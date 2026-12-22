//! Packet format. Decoding accepts any bytes and never trusts a length, an index or a number.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use sim::input::{CStick, Controls};
use sim::{MAX_FIGHTERS, Rules};

use crate::Player;

/// Changes with the format, so another version of the game is recognised instead of misread.
const MAGIC: u32 = 0x4b4e_4902;
/// Below the size that networks split into fragments.
pub(crate) const MAX_PACKET: usize = 1200;
/// The two high bytes of `Input::to_bits` are always zero.
const INPUT_BYTES: usize = 6;
/// Inputs per player in one packet.
pub(crate) const MAX_INPUTS: usize = 32;

/// Why a host turns a player away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Build,
    Content,
    Full,
    Started,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Setup {
    pub stage: u8,
    pub rules: Rules,
    pub seed: u64,
    pub players: [Option<Player>; MAX_FIGHTERS],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Packet<'a> {
    /// Guest to host, all along the lobby. `token` is 0 until the host has given it.
    Join {
        nonce: u64,
        token: u64,
        build: u64,
        content: u64,
        player: Player,
        stamp: Stamp,
    },
    /// Host to a stranger. Only the owner of an address can answer with the token.
    Challenge {
        nonce: u64,
        token: u64,
    },
    Refuse {
        nonce: u64,
        reason: Refusal,
    },
    Seats {
        nonce: u64,
        seat: u8,
        players: [Option<Player>; MAX_FIGHTERS],
        stamp: Stamp,
    },
    /// `addresses` as the host sees them. The host's own is not in it.
    Start {
        nonce: u64,
        token: u64,
        seat: u8,
        setup: Setup,
        addresses: [Option<SocketAddr>; MAX_FIGHTERS],
    },
    /// Between all players before the first tick. `heard` has a bit per player.
    Meet {
        token: u64,
        from: u8,
        heard: u8,
    },
    Play(Play<'a>),
    /// `secret` is the match token, or in the lobby the token or nonce that the receiver knows. `dropped` tells the
    /// receiver that the match went on without them.
    Bye {
        secret: u64,
        dropped: bool,
    },
}

/// Sender's clock in microseconds, wrapping. Then the last one that came from the receiver, and how long ago. Together
/// they give the round trip.
pub(crate) type Stamp = (u32, Option<(u32, u32)>);

/// Sent every tick to every other player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Play<'a> {
    pub token: u64,
    pub from: u8,
    pub stamp: Stamp,
    pub frame: u32,
    /// How far the sender thinks it runs ahead of the receiver, in ticks.
    pub lead: f32,
    /// Bit per player that the sender has lost.
    pub gone: u8,
    /// How many ticks of input the sender has for each player.
    pub have: [u32; MAX_FIGHTERS],
    /// A frame that can no longer change, and the hash of its state.
    pub check: (u32, u64),
    /// The sender's inputs, and those of players that are gone.
    pub inputs: [Option<Inputs<'a>>; MAX_FIGHTERS],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Inputs<'a> {
    pub player: u8,
    pub first: u32,
    bytes: &'a [u8],
}

impl<'a> Inputs<'a> {
    pub fn iter(self) -> impl Iterator<Item = u64> + 'a {
        let inputs = self.bytes.as_chunks::<INPUT_BYTES>().0;
        inputs.iter().map(|&[a, b, c, d, e, f]| u64::from_le_bytes([a, b, c, d, e, f, 0, 0]))
    }
}

// ---------------------------------------------------------------- writing

impl Packet<'_> {
    pub fn write(&self, out: &mut Vec<u8>) {
        out.clear();
        out.extend(MAGIC.to_le_bytes());
        match *self {
            Packet::Join { nonce, token, build, content, player, stamp } => {
                out.push(0);
                for word in [nonce, token, build, content] {
                    out.extend(word.to_le_bytes());
                }
                write_player(out, player);
                write_stamp(out, stamp);
            }
            Packet::Challenge { nonce, token } => {
                out.push(1);
                out.extend(nonce.to_le_bytes());
                out.extend(token.to_le_bytes());
            }
            Packet::Refuse { nonce, reason } => {
                out.push(2);
                out.extend(nonce.to_le_bytes());
                out.push(reason as u8);
            }
            Packet::Seats { nonce, seat, players, stamp } => {
                out.push(3);
                out.extend(nonce.to_le_bytes());
                out.push(seat);
                write_players(out, players);
                write_stamp(out, stamp);
            }
            Packet::Start { nonce, token, seat, setup, addresses } => {
                out.push(4);
                out.extend(nonce.to_le_bytes());
                out.extend(token.to_le_bytes());
                out.push(seat);
                write_setup(out, setup);
                for address in addresses {
                    write_address(out, address);
                }
            }
            Packet::Meet { token, from, heard } => {
                out.push(5);
                out.extend(token.to_le_bytes());
                out.extend([from, heard]);
            }
            Packet::Play(play) => {
                out.push(6);
                out.extend(play.token.to_le_bytes());
                out.push(play.from);
                write_stamp(out, play.stamp);
                out.extend(play.frame.to_le_bytes());
                out.extend(play.lead.to_le_bytes());
                out.push(play.gone);
                for count in play.have {
                    out.extend(count.to_le_bytes());
                }
                out.extend(play.check.0.to_le_bytes());
                out.extend(play.check.1.to_le_bytes());
                for inputs in play.inputs.iter().flatten() {
                    out.push(inputs.player);
                    out.extend(inputs.first.to_le_bytes());
                    out.push((inputs.bytes.len() / INPUT_BYTES) as u8);
                    out.extend(inputs.bytes);
                }
            }
            Packet::Bye { secret, dropped } => {
                out.push(7);
                out.extend(secret.to_le_bytes());
                out.push(u8::from(dropped));
            }
        }
        debug_assert!(out.len() <= MAX_PACKET);
    }
}

