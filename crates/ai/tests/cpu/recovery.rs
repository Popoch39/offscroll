//! Coming back to the stage, compared with what random play proves to be possible.

use crate::arena::spread;
use crate::roster;
use ai::Cpu;
use sim::input::button::{JUMP, SHIELD, SPECIAL};
use sim::rng::Rng;
use sim::{Action, Events, GameData, Input, MatchState, Rules, step, vec2};

/// Launches fighter 0 beyond the edge and leaves it there with random resources.
fn cast_away(data: &GameData, seed: u64) -> MatchState {
    let mut rng = Rng::new(seed);
    let rules = Rules { training: true, ..Rules::default() };
    let mut state = roster::versus(data, (seed % 2) as u8, &[(seed % 3) as u8, 0], rules, seed);
    let side = if rng.chance(50) { 1.0 } else { -1.0 };
    let f = &mut state.fighters[0];
    f.leave_ground();
    f.start(Action::Air, 0);
    f.facing = if rng.chance(50) { side } else { -side };
    f.pos = vec2(side * (86.0 + rng.below(110) as f32), rng.below(170) as f32 - 100.0);
    f.vel = vec2(side * (rng.below(20) as f32 - 8.0) * 0.1, rng.below(30) as f32 * 0.1 - 1.5);
    f.jumps_left = u8::from(rng.chance(60));
    f.air_dodged = rng.chance(50);
    state
}

/// Plays until the fighter stands, hangs or falls. True when it is safe.
fn survives(data: &GameData, mut state: MatchState, mut hand: impl FnMut(&MatchState) -> Input) -> bool {
    let mut events = Events::default();
    for _ in 0..400 {
        let input = hand(&state);
        step(data, &mut state, &[input, Input::default(), Input::default(), Input::default()], &mut events);
        let f = &state.fighters[0];
        if f.grounded() || f.action.is_on_ledge() {
            return true;
        }
        if f.action == Action::Dead {
            return false;
        }
    }
    false
}

/// A few hundred random ways back.
fn is_possible(data: &GameData, state: &MatchState, seed: u64) -> bool {
    let mut rng = Rng::new(seed ^ 0xabcd);
    (0..400).any(|_| {
        let presses = [JUMP, SPECIAL, SPECIAL, SHIELD].map(|b| (b, rng.below(80)));
        let (up_first, lean) = (rng.chance(70), rng.below(80) as f32);
        let start = state.tick;
        survives(data, *state, |state| {
            let f = &state.fighters[0];
            let inward = if f.pos.x > 0.0 { -1.0 } else { 1.0 };
            let t = state.tick - start;
            let pressed = presses.iter().position(|(_, at)| *at == t);
            // Under the lip of the stage, only going outward helps.
            let drift = if f.pos.x.abs() < 83.0 && f.pos.y < 0.0 { -inward } else { inward };
            let aim = sim::math::polar(90.0 - lean * inward, 0.62);
            match pressed {
                Some(i) => {
                    let up = (i == 1) == up_first;
                    let stick = match presses[i].0 {
                        SPECIAL if up => vec2(0.0, 0.62),
                        SPECIAL => vec2(inward * 0.62, 0.0),
                        SHIELD => sim::math::polar(90.0 - lean * inward, 1.0),
                        _ => vec2(drift, 0.0),
                    };
                    Input::new(stick, presses[i].0)
                }
                None if f.action == Action::Move && f.frame < 5 => Input::new(aim, 0),
                None => Input::new(vec2(drift, 0.0), 0),
            }
        })
    })
}

#[test]
fn comes_back_whenever_it_can() {
    let data = roster::game();
    let cases = 360;
    let results = spread(cases, |i| {
        let seed = i as u64;
        let state = cast_away(&data, seed);
        let possible = is_possible(&data, &state, seed);
        let saved = [1, 5, 9].map(|level| {
            let mut cpu = Cpu::new(level, seed);
            survives(&data, state, |state| cpu.think(&data, state, 0))
        });
        (possible, saved)
    });
    let possible = results.iter().filter(|(p, _)| *p).count();
    let rate = |i: usize| results.iter().filter(|(p, saved)| *p && saved[i]).count() as f32 / possible as f32;
    let extra = results.iter().filter(|(p, saved)| !*p && saved[2]).count();
    println!("{possible} of {cases} falls can be survived; level 9 also survived {extra} others");
    println!("survived: level 1 {:.3}, level 5 {:.3}, level 9 {:.3}", rate(0), rate(1), rate(2));
    for (i, _) in results.iter().enumerate().filter(|(_, (p, saved))| *p && !saved[2]).take(8) {
        println!("  level 9 falls from seed {i}: {:?}", cast_away(&data, i as u64).fighters[0].pos);
    }
    assert!(possible > cases / 4);
    assert!(rate(2) >= 0.97, "level 9 must take nearly every way back");
    assert!(rate(0) >= 0.85, "even level 1 knows how to come back");
}
