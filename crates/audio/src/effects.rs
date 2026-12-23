//! The recipe of every sound effect: ink, brush, paper, wood, taiko and bronze.
//! Pitched material uses D and A, which belong to both music tracks.
//!
//! Only one sound rings like a bell: the knell, on a hit of the ferrywoman that will KO. The rest of the time her bell
//! knocks, or sinks under water on a spike, so the ear does not tire and the KO is recognised at once. What everyone hears is drums and strings: D F A D are the countdown, and played
//! backwards they end the match.

use crate::sound::Sound;
use crate::synth::{AIR, Air, BLADE, BRONZE, Band, CLANG, CUP, Clip, MEMBRANE, Ring, Take, Tone, WOOD};
use crate::{ferry, king, scribe};

pub(crate) const D2: f32 = 73.42;
pub(crate) const A2: f32 = 110.0;
pub(crate) const D3: f32 = 146.83;
pub(crate) const A3: f32 = 220.0;
pub(crate) const D4: f32 = 293.66;
pub(crate) const F4: f32 = 349.23;
pub(crate) const A4: f32 = 440.0;
pub(crate) const D5: f32 = 587.33;
pub(crate) const F5: f32 = 698.46;
pub(crate) const A5: f32 = 880.0;
pub(crate) const D6: f32 = 1174.66;
pub(crate) const A6: f32 = 1760.0;
pub(crate) const D7: f32 = 2349.3;

/// Drum: a skin that drops in pitch, its membrane modes, and the stick.
pub(crate) fn taiko(t: &mut Take, at: f32, pitch: f32, decay: f32, stick: f32, gain: f32) {
    let pitch = t.vary(pitch, 0.02);
    t.tone(Tone { at, from: pitch * 2.6, to: pitch, glide: 0.018, attack: 0.0012, decay, gain });
    t.strike(at, pitch * 1.02, &MEMBRANE[1..], decay * 0.8, 0.004, gain * 0.55);
    t.air(Air { at, band: Band::Low, path: [1500.0, 700.0, 300.0], length: 0.05, rise: 0.02, gain: gain * 0.6, ..AIR });
    t.air(Air { at, path: [2600.0, 2100.0, 1500.0], length: 0.012, rise: 0.05, gain: stick, ..AIR });
}

/// Something wet and flat landing on paper.
pub(crate) fn splat(t: &mut Take, at: f32, size: f32, gain: f32) {
    let low = 1.0 / (0.6 + 0.6 * size);
    let length = 0.05 + 0.07 * size;
    t.air(Air {
        at,
        band: Band::Low,
        path: [2400.0 * low, 1100.0 * low, 260.0 * low],
        q: 1.1,
        length,
        rise: 0.03,
        gain,
        grain: (0.5, 190.0),
        ..AIR
    });
    t.air(Air {
        at: at + 0.006,
        path: [700.0 * low, 1500.0 * low, 520.0 * low],
        q: 2.4,
        length: length * 1.5,
        rise: 0.12,
        gain: gain * 0.5,
        grain: (0.8, 120.0),
        ..AIR
    });
    let count = (6.0 + 10.0 * size) as usize;
    t.bubbles(at + 0.015, 0.09 + 0.16 * size, count, (420.0 * low, 2300.0 * low), gain * 0.16);
}

/// The flat of a hand on stretched paper.
pub(crate) fn slap(t: &mut Take, at: f32, pitch: f32, gain: f32) {
    let pitch = t.vary(pitch, 0.12);
    t.air(Air {
        at,
        path: [pitch * 1.6, pitch, pitch * 0.6],
        q: 0.8,
        length: 0.03,
        rise: 0.02,
        gain,
        fall: 2.5,
        ..AIR
    });
    t.air(Air { at, band: Band::High, path: [4200.0; 3], length: 0.008, rise: 0.05, gain: gain * 0.6, ..AIR });
    t.crackle(at + 0.004, 0.05, 8, (1800.0, 6500.0), gain * 0.35);
}

pub(crate) fn wood(t: &mut Take, at: f32, pitch: f32, gain: f32) {
    t.strike(at, pitch, WOOD, 1.0, 0.002, gain);
    t.air(Air { at, path: [pitch * 3.0; 3], length: 0.005, rise: 0.05, gain: gain * 0.5, ..AIR });
}

/// A loaded brush through the air: bristles, breath above, body below.
pub(crate) fn brush(t: &mut Take, at: f32, length: f32, path: [f32; 3], weight: f32, gain: f32) {
    let path = path.map(|f| t.vary(f, 0.08));
    let rise = 0.42;
    t.air(Air { at, path, q: 1.1, length, rise, fall: 1.6, gain, grain: (0.55, 110.0), ..AIR });
    t.air(Air {
        at,
        path: path.map(|f| (f * 2.7).min(9000.0)),
        q: 0.8,
        length: length * 0.9,
        rise,
        gain: gain * 0.35 * (1.2 - weight),
        grain: (0.7, 260.0),
        ..AIR
    });
    t.aside(|t| {
        t.air(Air {
            at,
            path: path.map(|f| (f * 1.8).min(9000.0)),
            q: 0.8,
            length,
            rise: rise + 0.1,
            gain: gain * 0.4,
            ..AIR
        })
    });
    if weight > 0.2 {
        let low = path.map(|f| f * 0.3);
        t.air(Air { at, band: Band::Low, path: low, length: length * 1.15, rise, gain: gain * 1.4 * weight, ..AIR });
    }
}

