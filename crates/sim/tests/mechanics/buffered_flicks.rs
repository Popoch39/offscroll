//! Flicks of the stick made during a recovery, and let go before it ends.

use crate::harness::*;
use sim::data::Slot;
use sim::*;

/// Ways to be busy on the ground.
const RECOVERIES: [&str; 2] = ["move", "landing"];

/// Busy for a while. Returns the game and the number of ticks before the one that is free.
fn recovering(recovery: &str) -> (Game, u32) {
    let mut g = Game::new();
    g.stand(0, 0.0, 0.0, 1.0);
    if recovery == "move" {
        g.start_move(0, Slot::TiltUp);
    } else {
        g.f_mut(0).start_late(Action::Land, 20);
    }
    let left = g.f(0).length - g.f(0).frame;
    (g, left.into())
}

/// Holds an input for `held` ticks, `early` frames before the recovery ends, and stops on the first free frame.
fn flick(recovery: &str, input: Input, early: u32, held: u32) -> Game {
    let (mut g, left) = recovering(recovery);
    for tick in 0..=left {
        let on = tick + early >= left && tick + early < left + held;
        g.tap(0, if on { input } else { NEUTRAL });
    }
    g
}

#[test]
fn a_dash_flicked_and_let_go_during_a_recovery_comes_out() {
    for recovery in RECOVERIES {
        for (input, side) in [(RIGHT, 1.0), (LEFT, -1.0)] {
            for early in 0..=9 {
                for held in 1..=3 {
                    let g = flick(recovery, input, early, held);
                    let f = g.f(0);
                    let case = format!("{recovery}, {early} early, held {held}");
                    assert_eq!((f.action, f.facing, f.frame), (Action::Dash, side, 1), "{case}");
                }
            }
            assert_eq!(flick(recovery, input, 10, 1).f(0).action, Action::Idle, "{recovery}");
        }
    }
}

#[test]
fn a_dodge_asked_and_let_go_during_a_recovery_comes_out() {
    for recovery in RECOVERIES {
        for (stick, dodge) in [(RIGHT, Action::RollForward), (LEFT, Action::RollBack), (DOWN, Action::SpotDodge)] {
            for early in 0..=9 {
                for held in [1, 3, 30] {
                    let mut g = flick(recovery, with(stick, SHIELD), early, held);
                    assert_eq!(g.f(0).action, Action::Shield);
                    g.step();
                    assert_eq!(g.f(0).action, dodge, "{recovery}, {early} early, held {held}");
                }
            }
        }
    }
}

#[test]
fn a_flick_in_the_air_does_not_dash_after_landing() {
    let mut g = Game::new();
    g.float(0, 0.0, 3.0, 1.0);
    g.tap(0, RIGHT);
    assert!(!g.f(0).grounded());
    g.held[0] = NEUTRAL;
    let mut landed = false;
    for _ in 0..40 {
        g.step();
        landed |= g.f(0).grounded();
        assert_ne!(g.f(0).action, Action::Dash);
    }
    assert!(landed);
}

#[test]
fn a_newer_direction_replaces_a_buffered_dash() {
    let (mut g, left) = recovering("landing");
    g.run(left - 6);
    g.tap(0, RIGHT);
    g.held[0] = DOWN;
    g.run(6);
    assert_eq!(g.f(0).action, Action::Crouch);
}

#[test]
fn a_flick_let_go_before_the_shield_is_not_a_roll() {
    let (mut g, left) = recovering("landing");
    g.run(left - 6);
    g.tap(0, RIGHT);
    g.run(2);
    g.held[0] = SHIELD;
    g.run(6);
    assert_eq!(g.f(0).action, Action::Shield);
}
