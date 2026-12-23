//! Numbers about computer players, from whole matches.
//!
//! `cargo run --release -p ai --example soak -- ladder [matches]`: win rates of every level against the others.
//! `... -- cost`: time per call. `... -- manners [matches]`: how restless each level looks,
//! and how it defends. `... -- matchups [matches] [level]`: every fighter against the others, and what each move brings.
//! `... -- steps [matches]`: every level against the one below. `... -- trace <stage> <seed> <fighter:level>...`: what happens in one match.
//! Add `real` to play with the content files instead of the test roster.

#[path = "../tests/cpu/arena.rs"]
mod arena;
#[path = "../tests/cpu/roster.rs"]
mod roster;

use ai::Cpu;
use arena::{Entry, play, play_with, spread};
use sim::{Action, Events, GameData, Input, MAX_FIGHTERS, Phase, Rules, step};
use std::time::Instant;

fn main() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let real = args.iter().position(|a| a == "real").map(|i| args.remove(i)).is_some();
    let data = if real {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        content::load(&root).map_err(|e| e.to_string())?.game
    } else {
        roster::game()
    };
    let number = |i: usize, default: u64| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(default);
    match args.first().map(String::as_str) {
        Some("cost") => cost(&data),
        Some("steps") => steps(&data, number(1, 100) as usize),
        Some("matchups") => matchups(&data, number(1, 200) as usize, number(2, 9) as u8),
        Some("manners") => manners(&data, number(1, 36) as usize),
        Some("trace") => {
            let entry = |a: &String| -> Option<Entry> {
                let (fighter, level) = a.split_once(':')?;
                Some((fighter.parse().ok()?, level.parse().ok()?))
            };
            let entries: Vec<Entry> = args.iter().skip(3).filter_map(entry).collect();
            trace(&data, number(1, 0) as u8, number(2, 1), &entries);
        }
        _ => ladder(&data, number(1, 24) as usize),
    }
    Ok(())
}

fn ladder(data: &GameData, matches: usize) {
    let cast = data.fighters.len();
    println!("win rate of the row against the column, {matches} matches each");
    println!("      {}", (1..=9).map(|l| format!("{l:>5}")).collect::<String>());
    let (mut seconds, mut played, mut unfinished, mut sudden, mut lull) = (0, 0, 0, 0, 0);
    let mut mirrors = String::new();
    for a in 1..=9u8 {
        let mut line = String::new();
        for b in 1..=a {
            let reports = spread(matches, |i| {
                let (x, y) = ((i / 2 % cast) as u8, (i / 2 / cast % cast) as u8);
                let stage = (i / 2 / cast / cast % data.stages.len()) as u8;
                let second = i % 2 == 1;
                let entries = if second { [(y, b), (x, a)] } else { [(x, a), (y, b)] };
                let seed = 1000 * u64::from(a) + 100_000 * u64::from(b) + i as u64;
                (second, play(data, stage, &entries, Rules::default(), seed))
            });
            let wins = reports.iter().filter(|(second, r)| r.winner == u8::from(*second)).count();
            line += &format!("{:>4}%", 100 * wins / matches);
            let sum = |f: fn(&arena::Report) -> u32| reports.iter().map(|(_, r)| f(r)).sum::<u32>();
            if a == b {
                let (own, drowned, falls) = (sum(|r| r.self_destructs), sum(|r| r.drowned), sum(|r| r.falls));
                mirrors += &format!("  L{a}: {own} self-destructs, {drowned} failed recoveries, {falls} falls\n");
            }
            seconds += sum(|r| r.ticks / 60);
            unfinished += sum(|r| u32::from(!r.finished));
            sudden += sum(|r| u32::from(r.sudden_death));
            for (_, r) in &reports {
                lull = lull.max(r.lull);
                if r.sudden_death || r.lull > 40 * 60 {
                    println!("  slow match: L{a} against L{b}, seed {}, {} s without a hit", r.seed, r.lull / 60);
                }
            }
            played += matches as u32;
        }
        println!("  L{a}  {line}");
    }
    println!("{played} matches of {} s on average, {unfinished} unfinished, {sudden} sudden deaths", seconds / played);
    println!("longest time without a hit: {} s", lull / 60);
    print!("same level on both sides:\n{mirrors}");
}

