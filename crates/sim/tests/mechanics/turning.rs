//! Turning around at speed: back and forth on the stick, and the reverse aerial rush (run, turn, jump, back aerial).
//! A real stick or two keys take a few ticks to go from one side to the other, so these inputs do too.

use crate::harness::*;
use sim::data::Slot;
use sim::*;

/// Runs to the right, long enough to be out of the initial dash.
fn running() -> Game {
    let mut g = Game::new();
    g.stand(0, -40.0, 0.0, 1.0);
    g.held[0] = RIGHT;
    g.run(20);
    assert_eq!(g.f(0).action, Action::Run);
    g
}

/// Ways to go from right to left: ticks spent between both ends.
const CROSSINGS: [&[i8]; 6] = [&[], &[0], &[0, 0, 0], &[50, -50], &[60, 0, -60], &[70, 10, -35, -80]];

fn cross(g: &mut Game, way: &[i8]) {
    for x in way {
        g.tap(0, tilt(*x, 0));
    }
    g.held[0] = LEFT;
}

#[test]
fn a_run_turns_around_however_the_stick_crosses_the_center() {
    for way in CROSSINGS {
        let mut g = running();
        cross(&mut g, way);
        g.step();
        assert_eq!((g.f(0).action, g.f(0).facing), (Action::RunTurn, -1.0), "{way:?}");
    }
}

#[test]
fn a_released_run_still_skids_to_a_stop() {
    // A stick let go springs a little past the center.
    let mut g = running();
    g.held[0] = NEUTRAL;
    g.step();
    g.tap(0, tilt(-45, 0));
    assert_eq!((g.f(0).action, g.f(0).facing), (Action::RunStop, 1.0));
}

#[test]
fn a_released_run_attacks_as_if_standing() {
    let attacks = [
        (NEUTRAL, Slot::Jab),
        (tilt(60, 0), Slot::TiltForward),
        (tilt(0, 60), Slot::TiltUp),
        (tilt(0, -60), Slot::TiltDown),
    ];
    // From the very tick the stick is let go to the last one of the skid.
    for released in 0..=19 {
        for (stick, slot) in attacks {
            // A stick still pushed forward has not let go of the run.
            if released == 0 && slot == Slot::TiltForward {
                continue;
            }
            let mut g = running();
            g.held[0] = NEUTRAL;
            g.run(released);
            g.tap(0, with(stick, ATTACK));
            let f = g.f(0);
            assert_eq!((f.action, f.mv, f.facing), (Action::Move, slot as u8, 1.0), "{slot:?}, {released} ticks later");
        }
    }
}

#[test]
fn a_run_still_held_gives_a_dash_attack() {
    let mut g = running();
    g.tap(0, with(RIGHT, ATTACK));
    assert_eq!((g.f(0).action, g.f(0).mv), (Action::Move, Slot::DashAttack as u8));
}

#[test]
fn a_reverse_aerial_rush_ends_in_a_back_aerial_that_keeps_its_speed() {
    for way in CROSSINGS {
        for wait in 0..=8 {
            let mut g = running();
            cross(&mut g, way);
            g.run(wait);
            g.tap(0, with(LEFT, JUMP));
            // Back to the direction of the run, for the drift and the aerial.
            g.held[0] = RIGHT;
            g.until_action(0, Action::Air);
            g.tap(0, with(RIGHT, ATTACK));
            let f = g.f(0);
            assert_eq!((f.action, f.mv, f.facing), (Action::Move, Slot::AirBack as u8, -1.0), "{way:?}, {wait}");
            // Every tick of the turn brakes, so only a quick jump goes far.
            assert!(wait > 3 || f.vel.x > 0.5, "{way:?}, {wait}: goes on to the right, not {}", f.vel.x);
        }
    }
}