/// Knuckles: a short bright burst that says when and how hard, even on speakers with no bass.
pub(crate) fn crack(t: &mut Take, at: f32, pitch: f32, gain: f32) {
    let pitch = t.vary(pitch, 0.08);
    t.air(Air {
        at,
        path: [pitch * 1.5, pitch, pitch * 0.7],
        q: 1.1,
        length: 0.055,
        rise: 0.01,
        fall: 3.0,
        gain: gain * 1.6,
        ..AIR
    });
    t.air(Air { at, band: Band::High, path: [3600.0; 3], length: 0.014, rise: 0.02, fall: 3.0, gain, ..AIR });
    t.aside(|t| {
        t.air(Air { at, path: [pitch * 3.0, pitch * 2.0, pitch], length: 0.09, rise: 0.05, gain: gain * 0.6, ..AIR })
    });
}

/// One stroke of a metal clapper on cast bronze. `pitch` is the strike note, an octave above the hum.
pub(crate) fn bell(t: &mut Take, at: f32, pitch: f32, decay: f32, gain: f32) {
    let decay = decay * (D4 / pitch).sqrt();
    let ring = Ring { at, pitch, decay, beat: 0.9, bright: 1.0, gain: gain * 0.2 };
    t.ring(BRONZE, ring);
    t.ring(CLANG, Ring { beat: 6.0, gain: gain * 0.42, ..ring });
    t.air(Air { at, path: [6200.0, 5200.0, 3600.0], length: 0.008, rise: 0.05, gain: gain * 1.6, ..AIR });
}

/// What the bell leaves in the air: high notes that open one after the other, as ink opens in water.
pub(crate) fn bloom(t: &mut Take, at: f32, pitch: f32, gain: f32) {
    for (i, (ratio, beat)) in [(4.0, 4.1), (6.0, 4.7), (8.0, 5.3), (12.0, 6.1)].into_iter().enumerate() {
        let i = i as f32;
        let f = pitch * ratio;
        let note = Tone {
            at: at + 0.09 * i,
            from: f,
            to: f,
            glide: 1.0,
            attack: 0.1 + 0.03 * i,
            decay: 0.95 - 0.13 * i,
            gain: gain * (1.0 - 0.17 * i),
        };
        t.tone(note);
        t.tone(Tone { from: f + beat, to: f + beat, gain: note.gain * 0.7, ..note });
        t.aside(|t| t.tone(Tone { from: f - beat * 0.5, to: f - beat * 0.5, gain: note.gain * 0.9, ..note }));
    }
}

/// The great bell of the ferrywoman: the bell, the octave under it, and the bloom.
pub(crate) fn great_bell(t: &mut Take, at: f32, pitch: f32, gain: f32) {
    bell(t, at, pitch, 1.1, gain);
    bell(t, at, pitch * 0.5, 0.8, gain * 0.5);
    bloom(t, at + 0.04, pitch, gain * 0.11);
}

/// Four low strings under one hand: root, octave, fifth, octave.
fn chord(t: &mut Take, at: f32, root: f32, gain: f32) {
    for (i, ratio) in [0.5, 1.0, 1.5, 2.0].into_iter().enumerate() {
        t.pluck(at + 0.012 * i as f32, root * ratio, 0.9, 2.0, gain * 0.6);
    }
}

/// Splinters of something thin and hard, each with its own note.
pub(crate) fn shards(t: &mut Take, at: f32, length: f32, count: usize, pitch: (f32, f32), gain: f32) {
    for _ in 0..count {
        let ring = Ring {
            at: at + length * t.unit().powf(1.7),
            pitch: pitch.0 * (pitch.1 / pitch.0).powf(t.unit()),
            decay: 0.2 + 0.5 * t.unit(),
            beat: 9.0,
            bright: 1.0,
            gain: gain * (0.2 + 0.8 * t.unit()),
        };
        t.ring(CUP, ring);
    }
}

/// A small polished bronze cup: few partials, very clear.
pub(crate) fn glint(t: &mut Take, at: f32, pitch: f32, decay: f32, gain: f32) {
    t.ring(CUP, Ring { at, pitch, decay, beat: 1.6, bright: 1.0, gain });
}

pub(crate) fn sub(t: &mut Take, at: f32, from: f32, to: f32, decay: f32, gain: f32) {
    t.tone(Tone { at, from, to, glide: decay * 0.45, attack: 0.003, decay, gain });
}

pub(crate) fn blast(t: &mut Take, bright: f32, gain: f32) {
    let path = [5200.0 * bright, 1100.0 * bright, 90.0];
    t.air(Air { band: Band::Low, path, length: 1.35, rise: 0.012, fall: 2.6, gain, grain: (0.3, 60.0), ..AIR });
}

/// Air torn open on both sides of the listener.
pub(crate) fn wake(t: &mut Take, bright: f32, gain: f32) {
    let path = [5200.0 * bright, 2400.0 * bright, 500.0];
    t.aside(|t| t.air(Air { path, q: 0.6, length: 1.5, rise: 0.03, fall: 2.2, gain, grain: (0.3, 45.0), ..AIR }));
}

