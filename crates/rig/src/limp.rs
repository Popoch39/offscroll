//! The inertia of a body that no longer holds itself: limbs, spine and head hang on springs and keep going when the
//! hips stop. For drawing only, like `Pose::blend`: hurtboxes come from the clips.

use crate::SUBSTEP;
use crate::math::{Vec2, hypot, sin_cos, wave};
use crate::pose::{P, Pose};

/// How a value of the pose gives way.
#[derive(Clone, Copy, Debug)]
enum Joint {
    /// A direction, in degrees. The part is this long, in paint units: the shorter, the wilder it whips.
    Swing(f32),
    /// The position of a foot along X or Y, in paint units.
    Drag(usize),
}

#[derive(Clone, Copy, Debug)]
struct Limb {
    param: P,
    joint: Joint,
    /// Oscillations per second.
    pace: f32,
    damping: f32,
    /// Farthest from the pose.
    reach: f32,
    /// How far it flutters at full speed.
    flutter: f32,
}

const fn swing(param: P, length: f32, pace: f32, reach: f32, flutter: f32) -> Limb {
    Limb { param, joint: Joint::Swing(length), pace, damping: 0.34, reach, flutter }
}

const fn drag(param: P, axis: usize, pace: f32, flutter: f32) -> Limb {
    Limb { param, joint: Joint::Drag(axis), pace, damping: 0.42, reach: 130.0, flutter }
}

/// A skeleton ignores the values it does not have.
const LIMBS: [Limb; 12] = [
    swing(P::A2, 900.0, 5.0, 16.0, 1.5),
    swing(P::A3, 700.0, 4.6, 24.0, 2.5),
    swing(P::Hd, 520.0, 4.2, 34.0, 4.0),
    swing(P::Body, 1100.0, 5.0, 14.0, 1.5),
    swing(P::HeadAng, 620.0, 4.0, 26.0, 3.5),
    swing(P::NA, 330.0, 3.1, 78.0, 11.0),
    swing(P::FA, 330.0, 2.7, 78.0, 12.0),
    drag(P::Lx, 0, 3.4, 14.0),
    drag(P::Ly, 1, 3.4, 20.0),
    drag(P::Rx, 0, 3.0, 14.0),
    drag(P::Ry, 1, 3.0, 22.0),
    swing(P::Cape, 420.0, 3.4, 40.0, 8.0),
];

/// Largest change of speed the limbs feel at once, in paint units per second.
const HARDEST: f32 = 7000.0;
/// Speed at which the limbs flutter most.
const RUSH: f32 = 7000.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Limp {
    /// Distance from the pose, and its speed, for each limb.
    limbs: [[f32; 2]; LIMBS.len()],
    velocity: Vec2,
    time: f32,
    rest: f32,
    live: bool,
}

impl Limp {
    /// The body holds itself again.
    pub fn stiffen(&mut self) {
        *self = Limp::default();
    }

    /// Moves the limbs of `pose` to where inertia takes them. `velocity` is the speed of the body in paint units per
    /// second, X along the facing. `slack` goes from 0, a body that holds its pose, to 1.
    pub fn step(&mut self, pose: &mut Pose, velocity: Vec2, slack: f32, dt: f32) {
        if !self.live {
            *self = Limp { velocity, live: true, ..Limp::default() };
        }
        if dt > 0.0 {
            // What the limbs keep of the speed the body just lost.
            let kick = [self.velocity[0] - velocity[0], self.velocity[1] - velocity[1]];
            let soften = slack * (HARDEST / hypot(kick[0], kick[1]).max(HARDEST));
            self.kick(pose, [kick[0] * soften, kick[1] * soften]);
            self.velocity = velocity;
            self.rest += dt.min(0.1);
            while self.rest >= SUBSTEP {
                self.rest -= SUBSTEP;
                self.advance(slack);
            }
        }
        for (limb, [gap, _]) in LIMBS.iter().zip(self.limbs) {
            pose.set(limb.param, pose.get(limb.param) + gap);
        }
    }

