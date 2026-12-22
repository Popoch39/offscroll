//! Recorded matches: the setup and every input. The simulation does the rest, and hashes prove it did.
//!
//! Layout, little endian: magic, version, content fingerprint, setup, then one record per tick holding only the
//! players whose input changed, then a state hash per second and a final one, then the changes of controls.

use sim::digest::Digester;
use sim::input::{CStick, Controls};
use sim::{Entrant, GameData, Input, MAX_FIGHTERS, MatchSetup, MatchState, Rules};
use std::fmt;

const MAGIC: [u8; 4] = *b"INKR";
const VERSION: u16 = 2;
/// Without the changes of controls.
const VERSION_1: u16 = 1;
const CHECK_EVERY: u32 = 60;
/// Two hours. Longer matches keep playing but stop being recorded.
const MAX_TICKS: usize = 2 * 60 * 60 * 60;

#[derive(Clone, Debug, PartialEq)]
pub enum ReplayError {
    NotAReplay,
    Version(u16),
    /// Recorded with other fighters, stages or frame data.
    OtherContent,
    Damaged(&'static str),
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::NotAReplay => write!(f, "this file is not a replay"),
            ReplayError::Version(v) => write!(f, "replay format {v} is not supported by this version of the game"),
            ReplayError::OtherContent => write!(f, "recorded with different fighter or stage data"),
            ReplayError::Damaged(what) => write!(f, "the file is damaged ({what})"),
        }
    }
}

impl std::error::Error for ReplayError {}

/// Another device took a fighter over, with its own options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handover {
    /// Ticks played before it.
    pub tick: u32,
    pub player: u8,
    pub controls: Controls,
}

#[derive(Clone, Debug)]
pub struct Replay {
    pub fingerprint: u64,
    pub setup: MatchSetup,
    pub palettes: [u8; MAX_FIGHTERS],
    pub inputs: Vec<[Input; MAX_FIGHTERS]>,
    /// State hash after every `CHECK_EVERY` ticks.
    pub checks: Vec<u64>,
    pub final_hash: u64,
    pub handovers: Vec<Handover>,
}

/// Identifies the frame data a replay or an online match depends on.
pub fn fingerprint(data: &GameData) -> u64 {
    struct Text(Digester);
    impl fmt::Write for Text {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for chunk in s.as_bytes().chunks(8) {
                let mut word = [0; 8];
                word[..chunk.len()].copy_from_slice(chunk);
                self.0.write(u64::from_le_bytes(word));
            }
            Ok(())
        }
    }
    let mut text = Text(Digester::default());
    // Writing to a hasher cannot fail, and `Debug` prints every field, floats included, exactly.
    let _ = fmt::write(&mut text, format_args!("{data:?}"));
    text.0.finish()
}

impl Replay {
    pub fn new(fingerprint: u64, setup: MatchSetup, palettes: [u8; MAX_FIGHTERS]) -> Replay {
        // A full match fits without growing during play: 10 minutes.
        let ticks = 10 * 60 * 60;
        Replay {
            fingerprint,
            setup,
            palettes,
            inputs: Vec::with_capacity(ticks),
            checks: Vec::with_capacity(ticks / CHECK_EVERY as usize),
            final_hash: 0,
            // More than anyone unplugs in a match.
            handovers: Vec::with_capacity(16),
        }
    }

    /// Records the inputs of a tick and the state it led to.
    pub fn record(&mut self, inputs: &[Input; MAX_FIGHTERS], after: &MatchState) {
        if self.inputs.len() >= MAX_TICKS {
            return;
        }
        self.inputs.push(*inputs);
        if (self.inputs.len() as u32).is_multiple_of(CHECK_EVERY) {
            self.checks.push(after.hash());
        }
    }

    /// Records new controls, which count from the next tick recorded.
    pub fn hand_over(&mut self, player: u8, controls: Controls) {
        if self.inputs.len() < MAX_TICKS {
            self.handovers.push(Handover { tick: self.inputs.len() as u32, player, controls });
        }
    }

    pub fn finish(&mut self, last: &MatchState) {
        self.final_hash = last.hash();
    }

