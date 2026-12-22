//! Fighters against the stage. A body is a diamond: feet, head, and one point on each side.

use crate::data::StageDef;
use crate::math::{Vec2, vec2};

/// Longest step tested at once. Shorter than any solid is thick, so nothing tunnels.
const STEP: f32 = 1.5;
/// Distances closer than this are equal, whatever the rounding.
const TIE: f32 = 1e-3;
/// Sine of the angle under which a ceiling counts as flat.
const FLAT: f32 = 0.05;

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub half_width: f32,
    pub height: f32,
}

/// What a move ran into, last contact of each kind.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contact {
    pub floor: Option<u8>,
    /// Outward direction of the wall: 1 when it pushes right.
    pub wall: Option<f32>,
    pub ceiling: bool,
    /// Way up along an underside, whether it counts as a ceiling or a wall. Zero when flat.
    pub slope: Vec2,
}

/// Moves an airborne body and stops at the first floor. `passes` tells which floors it ignores.
pub fn move_airborne(
    stage: &StageDef,
    pos: &mut Vec2,
    delta: Vec2,
    body: Body,
    passes: impl Fn(u8) -> bool,
) -> Contact {
    let mut contact = Contact::default();
    let steps = (delta.length() / STEP).ceil().max(1.0);
    let step = delta * (1.0 / steps);
    for _ in 0..steps as u32 {
        let from = *pos;
        let mut to = from + step;
        if let Some((floor, at)) = floor_crossed(stage, from, to, &passes) {
            *pos = at;
            contact.floor = Some(floor);
            return contact;
        }
        push_out(stage, &mut to, body, &mut contact);
        // Being pushed sideways may put the feet through a floor.
        if let Some((floor, at)) = floor_crossed(stage, from, to, &passes) {
            *pos = at;
            contact.floor = Some(floor);
            return contact;
        }
        *pos = to;
    }
    contact
}

fn floor_crossed(stage: &StageDef, from: Vec2, to: Vec2, passes: impl Fn(u8) -> bool) -> Option<(u8, Vec2)> {
    if to.y > from.y {
        return None;
    }
    let mut best: Option<(u8, Vec2)> = None;
    for (i, floor) in stage.floors.iter().enumerate() {
        if from.y < floor.y || to.y > floor.y || passes(i as u8) {
            continue;
        }
        let drop = from.y - to.y;
        let t = if drop > 1e-6 { (from.y - floor.y) / drop } else { 0.0 };
        let x = from.x + (to.x - from.x) * t;
        if x >= floor.x0 && x <= floor.x1 && best.is_none_or(|(_, at)| floor.y > at.y) {
            best = Some((i as u8, vec2(to.x.clamp(floor.x0, floor.x1), floor.y)));
        }
    }
    best
}

/// Pushes the diamond out of every solid it overlaps.
pub fn push_out(stage: &StageDef, pos: &mut Vec2, body: Body, contact: &mut Contact) {
    let middle = body.height * 0.5;
    for solid in &stage.solids {
        for probe in [vec2(body.half_width, middle), vec2(-body.half_width, middle), vec2(0.0, body.height)] {
            if let Some(push) = exit(solid, *pos + probe) {
                *pos += push;
                note(push, contact);
            }
        }
        // Corners poking into the diamond, so a body slides along an edge instead of snapping past it.
        for &corner in solid {
            let height = corner.y - pos.y;
            if height <= 0.0 || height >= body.height {
                continue;
            }
            let width = if height < middle { height / middle } else { (body.height - height) / (body.height - middle) }
                * body.half_width;
            let dx = pos.x - corner.x;
            if dx.abs() < width && !inside(solid, vec2(pos.x, corner.y)) {
                // A body that a wall has just pushed is right on the corner: it goes on the same way, outward. So does
                // one that the thin tip of a stage runs through, or the next corner would push it back.
                let outward = dx.abs() < TIE || solid.iter().all(|c| c.y <= corner.y);
                let side =
                    if outward { corner.x - solid.iter().map(|c| c.x).sum::<f32>() / solid.len() as f32 } else { dx };
                let push = if side < 0.0 { -width - dx } else { width - dx };
                pos.x += push;
                note(vec2(push, 0.0), contact);
            }
        }
    }
}

fn note(push: Vec2, contact: &mut Contact) {
    if push.y < 0.0 {
        let along = vec2(push.y, -push.x).normalized();
        contact.slope = if along.y.abs() < FLAT { Vec2::ZERO } else { along * along.y.signum() };
    }
    if push.x.abs() >= push.y.abs() {
        contact.wall = Some(push.x.signum());
    } else if push.y < 0.0 {
        contact.ceiling = true;
    }
}

pub fn inside_solid(stage: &StageDef, p: Vec2) -> bool {
    stage.solids.iter().any(|solid| inside(solid, p))
}

