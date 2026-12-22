//! Drives a match one tick at a time. Fighter 0 starts on the left and faces right.

use crate::fixture;
use sim::data::{HitDef, MoveDef, Slot};
use sim::input::button;
use sim::*;

pub const LEFT: Input = tilt(-120, 0);
pub const RIGHT: Input = tilt(120, 0);
pub const UP: Input = tilt(0, 120);
pub const DOWN: Input = tilt(0, -120);
pub const NEUTRAL: Input = tilt(0, 0);
pub const ATTACK: Input = press(button::ATTACK);
pub const SPECIAL: Input = press(button::SPECIAL);
pub const JUMP: Input = press(button::JUMP);
pub const SHIELD: Input = press(button::SHIELD);
pub const GRAB: Input = press(button::GRAB);

pub const fn tilt(x: i8, y: i8) -> Input {
    Input { stick: [x, y], cstick: [0, 0], buttons: 0 }
}

pub const fn press(buttons: u16) -> Input {
    Input { stick: [0, 0], cstick: [0, 0], buttons }
}

/// Stick of one input with the buttons of both.
pub fn with(a: Input, b: Input) -> Input {
    Input { buttons: a.buttons | b.buttons, ..a }
}

pub struct Game {
    pub data: GameData,
    pub state: MatchState,
    pub events: Events,
    /// Held by each player until changed.
    pub held: [Input; MAX_FIGHTERS],
}

impl Game {
    /// Two fighters without a mechanic, on the tick before the fight starts.
    pub fn new() -> Game {
        Game::with_fighters(&[0, 0])
    }

    pub fn with_fighters(ids: &[u8]) -> Game {
        Game::with_rules(ids, Rules { time: 0, ..Rules::default() })
    }

    pub fn with_rules(ids: &[u8], rules: Rules) -> Game {
        let data = fixture::data();
        let mut entrants = [None; MAX_FIGHTERS];
        for (slot, id) in entrants.iter_mut().zip(ids) {
            *slot = Some(Entrant { fighter: *id, ..Entrant::default() });
        }
        let state = new_match(&data, &MatchSetup { stage: 0, rules, entrants, seed: 7 });
        let mut game = Game { data, state, events: Events::default(), held: [NEUTRAL; MAX_FIGHTERS] };
        game.run(179);
        assert_eq!(game.state.phase, Phase::Countdown);
        game
    }

    pub fn step(&mut self) {
        step(&self.data, &mut self.state, &self.held, &mut self.events);
    }

    pub fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.step();
        }
    }

    /// One tick with this input, then back to what was held.
    pub fn tap(&mut self, player: usize, input: Input) {
        let before = std::mem::replace(&mut self.held[player], input);
        self.step();
        self.held[player] = before;
    }

    /// Ticks until the condition holds, which must happen within 600.
    pub fn until(&mut self, what: &str, done: impl Fn(&Game) -> bool) -> u32 {
        for ticks in 1..=600 {
            self.step();
            if done(self) {
                return ticks;
            }
        }
        panic!("never happened: {what}. Fighters: {:?} {:?}", self.show(0), self.show(1));
    }

    pub fn until_action(&mut self, player: usize, action: Action) -> u32 {
        self.until(&format!("{action:?}"), |g| g.f(player).action == action)
    }

    fn show(&self, i: usize) -> (Action, u16, u16, Vec2, Vec2) {
        let f = self.f(i);
        (f.action, f.frame, f.length, f.pos, f.vel)
    }

    pub fn f(&self, i: usize) -> &Fighter {
        &self.state.fighters[i]
    }

    pub fn f_mut(&mut self, i: usize) -> &mut Fighter {
        &mut self.state.fighters[i]
    }

    /// The data of a move of fighter definition 0.
    pub fn mv(&mut self, slot: Slot) -> &mut MoveDef {
        &mut self.data.fighters[0].moves[slot as usize]
    }

    pub fn hit(&mut self, slot: Slot) -> &mut HitDef {
        &mut self.mv(slot).hitboxes[0].hit
    }

    /// Puts a fighter down, standing on the main floor or a platform when there is one at this height.
    pub fn stand(&mut self, i: usize, x: f32, y: f32, facing: f32) {
        let floors = &self.data.stages[0].floors;
        let floor = floors.iter().position(|f| f.y == y && x >= f.x0 && x <= f.x1).expect("a floor") as u8;
        let def = &self.data.fighters[usize::from(self.state.fighters[i].def)];
        let f = &mut self.state.fighters[i];
        f.pos = vec2(x, y);
        f.facing = facing;
        f.vel = Vec2::ZERO;
        f.touch_ground(floor, def);
        f.start_late(Action::Idle, 0);
    }

    /// Puts a fighter in the air, falling from rest.
    pub fn float(&mut self, i: usize, x: f32, y: f32, facing: f32) {
        self.f_mut(i).leave_ground();
        let f = self.f_mut(i);
        f.pos = vec2(x, y);
        f.facing = facing;
        f.vel = Vec2::ZERO;
        f.start_late(Action::Air, 0);
    }

    /// Both fighters on the main floor, face to face and in range of every attack.
    pub fn face_off(&mut self) {
        self.stand(0, -5.0, 0.0, 1.0);
        self.stand(1, 5.0, 0.0, -1.0);
    }

    pub fn start_move(&mut self, i: usize, slot: Slot) {
        let def = &self.data.fighters[usize::from(self.state.fighters[i].def)];
        self.state.fighters[i].start_move(slot as u8, def, i, &mut self.events);
        self.state.fighters[i].frame = 0;
    }

    /// Runs until this fighter's current attack touches something, and returns the event.
    pub fn until_hit(&mut self) -> Event {
        for _ in 0..120 {
            self.step();
            let hit = |e: &&Event| matches!(e, Event::Hit { .. } | Event::Shielded { .. } | Event::Parried { .. });
            if let Some(event) = self.events.as_slice().iter().find(hit) {
                return *event;
            }
        }
        panic!("nothing was hit: {:?} {:?}", self.show(0), self.show(1));
    }

    pub fn saw(&self, wanted: impl Fn(&Event) -> bool) -> bool {
        self.events.as_slice().iter().any(wanted)
    }
}

#[track_caller]
pub fn close(got: f32, expected: f32, tolerance: f32) {
    assert!((got - expected).abs() <= tolerance, "{got} should be {expected}");
}
