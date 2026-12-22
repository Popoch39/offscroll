//! From a raw stick position to the one the simulation reads.

use serde::{Deserialize, Serialize};
use sim::consts::{STICK_DEADZONE, STICK_SATURATION};

/// Smallest tilt the simulation does not ignore.
const FLOOR: f32 = STICK_DEADZONE as f32 / STICK_SATURATION;
/// A fully tilted stick this close to one of the eight notches points exactly at it. Worn sticks and hand-made gates
/// are a few degrees off, enough to turn a diagonal into a plain side or down input.
const NOTCH_DEGREES: f32 = 5.0;
const FULL_TILT: f32 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StickSettings {
    /// Tilt below which the stick counts as centred.
    pub dead_zone: f32,
    /// Tilt that already counts as full. Few sticks reach 1 in every direction.
    pub outer: f32,
}

impl Default for StickSettings {
    fn default() -> Self {
        StickSettings { dead_zone: 0.2, outer: 0.92 }
    }
}

impl StickSettings {
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        if !(0.05..=0.6).contains(&self.dead_zone) {
            return Err("dead_zone must be between 0.05 and 0.6");
        }
        if !(0.7..=1.0).contains(&self.outer) {
            return Err("outer must be between 0.7 and 1");
        }
        Ok(())
    }

    /// Keeps the direction and rescales the tilt, so any dead zone leaves the full range of walking speeds.
    pub(crate) fn apply(&self, raw: [f32; 2]) -> [f32; 2] {
        let tilt = length(raw);
        if tilt < self.dead_zone {
            return [0.0, 0.0];
        }
        let reach = ((tilt - self.dead_zone) / (self.outer - self.dead_zone)).min(1.0);
        let scaled = FLOOR + (1.0 - FLOOR) * reach;
        let direction = [raw[0] / tilt, raw[1] / tilt];
        let [x, y] = if scaled >= FULL_TILT { snap(direction) } else { direction };
        [x * scaled, y * scaled]
    }
}

fn snap(direction: [f32; 2]) -> [f32; 2] {
    let angle = direction[1].atan2(direction[0]).to_degrees();
    let notch = (angle / 45.0).round() * 45.0;
    if (angle - notch).abs() > NOTCH_DEGREES {
        return direction;
    }
    let (sin, cos) = notch.to_radians().sin_cos();
    [cos, sin]
}

pub(crate) fn length([x, y]: [f32; 2]) -> f32 {
    x.hypot(y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(degrees: f32, tilt: f32) -> [f32; 2] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [cos * tilt, sin * tilt]
    }

    #[test]
    fn the_dead_zone_is_round() {
        let s = StickSettings::default();
        for degrees in (0..360).step_by(5) {
            assert_eq!(s.apply(at(degrees as f32, 0.19)), [0.0, 0.0]);
            assert!(length(s.apply(at(degrees as f32, 0.21))) >= FLOOR);
        }
    }

    #[test]
    fn tilt_grows_smoothly_up_to_the_outer_edge() {
        for dead_zone in [0.05, 0.2, 0.6] {
            let s = StickSettings { dead_zone, ..StickSettings::default() };
            let mut last = 0.0;
            for i in 0..=100 {
                let tilt = s.apply([i as f32 / 100.0, 0.0])[0];
                assert!(tilt >= last && tilt <= 1.0);
                last = tilt;
            }
            assert_eq!(s.apply([0.92, 0.0]), [1.0, 0.0]);
            assert!(s.apply([dead_zone + 0.01, 0.0])[0] < 0.25, "slow walk is out of reach");
        }
    }

    #[test]
    fn corners_past_the_circle_stay_on_it() {
        assert!(length(StickSettings::default().apply([1.0, 1.0])) <= 1.0001);
    }

    #[test]
    fn a_full_tilt_snaps_to_the_eight_notches_only() {
        let s = StickSettings::default();
        for notch in (0..360).step_by(45) {
            for off in [-4.0, 4.0] {
                let [x, y] = s.apply(at(notch as f32 + off, 1.0));
                let [nx, ny] = at(notch as f32, 1.0);
                assert!((x - nx).abs() < 1e-3 && (y - ny).abs() < 1e-3);
            }
        }
        let free = s.apply(at(22.0, 1.0));
        assert!((free[1].atan2(free[0]).to_degrees() - 22.0).abs() < 0.01);
        let half = s.apply(at(42.0, 0.6));
        assert!((half[1].atan2(half[0]).to_degrees() - 42.0).abs() < 0.01);
    }
}
