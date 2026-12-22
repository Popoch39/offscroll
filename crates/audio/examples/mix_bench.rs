//! Cost of `Mixer::fill` against real time, with every effect voice busy and the battle music on.
//!
//! cargo run --release -p audio --example mix_bench

use std::time::{Duration, Instant};

use audio::{Sound, Track, mixer};

const RATE: u32 = 48_000;
const FRAMES: usize = 480;

fn main() {
    let started = Instant::now();
    let (mut control, mut mixer) = mixer(RATE);
    println!("synthesis {:?}", started.elapsed());
    let mut buffer = [0.0f32; FRAMES * 2];
    let budget = Duration::from_secs_f64(FRAMES as f64 / f64::from(RATE));

    for (label, music, effects) in [
        ("idle", None, 0),
        ("music", Some(Track::Battle), 0),
        ("music + 64 voices", Some(Track::Battle), 64),
        ("silence after", None, 0),
    ] {
        control.music(music);
        let mut times = Vec::new();
        for i in 0..6_000 {
            // Long sounds started again before they end, so the voices stay busy.
            if i % 100 == 0 {
                for j in 0..effects {
                    control.play([Sound::Knell, Sound::GameEnd, Sound::SuddenDeath, Sound::KoBottom][j % 4]);
                }
            }
            let started = Instant::now();
            mixer.fill(&mut buffer);
            times.push(started.elapsed());
        }
        times.sort_unstable();
        let share = |t: Duration| 100.0 * t.as_secs_f64() / budget.as_secs_f64();
        let mean = times.iter().sum::<Duration>() / times.len() as u32;
        println!(
            "{label:18} mean {:5.2} %  p99 {:5.2} %  worst {:5.2} %",
            share(mean),
            share(times[times.len() * 99 / 100]),
            share(times[times.len() - 1])
        );
    }
}
