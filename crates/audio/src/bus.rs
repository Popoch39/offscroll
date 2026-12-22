//! Processing shared by all voices: reverb, limiter and gains that glide.

use std::f32::consts::TAU;

/// Keeps feedback loops out of the denormal range, where arithmetic is up to a hundred times slower.
/// About -360 dB, so it is never heard.
const FLOOR: f32 = 1e-18;

/// A gain that moves to its target without a step.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glide {
    pub now: f32,
    pub target: f32,
    speed: f32,
}

impl Glide {
    pub fn new(value: f32, seconds: f32, rate: f32) -> Glide {
        Glide { now: value, target: value, speed: 1.0 - (-1.0 / (seconds * rate)).exp() }
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        let gap = self.target - self.now;
        if gap.abs() < 1e-5 {
            self.now = self.target;
        } else {
            self.now += gap * self.speed;
        }
        self.now
    }
}

/// How far the music steps back after a big hit: down in a few milliseconds, back up slowly.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Duck {
    depth: f32,
    release: f32,
    smooth: Glide,
}

impl Duck {
    pub fn new(rate: f32) -> Duck {
        Duck { depth: 0.0, release: (-1.0 / (0.4 * rate)).exp(), smooth: Glide::new(1.0, 0.006, rate) }
    }

    pub fn push(&mut self, depth: f32) {
        self.depth = self.depth.max(depth.clamp(0.0, 0.9));
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        self.depth = if self.depth > 1e-4 { self.depth * self.release } else { 0.0 };
        self.smooth.target = 1.0 - self.depth;
        self.smooth.next()
    }
}

#[derive(Debug)]
struct Delay {
    line: Box<[f32]>,
    at: usize,
}

impl Delay {
    fn new(samples: usize) -> Delay {
        Delay { line: vec![0.0; samples.max(1)].into(), at: 0 }
    }

    /// Oldest sample. Call `write` right after.
    #[inline]
    fn read(&self) -> f32 {
        self.line[self.at]
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.line[self.at] = x;
        self.at += 1;
        if self.at == self.line.len() {
            self.at = 0;
        }
    }
}

const LINES: usize = 8;
/// Lengths in milliseconds with no common period, so no pitch stands out.
const LENGTHS: [f32; LINES] = [23.3, 28.9, 32.1, 37.7, 41.3, 46.9, 53.3, 59.9];
const DIFFUSERS: [f32; 3] = [5.1, 7.9, 11.3];

/// A wooden temple hall: a feedback delay network behind a short pre-delay.
#[derive(Debug)]
pub(crate) struct Hall {
    wait: Delay,
    diffusers: [Delay; 3],
    lines: [Delay; LINES],
    gains: [f32; LINES],
    damp: [f32; LINES],
    damping: f32,
    low: f32,
    low_cut: f32,
}

impl Hall {
    pub fn new(rate: f32) -> Hall {
        let samples = |ms: f32| (ms * 0.001 * rate).round() as usize;
        let decay = 1.7;
        Hall {
            wait: Delay::new(samples(11.0)),
            diffusers: DIFFUSERS.map(|ms| Delay::new(samples(ms))),
            lines: LENGTHS.map(|ms| Delay::new(samples(ms))),
            gains: LENGTHS.map(|ms| 10f32.powf(-3.0 * ms * 0.001 / decay)),
            damp: [0.0; LINES],
            damping: 1.0 - (-TAU * 9000.0 / rate).exp(),
            low: 0.0,
            low_cut: 1.0 - (-TAU * 170.0 / rate).exp(),
        }
    }

    #[inline]
    pub fn next(&mut self, input: f32) -> [f32; 2] {
        let mut x = self.wait.read();
        self.wait.write(input + FLOOR);
        self.low += (x - self.low) * self.low_cut;
        x -= self.low;
        for d in &mut self.diffusers {
            let old = d.read();
            let v = x - old * 0.6 + FLOOR;
            d.write(v);
            x = old + v * 0.6;
        }

        let mut out = [0.0; LINES];
        let mut sum = 0.0;
        for (((out, line), damp), gain) in out.iter_mut().zip(&self.lines).zip(&mut self.damp).zip(self.gains) {
            *damp += (line.read() - *damp) * self.damping;
            *out = *damp * gain;
            sum += *out;
        }
        // Householder reflection: every line feeds every other one and no energy is created.
        sum *= 2.0 / LINES as f32;
        for (i, line) in self.lines.iter_mut().enumerate() {
            let sign = if i % 2 == 0 { 0.35 } else { -0.35 };
            line.write(out[i] - sum + x * sign + FLOOR);
        }
        [out[0] - out[2] + out[4] - out[6], out[1] - out[3] + out[5] - out[7]]
    }
}

/// Holds peaks under the ceiling. The gain comes down before the peak arrives, which costs 1.5 ms of delay.
#[derive(Debug)]
pub(crate) struct Limiter {
    waiting: Box<[[f32; 2]]>,
    gains: Box<[f32]>,
    sum: f64,
    at: usize,
    gain: f32,
    release: f32,
    /// Last inputs of each side, newest last.
    recent: [[f32; 6]; 2],
}

