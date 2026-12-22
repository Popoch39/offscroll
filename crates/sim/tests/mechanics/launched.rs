//! A launched body turns with its flight, and so do its hurtboxes.

use crate::harness::*;
use sim::combat::hurtboxes;
use sim::data::*;
use sim::math::angle_of;
use sim::*;

/// Fighter 1 flies in tumble, with its body already turned this way.
fn flying(at: Vec2, launch: Vec2, heading: f32) -> Game {
    let mut g = Game::new();
    g.float(1, at.x, at.y, 1.0);
    let f = g.f_mut(1);
    f.start_late(Action::Hitstun, 60);
    f.launch = launch;
    f.launch_decay = sim::knockback::launch_decay(launch);
    f.launch_speed = launch.length();
    f.tumble = true;
    f.clock = sim::knockback::HitstunClock::steady();
    f.heading = heading;
    g
}

/// How far the body reaches above the position of a fighter.
fn top(g: &Game) -> f32 {
    let f = g.f(1);
    hurtboxes(&g.data, f).map(|c| c.a.y.max(c.b.y) + c.r).fold(0.0, f32::max) - f.pos.y
}

#[test]
fn the_same_attack_hits_an_upright_body_and_passes_over_a_flat_one() {
    // Rising, leaning a little on its back, and flying backward: almost 14 units tall against 6.
    for (launch, heading, hits) in [(vec2(0.0, 3.0), 90.0, true), (vec2(-3.0, 0.0), 180.0, false)] {
        let mut g = flying(vec2(0.0, 80.0), launch, heading);
        g.run(10);
        // Where the body is on the next tick.
        let mut next = Game::new();
        next.state = g.state;
        next.step();
        assert_eq!(top(&next) > 13.0, hits, "{}", top(&next));
        let at = next.f(1).pos;
        // The hitbox reaches from 8 to 16 units above the feet of its target.
        g.float(0, at.x - 8.0, at.y + 5.0, 1.0);
        g.start_move(0, Slot::AirNeutral);
        g.f_mut(0).frame = 2;
        g.step();
        assert_eq!(g.saw(|e| matches!(e, Event::Hit { victim: 1, .. })), hits, "launched toward {launch:?}");
    }
}

#[test]
fn a_hit_turns_the_body_at_once_then_it_rolls_at_a_limited_pace() {
    let mut g = Game::new();
    g.face_off();
    g.f_mut(1).percent = 120.0;
    g.start_move(0, Slot::SmashForward);
    g.until_hit();
    let f = g.f(1);
    let (launch, facing) = (f.launch, f.facing);
    close(f.heading, angle_of(launch.faced(facing) - vec2(0.9, 0.0)), 1e-3);
    let mut last = f.heading;
    while g.f(1).action == Action::Hitstun {
        let turn = (g.f(1).heading - last).abs();
        assert!(turn.min(360.0 - turn) <= 11.0 + 1e-3, "turned by {turn}");
        last = g.f(1).heading;
        g.step();
    }
}

#[test]
fn a_heading_stays_in_one_turn_whatever_the_launch() {
    let speeds = [0.0, -0.0, 1e-30, -1e-30, 1e-7, -1e-7, 0.9, -0.9, 3.0, -3.0, 75.0, -75.0];
    for x in speeds {
        for y in speeds {
            for heading in [0.0, 1e-6, 180.0, 359.99997] {
                let mut g = flying(vec2(0.0, 20.0), vec2(x, y), heading);
                for _ in 0..5 {
                    g.step();
                    let heading = g.f(1).heading;
                    assert!((0.0..360.0).contains(&heading), "{heading} for ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn a_body_that_is_no_longer_flying_forgets_its_heading() {
    let fresh = Fighter::default().heading;
    let launch = vec2(1.0, -1.0);
    // Lands without a tech, then with one.
    for (input, action) in [(NEUTRAL, Action::Bounce), (SHIELD, Action::TechPlace)] {
        let mut g = flying(vec2(0.0, 6.0), launch, 20.0);
        g.tap(1, input);
        if g.f(1).action != action {
            g.until_action(1, action);
        }
        assert_eq!(g.f(1).heading, fresh, "{action:?}");
    }
    // Techs a wall.
    let mut g = flying(vec2(-90.0, -40.0), vec2(3.0, 0.0), 20.0);
    g.tap(1, SHIELD);
    g.until_action(1, Action::TechWall);
    assert_eq!(g.f(1).heading, fresh);
    // Grabs a ledge once out of hitstun.
    let mut g = flying(vec2(-85.0, -10.0), vec2(0.0, -0.1), 20.0);
    g.f_mut(1).start(Action::Tumble, 0);
    g.f_mut(1).tumble = true;
    g.until_action(1, Action::LedgeSnap);
    assert_eq!(g.f(1).heading, fresh);
    // Dies, and comes back.
    let mut g = flying(vec2(239.0, 50.0), vec2(5.0, 0.0), 20.0);
    g.step();
    assert_eq!((g.f(1).action, g.f(1).heading), (Action::Dead, fresh));
    g.until_action(1, Action::RespawnWait);
    assert_eq!(g.f(1).heading, fresh);
}

#[test]
fn a_tech_does_not_depend_on_how_the_body_is_turned() {
    let landing = |heading: f32| {
        let mut g = flying(vec2(0.0, 12.0), vec2(0.0, -1.0), heading);
        g.held[1] = SHIELD;
        g.until_action(1, Action::TechPlace)
    };
    assert_eq!([90.0, 180.0, 270.0].map(landing), [landing(0.0); 3]);
}

#[test]
fn a_body_that_falls_flat_can_be_jab_locked() {
    let mut g = flying(vec2(5.0, 8.0), vec2(0.0, -1.0), 180.0);
    g.until_action(1, Action::Lying);
    g.f_mut(1).percent = 0.0;
    let x = g.f(1).pos.x;
    g.stand(0, x - 10.0, 0.0, 1.0);
    g.start_move(0, Slot::TiltDown);
    g.until_hit();
    assert_eq!((g.f(1).action, g.f(1).jab_locks), (Action::JabLock, 1));
}