#[test]
fn a_turn_waiting_for_the_end_of_a_dash_still_comes_before_a_jump() {
    for shown in 1..=10 {
        let mut g = Game::new();
        g.held[0] = RIGHT;
        g.run(shown);
        g.held[0] = LEFT;
        g.step();
        g.tap(0, with(LEFT, JUMP));
        assert_eq!((g.f(0).action, g.f(0).facing), (Action::JumpSquat, -1.0), "after {shown}");
    }
}

#[test]
fn a_flick_during_a_turnaround_waits_for_frame_ten_then_dashes() {
    for early in 1..=12 {
        let mut g = running();
        g.held[0] = LEFT;
        g.run(early);
        g.held[0] = RIGHT;
        let ticks = early + g.until_action(0, Action::Dash);
        assert_eq!((g.f(0).facing, g.f(0).frame), (1.0, 1));
        assert_eq!(ticks, (early + 1).max(10), "flicked after {early}");
    }
}

/// Initial dashes: the ends of the range in `docs/mechanics.md`, and our two fighters.
const DASHES: [u16; 4] = [7, 10, 13, 15];

#[test]
fn a_short_flick_during_a_dash_is_kept_after_the_stick_is_let_go() {
    for dash in DASHES {
        // From a standstill, then as a reversal, which lasts two frames longer.
        for (first, side, length) in [(None, 1.0, dash), (Some(RIGHT), -1.0, dash + 2)] {
            for shown in 1..=length {
                for held in 1..=3 {
                    let mut g = Game::new();
                    g.data.fighters[0].attributes.dash_frames = dash;
                    if let Some(first) = first {
                        g.tap(0, first);
                    }
                    let (there, back) = if side > 0.0 { (RIGHT, LEFT) } else { (LEFT, RIGHT) };
                    g.held[0] = there;
                    g.run(shown.into());
                    assert_eq!((g.f(0).action, g.f(0).length, g.f(0).facing), (Action::Dash, length, side));
                    g.held[0] = back;
                    g.run(held);
                    g.held[0] = NEUTRAL;
                    g.run(u32::from(length + 1 - shown).saturating_sub(held));
                    let f = g.f(0);
                    let case = format!("dash of {length}, flicked after {shown} for {held}");
                    assert_eq!((f.action, f.facing), (Action::Dash, -side), "{case}");
                    assert!(f.vel.x * side < 0.0, "{case}");
                }
            }
        }
    }
}

#[test]
fn a_short_flick_during_a_turnaround_is_kept_too() {
    for early in 1..=12 {
        let mut g = running();
        g.held[0] = LEFT;
        g.run(early);
        g.tap(0, RIGHT);
        g.held[0] = NEUTRAL;
        g.run(9);
        assert_eq!((g.f(0).action, g.f(0).facing), (Action::Dash, 1.0), "flicked after {early}");
    }
}

#[test]
fn a_flick_back_then_forward_then_a_jump_is_a_reverse_aerial_rush_from_a_dash_too() {
    for dash in DASHES {
        // From the sixth frame on, the dash cannot turn at once. On its last two it ends while the stick is back: that
        // starts a dash the other way, and pushing forward again is a dash dance.
        for shown in (6..=30).filter(|shown| !(dash - 1..=dash).contains(shown)) {
            let mut g = Game::new();
            g.data.fighters[0].attributes.dash_frames = dash;
            g.stand(0, -40.0, 0.0, 1.0);
            g.held[0] = RIGHT;
            g.run(shown.into());
            g.held[0] = LEFT;
            g.run(2);
            g.held[0] = RIGHT;
            g.step();
            g.tap(0, with(RIGHT, JUMP));
            g.until_action(0, Action::Air);
            g.tap(0, with(RIGHT, ATTACK));
            let f = g.f(0);
            assert_eq!((f.mv, f.facing), (Slot::AirBack as u8, -1.0), "dash of {dash}, flicked after {shown}");
        }
    }
}

