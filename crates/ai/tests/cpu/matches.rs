//! Whole matches: levels, endings, self-destructs and repeatability.

use crate::arena::{Report, play, play_with, spread};
use crate::roster;
use ai::Cpu;
use sim::rng::Rng;
use sim::{Action, GameData, Phase, Rules, step};
use std::path::Path;

fn content() -> GameData {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    content::load(&root).unwrap_or_else(|e| panic!("content does not load: {e}")).game
}

/// Share of matches won by the first level, over every pair of fighters, side and stage.
fn win_rate(data: &GameData, strong: u8, weak: u8, matches: usize) -> f32 {
    let cast = data.fighters.len();
    let wins = spread(matches, |i| {
        let (x, y) = ((i / 2 % cast) as u8, (i / 2 / cast % cast) as u8);
        let stage = (i / 2 / cast / cast % data.stages.len()) as u8;
        let second = i % 2 == 1;
        let entries = if second { [(y, weak), (x, strong)] } else { [(x, strong), (y, weak)] };
        let report = play(data, stage, &entries, Rules::default(), i as u64 + 1000);
        u32::from(report.winner == u8::from(second))
    });
    wins.iter().sum::<u32>() as f32 / matches as f32
}

fn check_ladder(data: &GameData, matches: usize) {
    for (strong, weak, least) in [(3, 1, 0.85), (5, 3, 0.75), (7, 5, 0.65), (9, 6, 0.6), (9, 3, 0.95)] {
        let rate = win_rate(data, strong, weak, matches);
        println!("level {strong} beats level {weak} in {:.0}% of {matches} matches", rate * 100.0);
        assert!(rate >= least, "level {strong} wins only {rate} of its matches against level {weak}");
    }
}

/// Free-for-alls of 2, 3 and 4 players with mixed levels, fighters and stages.
fn brawls(data: &GameData, matches: usize) -> Vec<Report> {
    spread(matches, |i| {
        let seed = i as u64 + 1;
        let mut rng = Rng::new(seed);
        let players = 2 + i % 3;
        let entries: Vec<_> =
            (0..players).map(|_| (rng.below(data.fighters.len() as u32) as u8, 1 + rng.below(9) as u8)).collect();
        let stage = rng.below(data.stages.len() as u32) as u8;
        play(data, stage, &entries, Rules { final_smash: i % 4 == 0, ..Rules::default() }, seed)
    })
}

fn check_brawls(reports: &[Report]) {
    let falls: u32 = reports.iter().map(|r| r.falls).sum();
    let own: u32 = reports.iter().map(|r| r.self_destructs).sum();
    let longest = reports.iter().max_by_key(|r| r.lull).copied().unwrap_or_default();
    let lazy = reports.iter().max_by_key(|r| r.idle).copied().unwrap_or_default();
    println!("longest rest {:.1} s (seed {})", lazy.idle as f32 / 60.0, lazy.seed);
    println!("{own} self-destructs in {falls} falls, longest lull {} s (seed {})", longest.lull / 60, longest.seed);
    for r in reports {
        assert!(r.finished, "seed {} never ends", r.seed);
        assert!(r.lull < 45 * 60, "nothing happens for {} s with seed {}", r.lull / 60, r.seed);
        assert!(r.held < 8 * 60, "held for {} s with seed {}", r.held / 60, r.seed);
        assert!(r.jitter < 6, "{} dashes back and forth with seed {}", r.jitter, r.seed);
    }
    assert!(lazy.idle < 8 * 60, "stands still for {} s with seed {}", lazy.idle / 60, lazy.seed);
    assert!(falls as usize > reports.len() * 2);
    assert!(own * 50 <= falls, "{own} self-destructs in {falls} falls");
}

#[test]
fn a_higher_level_wins() {
    check_ladder(&roster::game(), 72);
}

#[test]
fn a_higher_level_wins_with_the_real_fighters() {
    check_ladder(&content(), 48);
}