fn edges(solid: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..solid.len()).map(|i| (solid[i], solid[(i + 1) % solid.len()]))
}

fn inside(solid: &[Vec2], p: Vec2) -> bool {
    edges(solid).all(|(a, b)| (b - a).cross(p - upper(a, b)) > 0.0)
}

/// The end of an edge to measure from. The first one would be another point in the mirror, rounded another way.
fn upper(a: Vec2, b: Vec2) -> Vec2 {
    if a.y >= b.y { a } else { b }
}

/// Shortest way out of a convex counter-clockwise polygon, never through its top.
fn exit(solid: &[Vec2], p: Vec2) -> Option<Vec2> {
    let mut best: Option<(f32, Vec2)> = None;
    for (a, b) in edges(solid) {
        let along = (b - a).normalized();
        let outward = vec2(along.y, -along.x);
        let depth = -(p - upper(a, b)).dot(outward);
        if depth <= 0.0 {
            return None;
        }
        // At equal depths the steeper side wins, so a corner stops nobody and does not depend on the edge order.
        let better = |(d, o): (f32, Vec2)| depth < d - TIE || (depth < d + TIE && outward.x.abs() > o.x.abs());
        if outward.y < 0.7 && best.is_none_or(better) {
            best = Some((depth, outward));
        }
    }
    best.map(|(depth, outward)| outward * depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Floor;

    fn slab() -> StageDef {
        StageDef {
            floors: vec![
                Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false },
                Floor { x0: -20.0, x1: 20.0, y: 25.0, soft: true },
            ],
            solids: vec![vec![vec2(-80.0, 0.0), vec2(-50.0, -20.0), vec2(50.0, -20.0), vec2(80.0, 0.0)]],
            ..StageDef::default()
        }
    }
    const BODY: Body = Body { half_width: 3.5, height: 15.0 };

    #[test]
    fn a_fast_fall_never_goes_through_the_floor() {
        let mut p = vec2(30.0, 9.0);
        let c = move_airborne(&slab(), &mut p, vec2(0.0, -400.0), BODY, |_| false);
        assert_eq!((c.floor, p), (Some(0), vec2(30.0, 0.0)));
    }

    #[test]
    fn soft_platforms_let_bodies_rise_through_and_catch_them_after() {
        let stage = slab();
        let mut p = vec2(0.0, 1.0);
        assert_eq!(move_airborne(&stage, &mut p, vec2(0.0, 30.0), BODY, |_| false).floor, None);
        assert_eq!(move_airborne(&stage, &mut p, vec2(0.0, -30.0), BODY, |_| false).floor, Some(1));
    }

    #[test]
    fn a_body_under_the_stage_hits_its_head() {
        let mut p = vec2(0.0, -60.0);
        let c = move_airborne(&slab(), &mut p, vec2(0.0, 50.0), BODY, |_| false);
        assert!(c.ceiling);
        assert!(p.y + BODY.height <= -20.0 + 1e-3, "{p:?}");
    }

    #[test]
    fn a_wall_stops_a_body_level_with_its_bottom_corner_on_both_sides() {
        let corners = vec![vec2(-80.0, 0.0), vec2(-80.0, -60.0), vec2(80.0, -60.0), vec2(80.0, 0.0)];
        let stage = StageDef { solids: vec![corners], ..StageDef::default() };
        for side in [-1.0, 1.0] {
            let mut p = vec2(82.0 * side, -72.3);
            for _ in 0..5 {
                move_airborne(&stage, &mut p, vec2(-1.47 * side, 0.0), BODY, |_| false);
            }
            assert!(p.x * side > 80.0, "went under the stage from side {side}: {p:?}");
        }
    }

    #[test]
    fn a_diagonal_into_a_bottom_corner_slides_up_the_wall_on_both_sides() {
        let corners = vec![vec2(-80.0, 0.0), vec2(-80.0, -60.0), vec2(80.0, -60.0), vec2(80.0, 0.0)];
        let stage = StageDef { solids: vec![corners], ..StageDef::default() };
        for side in [-1.0, 1.0] {
            let mut p = vec2(83.5 * side, -67.5);
            let c = move_airborne(&stage, &mut p, vec2(-0.9 * side, 0.9), BODY, |_| false);
            assert_eq!((c.wall, c.ceiling), (Some(side), false));
            assert!((p.y + 66.6).abs() < 1e-3 && (p.x * side - 83.5).abs() < 1e-3, "{p:?}");
        }
    }

    #[test]
    fn a_body_falling_past_the_edge_slides_along_it() {
        let stage = slab();
        let mut p = vec2(80.5, 1.0);
        let mut last = p.x;
        for _ in 0..40 {
            move_airborne(&stage, &mut p, vec2(0.0, -1.0), BODY, |_| false);
            assert!((p.x - last).abs() < 1.6, "snapped from {last} to {}", p.x);
            last = p.x;
        }
        assert!(p.y < -30.0);
    }
}
