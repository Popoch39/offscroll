//! Runs copies of fighters into the future with the real rules, one at a time and without combat.

use sim::consts::TRIP_FRAMES;
use sim::data::StageDef;
use sim::fighter::{self, Ctx, Interaction, Interactions};
use sim::rng::Rng;
use sim::{Action, Events, Fighter, GameData, Input, MatchState, Vec2};

#[derive(Clone, Copy, Debug)]
pub(crate) struct World<'a> {
    pub data: &'a GameData,
    pub state: &'a MatchState,
    pub stage: &'a StageDef,
    pub me: usize,
}

/// A projectile that left a copy's hands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fired {
    pub id: u8,
    pub offset: Vec2,
    pub angle: f32,
}

#[derive(Debug)]
pub(crate) struct Lab {
    events: Events,
    rng: Rng,
    interactions: Interactions,
    /// Ticks simulated since the lab was opened, to keep a call within its budget.
    pub spent: u32,
}

impl Lab {
    /// Too much was simulated already for this call: what is left can wait for the next one.
    pub fn is_tired(&self) -> bool {
        self.spent > 480
    }

    pub fn new() -> Lab {
        Lab { events: Events::default(), rng: Rng::new(0), interactions: Interactions::default(), spent: 0 }
    }

    /// Forgets the projectiles of the previous copy.
    pub fn reset(&mut self) {
        self.interactions = Interactions::default();
    }

    pub fn tick(&mut self, world: &World, f: &mut Fighter, id: usize, input: Input) {
        self.spent += 1;
        self.events.clear();
        if f.action != Action::Out {
            let frozen = f.hitlag > 0;
            f.input.read(input, &f.controls, frozen);
        }
        let mut ctx = Ctx {
            data: world.data,
            stage: world.stage,
            rules: world.state.rules,
            others: &world.state.fighters,
            me: id,
            locked: false,
            events: &mut self.events,
            rng: &mut self.rng,
            tick: world.state.tick,
            interactions: &mut self.interactions,
        };
        fighter::update(f, &mut ctx);
    }

    pub fn fired(&self) -> Option<Fired> {
        self.interactions.iter().find_map(|i| match i {
            Interaction::Fire { id, offset, angle, .. } => Some(Fired { id, offset, angle }),
            _ => None,
        })
    }
}

/// Cannot act on the next tick.
pub(crate) fn is_busy(f: &Fighter) -> bool {
    f.hitlag > 0
        || f.action == Action::Trip && f.frame <= TRIP_FRAMES
        || !matches!(
            f.action,
            Action::Idle
                | Action::Walk
                | Action::Dash
                | Action::Run
                | Action::RunStop
                | Action::RunTurn
                | Action::Turn
                | Action::Crouch
                | Action::Air
                | Action::AirJump
                | Action::Tumble
                | Action::Shield
                | Action::GrabHold
                | Action::Lying
                | Action::Trip
                | Action::LedgeHang
                | Action::Taunt
                | Action::RespawnWait
        )
}

/// Ticks until the fighter can act again. `None` when only an event can free it.
pub(crate) fn lag_left(f: &Fighter) -> Option<u16> {
    if !is_busy(f) {
        return Some(0);
    }
    if f.action == Action::Trip {
        return Some(TRIP_FRAMES + 1 - f.frame + f.hitlag);
    }
    if f.action == Action::Helpless || f.length == 0 {
        return if f.hitlag > 0 && f.action != Action::Helpless { Some(f.hitlag) } else { None };
    }
    Some(f.length.saturating_sub(f.frame) + f.hitlag)
}

/// Some ground below the feet.
pub(crate) fn is_over_ground(stage: &StageDef, p: Vec2) -> bool {
    stage.floors.iter().any(|floor| p.x > floor.x0 && p.x < floor.x1 && p.y >= floor.y - 0.01)
}

/// In the air with nothing to land on.
pub(crate) fn is_offstage(stage: &StageDef, f: &Fighter) -> bool {
    !f.grounded() && !f.action.is_on_ledge() && !is_over_ground(stage, f.pos)
}
