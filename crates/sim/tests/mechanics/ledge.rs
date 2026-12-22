use crate::harness::*;
use sim::data::Slot;
use sim::*;

/// Fighter 0 falls next to the left ledge and grabs it on this tick.
fn grab_ledge(from_y: f32) -> Game {
    let mut g = Game::new();
    g.float(0, -85.0, from_y, 1.0);
    g.step();
    assert_eq!((g.f(0).action, g.f(0).ledge), (Action::LedgeSnap, 0));
    g
}

#[test]
fn a_snap_lasts_nineteen_frames() {
    let mut g = grab_ledge(-10.0);
    assert_eq!((g.f(0).pos, g.f(0).facing, g.f(0).length), (vec2(-83.0, -15.0), 1.0, 19));
    assert!(g.saw(|e| matches!(e, Event::LedgeGrabbed { fighter: 0, .. })));
    g.held[0] = JUMP;
    assert_eq!(g.until_action(0, Action::LedgeJump), 20, "acts on frame 20");
}

#[test]
fn ledge_intangibility_follows_airtime_and_percent() {
    for (airtime, percent, total) in [(0, 0.0, 63), (299, 0.0, 122), (0, 120.0, 23), (149, 60.0, 70)] {
        let mut g = Game::new();
        g.float(0, -85.0, -10.0, 1.0);
        g.f_mut(0).airtime = airtime;
        g.f_mut(0).percent = percent;
        g.step();
        let mut frames = 0;
        g.step();
        while g.f(0).intangible > 0 {
            frames += 1;
            g.step();
        }
        // One tick was spent falling before the grab.
        let expected = sim::knockback::ledge_intangibility(airtime + 1, percent);
        assert_eq!(frames, expected);
        assert!((total..=total + 1).contains(&frames), "{frames} for {total}");
    }
}

#[test]
fn grabbing_from_below_leaves_two_open_frames() {
    let mut g = grab_ledge(-16.5);
    let mut open = Vec::new();
    for frame in 1..=63 {
        g.step();
        if g.f(0).intangible == 0 {
            open.push(frame);
        }
    }
    assert_eq!(open, [1, 2]);
    g.step();
    assert_eq!(g.f(0).intangible, 0);
}

#[test]
fn the_ledge_is_not_grabbed_holding_down_attacking_or_too_far() {
    let mut g = Game::new();
    g.float(0, -85.0, -10.0, 1.0);
    g.held[0] = DOWN;
    g.run(3);
    assert_eq!(g.f(0).ledge, NONE);

    let mut g = Game::new();
    g.float(0, -85.0, -5.0, 1.0);
    g.start_move(0, Slot::AirNeutral);
    g.run(5);
    assert_eq!(g.f(0).ledge, NONE);

    // 9 units of reach in front, 60% of it behind.
    for (x, facing, grabs) in [(-88.9, 1.0, true), (-89.2, 1.0, false), (-85.3, -1.0, true), (-85.6, -1.0, false)] {
        let mut g = Game::new();
        g.float(0, x, -10.0, facing);
        g.step();
        assert_eq!(g.f(0).ledge != NONE, grabs, "at {x} facing {facing}");
    }
}

#[test]
fn both_ledges_mirror_each_other() {
    let mut g = Game::new();
    g.float(0, -85.0, -10.0, 1.0);
    g.float(1, 85.0, -10.0, -1.0);
    g.step();
    assert_eq!((g.f(0).ledge, g.f(1).ledge), (0, 1));
    assert_eq!(g.f(0).pos, g.f(1).pos.faced(-1.0));
}

#[test]
fn five_ways_off_the_ledge() {
    // Input, action, last intangible frame, frames before acting, landing distance from the corner.
    let options: [(Input, Action, u16, u32, f32); 4] = [
        (RIGHT, Action::LedgeGetup, 33, 34, 7.0),
        (SHIELD, Action::LedgeRoll, 25, 45, 34.0),
        (ATTACK, Action::Move, 26, 55, 3.0),
        (JUMP, Action::LedgeJump, 12, 14, 1.0),
    ];
    for (input, action, protected, total, distance) in options {
        let mut g = grab_ledge(-10.0);
        g.run(19 + 10);
        assert_eq!(g.f(0).action, Action::LedgeHang);
        g.tap(0, input);
        assert_eq!((g.f(0).action, g.f(0).frame), (action, 1), "{input:?}");
        let mut last = 0;
        for frame in 1..=total {
            if g.f(0).intangible > 0 {
                last = frame;
            }
            assert_eq!(g.f(0).action, action, "{input:?} on frame {frame}");
            g.step();
        }
        assert_eq!(last as u16, protected, "{input:?}");
        assert_eq!(g.f(0).ledge, NONE);
        if action == Action::LedgeJump {
            assert_eq!(g.f(0).action, Action::Air);
            assert!(g.f(0).vel.y > 2.0);
        } else {
            assert_eq!(g.f(0).action, Action::Idle);
            close(g.f(0).pos.x, -80.0 + distance, 1e-3);
            assert!(g.f(0).grounded());
        }
    }
    for (input, fast) in [(LEFT, false), (DOWN, true)] {
        let mut g = grab_ledge(-10.0);
        g.run(29);
        g.tap(0, input);
        assert_eq!((g.f(0).action, g.f(0).intangible, g.f(0).fast_fall), (Action::Air, 0, fast));
    }
}

