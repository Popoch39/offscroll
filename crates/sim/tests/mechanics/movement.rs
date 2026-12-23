use crate::harness::*;
use sim::data::{Anim, Slot};
use sim::input::button;
use sim::pose::pose;
use sim::*;

/// Ticks spent in the air by a jump whose button is held for `hold` ticks.
fn airtime(hold: u32, fast_fall: bool) -> u32 {
    let mut g = Game::new();
    g.stand(0, 0.0, 0.0, 1.0);
    g.held[0] = JUMP;
    g.run(hold);
    g.held[0] = NEUTRAL;
    while g.f(0).grounded() {
        g.step();
    }
    let mut ticks = 1;
    loop {
        if fast_fall && g.f(0).vel.y <= 0.0 {
            g.held[0] = DOWN;
        }
        g.step();
        if g.f(0).grounded() {
            return ticks;
        }
        ticks += 1;
    }
}

#[test]
fn nobody_acts_before_the_countdown_ends() {
    let mut g = Game::new();
    assert_eq!(g.f(0).action, Action::Idle);
    g.held[0] = JUMP;
    g.step();
    assert_eq!((g.state.phase, g.f(0).action), (Phase::Fight, Action::JumpSquat));
    assert!(g.saw(|e| *e == Event::Countdown(0)));
}

#[test]
fn a_jump_leaves_the_ground_after_three_frames() {
    let mut g = Game::new();
    g.held[0] = JUMP;
    for frame in 1..=3 {
        g.step();
        assert_eq!((g.f(0).action, g.f(0).frame, g.f(0).pos.y), (Action::JumpSquat, frame, 0.0));
    }
    g.step();
    assert_eq!(g.f(0).action, Action::Air);
    assert!(g.f(0).pos.y > 0.0 && !g.f(0).grounded());
}

#[test]
fn air_times_match_the_reference_middleweight() {
    // Mario in `docs/mechanics.md`: short hop, full hop, and both with a fast fall.
    assert_eq!(airtime(1, false), 40);
    assert_eq!(airtime(4, false), 56);
    assert_eq!(airtime(1, true), 28);
    assert_eq!(airtime(4, true), 39);
}

#[test]
fn jump_heights_match_the_attributes() {
    for (hold, height) in [(1, 17.54), (4, 36.33)] {
        let mut g = Game::new();
        g.held[0] = JUMP;
        g.run(hold);
        g.held[0] = NEUTRAL;
        let mut top: f32 = 0.0;
        for _ in 0..70 {
            g.step();
            top = top.max(g.f(0).pos.y);
        }
        close(top, height, 0.1);
    }
}

#[test]
fn a_full_hop_does_most_of_its_climb_in_four_frames() {
    let mut g = Game::new();
    g.held[0] = JUMP;
    g.run(3 + 4);
    close(g.f(0).pos.y, 0.55 * 36.33, 1e-3);
}

#[test]
fn two_jump_buttons_make_a_single_short_hop() {
    let mut g = Game::new();
    g.held[0] = JUMP;
    g.step();
    g.held[0] = press(button::JUMP | button::JUMP_ALT);
    g.run(4);
    assert!(g.f(0).short_hop && g.f(0).jumps_left == 1);
    assert_eq!(g.f(0).action, Action::Air);
}

#[test]
fn the_midair_jump_works_once() {
    let mut g = Game::new();
    g.float(0, 0.0, 20.0, 1.0);
    g.f_mut(0).jumps_left = 1;
    g.tap(0, JUMP);
    assert_eq!((g.f(0).action, g.f(0).jumps_left), (Action::AirJump, 0));
    let start = 20.0;
    let mut top: f32 = 0.0;
    for _ in 0..40 {
        g.step();
        top = top.max(g.f(0).pos.y);
    }
    close(top - start, 36.33, 0.1);
    let serial = g.f(0).action_serial;
    g.tap(0, JUMP);
    assert_eq!(g.f(0).action_serial, serial, "a second midair jump");
    g.until("landing", |g| g.f(0).grounded());
    assert_eq!(g.f(0).jumps_left, 1);
}

