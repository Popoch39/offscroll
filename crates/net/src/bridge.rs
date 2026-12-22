//! Feeds GGRS from memory.
//!
//! GGRS wants to own the network. This socket answers its handshake on the spot, drops what it sends, and gives it
//! inputs that `wire` has already checked. Its message type has no public constructor, only serde, hence the small
//! serializer and deserializer.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use ggrs::{Message, NonBlockingSocket, PredictRepeatLast};
use serde::de::value::{Error as Unfit, SeqDeserializer, StrDeserializer};
use serde::de::{DeserializeSeed, EnumAccess, IntoDeserializer, VariantAccess, Visitor};
use serde::ser::{Impossible, SerializeStruct};
use serde::{Deserialize, Deserializer, Serialize, Serializer, forward_to_deserialize_any};
use sim::MatchState;

/// Peers are known to GGRS by player number.
#[derive(Debug)]
pub(crate) struct Config;

impl ggrs::Config for Config {
    type Input = u64;
    type InputPredictor = PredictRepeatLast;
    type State = MatchState;
    type Address = u8;
}

/// Messages waiting for GGRS, shared between the session and the socket it gave away.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mailbox(Rc<RefCell<Vec<(u8, Message)>>>);

impl NonBlockingSocket<u8> for Mailbox {
    fn send_to(&mut self, message: &Message, peer: &u8) {
        if let Some(number) = sync_request(message) {
            self.put(*peer, Value::Variant("SyncReply", &Value::Fields(&[Value::Int(i64::from(number))])));
        }
    }

    fn receive_all_messages(&mut self) -> Vec<(u8, Message)> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

impl Mailbox {
    fn put(&self, peer: u8, body: Value<'_>) {
        // Any constant works as the sender's number, except 0 which means "not known yet".
        let message = Message::deserialize(Value::Fields(&[Value::Fields(&[Value::Int(1)]), body]));
        debug_assert!(message.is_ok(), "GGRS changed its messages");
        if let Ok(message) = message {
            self.0.borrow_mut().push((peer, message));
        }
    }

    /// Tells GGRS that the peer has everything, so it neither resends nor gives up on it.
    pub fn acknowledge(&self, peer: u8) {
        self.put(peer, Value::Variant("InputAck", &Value::Fields(&[Value::Int(i64::from(i32::MAX))])));
    }

    /// Hands over inputs from frame `first`. `before` is the input of the frame before it, or 0.
    pub fn inputs(&self, peer: u8, players: usize, first: u32, before: u64, inputs: impl Iterator<Item = u64>) {
        let mut raw = Vec::new();
        let mut previous = before;
        for input in inputs {
            raw.extend((size_of::<u64>() as u16).to_le_bytes());
            raw.extend((input ^ previous).to_le_bytes());
            previous = input;
        }
        if raw.is_empty() {
            return;
        }
        // One uncompressed run: its length as a varint with a zero flag below, then the bytes.
        let mut packed = Vec::with_capacity(raw.len() + 4);
        let mut head = raw.len() << 1;
        while head >= 0x80 {
            packed.push(head as u8 | 0x80);
            head >>= 7;
        }
        packed.push(head as u8);
        packed.extend(raw);

        let connected = Value::Fields(&[Value::Bool(false), Value::Int(-1)]);
        let statuses = [connected; sim::MAX_FIGHTERS];
        let body = [
            Value::Fields(&statuses[..players]),
            Value::Bool(false),
            Value::Int(i64::from(first)),
            Value::Int(-1),
            Value::Bytes(&packed),
        ];
        self.put(peer, Value::Variant("Input", &Value::Fields(&body)));
    }
}

/// Just enough of a data model to build a `Message`.
#[derive(Clone, Copy)]
enum Value<'a> {
    Int(i64),
    Bool(bool),
    Bytes(&'a [u8]),
    /// A struct in declaration order, or a list.
    Fields(&'a [Value<'a>]),
    Variant(&'static str, &'a Value<'a>),
}

impl<'de> IntoDeserializer<'de, Unfit> for Value<'_> {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for Value<'_> {
    type Error = Unfit;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Unfit> {
        match self {
            Value::Int(v) => visitor.visit_i64(v),
            Value::Bool(v) => visitor.visit_bool(v),
            Value::Bytes(bytes) => visitor.visit_seq(SeqDeserializer::new(bytes.iter().copied())),
            Value::Fields(fields) => visitor.visit_seq(SeqDeserializer::new(fields.iter().copied())),
            Value::Variant(..) => visitor.visit_enum(self),
        }
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct
        newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

impl<'de> EnumAccess<'de> for Value<'_> {
    type Error = Unfit;
    type Variant = Self;

    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Self), Unfit> {
        let Value::Variant(name, body) = self else { return Err(serde::de::Error::custom("not a variant")) };
        let name: StrDeserializer<'_, Unfit> = name.into_deserializer();
        Ok((seed.deserialize(name)?, *body))
    }
}

impl<'de> VariantAccess<'de> for Value<'_> {
    type Error = Unfit;