#[test]
fn a_stick_held_since_the_snap_does_not_climb() {
    let mut g = Game::new();
    g.float(0, -85.0, -10.0, 1.0);
    g.held[0] = RIGHT;
    g.run(300);
    assert_eq!(g.f(0).action, Action::LedgeHang);
    g.held[0] = NEUTRAL;
    g.step();
    g.held[0] = RIGHT;
    g.step();
    assert_eq!(g.f(0).action, Action::LedgeGetup);
}

/// Hangs from the ledge with this stick since before the grab, and tap jump off: up is an option of the ledge itself.
fn hanging(held: Input) -> Game {
    let mut g = Game::new();
    g.f_mut(0).controls.tap_jump = false;
    g.float(0, -85.0, -10.0, 1.0);
    g.held[0] = held;
    g.run(10);
    assert_eq!(g.f(0).action, Action::LedgeSnap);
    g
}

#[test]
fn up_jumps_from_the_ledge_however_it_is_pushed() {
    // Slowly.
    let mut g = hanging(NEUTRAL);
    g.run(20);
    for y in 1..=20 {
        g.tap(0, tilt(0, 6 * y));
    }
    assert_eq!(g.f(0).action, Action::LedgeJump, "a slow push");

    // During the snap, and held until its end.
    let mut g = hanging(NEUTRAL);
    g.held[0] = UP;
    g.until_action(0, Action::LedgeJump);
    assert_eq!(g.f(0).length, 14);

    // Since before the grab, which would undo every recovery aimed up: it has to be pushed again.
    let mut g = hanging(UP);
    g.run(300);
    assert_eq!(g.f(0).action, Action::LedgeHang);
    g.tap(0, tilt(0, 60));
    g.tap(0, UP);
    assert_eq!(g.f(0).action, Action::LedgeJump, "pushed again");
}

#[test]
fn a_stick_resting_slightly_tilted_does_not_block_the_ledge_options() {
    for (rest, push, action) in [
        (tilt(0, 40), UP, Action::LedgeJump),
        (tilt(40, 0), RIGHT, Action::LedgeGetup),
        (tilt(-40, 0), LEFT, Action::Air),
        (tilt(0, -40), DOWN, Action::Air),
    ] {
        let mut g = hanging(rest);
        g.run(290);
        assert_eq!(g.f(0).action, Action::LedgeHang);
        g.tap(0, push);
        assert_eq!(g.f(0).action, action, "{push:?}");
    }
}

#[test]
fn a_hang_ends_in_a_tumble() {
    let mut g = grab_ledge(-10.0);
    assert_eq!(g.until_action(0, Action::Tumble), 19 + 360 + 1);
}

#[test]
fn letting_go_locks_the_ledge_for_44_frames() {
    let mut g = grab_ledge(-10.0);
    g.run(29);
    g.tap(0, LEFT);
    let mut ticks = 0;
    while g.f(0).ledge == NONE {
        // Stays within reach.
        g.f_mut(0).pos = vec2(-85.0, -10.0);
        g.f_mut(0).vel = Vec2::ZERO;
        g.step();
        ticks += 1;
    }
    assert_eq!(ticks, 44);
    assert_eq!((g.f(0).ledge_grabs, g.f(0).intangible), (2, 0), "no protection the second time");
}

