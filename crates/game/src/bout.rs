//! One match in progress: who drives each fighter, the state, and its recording. No drawing and no clock.

use crate::devices::{Devices, Source};
use crate::lobby::{Lobby, Seat};
use crate::replay::Replay;
use crate::settings::{PLAYERS, Profile};
use ai::{Cpu, Drill, Dummy};
use sim::input::Controls;
use sim::{Entrant, Events, GameData, Input, MatchSetup, MatchState, Phase, Rules};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driver {
    /// A device, and the player number whose bindings it uses.
    Human {
        source: Source,
        profile: usize,
    },
    Cpu(u8),
    Dummy,
}

/// Everything decided before a match starts.
#[derive(Clone, Debug)]
pub struct Plan {
    pub setup: MatchSetup,
    pub palettes: [u8; PLAYERS],
    /// Same order as the entrants, without holes.
    pub drivers: [Option<Driver>; PLAYERS],
}

impl Plan {
    /// Nobody plays. Online matches fill in what they know.
    pub fn empty() -> Plan {
        let setup = MatchSetup { stage: 0, rules: Rules::default(), entrants: [None; PLAYERS], seed: 0 };
        Plan { setup, palettes: [0; PLAYERS], drivers: [None; PLAYERS] }
    }

    pub fn new(
        lobby: &Lobby,
        stage: u8,
        rules: Rules,
        seed: u64,
        devices: &Devices,
        profiles: &[Profile; PLAYERS],
    ) -> Plan {
        let mut plan = Plan {
            setup: MatchSetup { stage, rules, entrants: [None; PLAYERS], seed },
            palettes: [0; PLAYERS],
            drivers: [None; PLAYERS],
        };
        for (i, (number, slot)) in lobby.players().into_iter().enumerate() {
            let (driver, controls) = match slot.seat {
                Seat::Human(source) => {
                    let driver = Driver::Human { source, profile: number };
                    (driver, devices.controls(source, &profiles[number]))
                }
                Seat::Cpu(_) if lobby.training => (Driver::Dummy, Default::default()),
                Seat::Cpu(level) => (Driver::Cpu(level), Default::default()),
                Seat::Closed => continue,
            };
            plan.setup.entrants[i] = Some(Entrant { fighter: slot.fighter, controls });
            plan.palettes[i] = slot.palette;
            plan.drivers[i] = Some(driver);
        }
        plan
    }

    /// The same match again with other luck.
    pub fn with_seed(mut self, seed: u64) -> Plan {
        self.setup.seed = seed;
        self
    }
}

#[derive(Debug)]
pub struct Bout {
    pub plan: Plan,
    pub state: MatchState,
    pub events: Events,
    cpus: [Option<Cpu>; PLAYERS],
    pub dummy: Dummy,
    recording: Option<Replay>,
    playback: Option<Replay>,
    /// Time the last tick took: deciding for the CPUs, then the simulation.
    pub spent: [Duration; 2],
    /// First tick at which a replay stopped matching its hashes.
    pub diverged: Option<u32>,
}

impl Bout {
    /// `fingerprint` turns recording on. Training is never recorded: the player edits the state by hand.
    pub fn new(data: &GameData, plan: Plan, fingerprint: Option<u64>) -> Bout {
        let state = sim::new_match(data, &plan.setup);
        let recording = fingerprint
            .filter(|_| !plan.setup.rules.training)
            .map(|print| Replay::new(print, plan.setup, plan.palettes));
        Bout {
            state,
            events: Events::default(),
            cpus: cpus(&plan),
            dummy: Dummy::new(Drill::default(), plan.setup.seed),
            recording,
            playback: None,
            spent: [Duration::ZERO; 2],
            diverged: None,
            plan,
        }
    }

    pub fn playback(data: &GameData, replay: Replay) -> Bout {
        let plan = Plan { setup: replay.setup, palettes: replay.palettes, drivers: [None; PLAYERS] };
        Bout { playback: Some(replay), ..Bout::new(data, plan, None) }
    }

    pub fn take_playback(&mut self) -> Option<Replay> {
        self.playback.take()
    }

    pub fn is_playback(&self) -> bool {
        self.playback.is_some()
    }

