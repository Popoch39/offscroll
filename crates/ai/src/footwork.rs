//! Moving along the ground without falling off it.

use sim::data::{Floor, StageDef};
use sim::math::sign;
use sim::{Action, Fighter, Vec2, vec2};

/// Below a dash, above the walking dead zone.
const WALK: f32 = 0.6;
/// Room a dash needs before an edge.
const DASH_ROOM: f32 = 30.0;

/// The floor under a grounded fighter.
pub(crate) fn floor_of<'a>(stage: &'a StageDef, f: &Fighter) -> Option<&'a Floor> {
    stage.floors.get(usize::from(f.floor))
}

/// Stick that brings a grounded fighter to `x`, running when it is far and in a hurry.
pub(crate) fn head_for(stage: &StageDef, f: &Fighter, x: f32, hurry: bool) -> Vec2 {
    let Some(floor) = floor_of(stage, f) else { return Vec2::ZERO };
    let x = if floor.soft { x } else { x.clamp(floor.x0 + 5.0, floor.x1 - 5.0) };
    let gap = x - f.pos.x;
    let side = sign(gap);
    let running = matches!(f.action, Action::Dash | Action::Run) && f.facing == side;
    // Speed carries on after the stick is released.
    let brake = if running { 14.0 } else { 3.0 };
    if gap.abs() < brake {
        return Vec2::ZERO;
    }
    let room = if side > 0.0 { floor.x1 - f.pos.x } else { f.pos.x - floor.x0 };
    // Walking stops at the end of a platform.
    if !running && floor.soft && (x > floor.x1 || x < floor.x0) {
        return if f.input.stick.x * side >= 0.2 { Vec2::ZERO } else { vec2(side, 0.0) };
    }
    let safe = floor.soft || room > if running { 16.0 } else { DASH_ROOM };
    if !hurry || !safe || (!running && gap.abs() < 24.0) {
        return vec2(side * WALK, 0.0);
    }
    // A dash needs the stick to come from the centre or the other side.
    if !running && f.input.stick.x * side >= 0.2 {
        return Vec2::ZERO;
    }
    vec2(side, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_off_a_platform_but_never_off_the_stage() {
        let floor = |soft| Floor { x0: -20.0, x1: 20.0, y: 0.0, soft };
        let stage = StageDef { floors: vec![floor(true), floor(false)], ..StageDef::default() };
        let mut f = Fighter { floor: 0, facing: 1.0, action: Action::Walk, ..Fighter::default() };
        f.pos.x = 19.5;
        assert_eq!(head_for(&stage, &f, 30.0, false).x, 1.0);
        f.input.stick.x = WALK;
        assert_eq!(head_for(&stage, &f, 30.0, false), Vec2::ZERO, "a dash starts from the centre");
        f.floor = 1;
        assert!(head_for(&stage, &f, 30.0, true).x <= 0.0);
    }
}
