//! Offline synthesis. Sounds are built once, by adding layers to a `Take`, then normalised into a `Clip`.

use std::f32::consts::TAU;

use sim::rng::Rng;

/// A finished sound. Starts and ends at zero, padded so that interpolation never reads past the end.
#[derive(Debug)]
pub(crate) struct Clip {
    /// What both ears hear.
    pub wave: Box<[f32]>,
    /// What the left ear hears more of and the right ear less. Empty for a sound without width.
    pub side: Box<[f32]>,
}

/// Zeros after the last sample, for the interpolator.
pub(crate) const PADDING: usize = 4;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Band {
    Low,
    Mid,
    High,
}

/// A sine that glides from one pitch to another and fades.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tone {
    pub at: f32,
    pub from: f32,
    pub to: f32,
    /// Time constant of the glide.
    pub glide: f32,
    pub attack: f32,
    /// Time constant of the fade.
    pub decay: f32,
    pub gain: f32,
}

/// Filtered noise whose pitch passes through three points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Air {
    pub at: f32,
    pub band: Band,
    pub path: [f32; 3],
    /// Resonance: 0.5 is flat, 5 whistles.
    pub q: f32,
    pub length: f32,
    /// Part of the length spent rising, from 0 to 1.
    pub rise: f32,
    /// Shape of the fall: 1 is straight, higher drops sooner.
    pub fall: f32,
    pub gain: f32,
    /// Bristles: depth of a fast irregular flutter, and its speed in Hz.
    pub grain: (f32, f32),
}

pub(crate) const AIR: Air = Air {
    at: 0.0,
    band: Band::Mid,
    path: [1000.0; 3],
    q: 0.7,
    length: 0.1,
    rise: 0.02,
    fall: 2.0,
    gain: 1.0,
    grain: (0.0, 1.0),
};

/// A struck piece of bronze that keeps ringing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ring {
    pub at: f32,
    pub pitch: f32,
    /// Stretches the decay of every partial.
    pub decay: f32,
    /// Beats per second of the lowest partial. The ones above beat faster.
    pub beat: f32,
    /// How hard the clapper is: 1 for bare metal, 0 for a wrapped mallet.
    pub bright: f32,
    pub gain: f32,
}

/// One partial of a struck object: ratio to the base pitch, level, decay in seconds.
pub(crate) type Partial = (f32, f32, f32);

pub(crate) const MEMBRANE: &[Partial] =
    &[(1.0, 1.0, 1.0), (1.59, 0.55, 0.45), (2.14, 0.4, 0.3), (2.65, 0.25, 0.22), (3.16, 0.18, 0.16)];

pub(crate) const WOOD: &[Partial] = &[(1.0, 1.0, 0.034), (2.57, 0.5, 0.017), (4.35, 0.28, 0.009), (6.1, 0.12, 0.006)];

/// A cast bell, relative to its strike note. The founder tunes the first five (hum, prime, tierce, quint and
/// nominal). The rim modes above follow the metal, and they are what makes a bell sound like bronze and not like
/// an organ pipe. Decays are for a strike note of 294 Hz.
pub(crate) const BRONZE: &[Partial] = &[
    (0.5, 0.34, 3.0),
    (1.0, 0.55, 1.9),
    (1.19, 0.52, 2.0),
    (1.5, 0.28, 1.2),
    (2.0, 1.0, 1.6),
    (2.52, 0.2, 0.8),
    (3.0, 0.75, 1.15),
    (4.17, 0.6, 0.85),
    (5.43, 0.875, 0.832),
    (6.8, 0.735, 0.65),
    (8.21, 0.63, 0.507),
    (9.68, 0.525, 0.403),
    (11.2, 0.455, 0.325),
    (12.8, 0.385, 0.26),
    (14.4, 0.333, 0.215),
    (16.0, 0.28, 0.176),
    (17.7, 0.245, 0.143),
    (19.5, 0.21, 0.124),
    (21.3, 0.175, 0.104),
    (23.2, 0.14, 0.091),
    (25.1, 0.123, 0.078),
];