    /// Hands a fighter to someone else, who brings their own controls. They keep them in a rematch.
    pub fn set_driver(&mut self, player: usize, driver: Driver, controls: Controls) {
        self.plan.drivers[player] = Some(driver);
        self.cpus[player] = cpus(&self.plan)[player].take();
        if let Some(entrant) = &mut self.plan.setup.entrants[player] {
            entrant.controls = controls;
        }
    }

    /// Gives the fighters the controls of the plan. Only right before a tick, so that a replay does it at the same time.
    fn apply_controls(&mut self) {
        if let Some(replay) = &self.playback {
            for h in replay.handovers.iter().filter(|h| h.tick == self.state.tick) {
                if let Some(entrant) = &mut self.plan.setup.entrants[usize::from(h.player)] {
                    entrant.controls = h.controls;
                }
            }
        }
        for (i, entrant) in self.plan.setup.entrants.iter().enumerate() {
            let Some(Entrant { controls, .. }) = *entrant else { continue };
            if self.state.fighters[i].controls != controls {
                self.state.fighters[i].controls = controls;
                if let Some(recording) = &mut self.recording {
                    recording.hand_over(i as u8, controls);
                }
            }
        }
    }

    /// Plays one tick. `human` reads a device. Returns false when there is nothing left to play.
    pub fn tick(&mut self, data: &GameData, mut human: impl FnMut(Source, usize) -> Input) -> bool {
        if self.is_over() {
            return false;
        }
        self.apply_controls();
        let start = Instant::now();
        let mut inputs = [Input::default(); PLAYERS];
        let tick = self.state.tick as usize;
        if let Some(replay) = &self.playback {
            inputs = replay.inputs.get(tick).copied().unwrap_or_default();
        } else {
            for (i, input) in inputs.iter_mut().enumerate() {
                let me = i as u8;
                *input = match self.plan.drivers[i] {
                    Some(Driver::Human { source, profile }) => human(source, profile),
                    Some(Driver::Cpu(_)) => {
                        self.cpus[i].as_mut().map_or_else(Input::default, |cpu| cpu.think(data, &self.state, me))
                    }
                    Some(Driver::Dummy) => self.dummy.think(data, &self.state, me),
                    None => Input::default(),
                };
            }
        }
        let decided = Instant::now();
        self.follow(data, tick as u32, &inputs);
        self.spent = [decided - start, decided.elapsed()];
        if let Some(replay) = &self.playback
            && self.diverged.is_none()
            && !replay.agrees(self.state.tick as usize, &self.state)
        {
            self.diverged = Some(self.state.tick);
        }
        true
    }

    /// Plays tick number `tick` with inputs decided elsewhere. A hole in the ticks ends the recording.
    pub fn follow(&mut self, data: &GameData, tick: u32, inputs: &[Input; PLAYERS]) {
        if tick != self.state.tick {
            self.recording = None;
        }
        sim::step(data, &mut self.state, inputs, &mut self.events);
        if let Some(recording) = &mut self.recording {
            recording.record(inputs, &self.state);
        }
    }

    pub fn is_over(&self) -> bool {
        let played = self.playback.as_ref().is_some_and(|r| self.state.tick as usize >= r.inputs.len());
        played || self.state.phase == Phase::Over
    }

    /// The recording so far, closed with the hash of the current state.
    pub fn finished_replay(&mut self) -> Option<Replay> {
        let mut replay = self.recording.take()?;
        replay.finish(&self.state);
        Some(replay)
    }

    /// Training: everyone back to their starting place. Keeps what drives them.
    pub fn restart(&mut self, data: &GameData) {
        self.state = sim::new_match(data, &self.plan.setup);
    }
}