    fn unit_variant(self) -> Result<(), Unfit> {
        Ok(())
    }

    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Unfit> {
        seed.deserialize(self)
    }

    fn tuple_variant<V: Visitor<'de>>(self, _: usize, visitor: V) -> Result<V::Value, Unfit> {
        self.deserialize_any(visitor)
    }

    fn struct_variant<V: Visitor<'de>>(self, _: &'static [&'static str], v: V) -> Result<V::Value, Unfit> {
        self.deserialize_any(v)
    }
}

/// The number to send back, if the message is a sync request.
fn sync_request(message: &Message) -> Option<u32> {
    let mut probe = Probe { in_request: false, number: None };
    // Stops with an error at the first thing that is not part of a sync request.
    let read = message.serialize(&mut probe);
    probe.number.filter(|_| read.is_ok())
}

struct Probe {
    in_request: bool,
    number: Option<u32>,
}

#[derive(Debug)]
struct NotARequest;

impl fmt::Display for NotARequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a sync request")
    }
}

impl std::error::Error for NotARequest {}

impl serde::ser::Error for NotARequest {
    fn custom<T: fmt::Display>(_: T) -> Self {
        NotARequest
    }
}

impl SerializeStruct for &mut Probe {
    type Ok = ();
    type Error = NotARequest;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, value: &T) -> Result<(), NotARequest> {
        value.serialize(&mut **self)
    }

    fn end(self) -> Result<(), NotARequest> {
        Ok(())
    }
}

macro_rules! refuse {
    ($($name:ident($($arg:ty),*) -> $out:ty;)*) => {
        $(fn $name(self, $(_: $arg),*) -> Result<$out, NotARequest> { Err(NotARequest) })*
    };
}

type Never = Impossible<(), NotARequest>;

impl Serializer for &mut Probe {
    type Ok = ();
    type Error = NotARequest;
    type SerializeSeq = Never;
    type SerializeTuple = Never;
    type SerializeTupleStruct = Never;
    type SerializeTupleVariant = Never;
    type SerializeMap = Never;
    type SerializeStruct = Self;
    type SerializeStructVariant = Never;

    /// The header.
    fn serialize_u16(self, _: u16) -> Result<(), NotARequest> {
        Ok(())
    }

    fn serialize_u32(self, number: u32) -> Result<(), NotARequest> {
        self.number = self.in_request.then_some(number);
        Ok(())
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, NotARequest> {
        Ok(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<(), NotARequest> {
        if variant != "SyncRequest" {
            return Err(NotARequest);
        }
        self.in_request = true;
        value.serialize(self)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, _: &T) -> Result<(), NotARequest> {
        Err(NotARequest)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, _: &T) -> Result<(), NotARequest> {
        Err(NotARequest)
    }

    refuse! {
        serialize_bool(bool) -> ();
        serialize_i8(i8) -> ();
        serialize_i16(i16) -> ();
        serialize_i32(i32) -> ();
        serialize_i64(i64) -> ();
        serialize_u8(u8) -> ();
        serialize_u64(u64) -> ();
        serialize_f32(f32) -> ();
        serialize_f64(f64) -> ();
        serialize_char(char) -> ();
        serialize_str(&str) -> ();
        serialize_bytes(&[u8]) -> ();
        serialize_none() -> ();
        serialize_unit() -> ();
        serialize_unit_struct(&'static str) -> ();
        serialize_unit_variant(&'static str, u32, &'static str) -> ();
        serialize_seq(Option<usize>) -> Never;
        serialize_tuple(usize) -> Never;
        serialize_tuple_struct(&'static str, usize) -> Never;
        serialize_tuple_variant(&'static str, u32, &'static str, usize) -> Never;
        serialize_map(Option<usize>) -> Never;
        serialize_struct_variant(&'static str, u32, &'static str, usize) -> Never;
    }
}
