//! Animal voices: pulses of the vocal folds, shaped by a throat that opens and closes.

use std::f32::consts::TAU;

use crate::synth::{Band, Filter, Take};

/// Resonances of a throat: pitch in Hz, sharpness, level. They slide from `closed` to `open` with the mouth.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Throat {
    pub closed: [(f32, f32, f32); 5],
    pub open: [(f32, f32, f32); 5],
}

/// A curve over a call: (part of its length from 0 to 1, value).
pub(crate) type Curve<'a> = &'a [(f32, f32)];

/// One cry, grunt or squeak.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Call<'a> {
    pub at: f32,
    pub length: f32,
    pub throat: &'a Throat,
    /// In Hz.
    pub pitch: Curve<'a>,
    /// From 0, closed, to 1, wide open.
    pub mouth: Curve<'a>,
    /// Loudness.
    pub swell: Curve<'a>,
    /// Effort: the frequency around which the harmonics fade. A shout reaches higher than a murmur.
    pub push: f32,
    /// Share of air in the voice.
    pub breath: f32,
    /// From 0, a clean voice, to 1, a torn one.
    pub rough: f32,
    /// Speed in Hz, bend of the pitch, and dip in loudness of a trill.
    pub trill: (f32, f32, f32),
    pub gain: f32,
}

pub(crate) const CALL: Call = Call {
    at: 0.0,
    length: 0.2,
    throat: &Throat { closed: [(500.0, 3.0, 1.0); 5], open: [(500.0, 3.0, 1.0); 5] },
    pitch: &[(0.0, 200.0)],
    mouth: &[(0.0, 0.1), (0.3, 1.0), (0.7, 0.8), (1.0, 0.1)],
    swell: &[(0.0, 0.0), (0.08, 1.0), (0.55, 0.8), (1.0, 0.0)],
    push: 2500.0,
    breath: 0.1,
    rough: 0.1,
    trill: (0.0, 0.0, 0.0),
    gain: 1.0,
};

/// Reads a curve, easing between its points.
fn along(curve: Curve, x: f32) -> f32 {
    let next = curve.partition_point(|p| p.0 <= x);
    let (Some(&(x0, y0)), Some(&(x1, y1))) = (curve.get(next.wrapping_sub(1)), curve.get(next)) else {
        return if next == 0 { curve[0].1 } else { curve[curve.len() - 1].1 };
    };
    let t = (x - x0) / (x1 - x0);
    y0 + (y1 - y0) * t * t * (3.0 - 2.0 * t)
}

/// Every harmonic up to `top`, each `fall` times the one before, at constant power. The sum has a closed form, so a
/// low voice with two hundred harmonics costs as much as a high one, and nothing folds back above the limit.
#[derive(Clone, Copy, Debug, Default)]
struct Folds {
    fall: f32,
    top: f32,
    /// What the first harmonic left out would weigh.
    rest: f32,
    level: f32,
}

impl Folds {
    fn new(fall: f32, top: f32) -> Folds {
        Folds { fall, top, rest: fall.powf(top + 1.0), level: (1.0 - fall * fall).sqrt() / fall }
    }

    fn at(&self, phase: f32) -> f32 {
        let Folds { fall, top, rest, level } = *self;
        let x = phase * TAU;
        let sum = fall * x.sin() - rest * ((top + 1.0) * x).sin() + rest * fall * (top * x).sin();
        sum / (1.0 - 2.0 * fall * x.cos() + fall * fall) * level
    }
}