#[test]
fn a_midair_jump_made_backward_is_a_backflip() {
    // The frame on which it leaves, and where it goes, for each facing and stick.
    let jump = |facing: f32, stick: i8| {
        let mut g = Game::new();
        g.float(0, 0.0, 60.0, facing);
        g.f_mut(0).jumps_left = 1;
        g.held[0] = tilt(stick, 0);
        g.tap(0, with(tilt(stick, 0), JUMP));
        assert_eq!((g.f(0).action, g.f(0).frame, g.f(0).facing), (Action::AirJump, 1, facing));
        let shown = pose(g.f(0), &g.data.fighters[0]).anim;
        g.run(10);
        (shown, g.f(0).pos.x.abs(), g.f(0).pos.y)
    };
    let (flip, jumped) = (Anim::AirJumpBack as usize, Anim::AirJump as usize);
    for facing in [1.0, -1.0] {
        let toward = if facing > 0.0 { 120 } else { -120 };
        let (back, forward) = (jump(facing, -toward), jump(facing, toward));
        assert_eq!((back.0, forward.0, jump(facing, 0).0), (flip, jumped, jumped), "facing {facing}");
        assert_eq!((back.1, back.2), (forward.1, forward.2), "only the picture changes");
    }
}

#[test]
fn a_jump_forward_after_a_backflip_is_not_one() {
    let mut g = Game::new();
    g.float(0, 0.0, 170.0, 1.0);
    g.f_mut(0).jumps_left = 2;
    g.tap(0, with(LEFT, JUMP));
    g.run(5);
    g.tap(0, with(RIGHT, JUMP));
    assert_eq!(pose(g.f(0), &g.data.fighters[0]).anim, Anim::AirJump as usize);
}

#[test]
fn a_special_during_the_rise_of_a_full_hop_keeps_a_normal_height() {
    let mut g = Game::new();
    g.held[0] = JUMP;
    g.run(4);
    g.held[0] = SPECIAL;
    let mut top: f32 = 0.0;
    for _ in 0..60 {
        g.step();
        top = top.max(g.f(0).pos.y);
    }
    assert!(top < 37.0, "rose to {top}");
}

#[test]
fn fast_fall_needs_a_tap_while_falling() {
    let mut g = Game::new();
    g.float(0, 0.0, 40.0, 1.0);
    g.f_mut(0).vel.y = 1.0;
    g.held[0] = DOWN;
    g.step();
    assert!(!g.f(0).fast_fall, "still rising");
    g.run(20);
    assert!(!g.f(0).fast_fall, "the stick was held, not tapped");
    g.held[0] = NEUTRAL;
    g.step();
    g.held[0] = DOWN;
    g.step();
    assert!(g.f(0).fast_fall);
    assert_eq!(g.f(0).vel.y, -2.4);
}

#[test]
fn falling_stops_at_the_fall_speed() {
    let mut g = Game::new();
    g.float(0, 100.0, 100.0, 1.0);
    g.run(17);
    close(g.f(0).vel.y, -17.0 * 0.087, 1e-4);
    g.run(10);
    assert_eq!(g.f(0).vel.y, -1.5);
}

#[test]
fn air_drift_and_friction_follow_the_attributes() {
    let mut g = Game::new();
    g.float(0, 0.0, 120.0, 1.0);
    g.held[0] = RIGHT;
    g.step();
    close(g.f(0).vel.x, 0.08, 1e-5);
    g.run(30);
    close(g.f(0).vel.x, 1.208, 1e-5);
    g.held[0] = NEUTRAL;
    g.step();
    close(g.f(0).vel.x, 1.208 - 0.015, 1e-5);
}

#[test]
fn soft_and_hard_landings() {
    for (height, lag) in [(2.0, 1), (60.0, 3)] {
        let mut g = Game::new();
        g.float(0, 70.0, height, 1.0);
        g.until("landing", |g| g.f(0).grounded());
        assert_eq!((g.f(0).action, g.f(0).length), (Action::Land, lag));
        g.held[0] = SHIELD;
        // The fighter acts on frame lag + 1.
        assert_eq!(g.until_action(0, Action::Shield), u32::from(lag) + 1);
    }
}