    fn kick(&mut self, pose: &Pose, by: Vec2) {
        for (limb, [_, speed]) in LIMBS.iter().zip(&mut self.limbs) {
            *speed += match limb.joint {
                Joint::Swing(length) => {
                    let (s, c) = sin_cos(pose.get(limb.param));
                    ((c * by[1] - s * by[0]) / length).to_degrees()
                }
                Joint::Drag(axis) => by[axis] * 0.42,
            };
        }
    }

    fn advance(&mut self, slack: f32) {
        self.time += SUBSTEP;
        let rush = (hypot(self.velocity[0], self.velocity[1]) / RUSH).min(1.0) * slack;
        for (i, (limb, [gap, speed])) in LIMBS.iter().zip(&mut self.limbs).enumerate() {
            let phase = i as f32 * 1.9;
            let goal = wave(self.time * (13.0 + i as f32 * 0.7) + phase) * limb.flutter * rush;
            // A body that takes hold of itself again gets there without swinging.
            let pace = std::f32::consts::TAU * limb.pace * (1.0 + (1.0 - slack));
            let damping = limb.damping + (1.0 - limb.damping) * (1.0 - slack);
            *speed += (pace * pace * (goal - *gap) - 2.0 * damping * pace * *speed) * SUBSTEP;
            *gap += *speed * SUBSTEP;
            if gap.abs() > limb.reach {
                *gap = gap.clamp(-limb.reach, limb.reach);
                *speed *= -0.2;
            }
        }
    }
}

impl Pose {
    /// Like `blend`, for a thrown body: its height eases too, as there is no footing to keep.
    pub fn blend_thrown(&mut self, from: &Pose, t: f32) {
        self.blend(from, t);
        self.set(P::My, self.get(P::My) + (from.get(P::My) - self.get(P::My)) * (1.0 - t));
    }

    pub(crate) fn raise(&mut self, by: f32) {
        self.set(P::My, self.get(P::My) - by);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FALL: Vec2 = [0.0, 6000.0];

    fn after(steps: usize, dt: f32, velocity: Vec2, slack: f32) -> Pose {
        let mut limp = Limp::default();
        limp.step(&mut Pose::default(), FALL, 1.0, dt);
        let mut pose = Pose::default();
        for _ in 0..steps {
            pose = Pose::default();
            limp.step(&mut pose, velocity, slack, dt);
        }
        pose
    }

    #[test]
    fn limbs_keep_falling_when_the_body_stops() {
        let pose = after(8, 1.0 / 240.0, [0.0; 2], 1.0);
        assert!(pose.get(P::Ly) > 25.0, "{}", pose.get(P::Ly));
        assert!(pose.get(P::NA) > 15.0, "an arm held forward swings down: {}", pose.get(P::NA));
    }

    #[test]
    fn a_still_body_comes_to_rest_in_its_pose() {
        let pose = after(960, 1.0 / 240.0, [0.0; 2], 1.0);
        for limb in LIMBS {
            assert!(pose.get(limb.param).abs() < 0.5, "{:?}", limb.param);
        }
    }

    #[test]
    fn limbs_move_alike_at_any_frame_rate() {
        let (slow, fast) = (after(6, 1.0 / 60.0, [0.0; 2], 1.0), after(24, 1.0 / 240.0, [0.0; 2], 1.0));
        for limb in LIMBS {
            let gap = slow.get(limb.param) - fast.get(limb.param);
            assert!(gap.abs() < limb.reach * 0.12, "{:?} differs by {gap}", limb.param);
        }
    }

    #[test]
    fn no_limb_leaves_its_reach() {
        let mut limp = Limp::default();
        for i in 0..200 {
            let mut pose = Pose::default();
            let side = if i % 7 < 3 { 90_000.0 } else { -90_000.0 };
            limp.step(&mut pose, [side, -side], 1.0, 1.0 / 144.0);
            assert!(LIMBS.iter().all(|l| pose.get(l.param).abs() <= l.reach + 1e-3));
        }
    }
}
