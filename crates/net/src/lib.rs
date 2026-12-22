//! Online matches: a lobby to agree on the match, then rollback over GGRS.
//!
//! ```no_run
//! # use net::{Identity, Lobby, Player};
//! # fn run(data: sim::GameData, data_hash: u64, my_input: sim::Input) -> Result<(), net::Error> {
//! let identity = Identity::new(env!("CARGO_PKG_VERSION"), data_hash, &data);
//! let mut lobby = Lobby::host(7000, identity, Player::default())?;
//! let mut session = loop {
//!     // Once per frame. The host calls `lobby.start(..)` when everyone is ready.
//!     if let Some(session) = lobby.poll(&data)? {
//!         break session;
//!     }
//! };
//! // Once per tick. The next tick is due after `tick length * status.pace`.
//! let status = session.advance(&data, my_input, |state, events| { /* view, audio */ })?;
//! # Ok(())
//! # }
//! ```
//!
//! # Rollback and events
//!
//! `on_tick` runs at most once per call, for the newest tick, with the corrected state. Ticks simulated again during a
//! rollback are not reported. Their events are compared with those already given: an event that only the correction
//! revealed (a remote player's attack, most of the time) comes with the next tick, a few ticks late, and one that the
//! correction merely moved is not repeated. An event that never happened after all cannot be taken back, so anything
//! that matters, such as the end of the match, has to be read from the state.
//!
//! # The end of a match
//!
//! When the state says that the match is over, the winner is certain, but the others may still miss our last inputs, and
//! leaving at once could change the last moments for them. Keep calling `advance` until [`Session::finished`], then drop the session. Others may leave first,
//! so notices no longer matter by then. For a replay, take [`Session::setup`] and what [`Session::settled`] gives after
//! each `advance`: when `finished` is true, it has given everything.
//!
//! # Trust
//!
//! GGRS keeps the input queues and decides when to roll back, but its own network protocol is not used: it panics or
//! exhausts memory on some packets that a peer can forge. Everything received goes through `wire`, which checks it,
//! and GGRS only sees messages built here.
//!
//! With three or four players, **one hostile player can get another one dropped**. Every packet of a match says whom its
//! sender has lost, and one such claim is enough: the players who receive it drop the one it names, and that player's
//! own game ends with [`Error::Dropped`]. So a modified game that names an honest player in a single packet removes
//! them, and plays on with the others. Only somebody seated in the match can do this, and with two players there is
//! nobody else to drop.
//!
//! Requiring a majority would not prevent it. Every player needs everyone's inputs, so a match cannot go on while one
//! player misses those of another. Say Bob reports that Alice's inputs do not reach him, while the others receive them.
//! Either Alice holds them back from Bob only, or Bob lies, and to the others both look the same, however many they are.
//! One of the two has to go, and whichever the rule picks, a hostile player can take the other part. Here the player
//! complained about goes, because then a player with a broken connection is dropped by those who cannot hear them.
//!
//! The way out is to pass on everybody's inputs, signed by their author: Bob would get Alice's inputs from the others,
//! who could not alter them, so neither of the two could block the match alone. This is not done.

mod bridge;
mod events;
#[cfg(test)]
mod fixture;
mod identity;
mod lobby;
mod rollback;
mod session;
#[cfg(test)]
mod tests;
mod wire;

use std::{fmt, io};

pub use identity::Identity;
pub use lobby::{DEFAULT_PORT, Lobby, Stage};
pub use session::{MAX_DELAY, Notice, Session, Status};
use sim::input::Controls;
pub use wire::Refusal;

/// Ticks simulated ahead of the slowest player before the match waits for them, so also the longest rollback.
pub const MAX_ROLLBACK: u32 = 8;

/// Every fighter has this many.
pub(crate) const PALETTES: u8 = 8;

/// One player's choices before the match.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Player {
    pub fighter: u8,
    pub palette: u8,
    pub controls: Controls,
    pub ready: bool,
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// Not an address.
    BadAddress(String),
    /// Nobody answers at the host's address.
    NoAnswer,
    Refused(Refusal),
    /// The host closed the lobby or went silent.
    HostLost,
    /// The host sent players or a match that this game cannot have.
    BadSetup,
    /// `start` was called without two to four ready players, or with rules out of range.
    CannotStart,
    /// This player could not be reached when the match started.
    Unreachable {
        player: u8,
    },
    /// The other players went on without us, after our connection was interrupted for too long.
    Dropped,
    /// The machines no longer agree on the state of the match, which cannot go on.
    Desync {
        tick: u32,
    },
    /// GGRS refused a request. Always a bug in this crate.
    Internal(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "network error: {e}"),
            Error::BadAddress(text) => write!(f, "{text:?} is not an address"),
            Error::NoAnswer => write!(f, "the host does not answer"),
            Error::Refused(Refusal::Build) => write!(f, "the host runs another version of the game"),
            Error::Refused(Refusal::Content) => write!(f, "the host has different fighter or stage data"),
            Error::Refused(Refusal::Full) => write!(f, "the lobby is full"),
            Error::Refused(Refusal::Started) => write!(f, "the match has already started"),
            Error::HostLost => write!(f, "the connection to the host was lost"),
            Error::BadSetup => write!(f, "the host sent a match that cannot be played"),
            Error::CannotStart => write!(f, "the match cannot start with these players or rules"),
            Error::Unreachable { player } => write!(f, "player {} cannot be reached", player + 1),
            Error::Dropped => write!(f, "disconnected from the match"),
            Error::Desync { tick } => write!(f, "the match went out of sync at tick {tick}"),
            Error::Internal(e) => write!(f, "rollback error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Io(e)
    }
}

impl From<ggrs::GgrsError> for Error {
    fn from(e: ggrs::GgrsError) -> Error {
        Error::Internal(e.to_string())
    }
}