#[test]
fn a_dash_starts_at_full_speed_then_becomes_a_run() {
    let mut g = Game::new();
    g.stand(0, -60.0, 0.0, 1.0);
    g.held[0] = RIGHT;
    for frame in 1..=10 {
        g.step();
        assert_eq!((g.f(0).action, g.f(0).frame, g.f(0).vel.x), (Action::Dash, frame, 1.936));
    }
    g.step();
    assert_eq!(g.f(0).action, Action::Run);
    g.run(10);
    close(g.f(0).vel.x, 1.76, 1e-4);
    g.held[0] = NEUTRAL;
    g.step();
    assert_eq!((g.f(0).action, g.f(0).length), (Action::RunStop, 19));
    g.run(19);
    assert_eq!(g.f(0).action, Action::Idle);
}

#[test]
fn a_released_dash_ends_standing() {
    let mut g = Game::new();
    g.tap(0, RIGHT);
    g.run(10);
    assert_eq!(g.f(0).action, Action::Idle);
}

#[test]
fn dash_dance_reverses_freely_on_the_first_five_frames() {
    for shown in 1..=8 {
        let mut g = Game::new();
        g.held[0] = RIGHT;
        g.run(shown);
        g.held[0] = LEFT;
        g.step();
        let f = g.f(0);
        if shown <= 5 {
            // Two frames longer when reversing.
            assert_eq!((f.action, f.facing, f.frame, f.length), (Action::Dash, -1.0, 1, 12), "after {shown}");
        } else {
            assert_eq!((f.facing, f.frame), (1.0, shown as u16 + 1), "after {shown}");
            g.until("the reversal", |g| g.f(0).facing < 0.0);
            assert_eq!((g.f(0).action, g.f(0).frame), (Action::Dash, 1));
        }
    }
}

#[test]
fn a_run_turnaround_leads_back_to_a_run() {
    let mut g = Game::new();
    g.held[0] = RIGHT;
    g.run(20);
    g.held[0] = LEFT;
    g.step();
    assert_eq!((g.f(0).action, g.f(0).facing), (Action::RunTurn, -1.0));
    let ticks = g.until("the end of the turn", |g| g.f(0).action != Action::RunTurn);
    assert_eq!((ticks, g.f(0).action), (20, Action::Run));
}

#[test]
fn a_run_turnaround_cancels_into_attacks_but_not_shield() {
    let mut g = Game::new();
    g.held[0] = RIGHT;
    g.run(20);
    g.held[0] = LEFT;
    g.run(6);
    g.held[0] = with(LEFT, SHIELD);
    g.run(2);
    assert_eq!(g.f(0).action, Action::RunTurn);
    g.held[0] = with(LEFT, ATTACK);
    g.step();
    assert_eq!((g.f(0).action, g.f(0).mv), (Action::Move, Slot::TiltForward as u8));
}

#[test]
fn walking_follows_the_stick() {
    let mut g = Game::new();
    for x in [30, 45, 60] {
        g.tap(0, tilt(x, 0));
    }
    g.held[0] = tilt(60, 0);
    g.run(20);
    assert_eq!(g.f(0).action, Action::Walk);
    close(g.f(0).vel.x, 1.155 * 0.5, 1e-4);
}

#[test]
fn no_shield_during_a_dash_or_a_skid() {
    let mut g = Game::new();
    g.held[0] = RIGHT;
    g.step();
    g.held[0] = with(RIGHT, SHIELD);
    g.run(9);
    assert_eq!(g.f(0).action, Action::Dash);
    g.step();
    assert_eq!(g.f(0).action, Action::Shield, "a run can shield at once");
}

