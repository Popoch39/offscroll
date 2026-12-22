//! The players of the music: each instrument is recorded at a few pitches and stretched to the ones between.

use std::f32::consts::TAU;

use crate::synth::{AIR, Air, BRONZE, Band, Clip, MEMBRANE, Ring, Take, Tone, WOOD};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Instrument {
    /// Large drum.
    Odaiko,
    /// Middle drum.
    Chu,
    /// Small tight drum.
    Shime,
    /// Stick on the wooden rim.
    Rim,
    Block,
    Shaker,
    /// Small bronze gong.
    Kane,
    /// Brush swell that ends on a downbeat.
    Sweep,
    Zither,
    Bass,
    Flute,
    Bell,
    Reeds,
}

/// How an instrument sits in the mix.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seat {
    pub gain: f32,
    pub pan: f32,
    pub send: f32,
    /// Seconds to fade when a note is let go.
    pub release: f32,
    pub priority: u8,
}

/// Seconds before a brush swell reaches its top.
pub(crate) const SWEEP_LENGTH: f32 = 1.1;

const ZITHER: &[f32] = &[48.0, 52.0, 56.0, 60.0, 64.0, 68.0, 72.0, 76.0, 80.0, 84.0, 88.0];
const BASS: &[f32] = &[32.0, 36.0, 40.0, 44.0, 48.0];
const FLUTE: &[f32] = &[62.0, 66.0, 70.0, 74.0, 78.0, 82.0, 86.0];
const BELL: &[f32] = &[45.0, 50.0, 57.0, 62.0, 69.0];
const REEDS: &[f32] = &[45.0, 49.0, 53.0, 57.0, 61.0, 65.0, 69.0, 73.0];

impl Instrument {
    pub const ALL: [Instrument; 13] = [
        Instrument::Odaiko,
        Instrument::Chu,
        Instrument::Shime,
        Instrument::Rim,
        Instrument::Block,
        Instrument::Shaker,
        Instrument::Kane,
        Instrument::Sweep,
        Instrument::Zither,
        Instrument::Bass,
        Instrument::Flute,
        Instrument::Bell,
        Instrument::Reeds,
    ];

    /// Recorded pitches, as MIDI notes. Empty for drums, which have takes instead.
    pub fn keys(self) -> &'static [f32] {
        match self {
            Instrument::Zither => ZITHER,
            Instrument::Bass => BASS,
            Instrument::Flute => FLUTE,
            Instrument::Bell => BELL,
            Instrument::Reeds => REEDS,
            _ => &[],
        }
    }

    pub fn takes(self) -> usize {
        match self {
            Instrument::Kane | Instrument::Sweep => 2,
            Instrument::Shime | Instrument::Shaker => 4,
            _ => 3,
        }
    }

    pub fn clips(self) -> usize {
        if self.keys().is_empty() { self.takes() } else { self.keys().len() }
    }

    pub fn seat(self) -> Seat {
        let seat = |gain, pan, send, release, priority| Seat { gain, pan, send, release, priority };
        match self {
            Instrument::Odaiko => seat(0.50, 0.0, 0.10, 0.05, 6),
            Instrument::Chu => seat(0.52, -0.2, 0.14, 0.05, 4),
            Instrument::Shime => seat(0.26, 0.35, 0.10, 0.05, 2),
            Instrument::Rim => seat(0.34, -0.4, 0.18, 0.05, 3),
            Instrument::Block => seat(0.36, 0.45, 0.24, 0.05, 3),
            Instrument::Shaker => seat(0.14, 0.55, 0.05, 0.05, 1),
            Instrument::Kane => seat(0.26, -0.5, 0.30, 0.2, 3),
            Instrument::Sweep => seat(0.30, 0.2, 0.20, 0.1, 2),
            Instrument::Zither => seat(0.62, -0.22, 0.24, 0.15, 5),
            Instrument::Bass => seat(0.40, 0.05, 0.03, 0.07, 6),
            Instrument::Flute => seat(0.62, 0.22, 0.34, 0.13, 7),
            Instrument::Bell => seat(0.46, -0.1, 0.35, 0.5, 5),
            Instrument::Reeds => seat(0.27, 0.0, 0.30, 0.7, 4),
        }
    }
}

pub(crate) fn hertz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

/// Every recording sounds as loud as the others. The seats set the balance.
const LEVEL: f32 = -14.0;