#[test]
fn a_stick_let_go_starts_no_dash_and_no_run_turnaround() {
    // It springs past the center for a tick or two, up to half of its range. At half of its range, a fighter who
    // already stands may still face that way, as after any push.
    for ticks in 1..=40 {
        for spring in [[-30, 0], [-60, 0], [-60, -30]] {
            let mut g = Game::new();
            g.stand(0, -40.0, 0.0, 1.0);
            g.held[0] = RIGHT;
            g.run(ticks);
            g.tap(0, NEUTRAL);
            g.held[0] = NEUTRAL;
            for x in spring {
                g.tap(0, tilt(x, 0));
            }
            for _ in 0..30 {
                let f = g.f(0);
                let turned = f.facing < 0.0 && matches!(f.action, Action::Dash | Action::Run | Action::RunTurn);
                assert!(!turned, "let go after {ticks}, {spring:?}: {:?}", f.action);
                g.step();
            }
        }
    }
}

#[test]
fn a_flick_does_not_get_older_during_hitlag() {
    use sim::input::{Controls, InputBuffer};
    let mut b = InputBuffer::default();
    b.read(LEFT, &Controls::default(), false);
    for _ in 0..20 {
        b.read(NEUTRAL, &Controls::default(), true);
    }
    assert_eq!(b.push_age(-1.0), 0);
    b.read(NEUTRAL, &Controls::default(), false);
    assert_eq!(b.push_age(-1.0), 1);
    b.clear();
    assert_eq!(
        b,
        InputBuffer {
            now: b.now,
            tilt_age: b.tilt_age,
            last_side: b.last_side,
            last_side_age: b.last_side_age,
            ..InputBuffer::default()
        }
    );
}

#[test]
fn a_used_flick_does_not_turn_a_later_jump() {
    // Left, then right at once: the jump goes with the dash.
    let mut g = Game::new();
    g.held[0] = LEFT;
    g.run(3);
    g.held[0] = RIGHT;
    g.run(3);
    g.tap(0, with(RIGHT, JUMP));
    assert_eq!((g.f(0).action, g.f(0).facing), (Action::JumpSquat, 1.0));
}

/// Longest time a turn can wait: the rest of a reversed dash or the start of a turnaround, then one tick.
fn longest_wait(dash: u16) -> u32 {
    u32::from((dash + 2).max(10)) + 1
}

/// After the last flick, held or let go, the fighter must face it and have moved that way.
fn ends_on_the_last_side(g: &mut Game, dash: u16, side: f32, release: bool, case: &str) {
    if release {
        g.held[0] = NEUTRAL;
    }
    let mut moved = g.f(0).facing == side && g.f(0).vel.x * side > 0.0;
    for _ in 0..longest_wait(dash) {
        g.f_mut(0).pos.x = 0.0;
        g.step();
        moved |= g.f(0).facing == side && g.f(0).vel.x * side > 0.0;
    }
    assert_eq!(g.f(0).facing, side, "{case}: {:?}", g.f(0).action);
    assert!(moved, "{case}: never moved that way");
}

#[test]
fn the_last_flick_is_never_lost_at_any_rhythm_on_either_side() {
    for dash in DASHES {
        for way in CROSSINGS {
            for period in way.len() as u32 + 1..=30 {
                for (flicks, first) in (1..=12).flat_map(|n| [(n, 1.0), (n, -1.0)]) {
                    for release in [false, true] {
                        let mut g = Game::new();
                        g.data.fighters[0].attributes.dash_frames = dash;
                        let mut side: f32 = first;
                        for flick in 0..flicks {
                            if flick > 0 {
                                side = -side;
                            }
                            let sign = side as i8;
                            // Long rhythms cross the whole stage.
                            g.f_mut(0).pos.x = 0.0;
                            for x in way.iter().filter(|_| flick > 0) {
                                g.tap(0, tilt(-x * sign, 0));
                            }
                            g.held[0] = tilt(120 * sign, 0);
                            g.run(period - way.len() as u32);
                        }
                        let case = format!("dash {dash}, {way:?}, every {period}, {flicks} from {first}, {release}");
                        ends_on_the_last_side(&mut g, dash, side, release, &case);
                    }
                }
            }
        }
    }
}