#[test]
fn a_tap_down_drops_through_a_platform() {
    let mut g = Game::new();
    g.stand(0, 40.0, 24.1, 1.0);
    g.held[0] = DOWN;
    g.step();
    assert_eq!(g.f(0).action, Action::PlatformDrop);
    close(g.f(0).pos.y, 23.6, 1e-4);
    g.step();
    close(g.f(0).pos.y, 23.1, 1e-4);
    g.step();
    assert_eq!(g.f(0).action, Action::Air);
    assert!(!g.f(0).fast_fall, "the same tap does not fast fall too");
    g.until("the main floor", |g| g.f(0).grounded());
    assert_eq!(g.f(0).floor, 0);
}

#[test]
fn a_tap_down_drops_even_when_the_stick_is_seen_on_its_way() {
    // Between the crouch and the drop thresholds on one tick, then on two.
    for way in [&[-80][..], &[-80, -82], &[-40, -80]] {
        let mut g = Game::new();
        g.stand(0, 40.0, 24.1, 1.0);
        for &y in way {
            g.tap(0, tilt(0, y));
        }
        g.held[0] = DOWN;
        g.step();
        assert_eq!(g.f(0).action, Action::PlatformDrop, "by {way:?}");
    }
    // A tap that has already become a crouch drops nobody.
    let mut g = Game::new();
    g.stand(0, 40.0, 24.1, 1.0);
    g.held[0] = RIGHT;
    g.f_mut(0).start_late(Action::Run, 0);
    g.step();
    g.held[0] = DOWN;
    g.run(10);
    assert_eq!((g.f(0).action, g.f(0).floor), (Action::Crouch, 2));
}

#[test]
fn a_slow_push_down_crouches_instead() {
    let mut g = Game::new();
    g.stand(0, 40.0, 24.1, 1.0);
    for y in [-30, -40, -50, -60, -70, -75, -78] {
        g.tap(0, tilt(0, y));
    }
    g.held[0] = DOWN;
    g.run(5);
    assert_eq!((g.f(0).action, g.f(0).floor), (Action::Crouch, 2));
}

#[test]
fn holding_down_falls_through_platforms_but_not_the_main_floor() {
    for (held, floor) in [(NEUTRAL, 2), (DOWN, 0)] {
        let mut g = Game::new();
        g.float(0, 40.0, 40.0, 1.0);
        g.held[0] = held;
        g.until("landing", |g| g.f(0).grounded());
        assert_eq!(g.f(0).floor, floor);
    }
}

#[test]
fn running_off_an_edge_falls_and_a_walk_stops() {
    let mut g = Game::new();
    g.stand(0, 70.0, 0.0, 1.0);
    g.held[0] = RIGHT;
    g.until_action(0, Action::Air);
    assert_eq!(g.f(0).jumps_left, 1);

    let mut g = Game::new();
    g.stand(0, 78.0, 0.0, 1.0);
    for x in [30, 40, 50] {
        g.tap(0, tilt(x, 0));
    }
    g.held[0] = tilt(60, 0);
    g.run(60);
    assert_eq!((g.f(0).pos.x, g.f(0).grounded()), (80.0, true));
}

#[test]
fn a_jump_started_near_an_edge_keeps_its_speed() {
    let take_off = |x: f32, y: f32, side: f32| {
        let mut g = Game::new();
        g.stand(0, x, y, side);
        g.f_mut(0).vel.x = 2.0 * side;
        g.f_mut(0).start_late(Action::Run, 0);
        g.held[0] = with(tilt(120 * side as i8, 0), JUMP);
        g.until_action(0, Action::Air);
        g.f(0).vel.x * side
    };
    // The main floor, then a soft platform, on both sides.
    for (edge, y) in [(80.0, 0.0), (17.3, 47.2)] {
        let far = take_off(0.0, y, 1.0);
        for side in [1.0, -1.0] {
            for before in 0..30 {
                let speed = take_off((edge - before as f32 / 4.0) * side, y, side);
                assert_eq!(speed, far, "{before} quarters before {edge} on side {side}");
            }
        }
    }
}