fn cpus(plan: &Plan) -> [Option<Cpu>; PLAYERS] {
    std::array::from_fn(|i| match plan.drivers[i] {
        // Same seed, same match: a rematch with another seed plays out differently.
        Some(Driver::Cpu(level)) => Some(Cpu::new(level, plan.setup.seed.wrapping_add(1 + i as u64))),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{replay, testing};
    use input::{KeyboardSeat, Layout, PadStyle};

    const KEYS: Source = Source::Keys(KeyboardSeat::Alone);

    fn plan(rules: Rules) -> Plan {
        let mut lobby = Lobby::new(KEYS, vec![[0, 1, 2, 3, 4, 5, 6, 7]; 2], rules.training);
        lobby.slots[3].seat = Seat::Human(Source::Pad(9));
        let mut devices = Devices::new(Layout::Qwerty);
        devices.plug(9, "Pad".to_string(), PadStyle::Xbox, None);
        Plan::new(&lobby, 0, rules, 5, &devices, &Default::default())
    }

    #[test]
    fn a_plan_closes_the_holes_of_the_lobby() {
        let p = plan(Rules::default());
        assert!(p.setup.entrants[..3].iter().all(Option::is_some) && p.setup.entrants[3].is_none());
        assert_eq!(p.drivers[2], Some(Driver::Human { source: Source::Pad(9), profile: 3 }));
        assert!(matches!(p.drivers[1], Some(Driver::Cpu(5))));
        // A keyboard has a jump key, a pad jumps with the stick too.
        assert!(!p.setup.entrants[0].unwrap().controls.tap_jump);
        assert!(p.setup.entrants[2].unwrap().controls.tap_jump);
    }

    #[test]
    fn a_recorded_match_plays_back_identically() {
        let data = testing::data();
        let print = replay::fingerprint(&data);
        let mut bout = Bout::new(&data, plan(Rules::default()), Some(print));
        for tick in 0..900 {
            bout.tick(&data, |_, profile| testing::busy_inputs(tick)[profile]);
        }
        let bytes = bout.finished_replay().unwrap().to_bytes();
        let replay = Replay::from_bytes(&bytes, &data, print).unwrap();
        let mut again = Bout::playback(&data, replay);
        while again.tick(&data, |_, _| unreachable!("a replay reads no device")) {}
        assert_eq!((again.diverged, again.state.tick), (None, 900));
        assert_eq!(again.state.hash(), bout.state.hash());
    }

    #[test]
    fn a_new_device_brings_its_controls_and_the_replay_follows() {
        let data = testing::data();
        let print = replay::fingerprint(&data);
        let mut bout = Bout::new(&data, plan(Rules::default()), Some(print));
        // Flicks up: they jump or not, depending on the controls.
        let up = |tick: u32| Input::new(sim::vec2(0.0, if tick % 40 < 6 { 1.0 } else { 0.0 }), 0);
        let jumps = |bout: &Bout| bout.state.fighters[0].action == sim::Action::JumpSquat;
        let mut jumped = [false; 2];
        let pad = Controls { tap_jump: true, ..Controls::default() };
        for tick in 0..900 {
            if tick == 500 {
                let driver = Driver::Human { source: Source::Pad(9), profile: 0 };
                bout.set_driver(0, driver, pad);
            }
            bout.tick(&data, |_, _| up(tick));
            jumped[usize::from(tick >= 500)] |= jumps(&bout);
        }
        assert_eq!(jumped, [false, true]);
        assert_eq!(bout.plan.setup.entrants[0].unwrap().controls, pad, "a rematch keeps them");
        // One more, too late to matter.
        bout.set_driver(0, Driver::Dummy, Controls::default());
        let bytes = bout.finished_replay().unwrap().to_bytes();
        let replay = Replay::from_bytes(&bytes, &data, print).unwrap();
        assert_eq!(replay.handovers.len(), 1);
        let mut again = Bout::playback(&data, replay);
        while again.tick(&data, |_, _| unreachable!("a replay reads no device")) {}
        assert_eq!((again.diverged, again.state.hash()), (None, bout.state.hash()));
    }

    #[test]
    fn training_is_not_recorded_and_restarts() {
        let data = testing::data();
        let mut bout = Bout::new(&data, plan(Rules { training: true, ..Rules::default() }), Some(1));
        let start = bout.state.hash();
        for tick in 0..200 {
            bout.tick(&data, |_, profile| testing::busy_inputs(tick)[profile]);
        }
        assert_ne!(bout.state.hash(), start);
        bout.restart(&data);
        assert_eq!(bout.state.hash(), start);
        assert!(bout.finished_replay().is_none());
    }
}