/// The clang of the first instants: modes of the shoulder and waist, out of tune and gone at once.
pub(crate) const CLANG: &[Partial] = &[
    (3.62, 0.3, 0.09),
    (4.74, 0.32, 0.08),
    (6.13, 0.34, 0.07),
    (7.51, 0.32, 0.06),
    (9.04, 0.3, 0.052),
    (10.9, 0.28, 0.045),
    (13.1, 0.26, 0.04),
    (15.4, 0.22, 0.034),
    (18.3, 0.2, 0.029),
    (22.4, 0.17, 0.024),
    (28.1, 0.14, 0.02),
];

/// A small polished cup: few partials, very clear.
pub(crate) const CUP: &[Partial] = &[(1.0, 1.0, 0.5), (2.74, 0.5, 0.26), (5.2, 0.28, 0.12), (8.1, 0.12, 0.06)];

/// The flat of a blade.
pub(crate) const BLADE: &[Partial] =
    &[(1.0, 0.7, 0.2), (1.51, 1.0, 0.16), (2.32, 0.8, 0.12), (2.91, 0.6, 0.09), (3.87, 0.4, 0.06)];

#[derive(Debug)]
pub(crate) struct Take {
    pub rate: f32,
    pub wave: Vec<f32>,
    pub side: Vec<f32>,
    pub rng: Rng,
}

impl Take {
    pub fn new(rate: f32, seconds: f32, seed: u64) -> Take {
        let silence = vec![0.0; (seconds * rate) as usize];
        Take { rate, side: silence.clone(), wave: silence, rng: Rng::new(seed) }
    }

    /// Adds to the side channel instead: heard around the listener, and gone on a mono speaker.
    pub fn aside(&mut self, recipe: impl FnOnce(&mut Take)) {
        std::mem::swap(&mut self.wave, &mut self.side);
        recipe(self);
        std::mem::swap(&mut self.wave, &mut self.side);
    }

