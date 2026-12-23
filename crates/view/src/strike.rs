//! Every hitbox has to show. Most lie on a limb, and what no limb covers gets a mark of the same size here.

use crate::View;
use crate::effects::{Hoop, Layer, Tint};
use crate::math::*;
use content::Content;
use draw::DrawList;
use rig::PAINT_PER_UNIT;
use sim::data::{EventKind, HitKind};
use sim::math::Capsule;
use sim::{Action, Fighter};

/// Places checked along a hitbox.
const SAMPLES: usize = 9;
/// A limb this close to the middle of a hitbox, in simulation units, still seems to fill it.
const NEAR: f32 = 3.0;
/// Radius from which a hitbox is a blast around the limb rather than the limb itself.
const BLAST: f32 = 7.0;

/// A hitbox that appeared and is still to be marked.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    slot: u8,
    /// The attacker on that tick. The picture may still be on its way to that pose, and a blade covers a lot of ground.
    by: Fighter,
    shape: Capsule,
    paint: Paint,
}

/// What a move paints along its own hitboxes, from the last cue it gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paint {
    /// Only what no limb covers.
    Bare,
    Roots,
    Roar,
}

/// How far into a move its hitboxes have been looked at.
#[derive(Clone, Copy, Debug, Default)]
pub struct Watched {
    serial: u16,
    mv: u8,
    frame: u16,
}

impl View {
    /// Notes the hitboxes that appear on this tick. The next frame marks them, even if another tick comes before it.
    pub(crate) fn watch_strikes(&mut self, content: &Content, i: usize) {
        let f = &self.now.fighters[i];
        if f.action != Action::Move {
            return;
        }
        let last = &mut self.watched[i];
        if (last.serial, last.mv) != (f.action_serial, f.mv) {
            *last = Watched { serial: f.action_serial, mv: f.mv, frame: 0 };
        }
        let events = &content.game.fighters[usize::from(f.def)].moves[usize::from(f.mv)].events;
        let names = &content.fighters[usize::from(f.def)].cues;
        let paint = |frame: u16| {
            let mut cues = events.iter().filter(|e| e.frame <= frame).filter_map(|e| match e.kind {
                EventKind::Cue(cue) => Some(names[usize::from(cue)].as_str()),
                _ => None,
            });
            match cues.next_back() {
                Some("crack") => Paint::Roots,
                Some("bellow") => Paint::Roar,
                _ => Paint::Bare,
            }
        };
        for (hitbox, shape) in sim::combat::visible_hitboxes(&content.game, f) {
            // Online, a correction can jump over the first active frame.
            let appears = hitbox.frames.0 > last.frame && hitbox.frames.0 <= f.frame;
            if appears && hitbox.kind == HitKind::Strike && self.strikes.len() < self.strikes.capacity() {
                self.strikes.push(Strike { slot: i as u8, by: *f, shape, paint: paint(hitbox.frames.0) });
            }
        }
        last.frame = last.frame.max(f.frame);
    }

    pub(crate) fn show_strikes(&mut self, content: &Content) {
        for k in 0..self.strikes.len() {
            let Strike { slot, by, shape, paint: own } = self.strikes[k];
            let i = usize::from(slot);
            let (a, b, radius) = (paint(shape.a), paint(shape.b), shape.r * PAINT_PER_UNIT);
            if self.effects.cut_slip(a, b, radius, slot) {
                continue;
            }
            match own {
                Paint::Bare => {}
                Paint::Roots => {
                    self.effects.roots(a, b, radius, slot);
                    continue;
                }
                Paint::Roar => {
                    self.effects.roar(mix(a, b, 0.5), radius, self.now.fighters[i].facing, slot);
                    continue;
                }
            }
            if shape.r >= BLAST {
                self.effects.oval(
                    mix(a, b, 0.5),
                    Hoop {
                        radius: (radius * 0.55, radius),
                        width: 16.0,
                        life: 0.3,
                        tint: Tint::pigment(slot),
                        angle: 0.0,
                        squash: 1.0,
                        layer: Layer::Behind,
                    },
                );
            }
            self.scratch.begin(draw::View::default());
            self.actors[i].draw_as_simulated(&mut self.scratch, content, &by);
            if let Some((from, to)) = bare_stretch(&shape, &self.scratch) {
                // The ends of the hitbox are round, those of the stroke are thin.
                let end = polar(angle_of(sub(to, from)), radius);
                self.effects.slash(sub(from, end), add(to, end), radius, 0.34, Tint::pigment(slot), 0.0);
            }
        }
        self.strikes.clear();
    }
}

/// The part of a hitbox with nothing painted on it, from end to end, in paint space.
fn bare_stretch(shape: &Capsule, picture: &DrawList) -> Option<(P2, P2)> {
    let (a, b) = (paint(shape.a), paint(shape.b));
    let reach = shape.r.min(NEAR) * PAINT_PER_UNIT;
    let covered = |p: P2| {
        picture.vertices().as_chunks::<4>().0.iter().any(|q| {
            let (across, down, to) = (sub(q[1].pos, q[0].pos), sub(q[2].pos, q[0].pos), sub(p, q[0].pos));
            let share = |side: P2| {
                let long = side[0] * side[0] + side[1] * side[1];
                if long > 0.0 { ((to[0] * side[0] + to[1] * side[1]) / long).clamp(0.0, 1.0) } else { 0.0 }
            };
            let (u, v) = (share(across), share(down));
            length(sub(to, [across[0] * u + down[0] * v, across[1] * u + down[1] * v])) < reach
        })
    };
    let at = |k: usize| mix(a, b, k as f32 / (SAMPLES - 1) as f32);
    let mut bare = (0..SAMPLES).filter(|&k| !covered(at(k)));
    let first = bare.next()?;
    let last = bare.next_back()?;
    (last - first >= 2).then(|| (at(first), at(last)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::vec2;

    #[test]
    fn only_what_no_limb_covers_is_marked() {
        let mut picture = DrawList::new();
        // Something painted on the right half.
        for x in 0..6 {
            picture.circle([x as f32 * 120.0, 0.0], 40.0, [0.0, 0.0, 0.0, 1.0]);
        }
        let shape = Capsule { a: vec2(-40.0, 0.0), b: vec2(16.0, 0.0), r: 3.0 };
        let (from, to) = bare_stretch(&shape, &picture).expect("the left is bare");
        assert!(from[0] == -40.0 * PAINT_PER_UNIT && to[0] < 0.0 && to[0] > -20.0 * PAINT_PER_UNIT, "{to:?}");
        let on_limb = Capsule { a: vec2(0.0, 0.0), b: vec2(16.0, 0.0), r: 3.0 };
        assert!(bare_stretch(&on_limb, &picture).is_none());
    }

    /// A ripple along the floor is thinner than the slack given to limbs, which used to hide that nothing covered it.
    #[test]
    fn a_thin_hitbox_next_to_a_limb_is_marked() {
        let mut picture = DrawList::new();
        picture.circle([0.0, 0.0], 3.0 * PAINT_PER_UNIT, [0.0, 0.0, 0.0, 1.0]);
        let ripple = Capsule { a: vec2(3.5, 0.0), b: vec2(9.0, 0.0), r: 2.0 };
        let (from, to) = bare_stretch(&ripple, &picture).expect("the far part is bare");
        assert!(from[0] > 4.5 * PAINT_PER_UNIT && to[0] > 8.9 * PAINT_PER_UNIT);
    }
}
