//! The ermine scribe: bristles, wet ink, silk and paper, zither strings, and the voice of a small quick hunter.

use crate::effects::*;
use crate::sound::Sound;
use crate::synth::{AIR, Air, BLADE, Band, Clip, Ring, Take, Tone};
use crate::throat::{CALL, Call, Throat};

const ERMINE: Throat = Throat {
    closed: [(820.0, 3.0, 1.0), (2500.0, 5.0, 0.4), (4700.0, 6.0, 0.18), (7400.0, 6.0, 0.08), (10200.0, 6.0, 0.04)],
    open: [(1500.0, 2.0, 0.75), (3300.0, 3.0, 1.15), (5700.0, 4.0, 0.85), (8300.0, 4.0, 0.45), (11000.0, 4.0, 0.2)],
};

/// One cry: pitch at the start, at the top and at the end.
fn yip(t: &mut Take, at: f32, length: f32, [low, top, end]: [f32; 3], rough: f32, gain: f32) {
    let k = t.vary(0.86, 0.025);
    t.call(Call {
        at,
        length,
        throat: &ERMINE,
        pitch: &[(0.0, low * k), (0.3, top * k), (0.55, top * 0.96 * k), (1.0, end * k)],
        mouth: &[(0.0, 0.05), (0.28, 1.0), (0.65, 0.8), (1.0, 0.1)],
        push: 4600.0 + 2400.0 * rough,
        breath: 0.16 + 0.16 * rough,
        rough,
        gain,
        ..CALL
    });
}

/// The clucking of a pleased ermine: short round notes, lips almost closed.
fn chuckle(t: &mut Take, at: f32, notes: &[f32], gap: f32, gain: f32) {
    for (i, pitch) in notes.iter().enumerate() {
        let p = t.vary(*pitch, 0.03);
        t.call(Call {
            at: at + gap * i as f32,
            length: gap * 0.72,
            throat: &ERMINE,
            pitch: &[(0.0, p * 0.78), (0.4, p * 1.18), (1.0, p * 0.7)],
            mouth: &[(0.0, 0.0), (0.4, 0.55), (1.0, 0.0)],
            swell: &[(0.0, 0.0), (0.15, 1.0), (0.5, 0.7), (1.0, 0.0)],
            push: 3400.0,
            breath: 0.14,
            rough: 0.18,
            gain,
            ..CALL
        });
    }
}

/// A rolled purr that rises.
fn trill(t: &mut Take, at: f32, length: f32, from: f32, to: f32, gain: f32) {
    t.call(Call {
        at,
        length,
        throat: &ERMINE,
        pitch: &[(0.0, from), (1.0, to)],
        mouth: &[(0.0, 0.1), (0.7, 0.6), (1.0, 0.9)],
        swell: &[(0.0, 0.0), (0.2, 0.7), (0.85, 1.0), (1.0, 0.0)],
        push: 4400.0,
        breath: 0.14,
        trill: (24.0, 0.10, 0.75),
        gain,
        ..CALL
    });
}

/// The tail through the air: a dry flick on top of the brush, tuned like a whistle.
fn tail(t: &mut Take, length: f32, top: f32, weight: f32) {
    brush(t, 0.0, length, [top * 0.3, top, top * 0.42], weight, 0.9);
    let f = t.vary(top * 1.25, 0.06);
    t.air(Air { path: [f * 0.45, f, f * 0.6], q: 7.0, length, rise: 0.45, fall: 2.4, gain: 0.8, ..AIR });
}

/// Paper that tears along its grain.
fn tear(t: &mut Take, at: f32, length: f32, gain: f32) {
    t.air(Air {
        at,
        path: [1500.0, 2700.0, 4300.0],
        q: 1.1,
        length,
        rise: 0.1,
        fall: 0.9,
        gain: gain * 0.8,
        grain: (0.95, 240.0),
        ..AIR
    });
    t.crackle(at, length, (length * 260.0) as usize, (1700.0, 7600.0), gain * 0.8);
}

/// Five notes to the octave, as a thumb drawn across a zither.
fn glide(t: &mut Take, at: f32, notes: usize, gap: f32, gain: f32) {
    const SCALE: [f32; 5] = [1.0, 1.189, 1.335, 1.498, 1.782];
    for i in 0..notes {
        let pitch = D4 * SCALE[i % 5] * 2f32.powi((i / 5) as i32);
        let level = gain * (0.45 + 0.55 * i as f32 / notes as f32);
        t.pluck(at + gap * i as f32, pitch, 0.9, 0.9, level);
    }
}

