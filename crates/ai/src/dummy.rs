//! A training partner that repeats one behaviour.

use crate::lab::{Lab, World};
use crate::suffer::about_to_crash;
use sim::input::button;
use sim::rng::Rng;
use sim::{Action, GameData, Input, MatchState, Vec2, vec2};

/// What the dummy does while nothing happens to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stance {
    #[default]
    Stand,
    Crouch,
    Jump,
    Shield,
}

/// Where the dummy holds the stick when it is launched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Influence {
    #[default]
    None,
    /// Toward the attacker.
    In,
    Away,
    Up,
    Down,
    /// A new direction for each hit.
    Random,
}

/// What the dummy does when it hits the floor in tumble.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tech {
    /// Misses the tech, then stands up.
    #[default]
    Miss,
    InPlace,
    RollIn,
    RollAway,
    /// A new choice for each hit, misses included.
    Random,
}

/// Settings of the training menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drill {
    pub stance: Stance,
    pub influence: Influence,
    pub tech: Tech,
    /// Air dodges on the first tick it can after each hit.
    pub air_dodge: bool,
}

#[derive(Clone, Debug)]
pub struct Dummy {
    pub drill: Drill,
    rng: Rng,
    was_frozen: bool,
    /// Side of the last attacker, -1 or 1.
    attacker_side: f32,
    influence: Influence,
    tech: Tech,
    /// The tech button went down for this launch.
    pressed: bool,
    /// Was hit, and has not dodged or landed since.
    owes_dodge: bool,
    /// Lets a worn shield grow back.
    resting: bool,
}

const DIRECTIONS: [Influence; 5] = [Influence::None, Influence::In, Influence::Away, Influence::Up, Influence::Down];
const TECHS: [Tech; 4] = [Tech::Miss, Tech::InPlace, Tech::RollIn, Tech::RollAway];

impl Dummy {
    pub fn new(drill: Drill, seed: u64) -> Dummy {
        Dummy {
            drill,
            rng: Rng::new(seed),
            was_frozen: false,
            attacker_side: 1.0,
            influence: Influence::None,
            tech: Tech::Miss,
            pressed: false,
            owes_dodge: false,
            resting: false,
        }
    }

    /// The input for the next tick.
    pub fn think(&mut self, data: &GameData, state: &MatchState, me: u8) -> Input {
        let f = &state.fighters[usize::from(me)];
        let hit = f.action == Action::Hitstun;
        if hit && f.hitlag > 0 && !self.was_frozen {
            self.new_hit(state, me);
        }
        self.was_frozen = hit && f.hitlag > 0;

        self.owes_dodge = match f.action {
            Action::Hitstun | Action::Tumble => self.drill.air_dodge,
            Action::Air | Action::AirJump => self.owes_dodge && self.drill.air_dodge,
            _ => false,
        };
        if self.owes_dodge && can_air_dodge(data, state, me) {
            return Input::new(Vec2::ZERO, button::SHIELD);
        }

        // Down, then released, so a stick or a button held for long is a new press each time.
        let blink = state.tick.is_multiple_of(2);
        match f.action {
            Action::Hitstun | Action::Tumble => self.fly(data, state, me),
            Action::AirDodge => Input::new(self.landing_stick(), 0),
            Action::Lying if blink => Input::new(vec2(0.0, 1.0), 0),
            Action::LedgeHang if blink => Input::new(vec2(f.facing, 0.0), 0),
            Action::Lying | Action::LedgeHang | Action::Bounce => Input::default(),
            _ => self.hold_stance(f.grounded(), f.shield, state.tick),
        }
    }

    fn new_hit(&mut self, state: &MatchState, me: u8) {
        let f = &state.fighters[usize::from(me)];
        // A launched fighter faces the way it came from.
        self.attacker_side = f.facing;
        self.pressed = false;
        let pick = |rng: &mut Rng, n: usize| rng.below(n as u32) as usize;
        self.influence = match self.drill.influence {
            Influence::Random => DIRECTIONS[pick(&mut self.rng, DIRECTIONS.len())],
            fixed => fixed,
        };
        self.tech = match self.drill.tech {
            Tech::Random => TECHS[pick(&mut self.rng, TECHS.len())],
            fixed => fixed,
        };
    }

    fn landing_stick(&self) -> Vec2 {
        match self.tech {
            Tech::RollIn => vec2(self.attacker_side * 0.7, 0.0),
            Tech::RollAway => vec2(-self.attacker_side * 0.7, 0.0),
            _ => Vec2::ZERO,
        }
    }

    fn fly(&mut self, data: &GameData, state: &MatchState, me: u8) -> Input {
        let f = &state.fighters[usize::from(me)];
        if f.action == Action::Hitstun && f.hitlag > 0 && !self.pressed {
            let stick = match self.influence {
                Influence::None | Influence::Random => Vec2::ZERO,
                Influence::In => vec2(self.attacker_side, 0.0),
                Influence::Away => vec2(-self.attacker_side, 0.0),
                Influence::Up => vec2(0.0, 1.0),
                Influence::Down => vec2(0.0, -1.0),
            };
            return Input::new(stick, 0);
        }
        if self.tech == Tech::Miss {
            return Input::default();
        }
        if self.pressed {
            return Input::new(self.landing_stick(), 0);
        }
        let Some(stage) = data.stages.get(usize::from(state.stage)) else { return Input::default() };
        let world = World { data, state, stage, me: usize::from(me) };
        if !about_to_crash(&world, &mut Lab::new(), f) {
            return Input::default();
        }
        self.pressed = true;
        // Past hitstun the button is an air dodge, which must not get a direction.
        let stick = if f.action == Action::Tumble { Vec2::ZERO } else { self.landing_stick() };
        Input::new(stick, button::SHIELD)
    }

    fn hold_stance(&mut self, grounded: bool, shield: f32, tick: u32) -> Input {
        self.resting = if self.resting { shield < 25.0 } else { shield < 8.0 };
        match self.drill.stance {
            Stance::Crouch if grounded => Input::new(vec2(0.0, -1.0), 0),
            Stance::Jump if grounded && tick.is_multiple_of(8) => Input::new(Vec2::ZERO, button::JUMP),
            Stance::Shield if grounded && !self.resting => Input::new(Vec2::ZERO, button::SHIELD),
            _ => Input::default(),
        }
    }
}

/// Shield pressed now starts an air dodge on the next tick. Pressed any sooner, it would only spend the tech.
fn can_air_dodge(data: &GameData, state: &MatchState, me: u8) -> bool {
    let me = usize::from(me);
    let mut f = state.fighters[me];
    if f.hitlag > 0 || f.grounded() {
        return false;
    }
    let Some(stage) = data.stages.get(usize::from(state.stage)) else { return false };
    let world = World { data, state, stage, me };
    Lab::new().tick(&world, &mut f, me, Input::new(Vec2::ZERO, button::SHIELD));
    f.action == Action::AirDodge
}