    /// From 0 to 1.
    pub fn unit(&mut self) -> f32 {
        (self.rng.draw() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// From -1 to 1.
    pub fn noise(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    /// `x` moved at random by up to the given fraction.
    pub fn vary(&mut self, x: f32, amount: f32) -> f32 {
        x * (1.0 + self.noise() * amount)
    }

    pub fn start(&self, at: f32) -> usize {
        ((at.max(0.0) * self.rate) as usize).min(self.wave.len())
    }

    pub fn tone(&mut self, t: Tone) {
        let start = self.start(t.at);
        let step = 1.0 / self.rate;
        let glide = (-step / t.glide.max(1e-4)).exp();
        let fade = (-step / t.decay).exp();
        let rise = step / t.attack.max(step);
        let (mut offset, mut level, mut up, mut phase) = (t.from - t.to, t.gain, 0.0f32, 0.0f32);
        for out in &mut self.wave[start..] {
            up = (up + rise).min(1.0);
            *out += (phase * TAU).sin() * level * up * up * (3.0 - 2.0 * up);
            phase = (phase + (t.to + offset) * step).fract();
            offset *= glide;
            level *= fade;
            if level.abs() < 1e-5 {
                break;
            }
        }
    }

    pub fn air(&mut self, a: Air) {
        let start = self.start(a.at);
        let count = ((a.length * self.rate) as usize).min(self.wave.len() - start);
        let mut filter = Filter::default();
        let mut flutter = 0.0;
        let (mut from, mut to) = (self.unit(), self.unit());
        for i in 0..count {
            let x = i as f32 / (a.length * self.rate);
            if i % 16 == 0 {
                let [f0, f1, f2] = a.path;
                let f = if x < 0.4 { f0 * (f1 / f0).powf(x / 0.4) } else { f1 * (f2 / f1).powf((x - 0.4) / 0.6) };
                filter.tune(f, a.q, self.rate);
            }
            flutter += a.grain.1 / self.rate;
            if flutter >= 1.0 {
                flutter -= 1.0;
                (from, to) = (to, self.unit());
            }
            let up = (x / a.rise.max(1e-4)).min(1.0);
            let down = ((1.0 - x) / (1.0 - a.rise)).min(1.0);
            let shape = up * up * (3.0 - 2.0 * up) * down.powf(a.fall);
            let bristle = 1.0 - a.grain.0 * (from + (to - from) * flutter);
            let input = self.noise();
            self.wave[start + i] += filter.next(input, a.band) * shape * bristle * a.gain;
        }
    }

    /// A struck object. `width` splits each partial in two so the sound beats, as cast bronze does.
    pub fn strike(&mut self, at: f32, base: f32, partials: &[Partial], decay: f32, width: f32, gain: f32) {
        let start = self.start(at);
        for &(ratio, level, fade) in partials {
            let detune = self.vary(width, 0.5);
            for (shift, share) in [(1.0, 0.65), (1.0 + detune, 0.35)] {
                self.partial(start, base * ratio * shift, fade * decay, level * share * gain, 0.0);
            }
        }
    }

    /// Bronze. No casting is perfectly round, so each partial is a pair a hair apart, which makes it beat. The two
    /// lean to opposite sides, and the beating turns around the listener.
    pub fn ring(&mut self, partials: &[Partial], r: Ring) {
        let start = self.start(r.at);
        for (i, &(ratio, level, fade)) in partials.iter().enumerate() {
            let soft = ratio.max(1.0).powf(-1.3 * (1.0 - r.bright));
            let level = self.vary(level * soft * r.gain, 0.12);
            let gap = self.vary(r.beat * (0.7 + 0.3 * ratio), 0.35);
            let lean = if i % 2 == 0 { 0.6 } else { -0.6 };
            let f = r.pitch * ratio;
            self.partial(start, f - gap * 0.4, fade * r.decay, level * 0.6, lean);
            self.partial(start, f + gap * 0.6, fade * r.decay, level * 0.4, -lean);
        }
    }

    /// One fading sine. `lean` sends a part of it to the side channel.
    fn partial(&mut self, start: usize, f: f32, fade: f32, level: f32, lean: f32) {
        if f > self.rate * 0.42 {
            return;
        }
        // A rotating vector is a sine that costs four multiplications.
        let (sin, cos) = (f / self.rate * TAU).sin_cos();
        let shrink = (-1.0 / (fade * self.rate)).exp();
        let (mut x, mut y) = (level, 0.0f32);
        for (out, side) in self.wave[start..].iter_mut().zip(&mut self.side[start..]) {
            *out += y;
            *side += y * lean;
            (x, y) = ((x * cos - y * sin) * shrink, (x * sin + y * cos) * shrink);
            if x.abs() + y.abs() < 1e-5 {
                break;
            }
        }
    }

    /// A plucked string. `bright` goes from 0 (thumb) to 1 (hard pick).
    pub fn pluck(&mut self, at: f32, pitch: f32, bright: f32, decay: f32, gain: f32) {
        let start = self.start(at);
        // The loop filter averages two samples, which adds half a sample of delay.
        let period = self.rate / pitch - 0.5;
        let whole = (period - 0.2) as usize;
        let rest = period - whole as f32;
        let allpass = (1.0 - rest) / (1.0 + rest);
        let loss = 10f32.powf(-3.0 / (pitch * decay));

        let mut line = vec![0.0; whole];
        let smooth = 0.12 + 0.8 * bright;
        let mut soft = 0.0;
        for x in &mut line {
            soft += (self.noise() - soft) * smooth;
            *x = soft;
        }
        // Plucking at a seventh of the length removes that harmonic and gives the hollow zither tone.
        let pick = (whole / 7).max(1);
        let bare = line.clone();
        for (i, x) in line.iter_mut().enumerate() {
            *x -= bare[(i + whole - pick) % whole];
        }
        let mean = line.iter().sum::<f32>() / whole as f32;
        let power = (line.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / whole as f32).sqrt().max(1e-6);
        for x in &mut line {
            *x = (*x - mean) / power * 0.3;
        }

        let rise = 0.0012 * self.rate;
        let (mut at, mut last, mut held, mut kept) = (0, 0.0, 0.0, 0.0);
        for (i, out) in self.wave[start..].iter_mut().enumerate() {
            let x = line[at];
            let mixed = (x + last) * 0.5 * loss;
            last = x;
            let y = allpass * (mixed - kept) + held;
            held = mixed;
            kept = y;
            line[at] = y;
            at = (at + 1) % whole;
            *out += x * gain * (i as f32 / rise).min(1.0);
        }
    }

    /// Bubbles bursting in wet ink: short sines that rise as they shrink, crowded at the start.
    pub fn bubbles(&mut self, at: f32, length: f32, count: usize, pitch: (f32, f32), gain: f32) {
        for _ in 0..count {
            let when = at + length * self.unit().powi(2);
            let f = pitch.0 * (pitch.1 / pitch.0).powf(self.unit());
            let decay = self.vary(9.0 / f, 0.5).clamp(0.002, 0.03);
            let level = gain * (0.35 + 0.65 * self.unit());
            self.tone(Tone { at: when, from: f, to: f * 1.9, glide: decay * 1.6, attack: 0.0008, decay, gain: level });
        }
    }

    /// Fibres tearing or crumpling: tiny grains of bright noise.
    pub fn crackle(&mut self, at: f32, length: f32, count: usize, pitch: (f32, f32), gain: f32) {
        for _ in 0..count {
            let f = pitch.0 * (pitch.1 / pitch.0).powf(self.unit());
            let grain = Air {
                at: at + length * self.unit().powf(1.4),
                path: [f, f, f * 0.8],
                q: 1.2,
                length: 0.0015 + 0.006 * self.unit(),
                rise: 0.15,
                gain: gain * (0.2 + 0.8 * self.unit().powi(2)),
                ..AIR
            };
            self.air(grain);
        }
    }

    /// Rounds off peaks, which thickens a sound.
    pub fn drive(&mut self, amount: f32) {
        let top = self.wave.iter().fold(1e-9f32, |m, x| m.max(x.abs()));
        for x in &mut self.wave {
            *x = (*x / top * amount).tanh();
        }
    }

    /// Runs everything so far through one filter.
    pub fn filter(&mut self, band: Band, pitch: f32, q: f32) {
        let mut filter = Filter::default();
        filter.tune(pitch, q, self.rate);
        for x in &mut self.wave {
            *x = filter.next(*x, band);
        }
    }

    /// Cleans the ends and sets the loudness, in dB relative to full scale (see `loudness`).
    pub fn finish(mut self, level: f32) -> Clip {
        self.filter(Band::High, 28.0, 0.7);
        self.aside(|t| t.filter(Band::High, 120.0, 0.7));
        let top = self.wave.iter().fold(0f32, |m, x| m.max(x.abs()));
        let last = self.wave.iter().rposition(|x| x.abs() > top * 0.0006).unwrap_or(0);
        self.wave.truncate(last + 1);
        self.side.truncate(last + 1);

        let len = self.wave.len();
        let rise = ((0.0004 * self.rate) as usize).min(len / 2);
        let fall = ((0.012 * self.rate) as usize).max(len / 12).min(len / 2);
        for wave in [&mut self.wave, &mut self.side] {
            for (i, x) in wave.iter_mut().take(rise).enumerate() {
                *x *= i as f32 / rise as f32;
            }
            for (i, y) in wave.iter_mut().rev().take(fall).enumerate() {
                let x = i as f32 / fall as f32;
                *y *= x * x * (3.0 - 2.0 * x);
            }
        }

        let gain = 10f32.powf((level - loudness(&self.wave, self.rate)) / 20.0);
        // A sharp attack can ask for more level than there is room for. Rounding off its first milliseconds
        // keeps the body loud, up to a point.
        let gain = gain.min(2.8 / top.max(1e-9));
        let wide = self.side.iter().any(|x| x.abs() * gain > 1e-5);
        for wave in [&mut self.wave, &mut self.side] {
            for x in wave.iter_mut() {
                *x = round_off(*x * gain);
                if x.abs() < 1e-8 {
                    *x = 0.0;
                }
            }
            wave.extend([0.0; PADDING]);
        }
        Clip { wave: self.wave.into(), side: if wide { self.side.into() } else { Box::default() } }
    }
}

/// Straight up to 0.6, then bends so that nothing passes 0.98.
fn round_off(x: f32) -> f32 {
    let over = x.abs() - 0.6;
    if over <= 0.0 { x } else { (0.6 + 0.38 * (over / 0.38).tanh()).copysign(x) }
}

/// State variable filter, stable while its pitch moves.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Filter {
    g: f32,
    k: f32,
    a: f32,
    one: f32,
    two: f32,
}

impl Filter {
    pub fn tune(&mut self, pitch: f32, q: f32, rate: f32) {
        self.g = (std::f32::consts::PI * (pitch / rate).clamp(0.0001, 0.45)).tan();
        self.k = 1.0 / q;
        self.a = 1.0 / (1.0 + self.g * (self.g + self.k));
    }

    pub fn next(&mut self, x: f32, band: Band) -> f32 {
        let [low, mid, high] = self.split(x);
        match band {
            Band::Low => low,
            Band::Mid => mid * self.k,
            Band::High => high,
        }
    }

    fn split(&mut self, x: f32) -> [f32; 3] {
        let high = (x - self.one * (self.g + self.k) - self.two) * self.a;
        let mid = self.g * high + self.one;
        let low = self.g * mid + self.two;
        self.one = self.g * high + mid;
        self.two = self.g * mid + low;
        [low, mid, high]
    }
}

/// Loudest 100 ms in LUFS, with the K weighting of ITU-R BS.1770: a bass cut and a 4 dB treble shelf.
pub(crate) fn loudness(wave: &[f32], rate: f32) -> f32 {
    let (mut cut, mut shelf) = (Filter::default(), Filter::default());
    cut.tune(38.135, 0.5003, rate);
    shelf.tune(1681.97, 0.7072, rate);
    let lift = 10f32.powf(4.0 / 20.0);
    let bend = shelf.k * (lift.sqrt() - lift);
    let window = (0.1 * rate) as usize;
    let hop = window / 8;
    let mut hops = vec![0.0f64; wave.len() / hop + 1];
    for (i, &x) in wave.iter().enumerate() {
        let x = cut.next(x, Band::High);
        let [low, mid, _] = shelf.split(x);
        let y = lift * x + bend * mid + (1.0 - lift) * low;
        hops[i / hop] += f64::from(y * y);
    }
    let best = (0..hops.len()).map(|i| hops[i..(i + 8).min(hops.len())].iter().sum::<f64>()).fold(0.0, f64::max);
    10.0 * (best / window as f64).max(1e-12).log10() as f32 - 0.691
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    /// Pitch from the best matching period near the expected one.
    fn pitch(wave: &[f32], near: f32) -> f32 {
        let period = RATE / near;
        let match_at = |lag: usize| (0..24_000).map(|i| wave[i] * wave[i + lag]).sum::<f32>();
        // Many periods at once make the measure finer than one sample.
        let turns = 20.0;
        let (low, high) = ((period * turns * 0.985) as usize, (period * turns * 1.015) as usize);
        let best = (low..high).max_by(|a, b| match_at(*a).total_cmp(&match_at(*b))).expect("a range");
        RATE * turns / best as f32
    }

    #[test]
    fn strings_are_in_tune() {
        for midi in [38.0, 50.0, 62.0, 74.0, 86.0] {
            let wanted = 440.0 * 2f32.powf((midi - 69.0) / 12.0);
            let mut take = Take::new(RATE, 2.0, 1);
            take.pluck(0.0, wanted, 0.6, 3.0, 1.0);
            let cents = 1200.0 * (pitch(&take.wave[2_400..], wanted) / wanted).log2();
            assert!(cents.abs() < 6.0, "{midi}: {cents} cents");
        }
    }

    #[test]
    fn loudness_of_a_full_sine_matches_the_standard() {
        let sine: Vec<f32> = (0..48_000).map(|i| (i as f32 * TAU * 997.0 / RATE).sin()).collect();
        assert!((loudness(&sine, RATE) + 3.01).abs() < 0.15, "{}", loudness(&sine, RATE));
    }
}
