//! What the effects are made of: motes that drift, billows of ink, splashes, fronts and glints.
//!
//! A strong hit freezes its fighters, and what it throws holds its breath with them: see [`Beat`].

use crate::effects::{Layer, Tint};
use crate::math::*;

/// Seconds of a burst before it hangs, and seconds it takes to let go.
const BURST: f32 = 0.035;
const RELEASE: f32 = 0.05;
/// Pace of what hangs in the air. Not quite still, so that it never looks stuck.
const HANG: f32 = 0.05;

/// The rhythm of a hit: its marks leap out, hang while the fighters are frozen, then fly away with the victim.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beat {
    clock: f32,
    freeze: f32,
}

impl Beat {
    pub fn frozen(freeze: f32) -> Beat {
        Beat { clock: 0.0, freeze }
    }

    /// Time that passes for a particle while `dt` passes for the player.
    pub fn step(&mut self, dt: f32) -> f32 {
        let before = self.flown(self.clock);
        self.clock += dt;
        self.flown(self.clock) - before
    }

    /// Particle time at a moment of real time, in closed form so that it does not depend on the frame rate.
    fn flown(&self, clock: f32) -> f32 {
        if self.freeze <= BURST {
            return clock;
        }
        let hung = (clock.min(self.freeze) - BURST).max(0.0);
        let released = (clock - self.freeze).max(0.0);
        // The pace grows evenly from `HANG` to 1.
        let growing = released.min(RELEASE);
        let gained = HANG * growing + (1.0 - HANG) * growing * growing / (2.0 * RELEASE);
        clock.min(BURST) + hung * HANG + gained + (released - RELEASE).max(0.0)
    }
}

/// Slow turbulence of the air, in paint units per second. It has no sources, so what drifts in it curls without bunching up.
pub fn draught(at: P2, time: f32) -> P2 {
    [
        (at[1] * 0.0052 + time * 1.7).sin() + 0.6 * (at[1] * 0.0131 - time * 2.3).sin(),
        (at[0] * 0.0047 - time * 1.4).sin() + 0.6 * (at[0] * 0.0122 + time * 2.1).sin(),
    ]
}

/// A fleck of ink light enough to float.
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub at: P2,
    pub velocity: P2,
    pub radius: f32,
    pub tint: Tint,
    /// Where it is drawn to. The others drift and sink.
    pub pull: Option<P2>,
    pub beat: Beat,
    pub age: f32,
    pub life: f32,
}

impl Mote {
    pub fn step(&mut self, time: f32, dt: f32) -> bool {
        let dt = self.beat.step(dt);
        self.age += dt;
        if self.age < 0.0 {
            return true;
        }
        if let Some(goal) = self.pull {
            // Closes in so that it arrives as it fades.
            let left = (self.life - self.age).max(0.02);
            let share = (dt * 2.4 / left).min(1.0);
            let swirl = 1.0 - (dt * 9.0).min(1.0);
            self.at = add(mix(self.at, goal, share), [self.velocity[0] * dt, self.velocity[1] * dt]);
            self.velocity = [self.velocity[0] * swirl, self.velocity[1] * swirl];
        } else {
            let drag = (-4.2 * dt).exp();
            let air = draught(self.at, time);
            let goal = [air[0] * 90.0, air[1] * 70.0 + 60.0];
            self.velocity = mix(goal, self.velocity, drag);
            self.at = add(self.at, [self.velocity[0] * dt, self.velocity[1] * dt]);
        }
        self.age < self.life
    }
}

/// A billow of ink let go in water.
#[derive(Clone, Copy, Debug)]
pub struct Smoke {
    pub at: P2,
    pub velocity: P2,
    /// Radius at the start and at the end.
    pub radius: (f32, f32),
    /// Length for a width of 1, along `angle`.
    pub stretch: f32,
    pub angle: f32,
    pub spin: f32,
    pub density: f32,
    pub tint: Tint,
    pub seed: f32,
    pub beat: Beat,
    pub age: f32,
    pub life: f32,
}

impl Smoke {
    pub fn step(&mut self, time: f32, dt: f32) -> bool {
        let dt = self.beat.step(dt);
        self.age += dt;
        if self.age < 0.0 {
            return true;
        }
        let drag = (-5.0 * dt).exp();
        let air = draught(self.at, time);
        self.velocity = mix([air[0] * 40.0, air[1] * 30.0 - 50.0], self.velocity, drag);
        self.at = add(self.at, [self.velocity[0] * dt, self.velocity[1] * dt]);
        self.angle += self.spin * dt * drag;
        self.age < self.life
    }
}

/// A splash that opens, then dries.
#[derive(Clone, Copy, Debug)]
pub struct Splat {
    pub at: P2,
    pub half: P2,
    pub angle: f32,
    pub tint: Tint,
    pub seed: f32,
    pub age: f32,
    pub life: f32,
}

/// The front of a blow, thickest toward `angle`.
#[derive(Clone, Copy, Debug)]
pub struct Shock {
    pub at: P2,
    /// Radius at the start and at the end.
    pub radius: (f32, f32),
    /// Depth of the front, as a share of its radius.
    pub thickness: f32,
    pub angle: f32,
    /// Length along `angle` for a height of 1.
    pub squash: f32,
    pub tint: Tint,
    pub layer: Layer,
    pub seed: f32,
    pub age: f32,
    pub life: f32,
}

/// A star of bare paper rimmed with pigment.
#[derive(Clone, Copy, Debug)]
pub struct Glint {
    pub at: P2,
    pub half: P2,
    pub angle: f32,
    pub slot: u8,
    pub age: f32,
    pub life: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beat_passes_the_same_time_at_any_frame_rate() {
        let (mut coarse, mut fine) = (Beat::frozen(0.2), Beat::frozen(0.2));
        let one = coarse.step(0.23) + coarse.step(0.1);
        let many: f32 = (0..3300).map(|_| fine.step(0.0001)).sum();
        assert!((one - many).abs() < 1e-3, "{one} {many}");
    }

    #[test]
    fn a_burst_hangs_during_the_freeze_only() {
        let mut beat = Beat::frozen(0.25);
        assert_eq!(beat.step(BURST), BURST);
        let hung = beat.step(0.25 - BURST);
        assert!(hung > 0.0 && hung < 0.015, "{hung}");
        beat.step(RELEASE);
        assert!((beat.step(0.1) - 0.1).abs() < 1e-5);
        assert_eq!(Beat::default().step(0.07), 0.07);
    }

    #[test]
    fn a_drawn_mote_arrives() {
        let tint = Tint::default();
        let mut mote = Mote {
            at: [300.0, 0.0],
            velocity: [0.0, 500.0],
            radius: 5.0,
            tint,
            pull: Some([0.0, 0.0]),
            beat: Beat::default(),
            age: 0.0,
            life: 0.3,
        };
        while mote.step(0.0, 1.0 / 144.0) {}
        assert!(length(mote.at) < 30.0, "{:?}", mote.at);
    }
}
