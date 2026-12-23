//! The buffalo ferrywoman: hooves on planks, straw, wet rope, deep water, bronze, and a chest like a drum.

use crate::effects::*;
use crate::sound::Sound;
use crate::synth::{AIR, Air, Band, Clip, Take, Tone};
use crate::throat::{CALL, Call, Throat};

const BUFFALO: Throat = Throat {
    closed: [(190.0, 3.0, 1.0), (480.0, 5.0, 0.5), (1050.0, 7.0, 0.22), (2100.0, 8.0, 0.1), (3100.0, 8.0, 0.05)],
    open: [(430.0, 3.5, 1.0), (880.0, 5.0, 0.9), (1650.0, 7.0, 0.5), (2550.0, 8.0, 0.32), (3500.0, 8.0, 0.18)],
};

/// One cry from the chest: pitch at the start, at the top and at the end.
fn bellow(t: &mut Take, at: f32, length: f32, [low, top, end]: [f32; 3], open: f32, rough: f32, gain: f32) {
    let k = t.vary(1.0, 0.03);
    t.call(Call {
        at,
        length,
        throat: &BUFFALO,
        pitch: &[(0.0, low * k), (0.25, top * k), (0.6, top * 0.95 * k), (1.0, end * k)],
        mouth: &[(0.0, 0.0), (0.3, open), (0.7, open * 0.85), (1.0, 0.05)],
        swell: &[(0.0, 0.0), (0.07, 1.0), (0.6, 0.85), (1.0, 0.0)],
        push: 900.0 + 1900.0 * open,
        breath: 0.22,
        rough,
        gain,
        ..CALL
    });
}

/// Air blown through wide nostrils that flap.
fn snort(t: &mut Take, at: f32, length: f32, gain: f32) {
    let k = t.vary(1.0, 0.08);
    t.air(Air {
        at,
        path: [700.0 * k, 1250.0 * k, 520.0 * k],
        q: 1.3,
        length,
        rise: 0.12,
        fall: 1.6,
        gain,
        grain: (0.75, 58.0),
        ..AIR
    });
    t.air(Air {
        at,
        path: [2400.0, 3300.0, 1800.0],
        q: 0.9,
        length: length * 0.8,
        rise: 0.1,
        fall: 2.0,
        gain: gain * 0.45,
        grain: (0.6, 58.0),
        ..AIR
    });
    t.air(Air {
        at,
        band: Band::Low,
        path: [300.0, 220.0, 130.0],
        length,
        rise: 0.1,
        gain: gain * 0.9,
        grain: (0.8, 34.0),
        ..AIR
    });
}

/// Horn on planks, and the plank answers.
fn hoof(t: &mut Take, at: f32, weight: f32, gain: f32) {
    let k = t.vary(1.0, 0.06);
    taiko(t, at, 98.0 * k / weight.sqrt(), 0.03 + 0.03 * weight, 0.08, gain * 0.9);
    wood(t, at, 520.0 * k, gain * 0.7);
    wood(t, at + 0.007, 340.0 * k, gain * 0.6);
    t.air(Air { at, path: [1900.0, 1300.0, 800.0], length: 0.014, gain: gain * 0.5, ..AIR });
}

/// The straw cape.
fn straw(t: &mut Take, at: f32, length: f32, gain: f32) {
    t.air(Air {
        at,
        path: [1500.0, 2700.0, 1700.0],
        q: 0.8,
        length,
        rise: 0.3,
        gain: gain * 0.6,
        grain: (0.9, 75.0),
        ..AIR
    });
    t.crackle(at, length, (length * 170.0) as usize, (1300.0, 5000.0), gain * 0.6);
}

/// Wet rope under load: it sticks and slips, at a rate that goes from one speed to the other.
fn creak(t: &mut Take, at: f32, length: f32, (from, to): (f32, f32), pitch: f32, gain: f32) {
    let mut x = 0.0;
    while x < 1.0 {
        let slip = t.vary(pitch * (0.9 + 0.25 * x), 0.05);
        let level = gain * (0.55 + 0.45 * t.unit()) * (std::f32::consts::PI * x).sin().sqrt();
        t.strike(
            at + length * x,
            slip,
            &[(1.0, 1.0, 0.011), (2.13, 0.7, 0.008), (3.4, 0.5, 0.006), (5.2, 0.3, 0.004)],
            1.0,
            0.01,
            level,
        );
        let speed = from * (to / from).powf(x);
        x += t.vary(1.0 / (speed * length), 0.18);
    }
}