#[test]
fn a_press_is_buffered_for_nine_frames() {
    for (early, expected) in [(9, Action::JumpSquat), (10, Action::Idle)] {
        let mut g = Game::new();
        g.run(1);
        g.f_mut(0).start_late(Action::Land, 20);
        // Free on frame 21: the press happens `early` frames before.
        g.run(20 - early);
        g.tap(0, JUMP);
        g.run(early);
        assert_eq!(g.f(0).action, expected, "pressed {early} frames early");
    }
}

#[test]
fn a_held_button_runs_however_early_it_was_pressed() {
    let mut g = Game::new();
    g.run(1);
    g.f_mut(0).start_late(Action::Land, 40);
    g.held[0] = JUMP;
    g.run(41);
    assert_eq!(g.f(0).action, Action::JumpSquat);
}

/// Jump, then up and attack `gap` frames later, both let go before `lag` more frames have passed.
fn buffer_jump_then_up_attack(g: &mut Game, gap: u32, lag: u32) {
    if gap == 0 {
        g.tap(0, with(UP, with(JUMP, ATTACK)));
    } else {
        g.tap(0, JUMP);
        g.run(gap - 1);
        g.tap(0, with(UP, ATTACK));
    }
    g.run(lag);
}

#[test]
fn a_jump_and_an_aerial_buffered_in_an_aerial_both_come_out() {
    for tap_jump in [true, false] {
        for gap in 0..=6 {
            let mut g = Game::new();
            g.f_mut(0).controls.tap_jump = tap_jump;
            g.float(0, 0.0, 170.0, 1.0);
            g.f_mut(0).jumps_left = 1;
            g.start_move(0, Slot::AirNeutral);
            let total = u32::from(g.f(0).length);
            // The attack is pressed three frames before the move ends.
            g.run(total - 3 - gap);
            buffer_jump_then_up_attack(&mut g, gap, 3);
            let context = format!("tap jump {tap_jump}, attack {gap} frames after the jump");
            assert_eq!((g.f(0).action, g.f(0).jumps_left), (Action::AirJump, 0), "{context}");
            g.step();
            assert_eq!((g.f(0).action, g.f(0).mv), (Action::Move, Slot::AirUp as u8), "{context}");
        }
    }
}

#[test]
fn an_aerial_buffered_without_a_jump_left_still_comes_out() {
    let mut g = Game::new();
    g.float(0, 0.0, 170.0, 1.0);
    g.f_mut(0).jumps_left = 0;
    g.start_move(0, Slot::AirNeutral);
    g.run(u32::from(g.f(0).length) - 5);
    buffer_jump_then_up_attack(&mut g, 2, 3);
    assert_eq!((g.f(0).action, g.f(0).mv, g.f(0).frame), (Action::Move, Slot::AirUp as u8, 1));
}

#[test]
fn up_and_attack_buffered_with_tap_jump_keep_the_air_jump() {
    let mut g = Game::new();
    g.float(0, 0.0, 170.0, 1.0);
    g.f_mut(0).jumps_left = 1;
    g.start_move(0, Slot::AirNeutral);
    g.run(u32::from(g.f(0).length) - 4);
    g.tap(0, UP);
    g.tap(0, with(UP, ATTACK));
    g.run(3);
    assert_eq!((g.f(0).action, g.f(0).mv, g.f(0).jumps_left), (Action::Move, Slot::AirUp as u8, 1));
}

#[test]
fn a_jump_and_an_attack_buffered_in_landing_lag_are_a_short_hop_aerial() {
    for (gap, early) in [(0, 9), (0, 5), (3, 5), (6, 1), (9, 0)] {
        let mut g = Game::new();
        g.run(1);
        g.f_mut(0).start_late(Action::Land, 20);
        g.run(20 - early - gap);
        if gap == 0 {
            g.tap(0, with(JUMP, ATTACK));
        } else {
            g.tap(0, JUMP);
            g.run(gap - 1);
            g.tap(0, ATTACK);
        }
        g.run(early);
        let context = format!("attack {gap} frames after the jump, {early} before the end");
        assert_eq!(g.f(0).action, Action::JumpSquat, "{context}");
        g.run(3);
        assert_eq!((g.f(0).action, g.f(0).mv), (Action::Move, Slot::AirNeutral as u8), "{context}");
        assert!(g.f(0).short_hop, "{context}");
    }
}