    /// Whether the state after `tick` ticks matches the recording. Ticks without a hash always match.
    pub fn agrees(&self, tick: usize, state: &MatchState) -> bool {
        let every = CHECK_EVERY as usize;
        if tick == self.inputs.len() {
            return state.hash() == self.final_hash;
        }
        if tick == 0 || !tick.is_multiple_of(every) {
            return true;
        }
        self.checks.get(tick / every - 1).is_none_or(|h| *h == state.hash())
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.inputs.len() * 4);
        out.extend(MAGIC);
        out.extend(VERSION.to_le_bytes());
        out.extend(self.fingerprint.to_le_bytes());
        let (s, r) = (&self.setup, &self.setup.rules);
        out.extend(s.seed.to_le_bytes());
        out.extend([s.stage, r.players, r.stocks]);
        out.extend(r.time.to_le_bytes());
        out.extend(r.launch_rate.to_le_bytes());
        out.extend([u8::from(r.final_smash), u8::from(r.training)]);
        for (entrant, palette) in s.entrants.iter().zip(self.palettes) {
            let e = entrant.unwrap_or_default();
            let flags = u8::from(entrant.is_some()) | flags(e.controls);
            out.extend([flags, e.fighter, e.controls.cstick as u8, palette]);
        }
        out.extend((self.inputs.len() as u32).to_le_bytes());
        let mut held = [Input::default(); MAX_FIGHTERS];
        for inputs in &self.inputs {
            let changed = (0..MAX_FIGHTERS).filter(|&i| inputs[i] != held[i]).fold(0u8, |mask, i| mask | 1 << i);
            out.push(changed);
            for i in (0..MAX_FIGHTERS).filter(|i| changed >> i & 1 != 0) {
                out.extend(&inputs[i].to_bits().to_le_bytes()[..6]);
            }
            held = *inputs;
        }
        out.extend((self.checks.len() as u32).to_le_bytes());
        for hash in &self.checks {
            out.extend(hash.to_le_bytes());
        }
        out.extend(self.final_hash.to_le_bytes());
        out.extend((self.handovers.len() as u32).to_le_bytes());
        for h in &self.handovers {
            out.extend(h.tick.to_le_bytes());
            out.extend([h.player, flags(h.controls), h.controls.cstick as u8]);
        }
        out
    }

    /// Reads a file and checks that it can be played with `data`.
    pub fn from_bytes(bytes: &[u8], data: &GameData, fingerprint: u64) -> Result<Replay, ReplayError> {
        let mut r = Reader { bytes };
        if r.take::<4>("header").map_err(|_| ReplayError::NotAReplay)? != MAGIC {
            return Err(ReplayError::NotAReplay);
        }
        let version = u16::from_le_bytes(r.take("version")?);
        if ![VERSION_1, VERSION].contains(&version) {
            return Err(ReplayError::Version(version));
        }
        if u64::from_le_bytes(r.take("fingerprint")?) != fingerprint {
            return Err(ReplayError::OtherContent);
        }
        let seed = u64::from_le_bytes(r.take("seed")?);
        let [stage, players, stocks] = r.take("rules")?;
        let time = u16::from_le_bytes(r.take("rules")?);
        let launch_rate = f32::from_le_bytes(r.take("rules")?);
        let [final_smash, training] = r.take::<2>("rules")?.map(|b| b != 0);
        if usize::from(stage) >= data.stages.len() {
            return Err(ReplayError::Damaged("stage"));
        }
        if !(0.1..=10.0).contains(&launch_rate) {
            return Err(ReplayError::Damaged("rules"));
        }
        let mut entrants = [None; MAX_FIGHTERS];
        let mut palettes = [0; MAX_FIGHTERS];
        for i in 0..MAX_FIGHTERS {
            let [flags, fighter, cstick, palette] = r.take("fighters")?;
            palettes[i] = palette;
            if flags & 1 == 0 {
                continue;
            }
            if usize::from(fighter) >= data.fighters.len() || (i > 0 && entrants[i - 1].is_none()) {
                return Err(ReplayError::Damaged("fighters"));
            }
            entrants[i] = Some(Entrant { fighter, controls: controls(flags, cstick)? });
        }
        if entrants[0].is_none() {
            return Err(ReplayError::Damaged("fighters"));
        }
        let ticks = u32::from_le_bytes(r.take("length")?) as usize;
        if ticks > MAX_TICKS || ticks > r.bytes.len() {
            return Err(ReplayError::Damaged("length"));
        }
        let mut inputs = Vec::with_capacity(ticks);
        let mut held = [Input::default(); MAX_FIGHTERS];
        for _ in 0..ticks {
            let [changed] = r.take("inputs")?;
            for (_, input) in held.iter_mut().enumerate().filter(|(i, _)| changed >> i & 1 != 0) {
                let [a, b, c, d, e, f] = r.take("inputs")?;
                *input = Input::from_bits(u64::from_le_bytes([a, b, c, d, e, f, 0, 0]));
            }
            inputs.push(held);
        }
        let count = u32::from_le_bytes(r.take("hashes")?) as usize;
        if count != ticks / CHECK_EVERY as usize {
            return Err(ReplayError::Damaged("hashes"));
        }
        let checks = (0..count).map(|_| r.take("hashes").map(u64::from_le_bytes)).collect::<Result<_, _>>()?;
        let final_hash = u64::from_le_bytes(r.take("hashes")?);
        let changes = if version == VERSION_1 { 0 } else { u32::from_le_bytes(r.take("controls")?) };
        let mut handovers = Vec::new();
        for _ in 0..changes {
            let tick = u32::from_le_bytes(r.take("controls")?);
            let [player, flags, cstick] = r.take("controls")?;
            if entrants.get(usize::from(player)).is_none_or(Option::is_none) {
                return Err(ReplayError::Damaged("controls"));
            }
            handovers.push(Handover { tick, player, controls: controls(flags, cstick)? });
        }
        let rules = Rules { players, stocks, time, launch_rate, final_smash, training };
        Ok(Replay {
            fingerprint,
            setup: MatchSetup { stage, rules, entrants, seed },
            palettes,
            inputs,
            checks,
            final_hash,
            handovers,
        })
    }
}