/// The bell carried through the air on its rope: a low breath.
fn whirl(t: &mut Take, at: f32, length: f32, weight: f32, gain: f32) {
    brush(t, at, length, [230.0, 1150.0, 300.0], weight, gain * 0.8);
}

/// A river let in at once.
fn flood(t: &mut Take, at: f32, length: f32, gain: f32) {
    t.air(Air {
        at,
        band: Band::Low,
        path: [3200.0, 1300.0, 320.0],
        length,
        rise: 0.06,
        fall: 1.6,
        gain,
        grain: (0.45, 38.0),
        ..AIR
    });
    t.air(Air {
        at,
        path: [2400.0, 3400.0, 1500.0],
        q: 0.7,
        length: length * 0.7,
        rise: 0.12,
        fall: 1.8,
        gain: gain * 0.4,
        grain: (0.6, 90.0),
        ..AIR
    });
    t.bubbles(at + 0.02, length * 0.8, (length * 110.0) as usize, (380.0, 2600.0), gain * 0.15);
}

/// Bronze set down hard on wood: it knocks and barely rings.
fn clonk(t: &mut Take, at: f32, gain: f32) {
    let k = t.vary(1.0, 0.02);
    t.strike(
        at,
        D4 * k,
        &[
            (1.0, 0.8, 0.09),
            (2.0, 1.0, 0.07),
            (3.0, 0.7, 0.055),
            (4.17, 0.6, 0.04),
            (5.43, 0.6, 0.03),
            (8.21, 0.4, 0.02),
        ],
        1.0,
        0.004,
        gain * 0.6,
    );
    wood(t, at, 300.0, gain * 0.6);
}