const THRESHOLD: f32 = 0.68;
/// No sample ever leaves the mixer above this. The room left is for the peaks that a converter draws between samples.
pub(crate) const CEILING: f32 = 0.79;

impl Limiter {
    pub fn new(rate: f32) -> Limiter {
        let len = (0.0015 * rate).ceil() as usize;
        Limiter {
            waiting: vec![[0.0; 2]; len].into(),
            gains: vec![1.0; len].into(),
            sum: len as f64,
            at: 0,
            gain: 1.0,
            release: 1.0 - (-1.0 / (0.12 * rate)).exp(),
            recent: [[0.0; 6]; 2],
        }
    }

    #[inline]
    pub fn next(&mut self, input: [f32; 2]) -> [f32; 2] {
        let mut peak = 0f32;
        for (recent, x) in self.recent.iter_mut().zip(input) {
            recent.rotate_left(1);
            recent[5] = x;
            peak = peak.max(x.abs()).max(between(recent).abs());
        }
        let wanted = if peak > THRESHOLD { THRESHOLD / peak } else { 1.0 };
        self.gain = wanted.min(self.gain + (1.0 - self.gain) * self.release);
        // The average over the delay turns the step into a ramp that ends when the peak comes out.
        self.sum += f64::from(self.gain) - f64::from(self.gains[self.at]);
        self.gains[self.at] = self.gain;
        let gain = (self.sum / self.gains.len() as f64) as f32;
        let out = std::mem::replace(&mut self.waiting[self.at], input);
        self.at += 1;
        if self.at == self.gains.len() {
            self.at = 0;
        }
        out.map(|x| soften(x * gain))
    }
}

/// The curve halfway between the two middle samples. A converter draws it, so it can clip where no sample does.
#[inline]
fn between([a, b, c, d, e, f]: &[f32; 6]) -> f32 {
    (150.0 * (c + d) - 25.0 * (b + e) + 3.0 * (a + f)) / 256.0
}

/// Bends what is left above the threshold towards the ceiling.
#[inline]
fn soften(x: f32) -> f32 {
    let over = x.abs() - THRESHOLD;
    if over <= 0.0 {
        return x;
    }
    let room = CEILING - THRESHOLD;
    (THRESHOLD + room * over / (over + room)).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limiter_holds_the_ceiling_and_leaves_quiet_sound_alone() {
        let mut limiter = Limiter::new(48_000.0);
        let mut quiet = Vec::new();
        for i in 0..4_800 {
            quiet.push(limiter.next([(i as f32 * 0.05).sin() * 0.5; 2])[0]);
        }
        for (i, y) in quiet.iter().enumerate().skip(72) {
            let expected = ((i - 72) as f32 * 0.05).sin() * 0.5;
            assert!((y - expected).abs() < 1e-5, "{i}: {y} {expected}");
        }
        for i in 0..48_000 {
            let x = (i as f32 * 0.05).sin() * 9.0 * if i % 7_000 < 900 { 1.0 } else { 0.1 };
            let [l, r] = limiter.next([x, -x]);
            assert!(l.abs() <= CEILING && r.abs() <= CEILING);
        }
    }

    #[test]
    fn the_limiter_sees_peaks_between_samples() {
        // A quarter of the sample rate, sampled away from its tops: every sample is 3 dB under the real peak.
        let mut limiter = Limiter::new(48_000.0);
        let wave = |i: usize| (i as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4).sin();
        let out: Vec<f32> = (0..48_000).map(|i| limiter.next([wave(i); 2])[0]).collect();
        let samples = out[24_000..].iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(samples * std::f32::consts::SQRT_2 < CEILING, "{samples}");
    }

    #[test]
    fn the_hall_fades_to_nothing_without_denormals() {
        let mut hall = Hall::new(48_000.0);
        let mut loudest = 0f32;
        for i in 0..48_000 * 40 {
            let [l, r] = hall.next(if i < 200 { 1.0 } else { 0.0 });
            if i > 48_000 * 6 {
                loudest = loudest.max(l.abs()).max(r.abs());
            }
        }
        assert!(loudest < 1e-5, "{loudest}");
        for line in &hall.lines {
            assert!(line.line.iter().all(|x| !x.is_subnormal()));
        }
        assert!(hall.damp.iter().all(|x| !x.is_subnormal()) && !hall.low.is_subnormal());
    }

    #[test]
    fn a_duck_goes_down_fast_and_comes_back() {
        let mut duck = Duck::new(48_000.0);
        duck.push(0.4);
        let mut path: Vec<f32> = (0..48_000 * 6).map(|_| duck.next()).collect();
        let step = path.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(step < 0.003, "{step}");
        assert!(path[..2_400].iter().copied().fold(1.0, f32::min) < 0.65);
        assert_eq!(path.pop(), Some(1.0));
    }
}