/// Inputs ready to be put in a packet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedInputs {
    bytes: [u8; MAX_INPUTS * INPUT_BYTES],
    len: usize,
}

impl PackedInputs {
    /// Takes at most `MAX_INPUTS`.
    pub fn new(inputs: impl Iterator<Item = u64>) -> PackedInputs {
        let mut packed = PackedInputs { bytes: [0; MAX_INPUTS * INPUT_BYTES], len: 0 };
        for (slot, bits) in packed.bytes.as_chunks_mut::<INPUT_BYTES>().0.iter_mut().zip(inputs) {
            slot.copy_from_slice(&bits.to_le_bytes()[..INPUT_BYTES]);
            packed.len += INPUT_BYTES;
        }
        packed
    }

    /// `None` when there is nothing to send.
    pub fn section(&self, player: u8, first: u32) -> Option<Inputs<'_>> {
        (self.len > 0).then(|| Inputs { player, first, bytes: &self.bytes[..self.len] })
    }
}

fn write_stamp(out: &mut Vec<u8>, (sent, echo): Stamp) {
    out.extend(sent.to_le_bytes());
    out.push(u8::from(echo.is_some()));
    let (echo, held) = echo.unwrap_or_default();
    out.extend(echo.to_le_bytes());
    out.extend(held.to_le_bytes());
}

fn write_player(out: &mut Vec<u8>, player: Player) {
    let Player { fighter, palette, controls: Controls { tap_jump, cstick, smash_shortcut }, ready } = player;
    let flags = u8::from(tap_jump) | u8::from(smash_shortcut) << 1 | u8::from(ready) << 2;
    out.extend([fighter, palette, flags, cstick as u8]);
}

fn write_players(out: &mut Vec<u8>, players: [Option<Player>; MAX_FIGHTERS]) {
    for player in players {
        out.push(u8::from(player.is_some()));
        write_player(out, player.unwrap_or_default());
    }
}

fn write_setup(out: &mut Vec<u8>, setup: Setup) {
    // Named one by one: a new rule must not be left out, or the players would not play the same match.
    let Rules { players: _, stocks, time, launch_rate, final_smash, training: _ } = setup.rules;
    out.extend([setup.stage, stocks]);
    out.extend(time.to_le_bytes());
    out.extend(launch_rate.to_le_bytes());
    out.push(u8::from(final_smash));
    out.extend(setup.seed.to_le_bytes());
    write_players(out, setup.players);
}

fn write_address(out: &mut Vec<u8>, address: Option<SocketAddr>) {
    let (kind, ip, port) = match address {
        None => (0, [0; 16], 0),
        Some(SocketAddr::V4(a)) => (4, a.ip().to_ipv6_mapped().octets(), a.port()),
        Some(SocketAddr::V6(a)) => (6, a.ip().octets(), a.port()),
    };
    out.push(kind);
    out.extend(ip);
    out.extend(port.to_le_bytes());
}