pub(crate) fn render(instrument: Instrument, index: usize, rate: f32) -> Clip {
    let seed = 0x5ea7 << 16 | (instrument as u64) << 8 | index as u64;
    let make = |seconds: f32| Take::new(rate, seconds, seed);
    let n = index as f32;
    let key = instrument.keys().get(index).copied().unwrap_or(60.0);
    let pitch = hertz(key);
    match instrument {
        Instrument::Odaiko => {
            let mut t = make(1.3);
            drum(&mut t, 73.4 * (1.0 + 0.008 * n), 0.24, 0.35);
            t.tone(Tone { at: 0.0, from: 110.0, to: 49.0, glide: 0.05, attack: 0.003, decay: 0.16, gain: 0.5 });
            t.drive(1.5);
            t.finish(LEVEL)
        }
        Instrument::Chu => {
            let mut t = make(0.8);
            drum(&mut t, 146.8 * (1.0 + 0.012 * n), 0.11, 0.5);
            t.drive(1.3);
            t.finish(LEVEL)
        }
        Instrument::Shime => {
            let mut t = make(0.35);
            drum(&mut t, 415.0 * (1.0 + 0.015 * n), 0.03, 0.8);
            t.air(Air { band: Band::High, path: [3000.0; 3], length: 0.035, gain: 0.3, ..AIR });
            t.finish(LEVEL)
        }
        Instrument::Rim => {
            let mut t = make(0.3);
            t.strike(0.0, 1080.0 * (1.0 + 0.02 * n), WOOD, 0.8, 0.003, 0.9);
            t.air(Air { path: [3200.0, 2600.0, 2000.0], length: 0.012, gain: 0.7, ..AIR });
            t.finish(LEVEL)
        }
        Instrument::Block => {
            let mut t = make(0.4);
            t.strike(0.0, 587.3 * [1.0, 1.335, 0.89][index % 3], WOOD, 1.5, 0.002, 1.0);
            t.finish(LEVEL)
        }
        Instrument::Shaker => {
            let mut t = make(0.2);
            let f = 5200.0 * (1.0 + 0.06 * n);
            t.air(Air { path: [f, f * 1.2, f], q: 0.9, length: 0.085, rise: 0.35, grain: (0.7, 380.0), ..AIR });
            t.finish(LEVEL)
        }
        Instrument::Kane => {
            let mut t = make(2.4);
            let gong = [(1.0, 1.0, 0.7), (1.48, 0.6, 0.5), (2.09, 0.5, 0.35), (2.76, 0.4, 0.25), (3.9, 0.3, 0.12)];
            t.strike(0.0, 587.3 * [1.0, 1.498][index % 2], &gong, 1.0, 0.005, 0.8);
            t.air(Air { band: Band::High, path: [4000.0; 3], length: 0.02, gain: 0.3, ..AIR });
            t.finish(LEVEL)
        }
        Instrument::Sweep => {
            let mut t = make(1.5);
            let path = [500.0, 1100.0, 5200.0 * (1.0 + 0.1 * n)];
            let length = SWEEP_LENGTH + 0.12;
            t.air(Air { path, q: 0.9, length, rise: SWEEP_LENGTH / length, grain: (0.6, 70.0), ..AIR });
            t.finish(LEVEL)
        }
        Instrument::Zither => {
            let high = (key - 48.0) / 40.0;
            let mut t = make(3.2 - 1.4 * high);
            t.pluck(0.0, pitch, 0.62 - 0.12 * high, 4.2 - 2.4 * high, 1.0);
            // The second string of the pair, a hair off, and the ivory pick on the soundboard.
            t.pluck(0.0006, pitch * 1.0012, 0.5, 3.6 - 2.0 * high, 0.35);
            t.air(Air { path: [2800.0, 2200.0, 1800.0], length: 0.007, gain: 0.35, ..AIR });
            t.strike(0.0, 196.0, &MEMBRANE[..3], 0.05, 0.01, 0.12);
            t.finish(LEVEL)
        }
        Instrument::Bass => {
            let mut t = make(2.0);
            t.pluck(0.0, pitch, 0.16, 3.0, 0.9);
            t.tone(Tone { at: 0.0, from: pitch * 1.02, to: pitch, glide: 0.03, attack: 0.004, decay: 0.5, gain: 0.45 });
            t.tone(Tone { at: 0.0, from: pitch * 2.0, to: pitch * 2.0, glide: 0.1, attack: 0.003, decay: 0.28, gain: 0.25 });
            t.drive(1.6);
            t.finish(LEVEL)
        }
        Instrument::Flute => flute(make(3.6), pitch),
        Instrument::Bell => {
            let mut t = make(5.0);
            // A wrapped mallet: the bell of the fight without its clang, so it stays behind the players.
            t.ring(BRONZE, Ring { at: 0.0, pitch, decay: (294.0 / pitch).sqrt() * 0.7, beat: 0.8, bright: 0.45, gain: 0.3 });
            t.finish(LEVEL)
        }
        Instrument::Reeds => reeds(make(6.4), pitch),
    }
}