/// As when nothing is buffered: up smash while the jump would still be crouching, up aerial after that.
#[test]
fn a_flicked_up_attack_buffered_after_a_jump_is_an_aerial_once_the_jump_would_have_left() {
    for (gap, slot) in [(3, Slot::SmashUp), (4, Slot::AirUp)] {
        let mut g = Game::new();
        g.run(1);
        g.f_mut(0).start_late(Action::Land, 20);
        g.run(20 - 2 - gap);
        buffer_jump_then_up_attack(&mut g, gap, 2);
        g.until("an attack", |g| g.f(0).action == Action::Move);
        assert_eq!(g.f(0).mv, slot as u8, "attack {gap} frames after the jump");
    }
}

#[test]
fn an_attack_buffered_well_before_a_jump_comes_first() {
    let mut g = Game::new();
    g.run(1);
    g.f_mut(0).start_late(Action::Land, 20);
    g.run(14);
    g.tap(0, ATTACK);
    g.run(3);
    g.tap(0, JUMP);
    g.run(2);
    assert_eq!((g.f(0).action, g.f(0).mv), (Action::Move, Slot::Jab as u8));
}

#[test]
fn a_wall_jump_leaps_after_five_frames() {
    let mut g = Game::new();
    // Against the left wall of the stage, below the reach of the ledge.
    g.float(0, -83.6, -40.0, 1.0);
    g.held[0] = LEFT;
    g.step();
    assert_eq!((g.f(0).action, g.f(0).facing), (Action::WallJump, -1.0));
    g.held[0] = NEUTRAL;
    g.run(4);
    assert_eq!((g.f(0).frame, g.f(0).vel), (5, Vec2::ZERO));
    g.step();
    assert!(g.saw(|e| matches!(e, Event::WallJumped { fighter: 0, .. })));
    close(g.f(0).vel.x, -1.3 + 0.015, 0.02);
    close(g.f(0).vel.y, 2.3 - 0.087, 1e-4);
    assert_eq!(g.f(0).jumps_left, 1, "the midair jump is not used");
}

#[test]
fn a_footstool_jumps_off_a_head() {
    let mut g = Game::new();
    g.stand(1, 0.0, 0.0, -1.0);
    g.float(0, 0.0, 16.0, 1.0);
    g.f_mut(0).jumps_left = 1;
    g.tap(0, JUMP);
    assert!(g.saw(|e| matches!(e, Event::Footstooled { fighter: 0, victim: 1, .. })));
    assert_eq!((g.f(1).action, g.f(1).length, g.f(1).percent), (Action::Hitstun, 20, 0.0));
    assert_eq!(g.f(0).jumps_left, 1);
    assert!(g.f(0).vel.y > 1.5);

    let mut g = Game::new();
    g.float(1, 0.0, 60.0, -1.0);
    g.float(0, 0.0, 76.0, 1.0);
    g.tap(0, JUMP);
    assert_eq!(g.f(1).action, Action::Tumble);
}

#[test]
fn fighters_meeting_on_the_same_spot_go_back_where_they_came_from_whatever_their_slot() {
    for left in 0..2 {
        let mut g = Game::new();
        let right = 1 - left;
        g.stand(left, 0.0, 0.0, 1.0);
        g.stand(right, 0.0, 0.0, 1.0);
        // Rolls and dodges go through each other, and can end like this.
        for (i, from) in [(left, -3.0), (right, 3.0)] {
            let f = g.f_mut(i);
            f.last_pos.x = from;
        }
        let stage = g.data.stages[0].clone();
        sim::combat::push_apart(&g.data, &stage, &mut g.state);
        assert_eq!((g.f(left).pos.x, g.f(right).pos.x), (-0.45, 0.45), "slot {left} on the left");
    }
}