// ---------------------------------------------------------------- reading

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(count)?;
        self.0 = tail;
        Some(head)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.bytes(N)?.try_into().ok()
    }

    fn u8(&mut self) -> Option<u8> {
        self.array().map(u8::from_le_bytes)
    }

    fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Option<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn f32(&mut self) -> Option<f32> {
        self.array().map(f32::from_le_bytes).filter(|v| v.is_finite())
    }

    fn bool(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn seat(&mut self) -> Option<u8> {
        self.u8().filter(|seat| usize::from(*seat) < MAX_FIGHTERS)
    }

    fn stamp(&mut self) -> Option<Stamp> {
        let (sent, echoes, echo) = (self.u32()?, self.bool()?, (self.u32()?, self.u32()?));
        Some((sent, echoes.then_some(echo)))
    }

    fn player(&mut self) -> Option<Player> {
        let [fighter, palette, flags, cstick] = self.array()?;
        let cstick = match cstick {
            0 => CStick::Smash,
            1 => CStick::Tilt,
            2 => CStick::Special,
            _ => return None,
        };
        let controls = Controls { tap_jump: flags & 1 != 0, smash_shortcut: flags & 2 != 0, cstick };
        Some(Player { fighter, palette, controls, ready: flags & 4 != 0 })
    }

    fn players(&mut self) -> Option<[Option<Player>; MAX_FIGHTERS]> {
        let mut players = [None; MAX_FIGHTERS];
        for slot in &mut players {
            let taken = self.bool()?;
            *slot = taken.then_some(self.player()?);
        }
        Some(players)
    }

    fn setup(&mut self) -> Option<Setup> {
        let [stage, stocks] = self.array()?;
        let (time, launch_rate, final_smash) = (self.u16()?, self.f32()?, self.bool()?);
        let (seed, players) = (self.u64()?, self.players()?);
        let count = players.iter().flatten().count() as u8;
        let rules = Rules { players: count, stocks, time, launch_rate, final_smash, training: false };
        Some(Setup { stage, rules, seed, players })
    }

    fn address(&mut self) -> Option<Option<SocketAddr>> {
        let kind = self.u8()?;
        let ip = Ipv6Addr::from(self.array::<16>()?);
        let port = self.u16()?;
        let ip = match kind {
            0 => return Some(None),
            4 => IpAddr::V4(ip.to_ipv4_mapped().unwrap_or(Ipv4Addr::UNSPECIFIED)),
            6 => IpAddr::V6(ip),
            _ => return None,
        };
        (port != 0 && !ip.is_unspecified() && !ip.is_multicast()).then(|| Some(SocketAddr::new(ip, port)))
    }

    fn inputs(&mut self) -> Option<Inputs<'a>> {
        let (player, first, count) = (self.seat()?, self.u32()?, usize::from(self.u8()?));
        let bytes = (1..=MAX_INPUTS).contains(&count).then(|| self.bytes(count * INPUT_BYTES))??;
        Some(Inputs { player, first, bytes })
    }

    fn play(&mut self) -> Option<Play<'a>> {
        let (token, from, stamp) = (self.u64()?, self.seat()?, self.stamp()?);
        let (frame, lead, gone) = (self.u32()?, self.f32()?, self.u8()?);
        let mut have = [0; MAX_FIGHTERS];
        for count in &mut have {
            *count = self.u32()?;
        }
        let check = (self.u32()?, self.u64()?);
        let mut inputs = [None; MAX_FIGHTERS];
        for section in &mut inputs {
            if self.0.is_empty() {
                break;
            }
            *section = Some(self.inputs()?);
        }
        Some(Play { token, from, stamp, frame, lead, gone, have, check, inputs })
    }
}

/// `None` for anything that is not exactly one packet of this version.
pub(crate) fn read(bytes: &[u8]) -> Option<Packet<'_>> {
    let mut r = Reader(bytes);
    if r.u32()? != MAGIC {
        return None;
    }
    let packet = match r.u8()? {
        0 => Packet::Join {
            nonce: r.u64()?,
            token: r.u64()?,
            build: r.u64()?,
            content: r.u64()?,
            player: r.player()?,
            stamp: r.stamp()?,
        },
        1 => Packet::Challenge { nonce: r.u64()?, token: r.u64()? },
        2 => {
            let nonce = r.u64()?;
            let reason = match r.u8()? {
                0 => Refusal::Build,
                1 => Refusal::Content,
                2 => Refusal::Full,
                3 => Refusal::Started,
                _ => return None,
            };
            Packet::Refuse { nonce, reason }
        }
        3 => Packet::Seats { nonce: r.u64()?, seat: r.seat()?, players: r.players()?, stamp: r.stamp()? },
        4 => {
            let (nonce, token, seat, setup) = (r.u64()?, r.u64()?, r.seat()?, r.setup()?);
            let mut addresses = [None; MAX_FIGHTERS];
            for address in &mut addresses {
                *address = r.address()?;
            }
            Packet::Start { nonce, token, seat, setup, addresses }
        }
        5 => Packet::Meet { token: r.u64()?, from: r.seat()?, heard: r.u8()? },
        6 => Packet::Play(r.play()?),
        7 => Packet::Bye { secret: r.u64()?, dropped: r.bool()? },
        _ => return None,
    };
    r.0.is_empty().then_some(packet)
}
