//! CPU time of `View::frame` during computer-played matches with four fighters.
//!
//!     cargo run --release -p view --example frame_cost -- [ticks]

use std::error::Error;
use std::path::Path;
use std::time::{Duration, Instant};

use ai::Cpu;
use draw::DrawList;
use sim::events::Events;
use sim::{Action, Entrant, Fighter, MatchSetup, Rules, vec2};
use view::{Overlay, View};

/// Drawn frames per tick, as on a 180 Hz screen.
const FRAMES: usize = 3;
/// The same match is shown this many times and each frame keeps its best time, which leaves out what other programs do
/// to the machine.
const SHOWINGS: usize = 8;

/// Sends a fighter flying, as a hit of that knockback does once its hitlag is over.
fn launch(f: &mut Fighter, x: f32) {
    let knockback = 115.0;
    f.pos = vec2(x, 20.0);
    f.last_pos = f.pos;
    f.floor = sim::NONE;
    f.action = Action::Hitstun;
    f.frame = 0;
    f.length = sim::knockback::hitstun(knockback, 0.0, false);
    f.tumble = true;
    f.launch = vec2(-x.signum() * 1.6, 2.6);
    f.launch_speed = f.launch.length();
    f.launch_decay = sim::knockback::launch_decay(f.launch);
    f.clock = sim::knockback::HitstunClock::tumble(knockback, 0.0);
}

fn main() -> Result<(), Box<dyn Error>> {
    let ticks: usize = std::env::args().nth(1).map_or(Ok(7200), |a| a.parse())?;
    let content = content::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")))?;
    let all = Overlay {
        hitboxes: true,
        hurtboxes: true,
        ledges: true,
        trajectory: true,
        frames: true,
        inputs: true,
        combos: true,
        no_hud: false,
    };
    for (name, overlay, thrown) in [
        ("match", Overlay::default(), false),
        ("every overlay", all, false),
        ("all four launched", Overlay::default(), true),
    ] {
        let entrants = std::array::from_fn(|i| Some(Entrant { fighter: i as u8 % 2, ..Entrant::default() }));
        let rules = Rules { stocks: 99, final_smash: true, ..Rules::default() };
        let mut state = sim::new_match(&content.game, &MatchSetup { stage: 0, rules, entrants, seed: 5 });
        let mut players: [Cpu; 4] = std::array::from_fn(|i| Cpu::new(9, i as u64 + 1));
        let first = state;
        let mut events = Events::default();
        let mut film = Vec::with_capacity(ticks);
        for tick in 0..ticks {
            if thrown && tick % 80 == 0 {
                state.fighters.iter_mut().zip([-60.0, -20.0, 20.0, 60.0]).for_each(|(f, x)| launch(f, x));
            }
            let held = std::array::from_fn(|i| players[i].think(&content.game, &state, i as u8));
            events.clear();
            sim::step(&content.game, &mut state, &held, &mut events);
            film.push((state, events.as_slice().to_vec()));
        }
        let (mut list, mut quads) = (DrawList::new(), 0);
        let mut costs = vec![Duration::MAX; ticks * FRAMES];
        for _ in 0..SHOWINGS {
            let mut view = View::new(&content, &first, &Default::default());
            for ((state, events), costs) in film.iter().zip(costs.chunks_mut(FRAMES)) {
                for (k, cost) in costs.iter_mut().enumerate() {
                    let alpha = (k + 1) as f32 / FRAMES as f32;
                    let start = Instant::now();
                    if k == 0 {
                        view.tick(&content, state, events);
                    }
                    view.frame(&content, alpha, 1.0 / (60 * FRAMES) as f32, [2560.0, 1440.0], &overlay, &mut list);
                    *cost = start.elapsed().min(*cost);
                    quads = quads.max(list.quads());
                }
            }
        }
        costs.sort_unstable();
        let us = |share: f64| costs[((costs.len() - 1) as f64 * share) as usize].as_secs_f64() * 1e6;
        println!(
            "{name}: {} frames, median {:.0} us, 99% {:.0} us, 99.9% {:.0} us, worst {:.0} us, at most {quads} quads",
            costs.len(),
            us(0.5),
            us(0.99),
            us(0.999),
            us(1.0)
        );
    }
    Ok(())
}
