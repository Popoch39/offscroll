//! The stag king: hooves on stone, a heavy mantle, a long blade of steel and gold, and the roar of the rut.
//! The gold sings in the sharp edges, always on the notes of the music.

use crate::effects::*;
use crate::sound::Sound;
use crate::synth::{AIR, Air, BLADE, Band, Clip, Ring, Take};
use crate::throat::{CALL, Call, Throat};

/// A long throat: low, narrow resonances, and a nose that stays in the sound.
const STAG: Throat = Throat {
    closed: [(230.0, 3.5, 1.0), (620.0, 5.0, 0.55), (1180.0, 7.0, 0.3), (2300.0, 8.0, 0.12), (3400.0, 8.0, 0.06)],
    open: [(520.0, 4.0, 1.0), (1040.0, 5.5, 0.95), (1900.0, 7.0, 0.6), (2800.0, 8.0, 0.38), (3900.0, 8.0, 0.2)],
};

/// One call: pitch at the start, at the top and at the end.
fn roar(t: &mut Take, at: f32, length: f32, [low, top, end]: [f32; 3], open: f32, rough: f32, gain: f32) {
    let k = t.vary(1.0, 0.03);
    t.call(Call {
        at,
        length,
        throat: &STAG,
        pitch: &[(0.0, low * k), (0.18, top * k), (0.65, top * 0.9 * k), (1.0, end * k)],
        mouth: &[(0.0, 0.05), (0.22, open), (0.75, open * 0.9), (1.0, 0.1)],
        swell: &[(0.0, 0.0), (0.06, 1.0), (0.65, 0.85), (1.0, 0.0)],
        push: 1100.0 + 2100.0 * open,
        breath: 0.28,
        rough,
        gain,
        ..CALL
    });
}

/// Two hard halves of a hoof on stone.
fn hoof(t: &mut Take, at: f32, weight: f32, gain: f32) {
    let k = t.vary(1.0, 0.06);
    taiko(t, at, 128.0 * k / weight.sqrt(), 0.022 + 0.02 * weight, 0.1, gain * 0.7);
    wood(t, at, 1180.0 * k, gain * 0.6);
    wood(t, at + 0.005, 860.0 * k, gain * 0.5);
}

/// The mantle: heavy wool that follows late.
fn mantle(t: &mut Take, at: f32, length: f32, gain: f32) {
    t.air(Air {
        at,
        band: Band::Low,
        path: [380.0, 1050.0, 420.0],
        length,
        rise: 0.35,
        fall: 1.8,
        gain,
        grain: (0.45, 46.0),
        ..AIR
    });
}

/// The blade through the air: a low edge of wind, and steel that whistles above it.
fn sweep(t: &mut Take, at: f32, length: f32, weight: f32, gain: f32) {
    let path = [520.0, 2500.0 - 900.0 * weight, 640.0].map(|f| t.vary(f, 0.06));
    t.air(Air { at, path, q: 1.3, length, rise: 0.4, fall: 1.7, gain, ..AIR });
    t.air(Air {
        at,
        path: [2600.0, 5600.0 - 1400.0 * weight, 2400.0],
        q: 2.6,
        length: length * 0.85,
        rise: 0.45,
        fall: 1.8,
        gain: gain * 0.35,
        ..AIR
    });
    t.air(Air { at, band: Band::Low, path: [180.0, 620.0, 200.0], length, rise: 0.4, gain: gain * weight, ..AIR });
}

/// Steel that rings short.
fn steel(t: &mut Take, at: f32, pitch: f32, decay: f32, gain: f32) {
    t.ring(BLADE, Ring { at, pitch, decay, beat: 7.0, bright: 1.0, gain });
}

/// An edge through cloth and hide: a bright tear that opens at once and closes over `length`.
fn slice(t: &mut Take, length: f32, gain: f32) {
    let top = t.vary(7600.0, 0.1);
    t.air(Air { path: [3000.0, top, 2600.0], q: 0.8, length, rise: 0.05, gain, ..AIR });
    t.air(Air {
        path: [1200.0, 3400.0, 1300.0],
        q: 1.4,
        length: length * 0.85,
        rise: 0.05,
        gain: gain * 1.1,
        grain: (0.6, 280.0),
        ..AIR
    });
    t.aside(|t| {
        t.air(Air { path: [3200.0, 8400.0, 3400.0], q: 0.8, length: length * 1.5, rise: 0.1, gain: gain * 0.5, ..AIR })
    });
}