#[test]
fn the_last_flick_is_never_lost_in_an_irregular_rhythm() {
    // A small generator of its own: the same sequence on every run.
    let mut seed = 0x2545_f491_u32;
    let mut draw = |below: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % below
    };
    for round in 0..3000 {
        let dash = DASHES[draw(4) as usize];
        let mut g = Game::new();
        g.data.fighters[0].attributes.dash_frames = dash;
        let mut side = if draw(2) == 0 { 1.0 } else { -1.0 };
        for _ in 0..=draw(12) {
            side = -side;
            g.f_mut(0).pos.x = 0.0;
            g.held[0] = NEUTRAL;
            g.run(draw(5));
            g.held[0] = if side > 0.0 { RIGHT } else { LEFT };
            g.run(1 + draw(25));
        }
        ends_on_the_last_side(&mut g, dash, side, round % 2 == 0, &format!("round {round}, dash {dash}"));
    }
}

#[test]
fn a_flick_turns_a_jump_for_nine_ticks_and_not_longer() {
    for (since, facing) in [(9, -1.0), (10, 1.0)] {
        let mut g = Game::new();
        g.stand(0, -40.0, 0.0, 1.0);
        g.held[0] = RIGHT;
        g.run(8);
        g.tap(0, LEFT);
        g.run(since - 1);
        g.tap(0, with(RIGHT, JUMP));
        assert_eq!((g.f(0).action, g.f(0).facing), (Action::JumpSquat, facing), "jumped {since} ticks after");
    }
}

#[test]
fn a_stick_that_springs_past_the_center_does_not_turn_a_standing_walking_or_running_fighter() {
    // Let go from full tilt, a stick swings past the center for a few ticks.
    let springs: [&[i8]; 4] = [&[-45], &[0, -55], &[40, -50, -30], &[70, 10, -35, -40]];
    for side in [1, -1] {
        for spring in springs {
            for held in [1, 14, 30] {
                for push in [70, 120] {
                    let mut g = Game::new();
                    g.stand(0, 0.0, 0.0, f32::from(side));
                    g.held[0] = tilt(push * side, 0);
                    g.run(held);
                    g.held[0] = NEUTRAL;
                    for x in spring {
                        g.tap(0, tilt(x * side, 0));
                        assert_eq!(g.f(0).facing, f32::from(side), "{spring:?} after {held} ticks at {push}");
                    }
                    g.run(30);
                    assert_eq!((g.f(0).action, g.f(0).facing), (Action::Idle, f32::from(side)));
                }
            }
        }
        // A light push that stays is meant, and so is a stronger one.
        for (x, wait) in [(40, 5), (70, 1)] {
            let mut g = Game::new();
            g.stand(0, 0.0, 0.0, f32::from(side));
            g.held[0] = tilt(70 * side, 0);
            g.run(10);
            g.held[0] = tilt(-x * side, 0);
            assert_eq!(g.until_action(0, Action::Turn), wait, "pushed to {x}");
        }
    }
}

#[test]
fn a_slow_push_still_walks_and_never_dashes() {
    for side in [1, -1] {
        let mut g = Game::new();
        for x in [36, 60, 84, 108] {
            g.tap(0, tilt(x * side, 0));
            assert_ne!(g.f(0).action, Action::Dash);
        }
        g.held[0] = tilt(120 * side, 0);
        for _ in 0..30 {
            g.step();
            assert!(matches!(g.f(0).action, Action::Walk | Action::Turn), "{:?}", g.f(0).action);
        }
    }
}

#[test]
fn a_run_turnaround_still_gives_a_pivot_grab_and_a_tilt() {
    for way in CROSSINGS {
        for (button, slot) in [(GRAB, Slot::PivotGrab), (ATTACK, Slot::TiltForward)] {
            let mut g = running();
            cross(&mut g, way);
            // Past the flick window of a smash.
            g.run(8);
            g.tap(0, with(LEFT, button));
            assert_eq!((g.f(0).mv, g.f(0).facing), (slot as u8, -1.0), "{way:?}");
        }
    }
}
