//! A match without a window: one attacker, one victim, inputs fed by hand.

use std::path::{Path, PathBuf};

use content::Content;
use sim::data::{MoveKind, Slot};
use sim::input::button;
use sim::{Action, Entrant, Event, Events, Input, MatchSetup, MatchState, Rules, Vec2, new_match, step, vec2};

pub const IDLE: Input = Input { stick: [0, 0], cstick: [0, 0], buttons: 0 };

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn load() -> Content {
    content::load(&root()).unwrap_or_else(|e| panic!("{e}"))
}

/// The stage without platforms.
pub fn flat(content: &Content) -> u8 {
    let flat = content.game.stages.iter().position(|s| s.floors.len() == 1);
    flat.expect("a flat stage") as u8
}

/// Training match on the flat stage, both fighters facing right and standing on the floor.
pub fn arena(content: &Content, attacker: usize, victim: usize, at: f32, gap: f32) -> MatchState {
    let entrant = |fighter: usize| Some(Entrant { fighter: fighter as u8, ..Entrant::default() });
    let setup = MatchSetup {
        stage: flat(content),
        rules: Rules { training: true, ..Rules::default() },
        entrants: [entrant(attacker), entrant(victim), None, None],
        seed: 7,
    };
    let mut state = new_match(&content.game, &setup);
    for (f, x) in state.fighters.iter_mut().zip([at, at + gap]) {
        f.pos = vec2(x, 0.0);
        f.last_pos = f.pos;
        f.facing = 1.0;
    }
    state
}

pub struct Sim<'a> {
    pub content: &'a Content,
    pub state: MatchState,
    pub events: Events,
}

impl<'a> Sim<'a> {
    pub fn new(content: &'a Content, state: MatchState) -> Sim<'a> {
        Sim { content, state, events: Events::default() }
    }

    pub fn tick(&mut self, attacker: Input, victim: Input) {
        let inputs = [attacker, victim, Input::default(), Input::default()];
        step(&self.content.game, &mut self.state, &inputs, &mut self.events);
    }

    /// Whether the first fighter hit the second one on this tick.
    pub fn hit(&self) -> bool {
        self.events.as_slice().iter().any(|e| matches!(e, Event::Hit { victim: 1, .. }))
    }

    /// Starts a move outright, whatever its input is.
    pub fn start(&mut self, who: usize, mv: u8) {
        let f = &mut self.state.fighters[who];
        let def = &self.content.game.fighters[usize::from(f.def)];
        f.start_move(mv, def, who, &mut self.events);
        f.frame = 0;
    }

    /// Lifts a fighter off the floor, or moves it in the air.
    pub fn lift(&mut self, who: usize, to: Vec2) {
        let f = &mut self.state.fighters[who];
        f.leave_ground();
        f.start(Action::Air, 0);
        f.pos = to;
        f.last_pos = to;
        f.jumps_left = self.content.game.fighters[usize::from(f.def)].attributes.air_jumps;
    }
}

/// The input that asks for a move, for a fighter facing right.
pub fn press(slot: Slot) -> Input {
    use Slot::*;
    let (stick, buttons) = match slot {
        Jab | AirNeutral | DashAttack => ((0.0, 0.0), button::ATTACK),
        TiltForward | AirForward => ((0.5, 0.0), button::ATTACK),
        TiltUp | AirUp => ((0.0, 0.5), button::ATTACK),
        TiltDown | AirDown => ((0.0, -0.5), button::ATTACK),
        AirBack => ((-0.5, 0.0), button::ATTACK),
        SmashForward => ((0.5, 0.0), button::ATTACK | button::SPECIAL),
        SmashUp => ((0.0, 0.5), button::ATTACK | button::SPECIAL),
        SmashDown => ((0.0, -0.5), button::ATTACK | button::SPECIAL),
        SpecialNeutral | FinalSmash => ((0.0, 0.0), button::SPECIAL),
        SpecialSide => ((0.7, 0.0), button::SPECIAL),
        SpecialUp => ((0.0, 1.0), button::SPECIAL),
        SpecialDown => ((0.0, -1.0), button::SPECIAL),
        Grab | DashGrab | PivotGrab => ((0.0, 0.0), button::GRAB),
        Pummel => ((0.0, 0.0), button::ATTACK),
        ThrowForward => ((1.0, 0.0), 0),
        ThrowBack => ((-1.0, 0.0), 0),
        ThrowUp => ((0.0, 1.0), 0),
        ThrowDown => ((0.0, -1.0), 0),
        GetupAttack | LedgeAttack => ((0.0, 0.0), button::ATTACK),
    };
    Input::new(vec2(stick.0, stick.1), buttons)
}

/// Nearest and farthest gap at which a move connects with a target standing still or in the air.
pub fn reach(content: &Content, attacker: usize, victim: usize, mv: u8) -> Option<(f32, f32)> {
    let kind = content.game.fighters[attacker].moves[usize::from(mv)].kind;
    let mut found: Option<(f32, f32)> = None;
    for step in -10..=30 {
        let gap = step as f32 * 2.0;
        for height in [0.0, 12.0, -14.0] {
            let mut sim = Sim::new(content, arena(content, attacker, victim, -10.0, gap));
            if kind == MoveKind::Aerial {
                sim.lift(0, vec2(-10.0, 30.0));
                sim.lift(1, vec2(-10.0 + gap, 30.0 + height));
            } else if height > 0.0 {
                sim.lift(1, vec2(-10.0 + gap, height));
            } else if height < 0.0 {
                continue;
            }
            sim.start(0, mv);
            for _ in 0..90 {
                sim.tick(IDLE, IDLE);
                let caught = sim.events.as_slice().iter().any(|e| matches!(e, Event::Grabbed { attacker: 0, .. }));
                if sim.hit() || caught {
                    found = Some(found.map_or((gap, gap), |(a, b)| (a.min(gap), b.max(gap))));
                    break;
                }
            }
        }
    }
    found
}