#[test]
fn six_grabs_then_the_ledge_refuses() {
    let mut g = Game::new();
    let lengths = [19, 19, 20, 22, 23, 25];
    let shares = [1.0, 0.8, 0.5, 0.0, 0.0, 0.0];
    for (length, share) in lengths.into_iter().zip(shares) {
        g.float(0, -85.0, -10.0, 1.0);
        g.f_mut(0).ledge_lock = 0;
        g.step();
        assert_eq!((g.f(0).action, g.f(0).length), (Action::LedgeSnap, length));
        g.until_action(0, Action::LedgeHang);
        g.f_mut(0).intangible = 0;
        g.tap(0, SHIELD);
        assert_eq!((g.f(0).action, g.f(0).intangible), (Action::LedgeRoll, (25.0 * share) as u16));
        g.f_mut(0).ledge = NONE;
    }
    g.float(0, -85.0, -10.0, 1.0);
    g.f_mut(0).ledge_lock = 0;
    g.run(3);
    assert_eq!(g.f(0).ledge, NONE);
}

#[test]
fn grabbing_an_occupied_ledge_throws_the_holder_off() {
    let mut g = grab_ledge(-10.0);
    g.run(30);
    g.float(1, -85.0, -10.0, 1.0);
    g.step();
    assert_eq!((g.f(1).action, g.f(1).ledge), (Action::LedgeSnap, 0));
    assert_eq!((g.f(0).action, g.f(0).ledge, g.f(0).intangible), (Action::LedgeTrumped, NONE, 0));
    close(g.f(0).vel.x, -0.9, 1e-5);
    g.held[0] = JUMP;
    assert_eq!(g.until_action(0, Action::AirJump), 29, "28 frames without control");
    // No protection on the next grab before landing.
    g.f_mut(1).ledge = NONE;
    g.stand(1, 0.0, 0.0, 1.0);
    g.held[0] = NEUTRAL;
    g.float(0, -85.0, -10.0, 1.0);
    g.f_mut(0).ledge_grabs = 0;
    g.step();
    assert_eq!((g.f(0).action, g.f(0).intangible), (Action::LedgeSnap, 0));
}

#[test]
fn an_option_buffered_during_the_snap_avoids_the_trump() {
    let mut g = grab_ledge(-10.0);
    g.run(14);
    g.held[0] = JUMP;
    g.float(1, -85.0, -10.0, 1.0);
    g.step();
    assert_eq!((g.f(0).action, g.f(1).action), (Action::LedgeSnap, Action::LedgeSnap));
    g.run(5);
    assert_eq!(g.f(0).action, Action::LedgeJump);
}

#[test]
fn an_option_that_expires_before_the_end_of_the_snap_does_not_save_from_a_trump() {
    let mut g = grab_ledge(-10.0);
    g.tap(0, JUMP);
    g.held[0] = NEUTRAL;
    g.float(1, -85.0, -10.0, 1.0);
    g.step();
    assert_eq!((g.f(0).action, g.f(1).action), (Action::LedgeSnap, Action::LedgeSnap));
    // Grabbed on tick 0, so the snap ends on tick 20.
    g.run(17);
    assert_eq!(g.f(0).action, Action::LedgeSnap);
    g.step();
    assert_eq!((g.f(0).action, g.f(0).ledge, g.f(1).ledge), (Action::LedgeTrumped, NONE, 0));
}

#[test]
fn a_postponed_trump_is_dropped_when_the_other_fighter_is_gone() {
    let mut g = grab_ledge(-10.0);
    g.tap(0, JUMP);
    g.held[0] = NEUTRAL;
    g.float(1, -85.0, -10.0, 1.0);
    g.step();
    g.f_mut(1).ledge = NONE;
    g.stand(1, 0.0, 0.0, 1.0);
    g.run(18);
    assert_eq!((g.f(0).action, g.f(0).ledge), (Action::LedgeHang, 0));
}

#[test]
fn one_fighter_keeps_a_ledge_reached_together_whatever_its_slot() {
    for near in 0..2 {
        let mut g = Game::new();
        g.float(near, -84.0, -10.0, 1.0);
        g.float(1 - near, -87.0, -10.0, 1.0);
        g.step();
        assert_eq!(g.f(near).action, Action::LedgeSnap);
        assert_eq!(g.f(1 - near).action, Action::LedgeTrumped);
    }
}

#[test]
fn a_directional_air_dodge_grabs_the_ledge_from_frame_24() {
    let mut g = Game::new();
    g.float(0, -85.0, -5.0, 1.0);
    g.held[0] = with(LEFT, SHIELD);
    g.step();
    for _ in 2..24 {
        g.f_mut(0).pos = vec2(-85.0, -10.0);
        g.step();
        assert_eq!(g.f(0).action, Action::AirDodge);
    }
    g.f_mut(0).pos = vec2(-85.0, -10.0);
    g.step();
    assert_eq!(g.f(0).action, Action::LedgeSnap);
}
