//! Plays whole matches between computer players and keeps the numbers.

use ai::Cpu;
use sim::events::Knockout;
use sim::{Action, Event, Events, GameData, Input, MAX_FIGHTERS, MatchState, NONE, Phase, Rules, step};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub seed: u64,
    pub ticks: u32,
    /// Slot of the winner, `NONE` without one.
    pub winner: u8,
    pub finished: bool,
    pub falls: u32,
    /// Falls of a fighter that had come back to the stage since the last hit it took.
    pub self_destructs: u32,
    /// Falls through the bottom, out of hitstun.
    pub drowned: u32,
    pub sudden_death: bool,
    /// Longest time without damage or a fall.
    pub lull: u32,
    /// Longest time spent in somebody's hands.
    pub held: u32,
    /// Longest chain of dashes that turn back within a few ticks.
    pub jitter: u32,
    /// Attacks that landed, met a shield, were parried, and grabs.
    pub hits: u32,
    pub blocks: u32,
    pub parries: u32,
    pub grabs: u32,
    /// Longest time a fighter that could act stood on the same spot.
    pub idle: u32,
    pub hash: u64,
}

/// One entrant: fighter and level.
pub type Entry = (u8, u8);

pub fn play(data: &GameData, stage: u8, entries: &[Entry], rules: Rules, seed: u64) -> Report {
    play_with(data, stage, entries, rules, seed, |_, _| ())
}

pub fn play_with(
    data: &GameData,
    stage: u8,
    entries: &[Entry],
    rules: Rules,
    seed: u64,
    mut watch: impl FnMut(&MatchState, &[Input; MAX_FIGHTERS]),
) -> Report {
    let fighters: Vec<u8> = entries.iter().map(|e| e.0).collect();
    let mut state = crate::roster::versus(data, stage, &fighters, rules, seed);
    let mut cpus: Vec<Cpu> = entries.iter().enumerate().map(|(i, e)| Cpu::new(e.1, seed * 8 + i as u64)).collect();
    let mut events = Events::default();
    let mut report = Report { seed, winner: NONE, ..Report::default() };
    let limit = (u32::from(rules.time) + 120) * sim::TICKS_PER_SECOND;
    let (mut quiet, mut last) = (0, (0.0, 0));
    let mut settled = [true; MAX_FIGHTERS];
    let mut stunned = [false; MAX_FIGHTERS];
    let mut held = [0u32; MAX_FIGHTERS];
    let mut idle = [(0.0, 0u32); MAX_FIGHTERS];
    // Facing and tick of the last dash, and how many quick ones came in a row.
    let mut dashes = [(0.0, 0u32, 0u32); MAX_FIGHTERS];
    while state.phase != Phase::Over && state.tick < limit {
        let mut inputs = [Input::default(); MAX_FIGHTERS];
        for (i, cpu) in cpus.iter_mut().enumerate() {
            inputs[i] = cpu.think(data, &state, i as u8);
        }
        watch(&state, &inputs);
        step(data, &mut state, &inputs, &mut events);
        for event in events.as_slice() {
            match event {
                Event::Hit { .. } => report.hits += 1,
                Event::Shielded { .. } => report.blocks += 1,
                Event::Parried { .. } => report.parries += 1,
                Event::Grabbed { .. } => report.grabs += 1,
                _ => {}
            }
            if let Event::Knockout { fighter, kind, .. } = *event {
                report.self_destructs += u32::from(settled[usize::from(fighter)]);
                report.drowned += u32::from(kind == Knockout::Bottom && !stunned[usize::from(fighter)]);
            }
        }
        for (i, f) in state.fighters.iter().enumerate() {
            assert!(f.pos.is_finite(), "seed {seed} tick {}: position {:?}", state.tick, f.pos);
            stunned[i] = f.action == Action::Hitstun;
            held[i] = if f.action == Action::Grabbed { held[i] + 1 } else { 0 };
            report.held = report.held.max(held[i]);
            let free = state.phase == Phase::Fight && matches!(f.action, Action::Idle | Action::Walk | Action::Crouch);
            idle[i] = if free && (f.pos.x - idle[i].0).abs() < 0.5 { (idle[i].0, idle[i].1 + 1) } else { (f.pos.x, 0) };
            report.idle = report.idle.max(idle[i].1);
            if f.action == Action::Dash && f.facing != dashes[i].0 {
                let (_, at, chain) = dashes[i];
                dashes[i] = (f.facing, state.tick, if state.tick - at < 6 { chain + 1 } else { 1 });
                report.jitter = report.jitter.max(dashes[i].2);
            }
            if f.grounded() || f.action.is_on_ledge() || f.action.is_respawning() {
                settled[i] = true;
            }
            if matches!(f.action, Action::Hitstun | Action::Grabbed | Action::BreakLaunch) {
                settled[i] = false;
            }
        }
        let now = (
            state.fighters.iter().map(|f| f.stats.taken).sum::<f32>(),
            state.fighters.iter().map(|f| f.stats.falls).sum::<u8>(),
        );
        quiet = if now == last { quiet + 1 } else { 0 };
        last = now;
        report.lull = report.lull.max(quiet);
        report.sudden_death |= state.sudden_death;
    }
    report.ticks = state.tick;
    report.finished = state.phase == Phase::Over;
    report.winner = state.winner;
    report.falls = state.fighters.iter().map(|f| u32::from(f.stats.falls)).sum();
    report.hash = state.hash();
    report
}

/// Runs `count` jobs on every core and returns their results in order.
pub fn spread<T: Send>(count: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut all: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            return done;
                        }
                        done.push((i, job(i)));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("a match panicked")).collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, t)| t).collect()
}
