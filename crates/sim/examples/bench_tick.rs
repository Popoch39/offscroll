//! Cost of one tick with 4 fighters, against the 0.5 ms budget. Run with `--release`.

#[path = "../tests/fixture/mod.rs"]
mod fixture;

use sim::data::Slot;
use sim::state::Projectile;
use sim::*;

const TICKS: usize = 200_000;
/// Each tick runs again from the same state, so its best time leaves out what the system did meanwhile.
const RUNS: usize = 5;
const BUDGET_US: f64 = 500.0;

fn main() {
    let data = fixture::data();
    let entrants = [0, 1, 2, 0].map(|fighter| Some(Entrant { fighter, ..Entrant::default() }));
    let rules = Rules { training: true, final_smash: true, ..Rules::default() };
    let start = new_match(&data, &MatchSetup { stage: 0, rules, entrants, seed: 1 });

    println!("state: {} bytes", size_of::<MatchState>());
    report("random play", &data, start, |_, _| {});
    // Everyone on the same spot with every hitbox out, and every projectile slot in use.
    report("worst case", &data, start, |state, tick| {
        for (i, f) in state.fighters.iter_mut().enumerate() {
            f.pos = vec2(i as f32 - 2.0, 0.0);
            f.floor = 0;
            f.hitlag = 0;
            f.partner = NONE;
            f.ledge = NONE;
            if f.action != Action::Move {
                f.start_late(Action::Move, 45);
                f.mv = if (tick + i).is_multiple_of(2) { Slot::AirNeutral } else { Slot::SmashDown } as u8;
                f.frame = 7;
            }
        }
        for (i, p) in state.projectiles.iter_mut().enumerate() {
            let owner = (i % MAX_FIGHTERS) as u8;
            *p = Projectile {
                active: true,
                owner,
                source: 0,
                def: 0,
                mv: Slot::SpecialNeutral as u8,
                pos: vec2(i as f32 - 8.0, 7.0),
                last_pos: vec2(i as f32 - 9.0, 7.0),
                vel: vec2(1.0, 0.0),
                life: 100,
                ..Projectile::default()
            };
        }
    });
}

#[expect(clippy::disallowed_types, reason = "a benchmark reads the clock, the simulation does not")]
fn report(name: &str, data: &GameData, mut state: MatchState, prepare: impl Fn(&mut MatchState, usize)) {
    let mut rng = rng::Rng::new(7);
    let mut events = Events::default();
    let mut inputs = [Input::default(); MAX_FIGHTERS];
    let mut first = Vec::with_capacity(TICKS);
    let mut best = Vec::with_capacity(TICKS);
    let mut happened = 0;
    for tick in 0..TICKS {
        if tick % 6 == 0 {
            inputs = inputs.map(|_| Input::from_bits(rng.draw()));
        }
        prepare(&mut state, tick);
        let saved = state;
        let times = [(); RUNS].map(|()| {
            state = saved;
            let before = std::time::Instant::now();
            step(data, &mut state, &inputs, &mut events);
            before.elapsed().as_nanos() as f64 / 1000.0
        });
        first.push(times[0]);
        best.push(times.into_iter().fold(f64::INFINITY, f64::min));
        happened += events.as_slice().len();
    }
    println!("{name}, {:.1} events per tick, budget {BUDGET_US} us", happened as f64 / TICKS as f64);
    for (label, mut times) in [("first run", first), ("best of runs", best)] {
        times.sort_by(f64::total_cmp);
        let at = |share: f64| times[((TICKS - 1) as f64 * share) as usize];
        println!(
            "  {label}: p50 {:.2} us, p99 {:.2} us, p99.9 {:.2} us, max {:.2} us",
            at(0.5),
            at(0.99),
            at(0.999),
            at(1.0)
        );
    }
}