fn drum(t: &mut Take, pitch: f32, decay: f32, stick: f32) {
    t.tone(Tone { at: 0.0, from: pitch * 1.9, to: pitch, glide: 0.016, attack: 0.001, decay, gain: 1.0 });
    t.strike(0.0, pitch * 1.01, &MEMBRANE[1..], decay * 0.9, 0.005, 0.5);
    t.air(Air { path: [2300.0, 1700.0, 1200.0], length: 0.014, rise: 0.04, gain: stick, ..AIR });
    t.air(Air { band: Band::Low, path: [1300.0, 700.0, 400.0], length: 0.05, gain: 0.35, ..AIR });
}

/// A bamboo flute: the note slides in from below on a burst of breath, and the vibrato comes late.
fn flute(mut t: Take, pitch: f32) -> Clip {
    let count = t.wave.len();
    let length = count as f32 / t.rate;
    let (mut phase, mut sway) = (0.0f32, 0.0f32);
    for i in 0..count {
        let s = i as f32 / t.rate;
        sway += (t.noise() - sway) * 0.0004;
        let late = ((s - 0.3) / 0.7).clamp(0.0, 1.0);
        let vibrato = (s * 5.1 * TAU + 2.0 * sway).sin() * late;
        let scoop = -0.035 * (-s / 0.035).exp();
        phase += pitch * (1.0 + scoop + 0.0055 * vibrato + 0.05 * sway) / t.rate;
        let angle = phase.fract() * TAU;
        let swell = (s / 0.055).min(1.0).powi(2) * (1.0 - 0.12 * vibrato) * (1.0 - s / length).powf(0.35);
        let push = 1.0 + 0.6 * (-s / 0.12).exp();
        let tone = angle.sin() + 0.24 * push * (2.0 * angle).sin() + 0.13 * push * (3.0 * angle).sin()
            + 0.03 * (4.0 * angle).sin();
        t.wave[i] = tone * swell * 0.5;
    }
    let hiss = |at, path, q, length, rise, gain| Air { at, path, q, length, rise, fall: 0.6, gain, grain: (0.35, 40.0), ..AIR };
    t.air(hiss(0.0, [pitch * 2.0; 3], 6.0, length, 0.03, 0.10));
    t.air(hiss(0.0, [pitch * 1.4, pitch * 2.2, pitch * 3.0], 1.2, 0.09, 0.2, 0.30));
    t.air(hiss(0.0, [3200.0; 3], 0.7, length, 0.05, 0.02));
    t.finish(LEVEL)
}

/// Bamboo reeds blown softly together, a slow bed under the other players.
fn reeds(mut t: Take, pitch: f32) -> Clip {
    let count = t.wave.len();
    let length = count as f32 / t.rate;
    for (detune, start) in [(0.9985, 0.1), (1.0, 0.6), (1.0017, 0.35)] {
        for k in 1..=9 {
            let f = pitch * detune * k as f32;
            if f > t.rate * 0.4 {
                break;
            }
            let odd = if k % 2 == 1 { 1.0 } else { 0.55 };
            let level = odd / (k as f32).powf(1.35) * (-f / 2600.0).exp();
            // Each partial breathes at its own pace, so the bed never stands still.
            let (pace, offset) = (0.17 + 0.09 * t.unit(), t.unit());
            let (sin, cos) = (f / t.rate * TAU).sin_cos();
            let (mut y, mut x) = ((start * k as f32 * TAU).sin(), (start * k as f32 * TAU).cos());
            let mut gain = 0.0;
            for i in 0..count {
                if i % 64 == 0 {
                    gain = level * (0.75 + 0.25 * ((i as f32 / t.rate * pace + offset) * TAU).sin());
                }
                t.wave[i] += y * gain;
                (x, y) = (x * cos - y * sin, x * sin + y * cos);
            }
        }
    }
    for (i, x) in t.wave.iter_mut().enumerate() {
        let s = i as f32 / t.rate;
        let up = (s / 0.5).min(1.0);
        let down = ((length - s) / 1.2).min(1.0);
        *x *= up * up * (3.0 - 2.0 * up) * down;
    }
    t.air(Air { path: [pitch * 2.0; 3], q: 2.0, length, rise: 0.2, fall: 1.0, gain: 0.15, ..AIR });
    t.finish(LEVEL)
}