/// Bit 0 is left to the caller.
fn flags(c: Controls) -> u8 {
    u8::from(c.tap_jump) << 1 | u8::from(c.smash_shortcut) << 2
}

fn controls(flags: u8, cstick: u8) -> Result<Controls, ReplayError> {
    let cstick = [CStick::Smash, CStick::Tilt, CStick::Special]
        .into_iter()
        .find(|c| *c as u8 == cstick)
        .ok_or(ReplayError::Damaged("controls"))?;
    Ok(Controls { tap_jump: flags & 2 != 0, smash_shortcut: flags & 4 != 0, cstick })
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self, what: &'static str) -> Result<[u8; N], ReplayError> {
        let (head, rest) = self.bytes.split_first_chunk::<N>().ok_or(ReplayError::Damaged(what))?;
        self.bytes = rest;
        Ok(*head)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;
    use sim::Events;
    use sim::input::button;

    fn played(ticks: usize) -> (GameData, Replay) {
        let data = testing::data();
        let entrant =
            |fighter| Some(Entrant { fighter, controls: Controls { tap_jump: false, ..Controls::default() } });
        let setup = MatchSetup {
            stage: 0,
            rules: Rules { launch_rate: 1.5, ..Rules::default() },
            entrants: [entrant(0), entrant(1), entrant(0), None],
            seed: 77,
        };
        let mut replay = Replay::new(fingerprint(&data), setup, [0, 3, 7, 0]);
        let mut state = sim::new_match(&data, &setup);
        let mut events = Events::default();
        for tick in 0..ticks {
            let inputs = testing::busy_inputs(tick as u32);
            sim::step(&data, &mut state, &inputs, &mut events);
            replay.record(&inputs, &state);
        }
        replay.finish(&state);
        (data, replay)
    }

    #[test]
    fn survives_the_disk_and_replays_to_the_same_state() {
        let (data, replay) = played(1000);
        let read = Replay::from_bytes(&replay.to_bytes(), &data, fingerprint(&data)).unwrap();
        assert_eq!(read.inputs, replay.inputs);
        assert_eq!(read.palettes, [0, 3, 7, 0]);
        let mut state = sim::new_match(&data, &read.setup);
        let mut events = Events::default();
        for (tick, inputs) in read.inputs.iter().enumerate() {
            assert!(read.agrees(tick, &state), "diverged at tick {tick}");
            sim::step(&data, &mut state, inputs, &mut events);
        }
        assert!(read.agrees(read.inputs.len(), &state));
        assert_eq!(read.checks.len(), 16);
    }

    #[test]
    fn replays_of_the_first_version_still_play() {
        let (data, replay) = played(130);
        let mut bytes = replay.to_bytes();
        bytes[4..6].copy_from_slice(&VERSION_1.to_le_bytes());
        // They ended with the last hash.
        bytes.truncate(bytes.len() - 4);
        let read = Replay::from_bytes(&bytes, &data, fingerprint(&data)).unwrap();
        assert_eq!((read.inputs, read.final_hash, read.handovers), (replay.inputs, replay.final_hash, Vec::new()));
    }

    #[test]
    fn a_changed_input_is_noticed() {
        let (data, mut replay) = played(600);
        for tick in &mut replay.inputs[200..260] {
            tick[0].stick = [120, 0];
        }
        let mut state = sim::new_match(&data, &replay.setup);
        let mut events = Events::default();
        let agreed = replay.inputs.iter().enumerate().all(|(tick, inputs)| {
            sim::step(&data, &mut state, inputs, &mut events);
            replay.agrees(tick + 1, &state)
        });
        assert!(!agreed);
    }

    #[test]
    fn damaged_files_are_refused_without_panicking() {
        let (data, mut replay) = played(130);
        replay.hand_over(1, Controls::default());
        let print = fingerprint(&data);
        let bytes = replay.to_bytes();
        for length in 0..bytes.len() {
            assert!(Replay::from_bytes(&bytes[..length], &data, print).is_err(), "accepted {length} bytes");
        }
        for at in 0..bytes.len() {
            let mut broken = bytes.clone();
            broken[at] ^= 0xff;
            // Must return. When it accepts the file, playing it must be possible.
            if let Ok(read) = Replay::from_bytes(&broken, &data, print) {
                sim::new_match(&data, &read.setup);
            }
        }
        assert!(matches!(Replay::from_bytes(b"PK\x03\x04 zip", &data, print), Err(ReplayError::NotAReplay)));
        assert!(matches!(Replay::from_bytes(&bytes, &data, print ^ 1), Err(ReplayError::OtherContent)));
    }

    #[test]
    fn fingerprint_follows_the_frame_data() {
        let data = testing::data();
        let mut tuned = testing::data();
        tuned.fighters[0].moves[button::ATTACK as usize].total += 1;
        assert_ne!(fingerprint(&data), fingerprint(&tuned));
        assert_eq!(fingerprint(&data), fingerprint(&testing::data()));
    }
}