pub(crate) fn render(sound: Sound, take: usize, rate: f32) -> Option<Clip> {
    let n = take as f32;
    let make = |seconds: f32| Take::new(rate, seconds, (sound as u64 + 1) << 16 | take as u64);
    let clip = match sound {
        // ---------------------------------------------------------------- voice
        Sound::FerryEffort => {
            let mut t = make(0.4);
            let (length, notes) = [
                (0.17, [98.0, 124.0, 84.0]),
                (0.14, [110.0, 138.0, 98.0]),
                (0.20, [90.0, 112.0, 74.0]),
                (0.15, [104.0, 118.0, 92.0]),
                (0.18, [94.0, 132.0, 80.0]),
            ][take % 5];
            bellow(&mut t, 0.0, length, notes, 0.42, 0.3, 1.0);
            snort(&mut t, length * 0.75, 0.13, 0.35);
            t.finish(-23.0)
        }
        Sound::FerryShout => {
            let mut t = make(0.7);
            let (length, notes) = [
                (0.36, [112.0, 176.0, 104.0]),
                (0.31, [126.0, 192.0, 132.0]),
                (0.41, [104.0, 160.0, 88.0]),
                (0.34, [118.0, 184.0, 96.0]),
            ][take % 4];
            bellow(&mut t, 0.0, length, notes, 1.0, 0.5, 1.0);
            t.air(Air {
                path: [600.0, 1500.0, 800.0],
                q: 1.0,
                length: length * 1.1,
                rise: 0.2,
                gain: 0.12,
                grain: (0.5, 60.0),
                ..AIR
            });
            t.finish(-18.0)
        }
        Sound::FerryHurt => {
            let mut t = make(0.5);
            let (length, notes) = [
                (0.22, [168.0, 158.0, 96.0]),
                (0.19, [150.0, 172.0, 110.0]),
                (0.26, [182.0, 160.0, 84.0]),
                (0.20, [142.0, 156.0, 92.0]),
                (0.23, [160.0, 178.0, 102.0]),
            ][take % 5];
            bellow(&mut t, 0.0, length, notes, 0.72, 0.45, 1.0);
            snort(&mut t, 0.0, 0.1, 0.3);
            t.finish(-20.0)
        }
        Sound::FerryCry => {
            let mut t = make(1.2);
            let k = [1.0, 0.92, 1.07][take % 3];
            bellow(&mut t, 0.0, 0.85 + 0.05 * n, [140.0 * k, 226.0 * k, 92.0 * k], 1.0, 0.7, 1.0);
            t.finish(-16.5)
        }
        Sound::FerryFall => {
            // A low that turns into a call across the water.
            let mut t = make(2.0);
            let k = [1.0, 0.92][take % 2];
            t.call(Call {
                length: 1.7,
                throat: &BUFFALO,
                pitch: &[(0.0, 130.0 * k), (0.12, 236.0 * k), (0.45, 190.0 * k), (1.0, 66.0 * k)],
                mouth: &[(0.0, 0.1), (0.15, 1.0), (0.6, 0.8), (1.0, 0.1)],
                swell: &[(0.0, 0.0), (0.05, 1.0), (0.45, 0.8), (1.0, 0.0)],
                push: 2700.0,
                breath: 0.2,
                rough: 0.5,
                trill: (5.5, 0.025, 0.1),
                ..CALL
            });
            t.finish(-16.5)
        }
        Sound::FerryTaunt => {
            // Two roars, and the bell shaken at each, held so it only knocks.
            let mut t = make(3.6);
            snort(&mut t, 0.12, 0.24, 0.5);
            straw(&mut t, 0.3, 0.3, 0.2);
            bellow(&mut t, 0.74, 0.34, [116.0, 172.0, 112.0], 1.0, 0.5, 1.0);
            bellow(&mut t, 1.21, 0.5, [122.0, 196.0, 92.0], 1.0, 0.6, 1.1);
            clonk(&mut t, 0.76, 0.4);
            clonk(&mut t, 1.23, 0.5);
            t.finish(-17.0)
        }
        Sound::FerryDaze => {
            let mut t = make(1.6);
            bellow(&mut t, 0.0, 0.55, [84.0, 108.0, 78.0], 0.2, 0.25, 1.0);
            snort(&mut t, 0.5, 0.2, 0.3);
            bellow(&mut t, 0.8, 0.6, [80.0, 98.0, 70.0], 0.2, 0.25, 0.8);
            t.finish(-24.0)
        }
        // ---------------------------------------------------------------- body
        Sound::FerryStep => {
            let mut t = make(0.3);
            hoof(&mut t, 0.0, 1.0, 0.8);
            straw(&mut t, 0.015, 0.1, 0.12 + 0.02 * n);
            t.finish(-29.0)
        }
        Sound::FerryJump => {
            let mut t = make(0.5);
            hoof(&mut t, 0.0, 1.5, 0.8);
            straw(&mut t, 0.02, 0.24, 0.45);
            t.air(Air {
                band: Band::Low,
                path: [260.0, 620.0, 380.0],
                length: 0.24 + 0.01 * n,
                rise: 0.4,
                gain: 0.8,
                ..AIR
            });
            t.finish(-23.0)
        }
        Sound::FerryAirJump => {
            // The cape beats the air once, like a sail.
            let mut t = make(0.6);
            t.air(Air {
                band: Band::Low,
                path: [240.0, 900.0, 300.0],
                length: 0.26,
                rise: 0.3,
                gain: 1.2,
                grain: (0.3, 40.0),
                ..AIR
            });
            slap(&mut t, 0.07, 620.0 + 30.0 * n, 0.6);
            straw(&mut t, 0.03, 0.26, 0.6);
            t.finish(-22.0)
        }
        Sound::FerryLand => {
            let mut t = make(0.4);
            hoof(&mut t, 0.0, 1.4, 1.0);
            hoof(&mut t, 0.034, 1.2, 0.7);
            straw(&mut t, 0.02, 0.14, 0.3 + 0.03 * n);
            t.finish(-23.0)
        }
        Sound::FerryLandHard => {
            // The whole raft takes it, and what is on it rattles.
            let mut t = make(0.8);
            taiko(&mut t, 0.0, 66.0 + 2.0 * n, 0.11, 0.1, 1.2);
            t.drive(1.5);
            hoof(&mut t, 0.0, 1.6, 0.9);
            hoof(&mut t, 0.03, 1.6, 0.7);
            for i in 0..4 {
                let (at, pitch) = (0.06 + 0.035 * i as f32, t.vary(620.0, 0.3));
                wood(&mut t, at, pitch, 0.3 - 0.05 * i as f32);
            }
            straw(&mut t, 0.02, 0.22, 0.4);
            t.finish(-18.0)
        }
        Sound::FerryDash => {
            let mut t = make(0.4);
            hoof(&mut t, 0.0, 1.2, 0.9);
            hoof(&mut t, 0.075, 1.0, 0.6);
            straw(&mut t, 0.0, 0.2 + 0.01 * n, 0.4);
            t.finish(-25.5)
        }
        Sound::FerrySkid => {
            // Hooves that plough the planks.
            let mut t = make(0.6);
            let f = 760.0 * (1.0 + 0.05 * n);
            t.air(Air {
                path: [f, f * 0.8, f * 0.5],
                q: 2.4,
                length: 0.36,
                rise: 0.06,
                fall: 1.3,
                grain: (0.9, 95.0),
                ..AIR
            });
            creak(&mut t, 0.02, 0.28, (70.0, 32.0), 520.0, 0.35);
            straw(&mut t, 0.0, 0.25, 0.25);
            t.finish(-24.5)
        }
        Sound::FerryDodge => {
            let mut t = make(0.5);
            t.air(Air {
                path: [420.0, 1300.0, 480.0],
                q: 0.9,
                length: 0.28 + 0.01 * n,
                rise: 0.3,
                fall: 2.0,
                gain: 0.9,
                ..AIR
            });
            straw(&mut t, 0.02, 0.26, 0.6);
            t.finish(-23.5)
        }
        // ---------------------------------------------------------------- arms
        Sound::FerryHeave => {
            // Shoulders, horns and hooves: a mass of straw that moves.
            let mut t = make(0.45);
            brush(&mut t, 0.0, 0.2 + 0.01 * n, [260.0, 1000.0, 340.0], 0.6, 0.9);
            straw(&mut t, 0.03, 0.18, 0.4);
            t.finish(-22.5)
        }
        Sound::FerrySwingLight => {
            let mut t = make(0.5);
            whirl(&mut t, 0.0, 0.17 + 0.008 * n, 0.4, 0.9);
            t.finish(-23.5)
        }
        Sound::FerrySwing => {
            let mut t = make(0.7);
            whirl(&mut t, 0.0, 0.23 + 0.01 * n, 0.7, 1.0);
            creak(&mut t, 0.0, 0.12, (60.0, 110.0), 460.0, 0.16);
            t.finish(-20.5)
        }
        Sound::FerrySwingHeavy => {
            let mut t = make(0.9);
            creak(&mut t, 0.0, 0.17, (45.0, 130.0), 400.0, 0.3);
            whirl(&mut t, 0.0, 0.3 + 0.012 * n, 1.0, 1.0);
            t.finish(-17.5)
        }
        Sound::FerryBlow => {
            // Horn and bone: blunt, with a crack inside.
            let mut t = make(0.5);
            taiko(&mut t, 0.0, 104.0 + 5.0 * n, 0.06, 0.2, 0.9);
            t.drive(1.7);
            wood(&mut t, 0.0, 640.0 + 40.0 * n, 1.0);
            crack(&mut t, 0.0, 1150.0, 1.0);
            straw(&mut t, 0.01, 0.12, 0.35);
            t.finish(-16.0)
        }
        Sound::FerryClang => {
            // The bell used as a hammer, held against her: a dull knock of thick metal, with no note left to ring.
            let mut t = make(0.6);
            taiko(&mut t, 0.0, 88.0 + 3.0 * n, 0.09, 0.2, 1.0);
            sub(&mut t, 0.0, 150.0, 48.0, 0.1, 0.5);
            t.drive(1.6);
            crack(&mut t, 0.0, 1050.0, 1.0);
            wood(&mut t, 0.0, 380.0 + 30.0 * n, 0.8);
            clonk(&mut t, 0.0, 0.4);
            t.finish(-15.0)
        }
        // ---------------------------------------------------------------- moves
        Sound::FerryCharge => {
            // The rope winds up, the bell turns faster.
            let mut t = make(1.4);
            creak(&mut t, 0.0, 1.15, (14.0, 75.0), 400.0, 0.5);
            let mut at = 0.0;
            while at < 1.0 {
                let x = at;
                let turn = 0.24 - 0.1 * x;
                t.air(Air {
                    at,
                    band: Band::Low,
                    path: [240.0, 620.0 + 500.0 * x, 260.0],
                    length: turn,
                    rise: 0.5,
                    gain: 0.45 + 0.5 * x,
                    ..AIR
                });
                at += turn * 0.9;
            }
            for (pitch, gain) in [(D3, 3.0), (A3, 1.8), (D4, 0.9)] {
                t.air(Air { path: [pitch; 3], q: 40.0, length: 1.15, rise: 0.85, fall: 1.0, gain, ..AIR });
            }
            t.finish(-20.0)
        }
        Sound::FerryRelease => {
            let mut t = make(0.6);
            t.pluck(0.0, D3 * (1.0 + 0.004 * n), 0.9, 0.25, 0.9);
            creak(&mut t, 0.0, 0.08, (140.0, 90.0), 520.0, 0.4);
            straw(&mut t, 0.0, 0.18, 0.4);
            t.finish(-20.0)
        }
        Sound::FerryCast => {
            // The rope runs out over the edge, the bell at its end.
            let mut t = make(0.9);
            creak(&mut t, 0.0, 0.26, (170.0, 90.0), 700.0, 0.5);
            whirl(&mut t, 0.0, 0.28, 0.6, 0.9);
            t.air(Air {
                path: [1100.0, 2300.0, 1000.0],
                q: 1.8,
                length: 0.28,
                rise: 0.15,
                gain: 0.6,
                grain: (0.85, 150.0 + 10.0 * n),
                ..AIR
            });
            clonk(&mut t, 0.13, 0.5);
            t.finish(-17.5)
        }
        Sound::FerryReel => {
            // Hand over hand: three pulls, each higher.
            let mut t = make(0.8);
            for i in 0..3 {
                let at = 0.085 * i as f32;
                creak(&mut t, at, 0.08, (90.0, 210.0), 420.0 + 90.0 * i as f32, 0.7);
                t.air(Air {
                    at,
                    path: [700.0, 1700.0, 900.0],
                    q: 1.2,
                    length: 0.08,
                    rise: 0.5,
                    gain: 0.4,
                    grain: (0.8, 160.0),
                    ..AIR
                });
            }
            t.finish(-20.5)
        }
        Sound::FerryHurl => {
            // The river throws her: a column of water, and the bell pulls on the rope.
            let mut t = make(1.5);
            taiko(&mut t, 0.0, 82.0 + 3.0 * n, 0.12, 0.2, 1.0);
            flood(&mut t, 0.0, 0.75, 1.0);
            t.air(Air { path: [300.0, 1100.0, 2600.0], q: 1.6, length: 0.5, rise: 0.3, gain: 0.8, ..AIR });
            t.aside(|t| t.air(Air { path: [800.0, 2600.0, 5200.0], length: 0.6, rise: 0.25, gain: 0.5, ..AIR }));
            creak(&mut t, 0.0, 0.1, (120.0, 60.0), 480.0, 0.4);
            t.finish(-15.5)
        }
        Sound::FerryPlant => {
            // An anchor: down, and nothing moves any more.
            let mut t = make(1.0);
            taiko(&mut t, 0.0, 70.0 + 2.0 * n, 0.14, 0.3, 1.2);
            t.drive(1.6);
            clonk(&mut t, 0.0, 1.1);
            crack(&mut t, 0.0, 800.0, 1.0);
            creak(&mut t, 0.07, 0.22, (90.0, 30.0), 380.0, 0.4);
            t.finish(-15.0)
        }
        Sound::FerrySlam => {
            // She goes through the surface.
            let mut t = make(2.4);
            taiko(&mut t, 0.0, 62.0 + 2.0 * n, 0.2, 0.4, 1.2);
            sub(&mut t, 0.0, 170.0, 40.0, 0.2, 0.7);
            t.drive(1.8);
            crack(&mut t, 0.0, 900.0, 1.5);
            flood(&mut t, 0.01, 0.8, 0.9);
            t.finish(-12.0)
        }
        Sound::FerrySpike => {
            // The bell goes under with whoever it caught: bronze with the water closed over it, sinking, on a heavy body.
            let mut t = make(2.6);
            for (ratio, gain, decay) in
                [(0.5, 0.7, 0.75), (1.0, 1.0, 0.6), (1.19, 0.45, 0.5), (2.0, 0.5, 0.3), (3.0, 0.25, 0.16)]
            {
                let from = D3 * ratio;
                t.tone(Tone { at: 0.0, from, to: from * 0.75, glide: 0.28, attack: 0.004, decay, gain });
                // A hair apart, so that it beats like bronze.
                let near = from + 1.3 + ratio;
                t.tone(Tone {
                    at: 0.0,
                    from: near,
                    to: near * 0.75,
                    glide: 0.28,
                    attack: 0.004,
                    decay,
                    gain: gain * 0.6,
                });
            }
            t.filter(Band::Low, 620.0, 0.8);
            taiko(&mut t, 0.0, 56.0 + 2.0 * n, 0.2, 0.3, 1.3);
            sub(&mut t, 0.0, 150.0, 36.0, 0.26, 0.8);
            t.drive(1.6);
            crack(&mut t, 0.0, 760.0, 1.0);
            flood(&mut t, 0.03, 0.7, 0.5);
            t.bubbles(0.12, 0.8, 22, (220.0, 1100.0), 0.12);
            t.finish(-12.5)
        }
        Sound::FerryEcho => {
            // Water that closes in for as long as the echo waits, 16 ticks, then the wave that comes back.
            let mut t = make(2.6);
            t.air(Air {
                path: [280.0, 520.0, 1500.0],
                q: 3.0,
                length: 0.272,
                rise: 0.96,
                fall: 1.0,
                gain: 0.6,
                grain: (0.3, 22.0),
                ..AIR
            });
            taiko(&mut t, 0.267, 96.0 + 3.0 * n, 0.09, 0.1, 0.8);
            flood(&mut t, 0.267, 0.3, 0.6);
            t.bubbles(0.267, 0.3, 8, (500.0, 1800.0), 0.12);
            t.finish(-22.0)
        }
        Sound::FerryTemple => {
            // The drowned temple: the river bed gives way, then the river itself. Its bell waits for a KO.
            let mut t = make(6.0);
            taiko(&mut t, 0.0, 52.0, 0.34, 0.6, 1.0);
            sub(&mut t, 0.0, 200.0, 32.0, 0.5, 0.8);
            blast(&mut t, 0.6, 1.0);
            flood(&mut t, 0.02, 1.8, 1.0);
            t.drive(1.7);
            crack(&mut t, 0.0, 900.0, 1.6);
            t.aside(|t| flood(t, 0.05, 1.9, 0.5));
            t.finish(-7.5)
        }
        // ---------------------------------------------------------------- menus
        Sound::FerryPick => {
            let mut t = make(3.2);
            hoof(&mut t, 0.0, 1.5, 0.9);
            snort(&mut t, 0.05, 0.16, 0.5);
            bellow(&mut t, 0.18, 0.42, [108.0, 164.0, 100.0], 0.9, 0.4, 1.0);
            clonk(&mut t, 0.2, 0.5);
            t.finish(-15.5)
        }
        Sound::FerryCheer => {
            // The bell comes down at 0.83 s, with the animation.
            let mut t = make(5.0);
            snort(&mut t, 0.0, 0.2, 0.4);
            whirl(&mut t, 0.2, 0.6, 1.0, 0.7);
            hoof(&mut t, 0.83, 1.8, 1.0);
            taiko(&mut t, 0.83, 70.0, 0.2, 0.4, 1.0);
            clonk(&mut t, 0.83, 0.9);
            bellow(&mut t, 0.95, 0.95, [118.0, 190.0, 100.0], 1.0, 0.5, 1.1);
            t.finish(-13.0)
        }
        _ => return None,
    };
    Some(clip)
}