pub(crate) fn render(sound: Sound, take: usize, rate: f32) -> Option<Clip> {
    let n = take as f32;
    let make = |seconds: f32| Take::new(rate, seconds, (sound as u64 + 1) << 16 | take as u64);
    let clip = match sound {
        // ---------------------------------------------------------------- voice
        Sound::ScribeEffort => {
            let mut t = make(0.2);
            let (length, notes) = [
                (0.105, [640.0, 1080.0, 820.0]),
                (0.085, [760.0, 1220.0, 1010.0]),
                (0.125, [580.0, 960.0, 640.0]),
                (0.095, [700.0, 1100.0, 1190.0]),
                (0.115, [620.0, 900.0, 720.0]),
            ][take % 5];
            yip(&mut t, 0.0, length, notes, 0.12, 1.0);
            t.finish(-24.0)
        }
        Sound::ScribeShout => {
            let mut t = make(0.5);
            let (length, notes) = [
                (0.24, [620.0, 1380.0, 860.0]),
                (0.20, [700.0, 1540.0, 1180.0]),
                (0.28, [560.0, 1240.0, 700.0]),
                (0.23, [820.0, 1460.0, 760.0]),
            ][take % 4];
            // A short catch before the cry.
            yip(&mut t, 0.0, 0.045, [notes[0] * 0.8, notes[0], notes[0]], 0.1, 0.4);
            yip(&mut t, 0.04, length, notes, 0.34, 1.0);
            t.finish(-19.0)
        }
        Sound::ScribeHurt => {
            let mut t = make(0.35);
            let (length, notes) = [
                (0.15, [1420.0, 1300.0, 700.0]),
                (0.13, [1180.0, 1360.0, 820.0]),
                (0.18, [1560.0, 1260.0, 560.0]),
                (0.14, [1050.0, 1240.0, 640.0]),
                (0.16, [1340.0, 1480.0, 780.0]),
            ][take % 5];
            yip(&mut t, 0.0, length, notes, 0.42, 1.0);
            t.finish(-20.5)
        }
        Sound::ScribeCry => {
            let mut t = make(0.9);
            let k = [1.0, 0.92, 1.07][take % 3];
            t.call(Call {
                length: 0.58 + 0.05 * n,
                throat: &ERMINE,
                pitch: &[(0.0, 760.0 * k), (0.14, 1420.0 * k), (0.5, 1240.0 * k), (1.0, 480.0 * k)],
                mouth: &[(0.0, 0.1), (0.12, 1.0), (0.7, 0.9), (1.0, 0.2)],
                push: 6400.0,
                breath: 0.24,
                rough: 0.55,
                trill: (13.0, 0.035, 0.2),
                ..CALL
            });
            t.finish(-17.0)
        }
        Sound::ScribeFall => {
            let mut t = make(1.7);
            let k = [1.0, 0.93][take % 2];
            t.call(Call {
                length: 1.35,
                throat: &ERMINE,
                pitch: &[(0.0, 880.0 * k), (0.1, 1500.0 * k), (0.4, 1210.0 * k), (1.0, 360.0 * k)],
                mouth: &[(0.0, 0.2), (0.1, 1.0), (0.8, 0.7), (1.0, 0.2)],
                swell: &[(0.0, 0.0), (0.05, 1.0), (0.4, 0.75), (1.0, 0.0)],
                push: 6000.0,
                breath: 0.24,
                rough: 0.45,
                trill: (7.5, 0.03, 0.15),
                ..CALL
            });
            t.finish(-17.0)
        }
        Sound::ScribeTaunt => {
            // Three strokes in the air while she chuckles, then the head goes up.
            let mut t = make(2.4);
            for (at, pitch) in [(0.40, D5), (0.62, F5), (0.84, A5)] {
                brush(&mut t, at, 0.18, [700.0, 2300.0, 900.0], 0.3, 0.5);
                t.pluck(at + 0.07, pitch, 0.7, 0.9, 0.35);
            }
            chuckle(&mut t, 0.36, &[430.0, 470.0, 440.0, 500.0, 560.0], 0.115, 0.8);
            trill(&mut t, 1.0, 0.2, 620.0, 900.0, 0.8);
            yip(&mut t, 1.19, 0.16, [900.0, 1420.0, 1240.0], 0.1, 1.1);
            t.finish(-19.0)
        }
        Sound::ScribeDaze => {
            let mut t = make(1.5);
            chuckle(&mut t, 0.0, &[420.0, 360.0, 430.0, 350.0, 330.0], 0.23, 0.8);
            t.finish(-24.0)
        }
        // ---------------------------------------------------------------- body
        Sound::ScribeStep => {
            // Pads, then claws.
            let mut t = make(0.12);
            let k = 1.0 + 0.05 * n;
            t.air(Air { band: Band::Low, path: [900.0 * k, 600.0 * k, 320.0], length: 0.022, gain: 1.0, ..AIR });
            wood(&mut t, 0.004, 1650.0 * k, 0.16);
            t.air(Air { at: 0.006, path: [4300.0 * k; 3], q: 1.5, length: 0.012, gain: 0.35, ..AIR });
            t.finish(-36.0)
        }
        Sound::ScribeJump => {
            let mut t = make(0.35);
            slap(&mut t, 0.0, 1500.0, 0.25);
            tail(&mut t, 0.15 + 0.008 * n, 3300.0, 0.05);
            t.finish(-26.0)
        }
        Sound::ScribeAirJump => {
            // She pushes on a drop of ink.
            let mut t = make(0.5);
            t.tone(Tone {
                at: 0.0,
                from: 340.0 + 15.0 * n,
                to: 1050.0,
                glide: 0.05,
                attack: 0.004,
                decay: 0.05,
                gain: 0.5,
            });
            splat(&mut t, 0.0, 0.3, 0.6);
            t.air(Air {
                at: 0.02,
                path: [1100.0, 3600.0, 2400.0],
                q: 1.4,
                length: 0.16,
                rise: 0.35,
                gain: 0.8,
                grain: (0.5, 130.0),
                ..AIR
            });
            t.finish(-23.5)
        }
        Sound::ScribeLand => {
            let mut t = make(0.25);
            for (at, gain) in [(0.0, 1.0), (0.021, 0.7)] {
                t.air(Air { at, band: Band::Low, path: [1100.0, 650.0, 300.0], length: 0.035, gain, ..AIR });
            }
            t.crackle(0.0, 0.07, 9 + take, (1800.0, 5600.0), 0.3);
            t.finish(-28.0)
        }
        Sound::ScribeLandHard => {
            let mut t = make(0.4);
            taiko(&mut t, 0.0, 165.0 + 6.0 * n, 0.035, 0.1, 0.6);
            slap(&mut t, 0.0, 1100.0, 0.8);
            t.bubbles(0.02, 0.12, 6, (700.0, 2200.0), 0.2);
            t.finish(-22.5)
        }
        Sound::ScribeDash => {
            // Three paws and a sleeve.
            let mut t = make(0.25);
            for i in 0..3 {
                let at = 0.03 * i as f32;
                t.air(Air { at, band: Band::Low, path: [1300.0, 800.0, 400.0], length: 0.02, gain: 0.8, ..AIR });
                t.air(Air { at, path: [4600.0; 3], q: 1.5, length: 0.01, gain: 0.3, ..AIR });
            }
            t.air(Air {
                path: [1500.0, 3100.0, 1700.0],
                q: 0.9,
                length: 0.15 + 0.008 * n,
                rise: 0.3,
                gain: 0.5,
                grain: (0.6, 150.0),
                ..AIR
            });
            t.finish(-29.0)
        }
        Sound::ScribeSkid => {
            let mut t = make(0.35);
            let f = 3000.0 * (1.0 + 0.05 * n);
            t.air(Air {
                path: [f, f * 0.85, f * 0.6],
                q: 2.2,
                length: 0.22,
                rise: 0.06,
                fall: 1.4,
                grain: (0.9, 260.0),
                ..AIR
            });
            t.crackle(0.0, 0.18, 16, (2200.0, 6000.0), 0.3);
            t.finish(-29.0)
        }
        Sound::ScribeDodge => {
            let mut t = make(0.4);
            let f = 2300.0 * (1.0 + 0.05 * n);
            t.air(Air {
                path: [f * 0.5, f * 1.5, f * 0.7],
                q: 1.1,
                length: 0.22,
                rise: 0.3,
                fall: 2.0,
                grain: (0.35, 60.0),
                ..AIR
            });
            t.aside(|t| t.air(Air { path: [f, f * 2.2, f], q: 0.8, length: 0.24, rise: 0.35, gain: 0.5, ..AIR }));
            t.finish(-25.0)
        }
        // ---------------------------------------------------------------- arms
        Sound::ScribePaw => {
            let mut t = make(0.25);
            t.air(Air {
                path: [900.0, 2700.0, 1300.0],
                q: 1.0,
                length: 0.115 + 0.006 * n,
                rise: 0.45,
                gain: 0.9,
                grain: (0.4, 140.0),
                ..AIR
            });
            t.finish(-27.0)
        }
        Sound::ScribeSwishLight => {
            let mut t = make(0.25);
            tail(&mut t, 0.13 + 0.006 * n, 3300.0, 0.05);
            t.finish(-24.5)
        }
        Sound::ScribeSwish => {
            let mut t = make(0.4);
            tail(&mut t, 0.19 + 0.008 * n, 2800.0, 0.25);
            t.finish(-22.0)
        }
        Sound::ScribeSwishHeavy => {
            // Loaded with ink: it spits drops as it turns.
            let mut t = make(0.7);
            let length = 0.28 + 0.012 * n;
            tail(&mut t, length, 2100.0, 0.7);
            t.bubbles(length * 0.45, 0.2, 12, (700.0, 2600.0), 0.14);
            t.finish(-18.5)
        }
        Sound::ScribePat => {
            // A small fist: short, dry, a dab of ink.
            let mut t = make(0.3);
            slap(&mut t, 0.0, 2100.0 + 90.0 * n, 1.0);
            splat(&mut t, 0.002, 0.15, 0.5);
            t.finish(-18.0)
        }
        Sound::ScribeEdge => {
            // The wet stroke first, then the sheet it opened.
            let mut t = make(0.7);
            let top = t.vary(6600.0, 0.1);
            t.air(Air { path: [2300.0, top, 2600.0], q: 0.9, length: 0.1, rise: 0.05, gain: 0.9, ..AIR });
            splat(&mut t, 0.0, 0.45, 0.8);
            tear(&mut t, 0.012, 0.13 + 0.01 * n, 0.55);
            t.ring(
                BLADE,
                Ring {
                    at: 0.002,
                    pitch: D7 * [1.0, 1.122, 0.944, 1.06][take % 4],
                    decay: 0.8,
                    beat: 9.0,
                    bright: 1.0,
                    gain: 0.09,
                },
            );
            t.aside(|t| {
                t.air(Air { path: [3000.0, 7800.0, 3400.0], q: 0.8, length: 0.16, rise: 0.1, gain: 0.5, ..AIR })
            });
            t.finish(-15.0)
        }
        // ---------------------------------------------------------------- moves
        Sound::ScribeStroke => {
            // One stroke of her seal. `Control` raises it with each stroke: D, F, A.
            let mut t = make(1.5);
            brush(&mut t, 0.0, 0.1, [1200.0, 3000.0, 1500.0], 0.0, 0.3);
            t.pluck(0.03, D5, 0.85, 1.0, 0.8);
            glint(&mut t, 0.03, D6, 0.5, 0.12);
            t.finish(-20.0)
        }
        Sound::ScribeSealed => {
            // The last stroke: the octave, and a brush that waits to be used.
            let mut t = make(2.6);
            for (i, pitch) in [D5, A5, D6].into_iter().enumerate() {
                t.pluck(0.03 + 0.03 * i as f32, pitch, 0.95, 1.4, 0.6);
            }
            glint(&mut t, 0.09, D7, 1.6, 0.22);
            bloom(&mut t, 0.09, D5, 0.05);
            t.aside(|t| {
                t.air(Air {
                    band: Band::High,
                    path: [3000.0, 6500.0, 9000.0],
                    length: 0.7,
                    rise: 0.2,
                    gain: 0.2,
                    ..AIR
                })
            });
            t.finish(-16.0)
        }
        Sound::ScribeCharge => {
            // Bristles twisting tighter, and a string pressed harder and harder.
            let mut t = make(1.3);
            t.air(Air {
                path: [600.0, 1500.0, 4200.0],
                q: 2.4,
                length: 1.05,
                rise: 0.88,
                fall: 1.0,
                gain: 0.6,
                grain: (0.7, 42.0),
                ..AIR
            });
            let mut at = 0.0;
            while at < 1.0 {
                t.pluck(at, D4 * 2f32.powf(at * 7.0 / 12.0), 0.5 + 0.4 * at, 0.25, 0.12 + 0.3 * at);
                at += 0.105 - 0.055 * at;
            }
            t.crackle(0.2, 0.85, 30, (1500.0, 5200.0), 0.25);
            t.finish(-22.0)
        }
        Sound::ScribeRelease => {
            let mut t = make(0.6);
            t.pluck(0.0, A4 * (1.0 + 0.003 * n), 1.0, 0.45, 0.8);
            slap(&mut t, 0.0, 2600.0, 0.5);
            tail(&mut t, 0.18, 3000.0, 0.2);
            t.finish(-20.5)
        }
        Sound::ScribeFlick => {
            let mut t = make(0.25);
            slap(&mut t, 0.0, 2900.0 + 120.0 * n, 0.7);
            t.crackle(0.0, 0.05, 12, (2200.0, 7000.0), 0.5);
            t.finish(-22.0)
        }
        Sound::ScribeDart => {
            // A needle of ink: a wet lip, then a thin whistle going away.
            let mut t = make(0.55);
            t.bubbles(0.0, 0.04, 6, (900.0, 2600.0), 0.6);
            let f = 4100.0 * (1.0 + 0.04 * n);
            t.air(Air { path: [f * 0.6, f, f * 0.55], q: 9.0, length: 0.34, rise: 0.08, fall: 2.0, gain: 1.3, ..AIR });
            t.air(Air { path: [2000.0, 5200.0, 2400.0], q: 0.9, length: 0.16, rise: 0.1, gain: 0.7, ..AIR });
            t.finish(-18.5)
        }
        Sound::ScribeSplash => {
            let mut t = make(0.4);
            splat(&mut t, 0.0, 0.3 + 0.1 * n, 0.8);
            t.finish(-22.0)
        }
        Sound::ScribeVanish => {
            // Drawn into the line: the air goes in, and nothing comes out until the cut.
            let mut t = make(0.6);
            splat(&mut t, 0.0, 0.7, 0.7);
            t.air(Air { path: [5200.0, 2600.0, 700.0], q: 1.6, length: 0.26, rise: 0.75, fall: 1.0, gain: 1.0, ..AIR });
            t.aside(|t| {
                t.air(Air {
                    path: [7000.0, 3600.0, 900.0],
                    q: 1.0,
                    length: 0.26,
                    rise: 0.8,
                    fall: 1.0,
                    gain: 0.8,
                    ..AIR
                })
            });
            t.pluck(0.0, A3 * (1.0 + 0.003 * n), 0.4, 0.3, 0.4);
            t.finish(-18.0)
        }
        Sound::ScribeLine => {
            // One stroke, heard after it has passed: the string, the steel, the sheet that falls in two.
            let mut t = make(2.4);
            t.air(Air { band: Band::High, path: [4200.0, 7600.0, 4200.0], length: 0.2, rise: 0.04, gain: 0.8, ..AIR });
            sub(&mut t, 0.0, 190.0, 58.0, 0.07, 0.6);
            crack(&mut t, 0.0, 2600.0, 0.9);
            t.ring(
                BLADE,
                Ring { at: 0.0, pitch: D7 * (1.0 + 0.002 * n), decay: 3.2, beat: 5.0, bright: 1.0, gain: 0.2 },
            );
            for (i, pitch) in [D4, A4, D5, A5].into_iter().enumerate() {
                t.pluck(0.004 * i as f32, pitch, 1.0, 1.1, 0.55);
            }
            tear(&mut t, 0.03, 0.3, 0.4);
            t.aside(|t| tear(t, 0.05, 0.4, 0.35));
            t.finish(-12.5)
        }
        Sound::ScribeFlourish => {
            // Turns that climb, a thumb across the strings under them.
            let mut t = make(1.6);
            for i in 0..5 {
                let x = i as f32;
                let f = 1700.0 * (1.0 + 0.16 * x);
                let turn = Air {
                    at: 0.066 * x,
                    path: [f * 0.5, f * 1.5, f * 0.6],
                    q: 2.2,
                    length: 0.12,
                    rise: 0.4,
                    gain: 0.9,
                    grain: (0.4, 130.0),
                    ..AIR
                };
                t.air(turn);
                let side = if i % 2 == 0 { 0.7 } else { -0.7 };
                t.aside(|t| t.air(Air { gain: side, q: 1.2, ..turn }));
            }
            glide(&mut t, 0.0, 9, 0.036, 0.4);
            t.bubbles(0.0, 0.35, 10, (700.0, 2400.0), 0.15);
            t.finish(-18.0)
        }
        Sound::ScribeSpill => {
            // A full inkwell turned over.
            let mut t = make(0.9);
            for i in 0..3 {
                let at = 0.055 * i as f32;
                let f = 230.0 + 60.0 * i as f32;
                t.tone(Tone { at, from: f, to: f * 2.1, glide: 0.04, attack: 0.006, decay: 0.035, gain: 0.7 });
            }
            splat(&mut t, 0.1, 1.2 + 0.1 * n, 0.9);
            t.bubbles(0.16, 0.45, 18, (380.0, 1700.0), 0.3);
            t.finish(-18.0)
        }
        Sound::ScribeFlurry => {
            // The last page: a storm of strokes and the whole zither.
            let mut t = make(2.4);
            for i in 0..10 {
                let x = i as f32;
                let f = 1500.0 + 260.0 * x;
                let stroke = Air {
                    at: 0.052 * x,
                    path: [f * 0.5, f * 1.6, f * 0.6],
                    q: 1.4,
                    length: 0.13,
                    rise: 0.3,
                    gain: 0.7,
                    grain: (0.5, 170.0),
                    ..AIR
                };
                t.air(stroke);
                let side = if i % 2 == 0 { 0.8 } else { -0.8 };
                t.aside(|t| t.air(Air { gain: side, ..stroke }));
            }
            glide(&mut t, 0.0, 15, 0.036, 0.6);
            tear(&mut t, 0.05, 0.5, 0.35);
            t.finish(-13.0)
        }
        Sound::ScribeStamp => {
            // Signed: the seal comes down on the page, and the page gives way.
            let mut t = make(3.4);
            taiko(&mut t, 0.0, 92.0, 0.2, 0.5, 1.1);
            sub(&mut t, 0.0, 210.0, 42.0, 0.26, 0.8);
            t.drive(1.8);
            wood(&mut t, 0.0, 410.0, 1.3);
            crack(&mut t, 0.0, 1500.0, 2.2);
            tear(&mut t, 0.02, 0.8, 0.7);
            t.aside(|t| tear(t, 0.04, 0.9, 0.7));
            for (i, pitch) in [D4, A4, D5, A5, D6].into_iter().enumerate() {
                t.pluck(0.01 + 0.012 * i as f32, pitch, 1.0, 1.9, 0.9);
            }
            bloom(&mut t, 0.05, D4, 0.14);
            t.finish(-8.5)
        }
        // ---------------------------------------------------------------- menus
        Sound::ScribePick => {
            let mut t = make(1.8);
            chuckle(&mut t, 0.0, &[450.0, 520.0], 0.11, 0.8);
            yip(&mut t, 0.22, 0.19, [820.0, 1360.0, 1220.0], 0.1, 1.0);
            for (at, pitch) in [(0.0, D5), (0.11, F5), (0.24, A5)] {
                t.pluck(at, pitch, 0.85, 1.1, 0.5);
            }
            t.finish(-16.5)
        }
        Sound::ScribeCheer => {
            let mut t = make(2.6);
            for (i, k) in [1.0, 1.12, 1.33].into_iter().enumerate() {
                yip(&mut t, 0.15 * i as f32, 0.12, [720.0 * k, 1080.0 * k, 900.0 * k], 0.1, 0.9);
            }
            trill(&mut t, 0.48, 0.32, 780.0, 1300.0, 0.9);
            yip(&mut t, 0.79, 0.24, [1200.0, 1620.0, 1400.0], 0.15, 1.1);
            glide(&mut t, 0.0, 12, 0.05, 0.5);
            t.pluck(0.79, D6, 0.95, 1.6, 0.8);
            t.finish(-15.5)
        }
        _ => return None,
    };
    Some(clip)
}