/// Stone and roots that give way.
fn quake(t: &mut Take, at: f32, length: f32, gain: f32) {
    t.air(Air {
        at,
        band: Band::Low,
        path: [1500.0, 520.0, 120.0],
        length,
        rise: 0.03,
        fall: 1.8,
        gain,
        grain: (0.85, 42.0),
        ..AIR
    });
    t.crackle(at, length * 0.8, (length * 130.0) as usize, (320.0, 2200.0), gain * 0.7);
}

pub(crate) fn render(sound: Sound, take: usize, rate: f32) -> Option<Clip> {
    let n = take as f32;
    let make = |seconds: f32| Take::new(rate, seconds, (sound as u64 + 1) << 16 | take as u64);
    let clip = match sound {
        // ---------------------------------------------------------------- voice
        Sound::KingEffort => {
            let mut t = make(0.4);
            let (length, notes) = [
                (0.15, [132.0, 168.0, 118.0]),
                (0.13, [146.0, 180.0, 128.0]),
                (0.18, [124.0, 156.0, 104.0]),
                (0.14, [138.0, 160.0, 122.0]),
                (0.16, [128.0, 174.0, 112.0]),
            ][take % 5];
            roar(&mut t, 0.0, length, notes, 0.4, 0.35, 1.0);
            t.finish(-23.0)
        }
        Sound::KingShout => {
            let mut t = make(0.7);
            let (length, notes) = [
                (0.34, [140.0, 226.0, 128.0]),
                (0.29, [156.0, 244.0, 164.0]),
                (0.38, [132.0, 208.0, 112.0]),
                (0.32, [148.0, 236.0, 122.0]),
            ][take % 4];
            roar(&mut t, 0.0, length, notes, 1.0, 0.65, 1.0);
            t.finish(-18.0)
        }
        Sound::KingHurt => {
            let mut t = make(0.5);
            let (length, notes) = [
                (0.20, [216.0, 204.0, 126.0]),
                (0.17, [196.0, 222.0, 142.0]),
                (0.24, [232.0, 206.0, 110.0]),
                (0.18, [188.0, 204.0, 120.0]),
                (0.21, [208.0, 228.0, 134.0]),
            ][take % 5];
            roar(&mut t, 0.0, length, notes, 0.75, 0.5, 1.0);
            t.finish(-20.0)
        }
        Sound::KingCry => {
            let mut t = make(1.2);
            let k = [1.0, 0.93, 1.06][take % 3];
            roar(&mut t, 0.0, 0.8 + 0.05 * n, [176.0 * k, 288.0 * k, 116.0 * k], 1.0, 0.75, 1.0);
            t.finish(-16.5)
        }
        Sound::KingFall => {
            let mut t = make(2.0);
            let k = [1.0, 0.92][take % 2];
            t.call(Call {
                length: 1.6,
                throat: &STAG,
                pitch: &[(0.0, 170.0 * k), (0.12, 304.0 * k), (0.45, 246.0 * k), (1.0, 84.0 * k)],
                mouth: &[(0.0, 0.1), (0.15, 1.0), (0.6, 0.8), (1.0, 0.1)],
                swell: &[(0.0, 0.0), (0.05, 1.0), (0.45, 0.8), (1.0, 0.0)],
                push: 2900.0,
                breath: 0.24,
                rough: 0.55,
                trill: (6.5, 0.03, 0.12),
                ..CALL
            });
            t.finish(-16.5)
        }
        Sound::KingTaunt => {
            // The sword is set down, then the rut call: short coughs that open into the long one.
            let mut t = make(3.6);
            steel(&mut t, 0.1, D5, 0.8, 0.12);
            hoof(&mut t, 0.1, 1.2, 0.5);
            for (i, top) in [170.0, 186.0, 204.0].into_iter().enumerate() {
                roar(&mut t, 0.5 + 0.2 * i as f32, 0.13, [130.0, top, 124.0], 0.6, 0.7, 0.7);
            }
            roar(&mut t, 1.15, 1.1, [140.0, 236.0, 104.0], 1.0, 0.75, 1.1);
            t.finish(-17.0)
        }
        Sound::KingDaze => {
            let mut t = make(1.6);
            roar(&mut t, 0.0, 0.5, [112.0, 138.0, 98.0], 0.2, 0.3, 1.0);
            roar(&mut t, 0.75, 0.55, [104.0, 126.0, 90.0], 0.2, 0.3, 0.8);
            t.finish(-24.0)
        }
        // ---------------------------------------------------------------- body
        Sound::KingStep => {
            let mut t = make(0.25);
            hoof(&mut t, 0.0, 0.9, 0.8);
            mantle(&mut t, 0.01, 0.09, 0.1 + 0.02 * n);
            t.finish(-30.0)
        }
        Sound::KingJump => {
            let mut t = make(0.45);
            hoof(&mut t, 0.0, 1.2, 0.7);
            mantle(&mut t, 0.02, 0.24 + 0.01 * n, 0.9);
            t.finish(-23.5)
        }
        Sound::KingAirJump => {
            let mut t = make(0.55);
            mantle(&mut t, 0.0, 0.28, 1.2);
            slap(&mut t, 0.06, 760.0 + 30.0 * n, 0.5);
            t.finish(-22.5)
        }
        Sound::KingLand => {
            let mut t = make(0.4);
            hoof(&mut t, 0.0, 1.2, 1.0);
            hoof(&mut t, 0.028, 1.1, 0.7);
            mantle(&mut t, 0.02, 0.15 + 0.01 * n, 0.35);
            t.finish(-23.5)
        }
        Sound::KingLandHard => {
            let mut t = make(0.7);
            taiko(&mut t, 0.0, 78.0 + 2.0 * n, 0.09, 0.1, 1.1);
            t.drive(1.4);
            hoof(&mut t, 0.0, 1.5, 0.9);
            hoof(&mut t, 0.026, 1.5, 0.7);
            steel(&mut t, 0.03, 1480.0, 0.35, 0.05);
            mantle(&mut t, 0.03, 0.22, 0.5);
            t.finish(-18.5)
        }
        Sound::KingDash => {
            let mut t = make(0.4);
            hoof(&mut t, 0.0, 1.1, 0.9);
            hoof(&mut t, 0.062, 1.0, 0.6);
            mantle(&mut t, 0.0, 0.2 + 0.01 * n, 0.6);
            t.finish(-25.5)
        }
        Sound::KingSkid => {
            let mut t = make(0.5);
            let f = 1300.0 * (1.0 + 0.05 * n);
            t.air(Air {
                path: [f, f * 0.8, f * 0.45],
                q: 2.0,
                length: 0.3,
                rise: 0.05,
                fall: 1.4,
                grain: (0.9, 120.0),
                ..AIR
            });
            hoof(&mut t, 0.0, 1.0, 0.4);
            t.finish(-25.0)
        }
        Sound::KingDodge => {
            let mut t = make(0.5);
            mantle(&mut t, 0.0, 0.3 + 0.01 * n, 1.1);
            t.air(Air { path: [600.0, 1900.0, 700.0], length: 0.24, rise: 0.3, fall: 2.0, gain: 0.5, ..AIR });
            t.finish(-23.5)
        }
        // ---------------------------------------------------------------- arms
        Sound::KingHeave => {
            let mut t = make(0.45);
            mantle(&mut t, 0.0, 0.22 + 0.01 * n, 1.0);
            brush(&mut t, 0.0, 0.18, [320.0, 1250.0, 420.0], 0.5, 0.5);
            t.finish(-22.5)
        }
        Sound::KingSwingLight => {
            let mut t = make(0.4);
            sweep(&mut t, 0.0, 0.14 + 0.006 * n, 0.2, 1.0);
            t.finish(-23.5)
        }
        Sound::KingSwing => {
            let mut t = make(0.5);
            sweep(&mut t, 0.0, 0.19 + 0.008 * n, 0.4, 1.0);
            steel(&mut t, 0.03, D7, 0.7, 0.05);
            t.finish(-19.5)
        }
        Sound::KingSwingHeavy => {
            // The pieces part, and the gold between them hums.
            let mut t = make(0.9);
            sweep(&mut t, 0.0, 0.27 + 0.01 * n, 0.7, 1.0);
            steel(&mut t, 0.04, D6, 1.2, 0.09);
            glint(&mut t, 0.05, D6, 0.5, 0.07);
            glint(&mut t, 0.08, A6, 0.4, 0.04);
            t.finish(-16.5)
        }
        Sound::KingBlow => {
            // Antlers: bone on bone.
            let mut t = make(0.45);
            taiko(&mut t, 0.0, 112.0 + 5.0 * n, 0.06, 0.2, 0.9);
            t.drive(1.6);
            wood(&mut t, 0.0, 900.0 + 50.0 * n, 1.0);
            wood(&mut t, 0.012, 1240.0 + 60.0 * n, 0.6);
            crack(&mut t, 0.0, 1500.0, 1.4);
            crack(&mut t, 0.008, 2600.0, 0.9);
            t.finish(-14.0)
        }
        Sound::KingEdge => {
            // All cut: the body of the hit already brings the weight.
            let mut t = make(0.8);
            slice(&mut t, 0.1, 1.0);
            steel(&mut t, 0.002, D7 * [1.0, 0.749, 0.891, 1.122][take % 4], 1.0, 0.2);
            t.finish(-14.0)
        }
        Sound::KingCleave => {
            // The same edge going all the way through: it bites, tears, and the whole blade rings.
            let mut t = make(1.3);
            sub(&mut t, 0.0, 170.0, 70.0, 0.05, 0.08);
            t.drive(1.5);
            crack(&mut t, 0.0, 2300.0, 1.2);
            slice(&mut t, 0.17, 1.5);
            t.crackle(0.02, 0.16, 30, (1100.0, 5200.0), 0.7);
            let pitch = D6 * [1.0, 0.749, 0.891, 1.122][take % 4];
            steel(&mut t, 0.002, pitch, 1.8, 0.3);
            steel(&mut t, 0.012, pitch * 2.0, 1.4, 0.2);
            t.finish(-11.5)
        }
        // ---------------------------------------------------------------- moves
        Sound::KingCharge => {
            // The gold heats: a fifth that swells out of the steel.
            let mut t = make(1.4);
            for (pitch, gain) in [(D3, 2.4), (A3, 2.0), (D4, 1.4), (A4, 0.7)] {
                t.air(Air { path: [pitch; 3], q: 40.0, length: 1.15, rise: 0.85, fall: 1.0, gain, ..AIR });
            }
            t.air(Air {
                path: [1800.0, 2600.0, 4200.0],
                q: 1.6,
                length: 1.15,
                rise: 0.9,
                gain: 0.25,
                grain: (0.7, 24.0),
                ..AIR
            });
            t.finish(-20.5)
        }
        Sound::KingRelease => {
            let mut t = make(0.6);
            steel(&mut t, 0.0, D6 * (1.0 + 0.003 * n), 0.7, 0.25);
            sweep(&mut t, 0.0, 0.14, 0.4, 0.6);
            t.finish(-20.0)
        }
        Sound::KingBellow => {
            // The roar of the rut, and the ground that hums under it.
            let mut t = make(1.8);
            roar(&mut t, 0.0, 0.62, [150.0, 212.0 + 6.0 * n, 96.0], 1.0, 0.9, 1.0);
            roar(&mut t, 0.012, 0.58, [101.0, 142.0 + 4.0 * n, 66.0], 0.9, 0.9, 0.7);
            sub(&mut t, 0.0, 110.0, 52.0, 0.2, 0.22);
            t.drive(1.7);
            t.aside(|t| {
                t.air(Air {
                    path: [500.0, 1500.0, 420.0],
                    length: 0.7,
                    rise: 0.1,
                    fall: 1.8,
                    gain: 0.7,
                    grain: (0.5, 34.0),
                    ..AIR
                })
            });
            t.finish(-12.5)
        }
        Sound::KingScrape => {
            // A hoof that rakes the ground, twice.
            let mut t = make(0.5);
            for (at, gain) in [(0.0, 0.7), (0.11, 1.0)] {
                t.air(Air {
                    at,
                    path: [1500.0 + 60.0 * n, 1000.0, 600.0],
                    q: 1.6,
                    length: 0.09,
                    rise: 0.2,
                    gain,
                    grain: (0.9, 130.0),
                    ..AIR
                });
            }
            roar(&mut t, 0.08, 0.14, [118.0, 134.0, 104.0], 0.2, 0.6, 0.5);
            t.finish(-22.0)
        }
        Sound::KingGallop => {
            let mut t = make(0.9);
            for (i, at) in [0.0, 0.055, 0.14, 0.195, 0.28].into_iter().enumerate() {
                hoof(&mut t, at, 1.4, 1.0 - 0.13 * i as f32);
            }
            mantle(&mut t, 0.0, 0.4 + 0.01 * n, 1.0);
            roar(&mut t, 0.0, 0.26, [138.0, 206.0, 130.0], 0.8, 0.6, 0.7);
            t.finish(-17.0)
        }
        Sound::KingRise => {
            // Up like a shoot through the ground: the sweep climbs instead of falling back.
            let mut t = make(1.0);
            quake(&mut t, 0.0, 0.18, 0.5);
            t.air(Air { path: [420.0, 1700.0, 3600.0], q: 1.2, length: 0.36, rise: 0.4, fall: 1.4, gain: 1.0, ..AIR });
            mantle(&mut t, 0.02, 0.36, 0.7);
            glint(&mut t, 0.1, D5 * (1.0 + 0.002 * n), 0.5, 0.1);
            glint(&mut t, 0.16, A5, 0.5, 0.08);
            t.finish(-17.0)
        }
        Sound::KingRoots => {
            // The blade enters the ground, and the roots leave it.
            let mut t = make(1.6);
            taiko(&mut t, 0.0, 66.0 + 2.0 * n, 0.15, 0.3, 1.2);
            sub(&mut t, 0.0, 150.0, 50.0, 0.13, 0.35);
            t.drive(1.7);
            crack(&mut t, 0.0, 1300.0, 2.0);
            quake(&mut t, 0.01, 0.5, 0.9);
            steel(&mut t, 0.0, A5, 0.9, 0.14);
            t.finish(-14.0)
        }
        Sound::KingSlam => {
            let mut t = make(0.7);
            taiko(&mut t, 0.0, 84.0 + 3.0 * n, 0.1, 0.3, 1.1);
            t.drive(1.6);
            crack(&mut t, 0.0, 1100.0, 1.0);
            hoof(&mut t, 0.0, 1.6, 0.8);
            t.finish(-16.0)
        }
        Sound::KingBroken => {
            // The day it broke: the sword comes apart, and every piece finds its note.
            let mut t = make(5.0);
            taiko(&mut t, 0.0, 54.0, 0.32, 0.6, 1.0);
            sub(&mut t, 0.0, 190.0, 34.0, 0.45, 0.8);
            blast(&mut t, 0.8, 0.9);
            t.drive(1.6);
            crack(&mut t, 0.0, 1200.0, 1.5);
            for (i, pitch) in [D4, A4, D5, F5, A5, D6].into_iter().enumerate() {
                steel(&mut t, 0.02 + 0.07 * i as f32, pitch, 2.2, 0.16);
            }
            shards(&mut t, 0.02, 0.9, 16, (1400.0, 5200.0), 0.05);
            t.finish(-8.5)
        }
        // ---------------------------------------------------------------- menus
        Sound::KingPick => {
            let mut t = make(3.0);
            hoof(&mut t, 0.0, 1.4, 0.8);
            steel(&mut t, 0.04, D5, 1.6, 0.2);
            glint(&mut t, 0.1, A5, 1.0, 0.1);
            roar(&mut t, 0.16, 0.5, [136.0, 214.0, 118.0], 0.95, 0.6, 1.0);
            t.finish(-15.5)
        }
        Sound::KingCheer => {
            let mut t = make(4.5);
            sweep(&mut t, 0.1, 0.5, 0.8, 0.7);
            taiko(&mut t, 0.72, 74.0, 0.18, 0.4, 1.0);
            steel(&mut t, 0.72, D5, 1.8, 0.2);
            glint(&mut t, 0.78, D6, 1.4, 0.1);
            roar(&mut t, 0.95, 1.15, [146.0, 244.0, 108.0], 1.0, 0.75, 1.1);
            t.finish(-13.0)
        }
        _ => return None,
    };
    Some(clip)
}
