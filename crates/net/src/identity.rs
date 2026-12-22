//! What two machines must have in common to play together.

use std::hash::{BuildHasher, Hasher, RandomState};

use sim::GameData;
use sim::digest::Digester;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub(crate) build: u64,
    pub(crate) content: u64,
    pub(crate) fighters: u8,
    pub(crate) stages: u8,
}

impl Identity {
    /// `build` names the exact version of the code, and `content` is the hash of `data`.
    pub fn new(build: &str, content: u64, data: &GameData) -> Identity {
        let mut hash = Digester::default();
        for byte in build.bytes() {
            hash.write(u64::from(byte));
        }
        Identity {
            build: hash.finish(),
            content,
            fighters: u8::try_from(data.fighters.len()).unwrap_or(u8::MAX),
            stages: u8::try_from(data.stages.len()).unwrap_or(u8::MAX),
        }
    }
}

/// Hard to guess, so a stranger cannot forge packets. The standard library seeds its hasher from the system.
pub(crate) fn secret() -> u64 {
    RandomState::new().build_hasher().finish()
}
