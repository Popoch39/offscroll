//! Movement techniques that reward practice: wavedash, waveland, slide, pivot smash and skid dash.

use crate::harness::*;
use sim::data::Slot;
use sim::*;

/// Stick aimed this many degrees below the horizontal, on one side.
fn below(degrees: f32, side: f32) -> Input {
    let aim = sim::math::polar(-degrees, 1.0);
    Input::new(vec2(aim.x * side, aim.y), 0)
}

/// Jumps, then air dodges on the first frame in the air. Returns the game on the tick it lands, and the ticks it took.
fn wavedash(g: &mut Game, aim: Input) -> u32 {
    g.tap(0, JUMP);
    g.held[0] = aim;
    g.step();
    g.tap(0, with(aim, SHIELD));
    let ticks = 3 + g.until_action(0, Action::Land);
    g.held[0] = NEUTRAL;
    ticks
}

#[test]
fn a_perfect_wavedash_lands_on_the_tick_it_takes_off() {
    for side in [1.0, -1.0] {
        let mut g = Game::new();
        g.stand(0, 0.0, 0.0, 1.0);
        assert_eq!(wavedash(&mut g, below(45.0, side)), 4, "three frames of jumpsquat, then the ground");
        let mut last = g.f(0).pos.x;
        assert!(last * side >= 0.0, "no step back");
        for _ in 0..10 {
            g.step();
            assert!((g.f(0).pos.x - last) * side > 0.0, "slides all along");
            assert_eq!(g.f(0).facing, 1.0);
            last = g.f(0).pos.x;
        }
        g.held[0] = SHIELD;
        g.step();
        assert_eq!(g.f(0).action, Action::Shield, "free after ten frames of lag");
    }
}

#[test]
fn a_shallower_wavedash_goes_farther() {
    let slide = |degrees| {
        let mut g = Game::new();
        g.stand(0, 0.0, 0.0, 1.0);
        wavedash(&mut g, below(degrees, 1.0));
        g.run(60);
        g.f(0).pos.x
    };
    let slides = [80.0, 60.0, 45.0, 30.0, 15.0].map(slide);
    assert!(slides.is_sorted_by(|a, b| a + 1.0 < *b), "{slides:?}");
}

#[test]
fn a_dodge_aimed_too_flat_still_winds_up() {
    for (degrees, forward) in [(5.0, false), (15.0, true)] {
        let mut g = Game::new();
        g.float(0, 0.0, 60.0, 1.0);
        g.tap(0, with(below(degrees, 1.0), SHIELD));
        assert_eq!(g.f(0).vel.x > 0.0, forward, "{degrees} degrees");
    }
}

#[test]
fn wavedashes_in_a_row_do_not_get_shorter() {
    let mut g = Game::new();
    let mut slides = Vec::new();
    for _ in 0..6 {
        g.stand(0, 0.0, 0.0, 1.0);
        wavedash(&mut g, below(30.0, 1.0));
        g.run(10);
        assert_eq!(g.f(0).dodge_stale, 0);
        slides.push(g.f(0).pos.x);
        g.run(1);
    }
    assert!(slides.iter().all(|s| (s - slides[0]).abs() < 1e-3), "{slides:?}");
}

#[test]
fn a_waveland_slides_on_a_platform_and_off_its_edge() {
    let mut g = Game::new();
    g.float(0, 10.0, 47.2 + 4.0, 1.0);
    g.tap(0, with(below(30.0, 1.0), SHIELD));
    g.until_action(0, Action::Land);
    assert_eq!((g.f(0).pos.y, g.f(0).length), (47.2, 10));
    // The edge cancels what is left of the landing lag, and gives the dodge and the jump back.
    let ticks = g.until_action(0, Action::Air);
    assert!(ticks < 10, "after {ticks}");
    assert!(!g.f(0).air_dodged && g.f(0).jumps_left == 1);
}

#[test]
fn down_during_a_dash_slides_into_a_crouch_that_can_shield() {
    for shown in 1..=9 {
        let mut g = Game::new();
        g.stand(0, 0.0, 0.0, 1.0);
        g.held[0] = RIGHT;
        g.run(shown);
        g.held[0] = DOWN;
        g.step();
        let slides = shown + 1 >= 7;
        assert_eq!(g.f(0).action == Action::Crouch, slides, "after {shown}");
        if slides {
            assert!(g.f(0).vel.x > 1.5, "keeps its speed");
            g.held[0] = SHIELD;
            g.step();
            assert_eq!(g.f(0).action, Action::Shield);
        }
    }
}

#[test]
fn a_smash_right_after_a_dash_dance_reversal_slides_backward() {
    // The attack comes on this frame of the dash the other way.
    for (frame, slides) in [(2, true), (3, true), (4, false)] {
        let mut g = Game::new();
        g.stand(0, 0.0, 0.0, 1.0);
        g.held[0] = RIGHT;
        g.run(4);
        g.held[0] = LEFT;
        g.run(frame - 1);
        assert_eq!((g.f(0).action, g.f(0).facing), (Action::Dash, -1.0));
        g.tap(0, with(LEFT, ATTACK));
        let f = g.f(0);
        assert_eq!((f.mv, f.facing), (Slot::SmashForward as u8, -1.0));
        assert_eq!(f.vel.x > 1.0, slides, "on frame {frame}: {}", f.vel.x);
    }
    // A first dash is no reversal of another, even when it turns the fighter around.
    let mut g = Game::new();
    g.held[0] = LEFT;
    g.step();
    g.tap(0, with(LEFT, ATTACK));
    assert_eq!((g.f(0).mv, g.f(0).vel.x), (Slot::SmashForward as u8, 0.0));
}

#[test]
fn a_skid_dashes_again_from_its_fifth_frame() {
    for (skid, frame) in [(1, 5), (6, 7)] {
        let mut g = Game::new();
        g.stand(0, -60.0, 0.0, 1.0);
        g.held[0] = RIGHT;
        g.run(20);
        g.held[0] = NEUTRAL;
        g.run(skid);
        assert_eq!((g.f(0).action, g.f(0).frame), (Action::RunStop, skid as u16));
        g.held[0] = RIGHT;
        assert_eq!(skid + g.until_action(0, Action::Dash), frame);
    }
}