impl Take {
    pub fn call(&mut self, c: Call) {
        let start = self.start(c.at);
        let span = c.length * self.rate;
        let count = (span as usize).min(self.wave.len() - start);
        let mut filters = [Filter::default(); 5];
        let mut levels = [0.0f32; 5];
        let (mut phase, mut trill, mut second) = (0.0f32, 0.0f32, false);
        // Bend and strength of the last fold pulse and of the next one. No two pulses of a living voice are equal.
        let (mut from, mut to) = ((0.0f32, 1.0f32), (0.0f32, 1.0f32));
        let (mut pitch, mut loud, mut onset) = (0.0, 0.0, 0.0);
        let mut folds = Folds::default();
        // Muscles never hold a note still.
        let (mut drift, mut lean) = (0.0f32, 0.0f32);
        // Curves are read every few samples. This hides the steps.
        let mut level = 0.0;
        let smooth = 1.0 - (-TAU * 400.0 / self.rate).exp();
        let settle = 1.0 - (-TAU * 9.0 / self.rate).exp();
        for i in 0..count {
            let x = i as f32 / span;
            if i % 16 == 0 {
                pitch = along(c.pitch, x);
                folds = Folds::new((-pitch / c.push).exp(), (self.rate * 0.4 / pitch).floor().max(1.0));
                // The air rushes out before the folds close on it.
                onset = (-x * 14.0).exp();
                loud = along(c.swell, x);
                let open = along(c.mouth, x);
                for (k, filter) in filters.iter_mut().enumerate() {
                    let ((f0, q0, l0), (f1, q1, l1)) = (c.throat.closed[k], c.throat.open[k]);
                    filter.tune(f0 * (f1 / f0).powf(open), q0 + (q1 - q0) * open, self.rate);
                    // Neighbours in opposite phase: in phase, they would dig a hole between them.
                    levels[k] = (l0 + (l1 - l0) * open) * if k % 2 == 0 { 1.0 } else { -1.0 };
                }
            }
            trill = (trill + c.trill.0 / self.rate).fract();
            let wave = (trill * TAU).sin();
            let bend = from.0 + (to.0 - from.0) * phase;
            lean += (self.noise() - lean) * settle;
            drift += (lean - drift) * settle;
            let f = pitch * (1.0 + c.trill.1 * wave) * (1.0 + bend + 1.6 * drift);
            let strength = from.1 + (to.1 - from.1) * phase;
            // More air at each pulse.
            let air = self.noise() * (1.6 - 1.2 * phase) * (1.0 + 2.5 * onset);
            let source = (folds.at(phase) * (1.0 - 0.6 * c.breath) * (1.0 - 0.5 * onset) + air * c.breath) * strength;
            phase += f / self.rate;
            if phase >= 1.0 {
                phase = phase.fract();
                second = !second;
                from = to;
                // A torn voice skips every other pulse: that is the growl an octave below.
                let skip = if second { 0.5 } else { 0.0 };
                to = (self.noise() * (0.006 + 0.07 * c.rough), 1.0 - c.rough * (skip + 0.4 * self.unit()));
            }
            let mut out = 0.0;
            for (filter, level) in filters.iter_mut().zip(levels) {
                out += filter.next(source, Band::Mid) * level;
            }
            let bite = 1.0 + 2.5 * c.rough;
            level += (loud * (1.0 - c.trill.2 * (0.5 + 0.5 * wave)) - level) * smooth;
            self.wave[start + i] += (out * bite).tanh() / bite.sqrt() * level * c.gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_passes_through_its_points() {
        let curve: Curve = &[(0.2, 1.0), (0.6, 3.0)];
        for (x, y) in [(0.0, 1.0), (0.2, 1.0), (0.4, 2.0), (0.6, 3.0), (1.0, 3.0)] {
            assert!((along(curve, x) - y).abs() < 1e-5, "{x}");
        }
    }

    #[test]
    fn harmonics_match_their_sum() {
        for (phase, fall, top) in [(0.13f32, 0.9f32, 30.0f32), (0.51, 0.5, 6.0), (0.97, 0.98, 200.0)] {
            let sum: f64 = (1..=top as i32)
                .map(|k| f64::from(fall).powi(k) * (f64::from(k) * f64::from(phase) * std::f64::consts::TAU).sin())
                .sum();
            let level = f64::from((1.0 - fall * fall).sqrt() / fall);
            assert!((f64::from(Folds::new(fall, top).at(phase)) - sum * level).abs() < 2e-3, "{phase} {fall} {top}");
        }
    }
}
