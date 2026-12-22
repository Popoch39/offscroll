//! State hashing, used to prove that two simulations are identical.

use crate::math::Vec2;

/// 64-bit hash over raw bit patterns. Two states share a digest only if every field is bit-identical.
#[derive(Clone, Copy, Debug)]
pub struct Digester(u64);

impl Default for Digester {
    fn default() -> Self {
        Digester(0xcbf2_9ce4_8422_2325)
    }
}

impl Digester {
    pub fn write(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29);
    }

    pub fn finish(self) -> u64 {
        let x = (self.0 ^ (self.0 >> 32)).wrapping_mul(0xd6e8_feb8_6659_fd93);
        x ^ (x >> 32)
    }
}

pub trait Digest {
    fn digest(&self, h: &mut Digester);
}

macro_rules! digest_as_u64 {
    ($($t:ty),*) => {$(
        impl Digest for $t {
            fn digest(&self, h: &mut Digester) {
                h.write(*self as u64);
            }
        }
    )*};
}
digest_as_u64!(u8, u16, u32, u64, i8, i16, i32, bool);

impl Digest for u128 {
    fn digest(&self, h: &mut Digester) {
        h.write(*self as u64);
        h.write((*self >> 64) as u64);
    }
}

impl Digest for f32 {
    fn digest(&self, h: &mut Digester) {
        h.write(u64::from(self.to_bits()));
    }
}

impl Digest for Vec2 {
    fn digest(&self, h: &mut Digester) {
        self.x.digest(h);
        self.y.digest(h);
    }
}

impl<T: Digest, const N: usize> Digest for [T; N] {
    fn digest(&self, h: &mut Digester) {
        for item in self {
            item.digest(h);
        }
    }
}

/// Declares a plain-data struct with a default value per field, copied by `memcpy` and hashed field by field.
/// A field added here can never be forgotten by the determinism tests.
macro_rules! state {
    ($(#[$meta:meta])* pub struct $name:ident { $($(#[$field_meta:meta])* pub $field:ident: $ty:ty = $default:expr,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name { $($(#[$field_meta])* pub $field: $ty,)* }

        impl Default for $name {
            fn default() -> Self {
                $name { $($field: $default,)* }
            }
        }

        impl $crate::digest::Digest for $name {
            fn digest(&self, h: &mut $crate::digest::Digester) {
                $($crate::digest::Digest::digest(&self.$field, h);)*
            }
        }
    };
}
pub(crate) use state;

/// Hashes a fieldless enum by its discriminant.
macro_rules! digest_enum {
    ($($t:ty),*) => {$(
        impl $crate::digest::Digest for $t {
            fn digest(&self, h: &mut $crate::digest::Digester) {
                h.write(*self as u64);
            }
        }
    )*};
}
pub(crate) use digest_enum;
