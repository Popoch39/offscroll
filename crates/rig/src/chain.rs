//! Springs for everything that trails: tail, scarf, hair, rope, straw.

use crate::math::{Vec2, lerp, near_zero, sin_cos, wave};
use std::f32::consts::TAU;

/// Links whose directions are springs chasing a target direction. It stores no position, so it can never tangle or
/// explode.
#[derive(Clone, Copy, Debug)]
pub struct Chain<const N: usize> {
    link: f32,
    /// Direction of each link, in degrees, and its value one substep earlier.
    pub angle: [f32; N],
    pub before: [f32; N],
    speed: [f32; N],
}

/// Spring frequency at the root and at the tip, and damping (1 has no overshoot).
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub root: f32,
    pub tip: f32,
    pub damping: f32,
}

impl<const N: usize> Chain<N> {
    pub fn new(length: f32) -> Chain<N> {
        Chain { link: length / N as f32, angle: [90.0; N], before: [90.0; N], speed: [0.0; N] }
    }

    /// Position of a link along the chain, 0 at the root and 1 at the tip.
    fn along(i: usize) -> f32 {
        i as f32 / (N - 1) as f32
    }

    pub fn snap(&mut self, target: impl Fn(f32) -> f32) {
        for i in 0..N {
            self.angle[i] = target(Self::along(i));
            self.before[i] = self.angle[i];
            self.speed[i] = 0.0;
        }
    }

    /// Adds whole turns, so that a new target close on screen is close in value too.
    pub fn unwind(&mut self, degrees: f32) {
        for i in 0..N {
            self.angle[i] += degrees;
            self.before[i] += degrees;
        }
    }

    /// `target` receives the position along the chain, the link and its current direction.
    pub fn step(&mut self, h: f32, spring: Spring, target: impl Fn(f32, usize, f32) -> f32) {
        for i in 0..N {
            self.pull(i, h, spring, target(Self::along(i), i, self.angle[i]));
        }
    }

    /// Like `step`, but a link also inherits the share `follow` of how far the one before it still is from its own
    /// target. A swing then starts at the root and runs down to the tip, where independent links would turn as one
    /// stiff rod. `target` receives the position along the chain.
    pub fn whip(&mut self, h: f32, spring: Spring, follow: f32, target: impl Fn(f32) -> f32) {
        let mut behind = 0.0;
        for i in 0..N {
            let goal = target(Self::along(i));
            self.pull(i, h, spring, goal + follow * behind);
            behind = self.angle[i] - goal;
        }
    }

    fn pull(&mut self, i: usize, h: f32, spring: Spring, goal: f32) {
        let w = TAU * lerp(spring.root, spring.tip, Self::along(i));
        self.before[i] = self.angle[i];
        self.speed[i] += (w * w * (goal - self.angle[i]) - 2.0 * spring.damping * w * self.speed[i]) * h;
        self.angle[i] += self.speed[i] * h;
    }

    /// Keeps neighbouring links within a maximum fold, so cloth curls instead of creasing.
    pub fn relax(&mut self, max: f32) {
        for i in 1..N {
            let fold = self.angle[i] - self.angle[i - 1];
            let near = near_zero(fold);
            let kept = near.clamp(-max, max);
            let shift = self.angle[i - 1] + kept - self.angle[i];
            if shift != 0.0 {
                self.before[i] += ((near - fold) / 360.0).round() * 360.0;
                self.angle[i] += shift;
                if kept != near {
                    self.speed[i] *= 0.9;
                }
            }
        }
    }

    /// Writes N + 1 points from an anchor, blended between the last two substeps. No point sinks below `floor`: links
    /// pushed into it lie down along it at full length, on the side the whole chain leans to, and those after them
    /// bend away from there. A chain hung from below the floor, as on a ledge, hangs freely.
    pub fn build(&self, out: &mut [Vec2], anchor: Vec2, blend: f32, scale: f32, floor: f32) {
        let length = self.link * scale;
        let lowest = floor.max(anchor[1] + 4.0 * (anchor[1] - floor).max(0.0));
        let wanted: [Vec2; N] = std::array::from_fn(|i| {
            let (s, c) = sin_cos(lerp(self.before[i], self.angle[i], blend));
            [c, s]
        });
        let lean = wanted.iter().map(|w| w[0]).sum::<f32>() / N as f32;
        let side = lean / (lean * lean + 0.006).sqrt();
        let (mut at, mut last, mut touch) = (anchor, [0.0; 2], 0.0_f32);
        out[0] = anchor;
        for (i, want) in wanted.iter().enumerate() {
            let pull = 1.2 * touch;
            let v = [want[0] + pull * last[0], want[1] + pull * last[1]];
            let size = (v[0] * v[0] + v[1] * v[1] + 0.02 * touch).sqrt();
            let [c, s] = [v[0] / size, v[1] / size];
            let drop = s.min((lowest - at[1]) / length);
            // Lying down takes some depth, so a link never snaps to the ground.
            let lying = ((s - drop) * 4.0).min(1.0);
            last = [lerp(c, (1.0 - drop * drop).max(0.0).sqrt() * side, lying), drop];
            touch = touch.max(lying);
            at = [at[0] + last[0] * length, at[1] + last[1] * length];
            out[i + 1] = at;
        }
    }
}

/// Phase of a sway whose pace may change. Adding it up keeps it smooth, where `time * pace` would jump.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock(f32);

impl Clock {
    pub fn advance(&mut self, radians: f32) {
        self.0 = (self.0 + radians) % TAU;
    }

    pub fn wave(self, offset: f32) -> f32 {
        wave(self.0 + offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::distance;

    const FLOOR: f32 = 0.0;

    fn line(angle: f32) -> [Vec2; 11] {
        let mut chain: Chain<10> = Chain::new(400.0);
        chain.snap(|_| angle);
        let mut out = [[0.0; 2]; 11];
        chain.build(&mut out, [0.0, -100.0], 1.0, 1.0, FLOOR);
        out
    }

    fn length(line: &[Vec2]) -> f32 {
        line.windows(2).map(|w| distance(w[0], w[1])).sum()
    }

    #[test]
    fn a_chain_pushed_into_the_ground_lies_down_at_full_length() {
        for angle in [20.0, 60.0, 75.0, 105.0, 120.0, 160.0] {
            let line = line(angle);
            assert!(line.iter().all(|p| p[1] <= FLOOR), "{angle}: below the floor");
            assert!(length(&line) > 360.0, "{angle}: {} long", length(&line));
        }
    }

    #[test]
    fn a_chain_meets_the_ground_without_a_jump() {
        for tenth in 0..1800 {
            let (a, b) = (line(tenth as f32 / 10.0), line(tenth as f32 / 10.0 + 0.1));
            let jump = a.iter().zip(&b).map(|(p, q)| distance(*p, *q)).fold(0.0, f32::max);
            assert!(jump < 8.0, "{jump} at {tenth}");
        }
    }
}