fn cost(data: &GameData) {
    for (players, level) in [(2, 1), (2, 5), (2, 9), (4, 1), (4, 5), (4, 9)] {
        let mut times = Vec::new();
        for seed in 0..6 {
            let cast: Vec<u8> = (0..players).map(|i| (i % data.fighters.len()) as u8).collect();
            let mut state = roster::versus(data, 0, &cast, Rules::default(), seed);
            let mut cpus: Vec<Cpu> = (0..players as u64).map(|i| Cpu::new(level, seed * 8 + i)).collect();
            let mut events = Events::default();
            while state.phase != Phase::Over && state.tick < 7200 {
                let mut inputs = [Input::default(); MAX_FIGHTERS];
                for (i, cpu) in cpus.iter_mut().enumerate() {
                    // The same call three times: the best one is free of what else the machine was doing.
                    let before = cpu.clone();
                    let mut best = f64::MAX;
                    for _ in 0..3 {
                        cpu.clone_from(&before);
                        let start = Instant::now();
                        inputs[i] = cpu.think(data, &state, i as u8);
                        best = best.min(start.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    times.push(best);
                }
                step(data, &mut state, &inputs, &mut events);
            }
        }
        times.sort_unstable_by(f64::total_cmp);
        let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
        println!(
            "{players} players, level {level}: mean {:.1} us, median {:.1}, p99 {:.1}, p99.9 {:.1}, worst {:.1}",
            times.iter().sum::<f64>() / times.len() as f64,
            at(0.5),
            at(0.99),
            at(0.999),
            at(1.0)
        );
    }
}

/// Every level against the one below.
fn steps(data: &GameData, matches: usize) {
    for level in 2..=9 {
        let cast = data.fighters.len();
        let wins = spread(matches, |i| {
            let (x, y) = ((i / 2 % cast) as u8, (i / 2 / cast % cast) as u8);
            let stage = (i / 2 / cast / cast % data.stages.len()) as u8;
            let second = i % 2 == 1;
            let entries = if second { [(y, level - 1), (x, level)] } else { [(x, level), (y, level - 1)] };
            u32::from(play(data, stage, &entries, Rules::default(), i as u64 + 1).winner == u8::from(second))
        });
        println!("  L{level} beats L{} in {}%", level - 1, 100 * wins.iter().sum::<u32>() as usize / matches);
    }
}

/// Win rates between fighters played equally well, then how often each move is used, lands and takes a stock.
fn matchups(data: &GameData, matches: usize, level: u8) {
    let cast = data.fighters.len();
    // Uses, hits, damage and stocks taken, by fighter and move.
    let mut moves: Vec<Vec<[f32; 4]>> = data.fighters.iter().map(|f| vec![[0.0; 4]; f.moves.len()]).collect();
    println!("win rate of the row against the column, {matches} matches each at level {level}");
    for (a, totals) in moves.iter_mut().enumerate() {
        let mut line = String::new();
        for b in (0..cast).filter(|&b| b != a) {
            let reports = spread(matches, |i| {
                let second = i % 2 == 1;
                let pair = if second { [b, a] } else { [a, b] };
                let stage = (i / 2 % data.stages.len()) as u8;
                let mut own = vec![[0.0; 4]; data.fighters[a].moves.len()];
                let me = usize::from(second);
                let (mut serial, mut percent, mut stocks, mut last) = (0, 0.0, 3, 0);
                let entries = pair.map(|f| (f as u8, level));
                let report = play_with(data, stage, &entries, Rules::default(), i as u64 + 1, |state, _| {
                    let (f, other) = (&state.fighters[me], &state.fighters[1 - me]);
                    if f.action_serial != serial && usize::from(f.mv) < own.len() {
                        own[usize::from(f.mv)][0] += 1.0;
                    }
                    serial = f.action_serial;
                    if other.percent > percent && usize::from(f.mv) < own.len() {
                        last = usize::from(f.mv);
                        own[last][1] += 1.0;
                        own[last][2] += other.percent - percent;
                    }
                    if other.stocks < stocks {
                        own[last][3] += 1.0;
                    }
                    (percent, stocks) = (other.percent, other.stocks);
                });
                (report.winner == me as u8, own)
            });
            let wins = reports.iter().filter(|r| r.0).count();
            line += &format!("  {} {}%", data.fighters[b].name, 100 * wins / matches);
            for (total, own) in reports.iter().flat_map(|(_, own)| own.iter().enumerate()) {
                for (sum, n) in totals[total].iter_mut().zip(own) {
                    *sum += n;
                }
            }
        }
        println!("  {:<8}{line}", data.fighters[a].name);
    }
    let played = (matches * (cast - 1)) as f32;
    for (f, moves) in data.fighters.iter().zip(&moves) {
        println!("{}, per match:      uses  hits  damage  stocks", f.name);
        for (mv, n) in f.moves.iter().zip(moves) {
            let [uses, hits, damage, stocks] = n.map(|n| n / played);
            println!("  {:<20}{uses:>6.2}{hits:>6.2}{damage:>8.1}{stocks:>8.2}", mv.name);
        }
    }
}

/// How restless each level looks in mirror matches.
fn manners(data: &GameData, matches: usize) {
    let cast = data.fighters.len();
    println!("per fighter: attacks and dashes per second, about-turns among them, then shares of the time");
    for level in 1..=9 {
        let counts = spread(matches, |i| {
            let entries = [((i % cast) as u8, level), ((i / cast % cast) as u8, level)];
            let stage = (i / cast / cast % data.stages.len()) as u8;
            // Ticks, dashes, about-turns, still, walking, dashing or running, shielding, near the opponent, attacks.
            let mut n = [0u32; 9];
            let mut last = [(0, 0, 0.0); 2];
            let mut moves = [0; 2];
            let report = play_with(data, stage, &entries, Rules::default(), i as u64 + 1, |state, _| {
                if state.phase != Phase::Fight {
                    return;
                }
                let apart = state.fighters[0].pos - state.fighters[1].pos;
                for ((f, last), serial) in state.fighters.iter().zip(&mut last).zip(&mut moves) {
                    n[0] += 1;
                    if f.action == Action::Dash && f.action_serial != last.0 {
                        n[1] += 1;
                        n[2] += u32::from(state.tick - last.1 < 40 && f.facing != last.2);
                        *last = (f.action_serial, state.tick, f.facing);
                    }
                    if f.action == Action::Move && std::mem::replace(serial, f.action_serial) != f.action_serial {
                        n[8] += 1;
                    }
                    n[3] += u32::from(matches!(f.action, Action::Idle | Action::Crouch));
                    n[4] += u32::from(f.action == Action::Walk);
                    n[5] += u32::from(matches!(f.action, Action::Dash | Action::Run | Action::RunStop));
                    n[6] += u32::from(matches!(f.action, Action::Shield | Action::ShieldStun));
                    n[7] += u32::from(apart.x.abs() < 25.0 && apart.y.abs() < 20.0);
                }
            });
            (n, report)
        });
        let total: Vec<f32> = (0..9).map(|k| counts.iter().map(|(n, _)| n[k]).sum::<u32>() as f32).collect();
        let sum = |f: fn(&arena::Report) -> u32| counts.iter().map(|(_, r)| f(r)).sum::<u32>();
        let (hits, blocks, parries) = (sum(|r| r.hits), sum(|r| r.blocks), sum(|r| r.parries));
        let share = |k: usize| 100.0 * total[k] / total[0];
        println!(
            "  L{level}: {:.2} attacks, {:.2} dashes, {:.2} about-turns, still {:.0}%, walk {:.0}%, run {:.0}%, shield {:.1}%, near {:.0}%",
            60.0 * total[8] / total[0],
            60.0 * total[1] / total[0],
            60.0 * total[2] / total[0],
            share(3),
            share(4),
            share(5),
            share(6),
            share(7)
        );
        println!(
            "      {hits} hits, {blocks} blocked ({}%), {parries} parried, {} grabs in {matches} matches",
            100 * blocks / (hits + blocks + parries).max(1),
            sum(|r| r.grabs)
        );
    }
}

fn trace(data: &GameData, stage: u8, seed: u64, entries: &[Entry]) {
    let mut before = [None; MAX_FIGHTERS];
    play_with(data, stage, entries, Rules::default(), seed, |state, inputs| {
        for (i, f) in state.fighters.iter().enumerate().take(entries.len()) {
            if before[i].replace(f.action_serial) == Some(f.action_serial) {
                continue;
            }
            let mv = data.fighters[usize::from(f.def)].moves.get(usize::from(f.mv)).map_or("", |m| &m.name);
            println!(
                "{:>6} {:width$}P{i} {:?} {mv} at {:.0},{:.0} facing {} {:.0}% stick {:?} buttons {:x}",
                state.tick,
                "",
                f.action,
                f.pos.x,
                f.pos.y,
                f.facing,
                f.percent,
                inputs[i].stick,
                inputs[i].buttons,
                width = i * 40
            );
        }
    });
}