/// Builds one variation of a sound.
pub(crate) fn render(sound: Sound, take: usize, rate: f32) -> Clip {
    let n = take as f32;
    let seed = (sound as u64 + 1) << 16 | take as u64;
    let make = |seconds: f32| Take::new(rate, seconds, seed);
    match sound {
        Sound::HitLight => {
            let mut t = make(0.35);
            taiko(&mut t, 0.0, 205.0, 0.04, 0.3, 0.4);
            t.drive(1.3);
            crack(&mut t, 0.0, 1900.0, 1.6);
            t.finish(-16.0)
        }
        Sound::HitMedium => {
            let mut t = make(0.5);
            taiko(&mut t, 0.0, 150.0, 0.055, 0.5, 0.6);
            t.strike(0.0, 330.0, MEMBRANE, 0.055, 0.01, 0.6);
            t.drive(1.5);
            crack(&mut t, 0.0, 1450.0, 1.9);
            slap(&mut t, 0.0, 1350.0, 1.2);
            t.finish(-12.5)
        }
        Sound::HitHeavy => {
            let mut t = make(0.9);
            taiko(&mut t, 0.0, 116.0, 0.09, 0.6, 0.8);
            sub(&mut t, 0.004, 190.0, 56.0, 0.1, 0.4);
            t.strike(0.0, 268.0, MEMBRANE, 0.075, 0.01, 0.7);
            t.drive(1.9);
            // Added last, so the low end does not smother the crack.
            wood(&mut t, 0.0, 430.0, 0.8);
            crack(&mut t, 0.0, 1050.0, 2.0);
            crack(&mut t, 0.007, 2400.0, 0.9);
            t.finish(-9.5)
        }
        Sound::Splat => {
            let mut t = make(0.5);
            let size = 0.35 + 0.14 * n;
            splat(&mut t, 0.0, size, 1.0);
            t.finish(-18.0)
        }
        Sound::Slash => {
            // Steel first, then the paper it went through.
            let mut t = make(0.9);
            let top = t.vary(7400.0, 0.1);
            t.air(Air { path: [2600.0, top, 3000.0], q: 0.8, length: 0.12, rise: 0.05, gain: 0.8, ..AIR });
            t.aside(|t| {
                t.air(Air { path: [3200.0, 8200.0, 3600.0], q: 0.8, length: 0.16, rise: 0.1, gain: 0.5, ..AIR })
            });
            t.air(Air {
                path: [900.0, 3000.0, 1200.0],
                q: 1.6,
                length: 0.09,
                rise: 0.05,
                gain: 1.1,
                grain: (0.6, 300.0),
                ..AIR
            });
            t.crackle(0.01, 0.12, 22, (1600.0, 6500.0), 0.5);
            let pitch = D7 * [1.0, 1.122, 0.944, 1.06][take % 4];
            t.ring(BLADE, Ring { at: 0.002, pitch, decay: 1.0, beat: 9.0, bright: 1.0, gain: 0.16 });
            t.finish(-14.5)
        }
        Sound::Spark => {
            let mut t = make(0.6);
            // A dry current: irregular pulses that thin out.
            let mut at = 0.0;
            while at < 0.3 {
                let f = 1400.0 + 5200.0 * t.unit();
                let gain = (1.0 - at / 0.32) * (0.4 + 0.6 * t.unit());
                t.air(Air { at, path: [f, f * 0.8, f * 0.5], q: 1.6, length: 0.009, rise: 0.04, gain, ..AIR });
                at += (0.002 + 0.03 * at) * (0.5 + t.unit());
            }
            let hum = t.vary(118.0, 0.05);
            for (k, level) in [(1.0, 0.3), (3.0, 0.25), (5.0, 0.2), (7.0, 0.16), (9.0, 0.12)] {
                t.tone(Tone {
                    at: 0.0,
                    from: hum * k * 1.4,
                    to: hum * k,
                    glide: 0.05,
                    attack: 0.001,
                    decay: 0.07,
                    gain: level,
                });
            }
            t.drive(2.2);
            t.finish(-16.0)
        }
        Sound::Knell => {
            // The great bell of a drowned temple, heard only when a hit will KO: the ground gives way under the stroke,
            // three octaves of bronze ring over it, and the light opens above.
            let mut t = make(8.0);
            bell(&mut t, 0.0, D4 * 0.5, 1.5, 1.3);
            bell(&mut t, 0.0, D4 * 0.25, 1.2, 0.9);
            t.filter(Band::Low, 1800.0, 0.7);
            sub(&mut t, 0.0, 170.0, 36.7, 0.6, 0.9);
            taiko(&mut t, 0.0, 58.0, 0.3, 0.5, 0.8);
            t.drive(1.5);
            crack(&mut t, 0.0, 1300.0, 1.2);
            great_bell(&mut t, 0.0, D4 * (1.0 + 0.002 * n), 1.0);
            bloom(&mut t, 0.35, D4 * 1.5, 0.05);
            wake(&mut t, 0.8, 0.5);
            t.finish(-7.0)
        }
        Sound::Seal => {
            // The stamp that signs a painting: wood on paper on stone, then a string chord.
            let mut t = make(2.4);
            taiko(&mut t, 0.0, 120.0, 0.1, 0.4, 0.8);
            wood(&mut t, 0.0, 310.0, 1.2);
            crack(&mut t, 0.0, 900.0, 1.4);
            for (i, pitch) in [D4, A4, D5, A5, D6].into_iter().enumerate() {
                t.pluck(0.03 + 0.022 * i as f32, pitch, 0.9, 1.6, 0.6);
            }
            glint(&mut t, 0.14, D7, 1.2, 0.1);
            t.finish(-11.0)
        }
        Sound::Finish => {
            let mut t = make(3.6);
            // A crack with nothing around it, then the floor drops and the light comes in.
            taiko(&mut t, 0.0, 84.0, 0.22, 0.8, 1.2);
            sub(&mut t, 0.01, 240.0, 40.0, 0.34, 1.0);
            splat(&mut t, 0.012, 1.4, 0.6);
            t.drive(2.2);
            wood(&mut t, 0.0, 520.0, 1.2);
            crack(&mut t, 0.0, 1100.0, 2.8);
            crack(&mut t, 0.009, 2700.0, 1.8);
            shards(&mut t, 0.02, 0.35, 9 + take, (D7, 7200.0), 0.16);
            t.aside(|t| {
                t.air(Air {
                    at: 0.02,
                    band: Band::High,
                    path: [2500.0, 6500.0, 9000.0],
                    length: 0.9,
                    rise: 0.12,
                    gain: 0.35,
                    ..AIR
                })
            });
            t.finish(-8.0)
        }
        Sound::Guard => {
            // Oiled paper stretched on a frame.
            let mut t = make(0.4);
            let pitch = 205.0 * (1.0 + 0.03 * n);
            t.strike(0.0, pitch, MEMBRANE, 0.06, 0.01, 0.9);
            t.air(Air { path: [900.0, 620.0, 380.0], q: 1.4, length: 0.07, gain: 0.8, grain: (0.5, 150.0), ..AIR });
            t.crackle(0.0, 0.05, 6, (1500.0, 4000.0), 0.3);
            t.finish(-18.5)
        }
        Sound::Parry => {
            // Two wood clappers, then a bright rising fifth that nothing else in the game uses.
            let mut t = make(2.6);
            wood(&mut t, 0.0, 1320.0, 0.8);
            wood(&mut t, 0.0, 1980.0, 0.5);
            crack(&mut t, 0.0, 3200.0, 0.8);
            glint(&mut t, 0.0, D6, 1.3, 0.5);
            glint(&mut t, 0.05, A6 * (1.0 + 0.002 * n), 1.8, 0.6);
            t.tone(Tone { at: 0.05, from: D7, to: D7 * 1.5, glide: 0.06, attack: 0.004, decay: 0.2, gain: 0.12 });
            bloom(&mut t, 0.05, D5, 0.05);
            sub(&mut t, 0.0, 220.0, 90.0, 0.06, 0.4);
            t.finish(-10.0)
        }
        Sound::Armor => {
            let mut t = make(0.7);
            let plate = [
                (1.0, 1.0, 0.08),
                (1.47, 0.8, 0.07),
                (2.09, 0.7, 0.055),
                (2.9, 0.6, 0.045),
                (4.3, 0.5, 0.035),
                (6.2, 0.35, 0.025),
                (9.1, 0.25, 0.015),
            ];
            taiko(&mut t, 0.0, 130.0, 0.06, 0.3, 0.55);
            t.drive(1.4);
            t.ring(
                &plate,
                Ring { at: 0.0, pitch: 392.0 * (1.0 + 0.05 * n), decay: 1.0, beat: 11.0, bright: 1.0, gain: 0.5 },
            );
            crack(&mut t, 0.0, 1700.0, 0.8);
            t.finish(-13.0)
        }
        Sound::Counter => {
            let mut t = make(2.2);
            t.air(Air { path: [500.0, 2600.0, 6200.0], q: 1.6, length: 0.2, rise: 0.92, gain: 0.8, ..AIR });
            t.aside(|t| {
                t.air(Air { path: [700.0, 3400.0, 8000.0], q: 1.2, length: 0.2, rise: 0.92, gain: 0.5, ..AIR })
            });
            t.pluck(0.17, D4, 1.0, 1.2, 0.9);
            t.pluck(0.19, A4, 1.0, 1.4, 0.9);
            glint(&mut t, 0.19, A5 * (1.0 + 0.003 * n), 1.1, 0.35);
            taiko(&mut t, 0.18, 115.0, 0.09, 0.3, 0.6);
            crack(&mut t, 0.18, 1600.0, 1.0);
            t.finish(-11.5)
        }
        Sound::Reflect => {
            let mut t = make(1.6);
            t.tone(Tone { at: 0.0, from: A4, to: A6, glide: 0.07, attack: 0.004, decay: 0.12, gain: 0.3 });
            glint(&mut t, 0.03, A5, 0.9, 0.4);
            glint(&mut t, 0.07, D6 * (1.0 + 0.002 * n), 1.0, 0.45);
            glint(&mut t, 0.11, A6, 1.0, 0.3);
            t.aside(|t| {
                t.air(Air {
                    band: Band::High,
                    path: [2000.0, 5000.0, 9000.0],
                    length: 0.3,
                    rise: 0.2,
                    gain: 0.4,
                    ..AIR
                })
            });
            t.finish(-13.5)
        }
        Sound::Clank => {
            // Two weapons meet: neither is in tune with the other.
            let mut t = make(1.1);
            let pitch = 1180.0 * (1.0 + 0.07 * n);
            wood(&mut t, 0.0, pitch * 0.55, 0.7);
            t.ring(BLADE, Ring { at: 0.0, pitch, decay: 1.3, beat: 14.0, bright: 1.0, gain: 0.45 });
            t.ring(BLADE, Ring { at: 0.009, pitch: pitch * 1.39, decay: 1.0, beat: 19.0, bright: 1.0, gain: 0.3 });
            crack(&mut t, 0.0, 2600.0, 1.0);
            t.finish(-12.5)
        }
        Sound::GuardBreak => {
            // A porcelain bowl dropped on stone.
            let mut t = make(2.8);
            taiko(&mut t, 0.0, 92.0, 0.13, 0.5, 0.7);
            crack(&mut t, 0.0, 1500.0, 2.0);
            t.crackle(0.0, 0.45, 80, (1800.0, 8500.0), 0.7);
            shards(&mut t, 0.0, 0.7, 34, (1500.0, 8000.0), 0.3);
            t.air(Air {
                path: [3800.0, 1600.0, 500.0],
                q: 0.9,
                length: 0.5,
                rise: 0.02,
                gain: 0.5,
                grain: (0.85, 85.0),
                ..AIR
            });
            for (i, pitch) in [D6, A5, F5, D5].into_iter().enumerate() {
                glint(&mut t, 0.05 + 0.085 * i as f32, pitch * (1.0 + 0.003 * n), 0.9, 0.3);
            }
            t.finish(-9.5)
        }
        Sound::Dodge => {
            let mut t = make(0.35);
            let f = 1500.0 * (1.0 + 0.05 * n);
            t.air(Air { path: [f, f * 2.3, f * 1.1], q: 0.9, length: 0.2, rise: 0.25, fall: 2.2, ..AIR });
            t.air(Air { at: 0.01, path: [340.0, 520.0, 300.0], q: 1.5, length: 0.13, rise: 0.3, gain: 0.5, ..AIR });
            t.finish(-25.0)
        }
        Sound::Tech => {
            let mut t = make(0.45);
            wood(&mut t, 0.0, 880.0 * (1.0 + 0.04 * n), 0.9);
            slap(&mut t, 0.0, 1700.0, 0.8);
            taiko(&mut t, 0.0, 130.0, 0.05, 0.2, 0.6);
            t.air(Air { at: 0.02, path: [1200.0, 3000.0, 1600.0], length: 0.16, rise: 0.2, gain: 0.4, ..AIR });
            t.finish(-15.0)
        }
        Sound::WhooshLight => {
            let mut t = make(0.3);
            let length = 0.13 + 0.008 * n;
            brush(&mut t, 0.0, length, [750.0, 2500.0, 1050.0], 0.1, 1.0);
            t.finish(-25.0)
        }
        Sound::WhooshMedium => {
            let mut t = make(0.4);
            let length = 0.19 + 0.01 * n;
            brush(&mut t, 0.0, length, [560.0, 2200.0, 760.0], 0.4, 1.0);
            t.finish(-22.0)
        }
        Sound::WhooshHeavy => {
            let mut t = make(0.6);
            let length = 0.29 + 0.015 * n;
            brush(&mut t, 0.0, length, [280.0, 1350.0, 380.0], 0.9, 1.0);
            t.bubbles(length * 0.45, 0.15, 5, (500.0, 1600.0), 0.05);
            t.finish(-18.5)
        }
        Sound::Effort => {
            // Sleeves and a short breath.
            let mut t = make(0.3);
            t.crackle(0.0, 0.1, 14, (900.0, 3200.0), 0.35);
            t.air(Air {
                path: [520.0, 900.0, 600.0],
                q: 1.8,
                length: 0.12,
                rise: 0.4,
                gain: 0.7,
                grain: (0.4, 90.0),
                ..AIR
            });
            t.finish(-29.0)
        }
        Sound::Charge => {
            // Ink drawn up into the bristles.
            let mut t = make(1.3);
            t.air(Air {
                path: [240.0, 520.0, 1500.0],
                q: 2.2,
                length: 1.0,
                rise: 0.85,
                fall: 1.0,
                gain: 0.7,
                grain: (0.5, 34.0),
                ..AIR
            });
            for (pitch, gain) in [(D3, 0.16), (A3, 0.10), (D4 * 1.003, 0.06)] {
                t.air(Air { path: [pitch; 3], q: 40.0, length: 1.05, rise: 0.8, fall: 1.0, gain: gain * 14.0, ..AIR });
            }
            for i in 0..14 {
                let x = i as f32 / 14.0;
                let f = 380.0 + 900.0 * x + 40.0 * n;
                t.bubbles(0.9 * x.sqrt(), 0.04, 1, (f, f * 1.2), 0.12 + 0.12 * x);
            }
            t.finish(-22.0)
        }
        Sound::Release => {
            let mut t = make(0.5);
            t.pluck(0.0, D3 * (1.0 + 0.004 * n), 1.0, 0.4, 0.7);
            brush(&mut t, 0.0, 0.2, [900.0, 2600.0, 700.0], 0.6, 0.7);
            t.finish(-21.0)
        }
        Sound::Shot => {
            let mut t = make(0.4);
            brush(&mut t, 0.0, 0.14, [700.0, 2600.0, 1000.0], 0.2, 0.8);
            t.bubbles(0.0, 0.05, 5, (500.0, 1500.0), 0.35);
            t.tone(Tone {
                at: 0.0,
                from: 620.0 + 30.0 * n,
                to: 210.0,
                glide: 0.03,
                attack: 0.002,
                decay: 0.045,
                gain: 0.5,
            });
            t.finish(-19.0)
        }
        Sound::ShotSpark => {
            let mut t = make(0.4);
            t.crackle(0.0, 0.2, 40, (1800.0, 7500.0), 0.8);
            t.tone(Tone {
                at: 0.0,
                from: 1900.0 + 90.0 * n,
                to: 240.0,
                glide: 0.04,
                attack: 0.001,
                decay: 0.07,
                gain: 0.5,
            });
            t.drive(1.8);
            t.finish(-18.5)
        }
        Sound::ShotToll => {
            let mut t = make(2.2);
            // A push of water, without the bell that sent it.
            taiko(&mut t, 0.0, 120.0 + 4.0 * n, 0.08, 0.15, 0.9);
            splat(&mut t, 0.0, 0.8, 0.6);
            brush(&mut t, 0.0, 0.24, [400.0, 1500.0, 600.0], 0.4, 0.4);
            t.finish(-17.0)
        }
        Sound::Drip => {
            let mut t = make(0.35);
            t.bubbles(0.0, 0.14, 4 + take, (600.0, 2000.0), 0.8);
            t.air(Air { band: Band::Low, path: [1500.0, 800.0, 400.0], length: 0.05, gain: 0.5, ..AIR });
            t.finish(-25.0)
        }
        Sound::Jump => {
            let mut t = make(0.3);
            taiko(&mut t, 0.0, 150.0, 0.028, 0.05, 0.45);
            t.air(Air {
                path: [700.0, 1900.0, 2600.0],
                q: 1.0,
                length: 0.14 + 0.01 * n,
                rise: 0.25,
                gain: 0.8,
                grain: (0.5, 120.0),
                ..AIR
            });
            t.finish(-25.0)
        }
        Sound::AirJump => {
            let mut t = make(0.4);
            for (at, f) in [(0.0, 1100.0), (0.07, 1500.0)] {
                let path = [f, f * 2.0, f * 1.4].map(|f| f * (1.0 + 0.04 * n));
                t.air(Air { at, path, length: 0.13, rise: 0.3, gain: 0.9, ..AIR });
            }
            t.tone(Tone { at: 0.0, from: 330.0, to: 720.0, glide: 0.06, attack: 0.01, decay: 0.05, gain: 0.16 });
            t.finish(-24.0)
        }
        Sound::WallJump => {
            let mut t = make(0.35);
            wood(&mut t, 0.0, 420.0 * (1.0 + 0.05 * n), 0.9);
            taiko(&mut t, 0.0, 140.0, 0.035, 0.1, 0.5);
            t.air(Air { at: 0.015, path: [800.0, 2300.0, 1500.0], length: 0.14, rise: 0.25, gain: 0.6, ..AIR });
            t.finish(-21.0)
        }
        Sound::Footstool => {
            let mut t = make(0.45);
            t.tone(Tone {
                at: 0.0,
                from: 190.0,
                to: 430.0 + 20.0 * n,
                glide: 0.05,
                attack: 0.002,
                decay: 0.07,
                gain: 0.7,
            });
            wood(&mut t, 0.0, 560.0, 0.7);
            slap(&mut t, 0.0, 1400.0, 0.5);
            t.finish(-18.0)
        }
        Sound::Land => {
            let mut t = make(0.25);
            taiko(&mut t, 0.0, 122.0 * (1.0 + 0.04 * n), 0.03, 0.03, 0.7);
            t.air(Air {
                band: Band::Low,
                path: [900.0, 500.0, 260.0],
                length: 0.07,
                gain: 0.7,
                grain: (0.4, 130.0),
                ..AIR
            });
            t.finish(-25.0)
        }
        Sound::LandHard => {
            let mut t = make(0.45);
            taiko(&mut t, 0.0, 84.0 * (1.0 + 0.03 * n), 0.075, 0.1, 1.0);
            t.air(Air {
                band: Band::Low,
                path: [1300.0, 600.0, 200.0],
                length: 0.15,
                gain: 0.8,
                grain: (0.5, 110.0),
                ..AIR
            });
            t.crackle(0.02, 0.12, 8, (900.0, 3000.0), 0.2);
            t.finish(-20.0)
        }
        Sound::Dash => {
            let mut t = make(0.25);
            t.air(Air {
                path: [1100.0, 2300.0, 1300.0],
                q: 0.8,
                length: 0.12 + 0.008 * n,
                rise: 0.15,
                grain: (0.7, 170.0),
                ..AIR
            });
            t.air(Air { band: Band::Low, path: [420.0, 300.0, 200.0], length: 0.05, gain: 0.8, ..AIR });
            t.finish(-28.0)
        }
        Sound::Skid => {
            let mut t = make(0.4);
            let f = 1700.0 * (1.0 + 0.05 * n);
            t.air(Air {
                path: [f, f * 0.8, f * 0.55],
                q: 1.5,
                length: 0.24,
                rise: 0.08,
                fall: 1.4,
                grain: (0.8, 210.0),
                ..AIR
            });
            t.finish(-27.0)
        }
        Sound::Bounce => {
            let mut t = make(0.7);
            taiko(&mut t, 0.0, 112.0 * (1.0 + 0.03 * n), 0.1, 0.3, 0.9);
            t.drive(1.6);
            crack(&mut t, 0.0, 800.0, 1.5);
            t.crackle(0.03, 0.2, 16, (700.0, 2600.0), 0.5);
            t.finish(-13.5)
        }
        Sound::LedgeGrab => {
            let mut t = make(0.35);
            wood(&mut t, 0.0, 380.0 * (1.0 + 0.05 * n), 0.9);
            wood(&mut t, 0.028, 470.0 * (1.0 + 0.05 * n), 0.5);
            t.air(Air { path: [1500.0, 1000.0, 700.0], length: 0.05, gain: 0.5, ..AIR });
            t.finish(-20.0)
        }
        Sound::Grab => {
            let mut t = make(0.45);
            slap(&mut t, 0.0, 900.0, 0.8);
            t.crackle(0.0, 0.16, 34, (1000.0, 4200.0), 0.6);
            taiko(&mut t, 0.012, 135.0 * (1.0 + 0.03 * n), 0.05, 0.1, 0.7);
            t.finish(-17.0)
        }
        Sound::GrabBreak => {
            let mut t = make(0.4);
            t.air(Air {
                path: [900.0, 2600.0, 3600.0],
                length: 0.12,
                rise: 0.5,
                gain: 0.8,
                grain: (0.7, 140.0),
                ..AIR
            });
            slap(&mut t, 0.06, 1500.0, 0.9);
            wood(&mut t, 0.06, 700.0 * (1.0 + 0.04 * n), 0.4);
            t.finish(-18.0)
        }
        Sound::Cut => {
            // One clean stroke, heard after the blade has passed.
            let mut t = make(1.8);
            t.air(Air { band: Band::High, path: [4800.0, 7600.0, 4200.0], length: 0.24, rise: 0.12, gain: 0.7, ..AIR });
            t.air(Air { path: [1400.0, 5200.0, 2200.0], q: 2.2, length: 0.14, rise: 0.1, gain: 0.7, ..AIR });
            glint(&mut t, 0.012, D7 * 1.335 * (1.0 + 0.004 * n), 1.0, 0.18);
            sub(&mut t, 0.0, 170.0, 52.0, 0.09, 0.5);
            t.finish(-14.5)
        }
        Sound::Puddle => {
            let mut t = make(0.7);
            splat(&mut t, 0.0, 1.0 + 0.1 * n, 0.8);
            t.bubbles(0.05, 0.35, 16, (260.0, 1200.0), 0.35);
            t.finish(-18.0)
        }
        Sound::Stomp => {
            let mut t = make(0.6);
            taiko(&mut t, 0.0, 92.0 * (1.0 + 0.03 * n), 0.11, 0.15, 1.0);
            t.air(Air {
                band: Band::Low,
                path: [900.0, 420.0, 140.0],
                length: 0.2,
                gain: 1.0,
                grain: (0.4, 90.0),
                ..AIR
            });
            t.drive(1.6);
            crack(&mut t, 0.0, 700.0, 1.4);
            t.crackle(0.02, 0.18, 14, (600.0, 2400.0), 0.5);
            t.finish(-13.5)
        }
        Sound::Gust => {
            let mut t = make(1.0);
            let k = 1.0 + 0.05 * n;
            t.air(Air {
                path: [320.0 * k, 900.0 * k, 420.0 * k],
                q: 2.6,
                length: 0.8,
                rise: 0.35,
                gain: 0.9,
                grain: (0.35, 18.0),
                ..AIR
            });
            t.air(Air {
                path: [1400.0, 2600.0, 1500.0],
                q: 0.8,
                length: 0.7,
                rise: 0.4,
                gain: 0.35,
                grain: (0.4, 26.0),
                ..AIR
            });
            t.finish(-20.0)
        }
        Sound::String => {
            let mut t = make(2.0);
            let root = [D3, A3, D4][take % 3];
            for (i, ratio) in [1.0, 1.5, 2.0].into_iter().enumerate() {
                t.pluck(0.016 * i as f32, root * ratio, 0.85, 1.6, 0.6);
            }
            t.finish(-16.0)
        }
        Sound::Paper => {
            let mut t = make(0.5);
            t.crackle(0.0, 0.28, 70, (1300.0, 6500.0), 0.8);
            t.air(Air {
                path: [2100.0, 3400.0, 1800.0],
                q: 0.7,
                length: 0.22,
                rise: 0.2,
                gain: 0.3,
                grain: (0.9, 95.0),
                ..AIR
            });
            t.finish(-21.0)
        }
        Sound::KoSide => {
            let mut t = make(4.2);
            taiko(&mut t, 0.0, 74.0, 0.26, 0.6, 1.2);
            taiko(&mut t, 0.11, 92.0, 0.2, 0.4, 0.8);
            sub(&mut t, 0.0, 190.0, 36.0, 0.4, 1.0);
            blast(&mut t, 1.0, 1.4);
            t.drive(2.0);
            crack(&mut t, 0.0, 950.0, 3.0);
            splat(&mut t, 0.02, 1.8, 0.9);
            blast(&mut t, 1.6, 1.0);
            wake(&mut t, 1.4, 0.9);
            chord(&mut t, 0.0, D4 * (1.0 + 0.002 * n), 0.9);
            t.finish(-7.5)
        }
        Sound::KoBottom => {
            // Swallowed by a deep pool of ink.
            let mut t = make(4.2);
            sub(&mut t, 0.0, 170.0, 34.0, 0.5, 1.1);
            taiko(&mut t, 0.0, 66.0, 0.32, 0.4, 1.1);
            blast(&mut t, 0.6, 1.4);
            t.drive(1.9);
            crack(&mut t, 0.0, 700.0, 2.2);
            splat(&mut t, 0.0, 1.9, 1.6);
            wake(&mut t, 0.7, 0.8);
            t.bubbles(0.08, 1.2, 40, (260.0, 1600.0), 0.45);
            t.aside(|t| t.bubbles(0.12, 1.3, 40, (260.0, 1800.0), 0.35));
            chord(&mut t, 0.0, A3 * (1.0 + 0.002 * n), 0.9);
            t.finish(-7.5)
        }
        Sound::KoTop => {
            let mut t = make(4.2);
            taiko(&mut t, 0.0, 84.0, 0.22, 0.7, 1.0);
            sub(&mut t, 0.0, 230.0, 48.0, 0.32, 0.8);
            blast(&mut t, 1.6, 1.2);
            t.drive(1.8);
            crack(&mut t, 0.0, 1300.0, 2.8);
            t.air(Air { path: [600.0, 2400.0, 7500.0], q: 1.8, length: 0.9, rise: 0.25, gain: 1.0, ..AIR });
            wake(&mut t, 2.0, 0.9);
            chord(&mut t, 0.0, A4 * (1.0 + 0.002 * n), 0.8);
            t.finish(-8.0)
        }
        Sound::KoStar => {
            // Far away: a long fall, a pause, one point of light.
            let mut t = make(3.6);
            let mut phase = 0.0f32;
            let count = (1.35 * t.rate) as usize;
            for i in 0..count {
                let x = i as f32 / count as f32;
                let wave = (x * 1.35 * 6.5 * std::f32::consts::TAU).sin();
                let f = 1500.0 * (1.0 - n * 0.06) * (0.2f32).powf(x) * (1.0 + 0.012 * wave);
                phase = (phase + f / t.rate).fract();
                let shape = (x * 12.0).min(1.0) * (1.0 - x).powf(1.2);
                let breath = t.noise() * 0.06;
                let angle = phase * std::f32::consts::TAU;
                t.wave[i] += (angle.sin() + 0.18 * (2.0 * angle).sin() + breath) * shape * 0.5;
            }
            glint(&mut t, 1.45, A6, 2.2, 0.45);
            glint(&mut t, 1.52, D7, 1.8, 0.3);
            t.finish(-15.0)
        }
        Sound::KoScreen => {
            // Face first on the paper in front of us, then sliding down it.
            let mut t = make(2.0);
            taiko(&mut t, 0.0, 92.0, 0.14, 0.4, 1.2);
            t.drive(2.2);
            slap(&mut t, 0.0, 700.0, 2.0);
            splat(&mut t, 0.0, 1.4, 1.3);
            t.air(Air {
                at: 0.35,
                path: [1250.0, 820.0, 560.0 + 40.0 * n],
                q: 9.0,
                length: 0.9,
                rise: 0.2,
                fall: 1.2,
                gain: 0.9,
                grain: (0.8, 38.0),
                ..AIR
            });
            t.bubbles(0.5, 0.9, 9, (500.0, 1500.0), 0.1);
            t.finish(-10.0)
        }
        Sound::Respawn => {
            let mut t = make(3.4);
            t.air(Air { path: [350.0, 1000.0, 2200.0], q: 1.6, length: 0.9, rise: 0.6, gain: 0.35, ..AIR });
            t.aside(|t| t.air(Air { path: [900.0, 2400.0, 5200.0], length: 1.0, rise: 0.6, gain: 0.25, ..AIR }));
            for (i, pitch) in [D4, A4, D5, A5].into_iter().enumerate() {
                t.pluck(0.12 + 0.075 * i as f32, pitch * (1.0 + 0.001 * n), 0.65, 2.0, 0.5);
            }
            t.finish(-16.5)
        }
        Sound::Count => {
            // One string and one drum. `Control` raises them: D, F, A.
            let mut t = make(2.2);
            taiko(&mut t, 0.0, A2, 0.13, 0.5, 0.45);
            wood(&mut t, 0.0, D5 * 1.5, 1.0);
            t.pluck(0.0, D4, 0.95, 1.2, 1.0);
            t.pluck(0.0, D5, 0.9, 0.9, 0.5);
            t.finish(-12.0)
        }
        Sound::Go => {
            let mut t = make(5.0);
            taiko(&mut t, 0.0, D2, 0.3, 0.8, 1.0);
            taiko(&mut t, 0.03, D2 * 1.5, 0.2, 0.5, 0.7);
            t.drive(1.6);
            crack(&mut t, 0.0, 1100.0, 2.0);
            chord(&mut t, 0.0, D4, 0.9);
            chord(&mut t, 0.0, D5, 0.7);
            t.air(Air { path: [1200.0, 4200.0, 8000.0], length: 0.6, rise: 0.1, gain: 0.6, ..AIR });
            wake(&mut t, 1.6, 0.7);
            t.finish(-8.5)
        }
        Sound::SuddenDeath => {
            let mut t = make(4.8);
            taiko(&mut t, 0.0, 78.0, 0.28, 0.4, 0.8);
            taiko(&mut t, 0.38, 66.0, 0.34, 0.4, 0.9);
            for at in [0.0, 0.38] {
                crack(&mut t, at, 800.0, 1.4);
            }
            chord(&mut t, 0.0, D4, 1.1);
            // A tritone below: the only dissonance in the game.
            chord(&mut t, 0.38, D4 * std::f32::consts::FRAC_1_SQRT_2, 1.2);
            t.finish(-9.5)
        }
        Sound::GameEnd => {
            // The countdown told backwards: the strings give its notes back one by one, over a slowing roll.
            let mut t = make(6.5);
            for (i, at) in [0.0, 0.08, 0.17, 0.275, 0.395, 0.53].into_iter().enumerate() {
                taiko(&mut t, at, 120.0, 0.08, 0.3, 0.2 + 0.05 * i as f32);
            }
            for (at, pitch, gain) in [(0.0, D5, 0.5), (0.17, A4, 0.6), (0.395, F4, 0.7)] {
                t.pluck(at, pitch, 0.95, 1.4, gain);
            }
            taiko(&mut t, 0.72, 74.0, 0.36, 0.8, 1.1);
            crack(&mut t, 0.72, 900.0, 1.6);
            chord(&mut t, 0.72, D4, 1.3);
            t.finish(-8.5)
        }
        Sound::FinalSmash => {
            // The countdown in one breath, D F A. The octave comes with the blow, as `Go`.
            let mut t = make(3.0);
            t.air(Air { path: [300.0, 1600.0, 8000.0], q: 1.4, length: 0.4, rise: 0.94, gain: 1.2, ..AIR });
            t.aside(|t| t.air(Air { path: [500.0, 2600.0, 9000.0], length: 0.4, rise: 0.94, gain: 0.9, ..AIR }));
            crack(&mut t, 0.0, 1300.0, 1.2);
            for (i, pitch) in [D4, F4, A4].into_iter().enumerate() {
                t.pluck(0.11 * i as f32, pitch, 0.95, 1.2, 0.8 + 0.1 * i as f32);
            }
            t.finish(-10.5)
        }
        Sound::MenuMove => {
            // The tip of a brush touching paper.
            let mut t = make(0.2);
            wood(&mut t, 0.0, 1180.0 * (1.0 + 0.015 * n), 0.5);
            t.air(Air { path: [2600.0, 1900.0, 1200.0], length: 0.03, gain: 0.5, ..AIR });
            t.finish(-27.0)
        }
        Sound::MenuConfirm => {
            let mut t = make(1.5);
            wood(&mut t, 0.0, 640.0, 0.9);
            taiko(&mut t, 0.0, 190.0, 0.04, 0.1, 0.5);
            t.pluck(0.0, D4 * (1.0 + 0.001 * n), 0.8, 1.1, 0.5);
            t.pluck(0.05, A4, 0.8, 1.2, 0.5);
            t.finish(-18.5)
        }
        Sound::MenuBack => {
            let mut t = make(0.7);
            t.air(Air {
                path: [2400.0, 1500.0, 700.0],
                length: 0.13,
                rise: 0.2,
                gain: 0.5,
                grain: (0.6, 130.0),
                ..AIR
            });
            t.pluck(0.0, A3 * (1.0 + 0.001 * n), 0.45, 0.5, 0.7);
            wood(&mut t, 0.0, 430.0, 0.4);
            t.finish(-22.0)
        }
        Sound::MenuStart => {
            let mut t = make(5.0);
            brush(&mut t, 0.0, 0.42, [300.0, 2200.0, 700.0], 0.8, 1.2);
            taiko(&mut t, 0.17, 98.0, 0.2, 0.6, 0.8);
            crack(&mut t, 0.17, 1100.0, 1.4);
            for (i, pitch) in [D4, A4, D5, A5, D6].into_iter().enumerate() {
                t.pluck(0.19 + 0.04 * i as f32, pitch, 0.9, 2.2, 0.8);
            }
            chord(&mut t, 0.17, D4, 0.9);
            t.finish(-10.5)
        }
        // A test plays every sound, so one that nobody makes is found there.
        _ => scribe::render(sound, take, rate)
            .or_else(|| ferry::render(sound, take, rate))
            .or_else(|| king::render(sound, take, rate))
            .unwrap_or_else(|| make(0.1).finish(-60.0)),
    }
}