#[test]
fn matches_end_without_anyone_stuck_or_jumping_off() {
    check_brawls(&brawls(&roster::game(), 90));
}

#[test]
fn matches_end_with_the_real_fighters() {
    check_brawls(&brawls(&content(), 90));
}

#[test]
fn a_seed_always_plays_the_same_match() {
    let data = roster::game();
    let run = |seed| play(&data, 0, &[(0, 9), (1, 4), (2, 6)], Rules::default(), seed);
    let (first, again, other) = (run(3), run(3), run(4));
    assert_eq!((first.hash, first.ticks), (again.hash, again.ticks));
    assert_ne!(first.hash, other.hash);
}

/// What opponents hold, and what they did less than a reaction delay ago, changes nothing.
#[test]
fn opponents_are_seen_late_and_their_fingers_never() {
    let data = roster::game();
    let mut honest = Cpu::new(9, 5);
    let mut fooled = honest.clone();
    let mut blurred = honest.clone();
    let mut old = Vec::new();
    play_with(&data, 0, &[(0, 9), (1, 7)], Rules::default(), 11, |state, _| {
        old.push(*state);
        if state.phase != Phase::Fight || state.tick > 3000 {
            return;
        }
        let expected = honest.think(&data, state, 0);
        let mut lie = *state;
        lie.fighters[1].input = lie.fighters[0].input;
        assert_eq!(fooled.think(&data, &lie, 0), expected, "read the opponent's inputs on tick {}", state.tick);

        // Same memories, but the opponent just vanished from sight.
        let mut now = blurred.clone();
        blurred.think(&data, state, 0);
        let mut gone = *state;
        let held = state.fighters[0].partner == 1 || state.fighters[1].partner == 0;
        if !held && state.projectiles.iter().all(|p| !p.active) {
            gone.fighters[1].pos.x += 40.0;
            gone.fighters[1].facing *= -1.0;
            assert_eq!(now.think(&data, &gone, 0), expected, "saw the present on tick {}", state.tick);
        }
    });
    assert!(old.len() > 1000);
}

/// Attack pressed during a pummel starts another one, for ever if nobody stops.
#[test]
fn a_grab_ends_with_a_throw() {
    let data = content();
    let mut events = sim::Events::default();
    for seed in 0..60 {
        let mut state = roster::versus(&data, 1, &[0, 0], Rules { training: true, ..Rules::default() }, seed);
        let edge = data.stages[1].floors[0].x1;
        let [holder, victim, ..] = &mut state.fighters;
        (holder.pos.x, holder.facing, holder.action, holder.partner) = (edge, 1.0, Action::GrabHold, 1);
        (victim.action, victim.partner, victim.hold) = (Action::Grabbed, 0, 90.0);
        let mut cpu = Cpu::new(1 + (seed % 9) as u8, seed);
        let mut held = 0;
        while state.fighters[1].action == Action::Grabbed {
            let input = cpu.think(&data, &state, 0);
            step(&data, &mut state, &[input, Default::default(), Default::default(), Default::default()], &mut events);
            held += 1;
            assert!(held < 240, "seed {seed} never lets go");
        }
    }
}

#[test]
fn a_new_match_or_a_reset_is_taken_in_stride() {
    let data = roster::game();
    let mut cpu = Cpu::new(9, 1);
    let mut events = sim::Events::default();
    for seed in 0..3 {
        let mut state = roster::versus(&data, 1, &[2, 0], Rules { training: true, ..Rules::default() }, seed);
        let start = state;
        for tick in 0..900 {
            if tick == 500 {
                state = start;
            }
            let input = cpu.think(&data, &state, 0);
            step(&data, &mut state, &[input, Default::default(), Default::default(), Default::default()], &mut events);
        }
        assert!(state.fighters[1].stats.taken > 0.0, "never touched a standing opponent");
    }
}
