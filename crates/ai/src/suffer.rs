//! What to do while being hit, held, stunned or down.

use crate::lab::{Lab, World};
use crate::skill::Skill;
use sim::input::button::{ATTACK, SHIELD, SPECIAL};
use sim::rng::Rng;
use sim::{Action, Fighter, Input, Vec2, vec2};

const DIAGONAL: f32 = std::f32::consts::FRAC_1_SQRT_2;
const STICKS: [Vec2; 9] = [
    Vec2::ZERO,
    vec2(1.0, 0.0),
    vec2(-1.0, 0.0),
    vec2(0.0, 1.0),
    vec2(0.0, -1.0),
    vec2(DIAGONAL, DIAGONAL),
    vec2(-DIAGONAL, DIAGONAL),
    vec2(DIAGONAL, -DIAGONAL),
    vec2(-DIAGONAL, -DIAGONAL),
];
/// Directions examined on each tick of hitlag.
const TRIES: usize = 2;
/// Ticks between the tech press and the ground.
const TECH_LEAD: usize = 7;

/// Reaction to one hit.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pain {
    /// Hit this reaction was decided for.
    serial: u16,
    influences: bool,
    techs: bool,
    pressed: bool,
    roll: f32,
    tried: usize,
    best: Option<(Vec2, f32)>,
}

impl Pain {
    pub fn drive(&mut self, world: &World, lab: &mut Lab, rng: &mut Rng, skill: &Skill) -> Input {
        let f = &world.state.fighters[world.me];
        if f.action_serial != self.serial {
            *self = Pain {
                serial: f.action_serial,
                influences: rng.chance(u32::from(skill.influence)),
                techs: rng.chance(u32::from(skill.tech)),
                roll: rng.below(3) as f32 - 1.0,
                ..Pain::default()
            };
        }
        if f.hitlag > 0 {
            if !f.pending_di || !f.tumble || !self.influences {
                return Input::default();
            }
            for stick in STICKS.iter().skip(self.tried).take(TRIES) {
                let score = survive(world, lab, f, *stick);
                if self.best.is_none_or(|(_, best)| score > best) {
                    self.best = Some((*stick, score));
                }
            }
            self.tried += TRIES;
            return Input::new(self.best.map_or(Vec2::ZERO, |(stick, _)| stick), 0);
        }
        let roll = vec2(self.roll, 0.0);
        if self.pressed {
            return Input::new(roll, 0);
        }
        if f.tumble && self.techs && f.tech_lock == 0 && about_to_crash(world, lab, f) {
            self.pressed = true;
            return Input::new(roll, SHIELD);
        }
        Input::default()
    }
}

/// How far from the blast lines a launch stays with the stick held one way.
fn survive(world: &World, lab: &mut Lab, f: &Fighter, stick: Vec2) -> f32 {
    let mut f = *f;
    let blast = world.stage.blast;
    let mut margin = 120.0f32;
    for t in 0..140 {
        lab.tick(world, &mut f, world.me, Input::new(stick, 0));
        let side = (f.pos.x - blast.left).min(blast.right - f.pos.x);
        // Rising past the top only kills while the launch lasts.
        margin = margin.min(side).min(blast.top - f.pos.y);
        if margin < 0.0 || f.pos.y < blast.bottom {
            return t as f32 - 1000.0;
        }
        if f.action != Action::Hitstun {
            break;
        }
    }
    margin
}

/// A launched body will meet a surface within the tech window.
pub(crate) fn about_to_crash(world: &World, lab: &mut Lab, f: &Fighter) -> bool {
    let mut f = *f;
    let action = f.action;
    for _ in 0..TECH_LEAD {
        lab.tick(world, &mut f, world.me, Input::default());
        if f.action != action || f.hitlag > 0 {
            return matches!(f.action, Action::Bounce | Action::Hitstun);
        }
    }
    false
}

/// Alternates buttons and stick directions to shorten a grab or a stun.
pub(crate) fn mash(tick: u32, skill: &Skill) -> Input {
    let every = u32::from(skill.mash);
    if !tick.is_multiple_of(every) {
        return Input::default();
    }
    let turn = tick / every;
    let button = if turn.is_multiple_of(2) { ATTACK } else { SPECIAL };
    let side = if turn % 4 < 2 { 0.75 } else { -0.75 };
    Input::new(vec2(side, 0.0), button)
}
