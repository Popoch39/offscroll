use crate::harness::*;
use sim::data::*;
use sim::*;
use std::f32::consts::FRAC_1_SQRT_2 as DIAGONAL;

/// Fighter 1 holds a shield, fighter 0 hits it with this move. Stops on the tick of the hit.
fn hit_shield(slot: Slot) -> (Game, Event) {
    let mut g = Game::new();
    g.face_off();
    g.held[1] = SHIELD;
    g.run(5);
    g.start_move(0, slot);
    let event = g.until_hit();
    (g, event)
}

#[test]
fn a_held_shield_shrinks_and_breaks_after_five_and_a_half_seconds() {
    let mut g = Game::new();
    g.held[0] = SHIELD;
    g.step();
    assert_eq!((g.f(0).action, g.f(0).frame), (Action::Shield, 1));
    let full = sim::combat::shield_shape(&g.data, g.f(0)).expect("a shield").r;
    close(full, 9.7, 1e-3);
    g.run(100);
    close(g.f(0).shield, 35.0, 1e-2);
    let smaller = sim::combat::shield_shape(&g.data, g.f(0)).expect("a shield").r;
    close(smaller, 9.7 * (0.7 * 0.85 + 0.15), 1e-2);
    let ticks = 101 + g.until_action(0, Action::BreakLaunch);
    assert!((333..=335).contains(&ticks), "{ticks}");
}

#[test]
fn a_dropped_shield_takes_eleven_frames_and_comes_back_after_ten() {
    let mut g = Game::new();
    g.f_mut(0).shield = 30.0;
    g.f_mut(0).shield_regen_delay = 1;
    g.tap(0, SHIELD);
    // At least 3 frames up, whatever the button does.
    g.run(2);
    assert_eq!((g.f(0).action, g.f(0).frame), (Action::Shield, 3));
    g.step();
    assert_eq!((g.f(0).action, g.f(0).frame, g.f(0).length), (Action::ShieldDrop, 1, 11));
    let low = g.f(0).shield;
    g.run(9);
    assert_eq!(g.f(0).shield, low);
    g.step();
    close(g.f(0).shield, low + 0.08, 1e-4);
    assert_eq!((g.f(0).action, g.f(0).frame), (Action::ShieldDrop, 11));
    g.step();
    assert_eq!(g.f(0).action, Action::Idle);
}

#[test]
fn a_blocked_hit_follows_the_formulas() {
    let (mut g, event) = hit_shield(Slot::TiltForward);
    assert!(matches!(event, Event::Shielded { attacker: 0, victim: 1, .. }));
    let before = 50.0 - g.f(1).shield;
    // 5 frames of decay at most around the 10.5 * 1.19 of the hit.
    assert!((10.5 * 1.19..10.5 * 1.19 + 10.0 * 0.15).contains(&before), "{before}");
    assert_eq!((g.f(1).action, g.f(1).percent), (Action::ShieldStun, 0.0));
    // floor(0.8 * 10.5 + 2), and floor((10.5 * 0.65 + 6) * 0.67) for both.
    assert_eq!((g.f(1).length, g.f(1).hitlag, g.f(0).hitlag), (10, 8, 8));
    let (a, b, shield) = (g.f(0).pos.x, g.f(1).pos.x, g.f(1).shield);
    g.run(8);
    assert_eq!((g.f(0).pos.x, g.f(1).pos.x), (a, b));
    g.step();
    close(g.f(1).pos.x - b, (0.8 * 10.5 + 3.0) * 0.09, 1e-4);
    close(a - g.f(0).pos.x, 10.5 * 0.04 + 0.025, 1e-4);
    g.run(9);
    assert_eq!((g.f(1).action, g.f(1).shield), (Action::ShieldStun, shield), "no decay during shieldstun");
    g.step();
    assert_eq!(g.f(1).action, Action::Shield);
}

#[test]
fn shieldstun_depends_on_the_kind_of_attack() {
    // floor(0.8 * 14.7 * 0.725 + 2)
    assert_eq!(hit_shield(Slot::SmashForward).0.f(1).length, 10);
    let mut g = Game::new();
    g.stand(1, 0.0, 0.0, -1.0);
    g.held[1] = SHIELD;
    g.run(4);
    g.float(0, -10.0, 3.0, 1.0);
    g.start_move(0, Slot::AirNeutral);
    g.until_hit();
    // floor(0.8 * 8.4 * 0.33 + 2)
    assert_eq!((g.f(1).action, g.f(1).length), (Action::ShieldStun, 4));
    assert!(g.f(0).push < 0.0, "an aerial attacker is pushed back too");
}

#[test]
fn shield_pushback_stops_at_the_edge() {
    let mut g = Game::new();
    g.stand(1, 79.9, 0.0, -1.0);
    g.stand(0, 69.9, 0.0, 1.0);
    g.held[1] = SHIELD;
    g.run(4);
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    g.run(30);
    assert_eq!((g.f(1).pos.x, g.f(1).grounded()), (80.0, true));
}

#[test]
fn a_small_shield_gets_poked() {
    let mut g = Game::new();
    g.data.fighters[0].moves[Slot::TiltForward as usize].hitboxes[0].shapes =
        vec![sim::math::Capsule::circle(vec2(8.0, 0.5), 0.5)];
    g.face_off();
    g.held[1] = SHIELD;
    g.run(3);
    g.f_mut(1).shield = 8.0;
    g.start_move(0, Slot::TiltForward);
    assert!(matches!(g.until_hit(), Event::Hit { victim: 1, .. }));
}

/// Fighter 1 releases its shield so that the hit lands on this frame of the drop.
fn release_before_hit(drop_frame: u32) -> Game {
    let mut g = Game::new();
    g.face_off();
    g.held[1] = SHIELD;
    g.run(20);
    g.start_move(0, Slot::TiltForward);
    // The hit comes on the 5th tick from here.
    g.run(5 - drop_frame.min(5));
    if drop_frame > 5 {
        g.start_move(0, Slot::Jab);
        g.f_mut(0).action = Action::Idle;
        g.held[1] = NEUTRAL;
        g.run(drop_frame - 5);
        g.start_move(0, Slot::TiltForward);
    }
    g.held[1] = NEUTRAL;
    g.until_hit();
    g
}

#[test]
fn a_parry_needs_the_first_five_frames_of_the_drop() {
    for frame in 1..=6 {
        let g = release_before_hit(frame);
        let parried = g.saw(|e| matches!(e, Event::Parried { attacker: 0, victim: 1, .. }));
        assert_eq!(parried, frame <= 5, "drop frame {frame}");
        assert_eq!(g.f(1).percent > 0.0, frame > 5);
    }
}

#[test]
fn a_parry_costs_the_attacker_three_more_frames() {
    let mut g = release_before_hit(2);
    let shield = g.f(1).shield;
    assert_eq!((g.f(0).hitlag, g.f(1).hitlag), (8 + 14, 8 + 11));
    g.held[1] = JUMP;
    g.run(8 + 11);
    assert!(g.f(1).intangible > 0);
    g.step();
    assert_eq!(g.f(1).action, Action::JumpSquat, "free as soon as its hitlag ends");
    assert!(g.f(1).shield >= shield);
    assert!(g.f(0).stale[0].on_shield, "still enters the stale queue");
}

#[test]
fn no_parry_right_after_blocking() {
    for (wait, parries) in [(0, false), (2, false), (3, true)] {
        let (mut g, _) = hit_shield(Slot::TiltForward);
        g.until_action(1, Action::Shield);
        // Shieldstun ended on this tick.
        if wait == 0 {
            g = hit_shield(Slot::TiltForward).0;
            g.run(8 + 10);
        } else {
            g.run(wait - 1);
        }
        g.held[1] = NEUTRAL;
        g.f_mut(0).hitlag = 0;
        g.step();
        assert_eq!((g.f(1).action, g.f(1).frame), (Action::ShieldDrop, 1));
        let x = g.f(1).pos.x;
        g.stand(0, x - 10.0, 0.0, 1.0);
        g.start_move(0, Slot::Jab);
        g.until_hit();
        assert_eq!(g.saw(|e| matches!(e, Event::Parried { .. })), parries, "drop {wait} frames after shieldstun");
    }
}

#[test]
fn parrying_a_strike_that_is_not_part_of_the_body_frees_the_defender_sooner() {
    let mut g = Game::new();
    g.hit(Slot::TiltForward).indirect = true;
    g.face_off();
    g.held[1] = SHIELD;
    g.run(20);
    g.start_move(0, Slot::TiltForward);
    g.run(3);
    g.held[1] = NEUTRAL;
    g.until_hit();
    assert!(g.saw(|e| matches!(e, Event::Parried { .. })));
    assert_eq!((g.f(0).hitlag, g.f(1).hitlag), (8 + 14, 8 + 2));
}

#[test]
fn parrying_a_projectile_frees_the_defender_one_frame_sooner() {
    let mut g = Game::new();
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 0.0, 0.0, -1.0);
    g.start_move(0, Slot::SpecialNeutral);
    g.held[1] = SHIELD;
    g.until("the shot in range", |g| g.state.projectiles[0].active && g.state.projectiles[0].pos.x > -16.0);
    g.held[1] = NEUTRAL;
    g.until_hit();
    assert!(g.saw(|e| matches!(e, Event::Parried { .. })));
    // floor((6.3 * 0.65 + 6) * 0.67) - 1
    assert_eq!((g.f(0).hitlag, g.f(1).hitlag), (0, 6 - 1));
}

#[test]
fn a_broken_shield_launches_then_stuns() {
    let mut g = Game::new();
    g.stand(1, 70.0, 0.0, -1.0);
    g.stand(0, 60.0, 0.0, 1.0);
    g.held[1] = SHIELD;
    g.run(5);
    g.f_mut(1).shield = 5.0;
    g.start_move(0, Slot::TiltForward);
    g.until_hit_or_break();
    assert_eq!((g.f(1).action, g.f(1).shield, g.f(1).percent), (Action::BreakLaunch, 37.5, 0.0));
    g.f_mut(1).percent = 100.0;
    g.f_mut(1).pos.x = 70.0;
    g.held[1] = NEUTRAL;
    let mut top: f32 = 0.0;
    while g.f(1).action == Action::BreakLaunch {
        g.step();
        top = top.max(g.f(1).pos.y);
    }
    close(top, 44.1, 0.1);
    assert_eq!((g.f(1).action, g.f(1).length), (Action::BreakStand, 49));
    assert_eq!(g.until_action(1, Action::Dizzy), 50);
    // 400 - percent frames, then 33 to recover.
    assert_eq!(g.until("the end of the stun", |g| g.f(1).action != Action::Dizzy), 300);
    g.held[1] = JUMP;
    assert_eq!(g.f(1).shield, 37.5);
    assert_eq!(g.until_action(1, Action::JumpSquat), 33);
}

impl Game {
    fn until_hit_or_break(&mut self) {
        self.until("the break", |g| g.saw(|e| matches!(e, Event::ShieldBroken { .. })));
    }
}

#[test]
fn mashing_shortens_the_stun() {
    let mut g = Game::new();
    g.f_mut(1).start_late(Action::Dizzy, 0);
    g.f_mut(1).hold = 300.0;
    for _ in 0..10 {
        // A button every third frame: 5.4 each.
        g.tap(1, ATTACK);
        g.run(2);
    }
    close(g.f(1).hold, 300.0 - 30.0 - 54.0, 1e-3);
}

#[test]
fn what_comes_straight_out_of_a_shield() {
    let up_smash = UP.with_cstick(vec2(0.0, 1.0));
    let from_shield: [(Input, Action, u8); 8] = [
        (JUMP, Action::JumpSquat, NONE),
        (GRAB, Action::Move, Slot::Grab as u8),
        (ATTACK, Action::Move, Slot::Grab as u8),
        (Input { stick: [0, 0], ..up_smash }, Action::Move, Slot::SmashUp as u8),
        (with(UP, SPECIAL), Action::Move, Slot::SpecialUp as u8),
        (LEFT, Action::RollForward, NONE),
        (RIGHT, Action::RollBack, NONE),
        (DOWN, Action::SpotDodge, NONE),
    ];
    for (input, action, mv) in from_shield {
        let mut g = Game::new();
        g.held[1] = SHIELD;
        g.run(10);
        g.tap(1, with(input, SHIELD));
        assert_eq!((g.f(1).action, g.f(1).mv, g.f(1).frame), (action, mv, 1), "{input:?}");
    }
    // During the drop: jump, up smash and up special only.
    for (input, action, _) in from_shield {
        let mut g = Game::new();
        g.held[1] = SHIELD;
        g.run(10);
        g.held[1] = NEUTRAL;
        g.run(2);
        assert_eq!(g.f(1).action, Action::ShieldDrop);
        g.tap(1, input);
        let quick = input == JUMP || input.stick == UP.stick || input.cstick != [0, 0];
        let expected = if quick { action } else { Action::ShieldDrop };
        assert_eq!(g.f(1).action, expected, "{input:?}");
    }
}

#[test]
fn an_attack_out_of_shield_waits_for_the_drop() {
    let mut g = Game::new();
    g.held[1] = SHIELD;
    g.run(10);
    g.held[1] = NEUTRAL;
    g.run(5);
    g.held[1] = ATTACK;
    assert_eq!(g.until_action(1, Action::Move), 7);
    assert_eq!(g.f(1).mv, Slot::Jab as u8);
}

#[test]
fn a_grab_right_after_shieldstun_costs_four_more_frames() {
    let (mut g, _) = hit_shield(Slot::TiltForward);
    g.held[1] = with(SHIELD, GRAB);
    let ticks = g.until("the grab", |g| g.f(1).mv == Slot::Grab as u8);
    assert_eq!(ticks, 8 + 10 + 1 + 4);
}

#[test]
fn holding_special_tilts_the_shield_without_dodging() {
    let mut g = Game::new();
    g.held[1] = SHIELD;
    g.run(5);
    g.held[1] = with(SHIELD, SPECIAL);
    g.run(2);
    g.held[1] = with(LEFT, with(SHIELD, SPECIAL));
    g.run(20);
    assert_eq!(g.f(1).action, Action::Shield);
    close(g.f(1).shield_tilt.x, -1.0, 0.01);
    g.held[1] = NEUTRAL;
    g.run(12);
    assert_eq!(g.f(1).action, Action::Idle, "the special used to tilt does not come out");
}

#[test]
fn shield_sdi_is_shorter_and_has_no_cooldown() {
    let (mut g, _) = hit_shield(Slot::SmashForward);
    let x = g.f(1).pos.x;
    g.step();
    for stick in [RIGHT, NEUTRAL, RIGHT] {
        g.held[1] = with(stick, SHIELD);
        g.step();
    }
    close(g.f(1).pos.x - x, 2.0 * 2.0 * 0.66, 1e-4);
}

#[test]
fn a_long_blocked_string_can_be_dodged_out_of() {
    for (blocked, dodges) in [(8, false), (9, true)] {
        let mut g = Game::new();
        g.face_off();
        g.held[1] = SHIELD;
        g.run(5);
        g.f_mut(1).blocked_hits = blocked;
        g.start_move(0, Slot::TiltForward);
        g.until_hit();
        g.run(8);
        g.held[1] = with(DOWN, SHIELD);
        g.step();
        assert_eq!(g.f(1).action == Action::SpotDodge, dodges);
    }
}

/// Frames of the current action on which the fighter is intangible, and its length.
fn protected_frames(g: &mut Game, i: usize) -> (u16, u16, u16) {
    let (serial, length) = (g.f(i).action_serial, g.f(i).length);
    let mut frames = Vec::new();
    while g.f(i).action_serial == serial {
        if g.f(i).intangible > 0 && g.f(i).frame > 0 {
            frames.push(g.f(i).frame);
        }
        g.step();
    }
    let (first, last) = (frames.first().copied().unwrap_or(0), frames.last().copied().unwrap_or(0));
    assert_eq!(frames.len(), usize::from(if first == 0 { 0 } else { last - first + 1 }), "a hole in {frames:?}");
    (first, last, length)
}

fn dodge_frames(input: Input, stale: u8) -> (u16, u16, u16) {
    dodge_frames_in(&mut Game::new(), input, stale)
}

fn dodge_frames_in(g: &mut Game, input: Input, stale: u8) -> (u16, u16, u16) {
    g.held[0] = SHIELD;
    g.run(5);
    g.f_mut(0).dodge_stale = stale;
    g.tap(0, with(input, SHIELD));
    protected_frames(g, 0)
}

#[test]
fn dodges_last_and_protect_as_in_the_reference() {
    assert_eq!(dodge_frames(DOWN, 0), (3, 17, 25));
    assert_eq!(dodge_frames(RIGHT, 0), (4, 15, 29));
    assert_eq!(dodge_frames(LEFT, 0), (5, 16, 34));
    assert_eq!(dodge_frames(DOWN, 5), (6, 17, 33));
    assert_eq!(dodge_frames(RIGHT, 5), (8, 14, 38));
    assert_eq!(dodge_frames(LEFT, 5), (9, 14, 51));
    assert_eq!(dodge_frames(DOWN, 4).0, 3, "later only at the last level");
}

/// The columns of the light and the heavy fighter: fresh window, stale window.
#[test]
fn stale_dodges_protect_later_and_for_fewer_frames() {
    let light = [((3, 14), (6, 15)), ((4, 12), (8, 12)), ((4, 14), (8, 13))];
    let heavy = [((3, 18), (6, 18)), ((4, 16), (8, 15)), ((5, 17), (9, 15))];
    for column in [light, heavy] {
        for (input, (fresh, stale)) in [DOWN, RIGHT, LEFT].into_iter().zip(column) {
            for (level, window) in [(4, fresh), (5, stale)] {
                let mut g = Game::new();
                let dodge = &mut g.data.fighters[0].attributes.dodge;
                for frames in [&mut dodge.spot, &mut dodge.roll_forward, &mut dodge.roll_back] {
                    frames.intangible = fresh;
                }
                let (first, last, _) = dodge_frames_in(&mut g, input, level);
                assert_eq!((first, last), window, "{input:?} at level {level}");
            }
        }
    }
}

#[test]
fn rolls_travel_their_distance_and_the_forward_one_turns_around() {
    for (input, distance, facing) in [(RIGHT, 32.0, -1.0), (LEFT, -32.0, 1.0)] {
        let mut g = Game::new();
        g.held[0] = SHIELD;
        g.run(5);
        let x = g.f(0).pos.x;
        g.tap(0, with(input, SHIELD));
        g.held[0] = NEUTRAL;
        g.until_action(0, Action::Idle);
        close(g.f(0).pos.x - x, distance, 1e-2);
        assert_eq!(g.f(0).facing, facing);
    }
}

#[test]
fn a_spot_dodge_cancels_into_attacks_five_frames_early() {
    for (input, start) in [(ATTACK, 21), (GRAB, 26)] {
        let mut g = Game::new();
        g.held[0] = SHIELD;
        g.run(5);
        g.held[0] = NEUTRAL;
        g.tap(0, with(DOWN, SHIELD));
        g.run(14);
        g.held[0] = input;
        let ticks = 15 + g.until_action(0, Action::Move);
        assert_eq!(ticks, start, "{input:?}");
    }
}

#[test]
fn dodges_get_stale_and_recover() {
    let mut g = Game::new();
    g.held[0] = SHIELD;
    g.run(5);
    g.tap(0, with(DOWN, SHIELD));
    let start = g.state.tick;
    assert_eq!((g.f(0).dodge_stale, g.f(0).dodge_level), (1, 0));
    g.f_mut(0).dodge_stale = 4;
    g.held[0] = NEUTRAL;
    g.until("the first recovery", |g| g.f(0).dodge_stale == 3);
    assert_eq!(g.state.tick - start, 25 + 60, "60 frames after the dodge ended");
    g.until("the second recovery", |g| g.f(0).dodge_stale == 2);
    assert_eq!(g.state.tick - start, 120);
    g.until("the third recovery", |g| g.f(0).dodge_stale == 1);
    assert_eq!(g.state.tick - start, 240);
}

#[test]
fn a_neutral_air_dodge_keeps_momentum_and_does_not_drift() {
    let mut g = Game::new();
    g.float(0, 0.0, 150.0, 1.0);
    g.f_mut(0).vel.x = 1.0;
    g.tap(0, SHIELD);
    assert_eq!((g.f(0).action, g.f(0).length), (Action::AirDodge, 52));
    g.held[0] = RIGHT;
    let mut probe = Game::new();
    probe.state = g.state;
    probe.held = g.held;
    assert_eq!(protected_frames(&mut probe, 0), (3, 29, 52));
    g.run(20);
    close(g.f(0).vel.x, 1.0 - 21.0 * 0.015, 1e-4);
    g.tap(0, with(RIGHT, SHIELD));
    g.until("the end", |g| g.f(0).action == Action::Air);
    g.tap(0, SHIELD);
    assert_eq!(g.f(0).action, Action::Air, "one per airtime");
}

#[test]
fn an_air_dodge_during_the_rise_of_a_full_hop_does_not_fly_away() {
    let mut g = Game::new();
    g.held[0] = JUMP;
    g.run(4);
    g.tap(0, SHIELD);
    let mut top: f32 = 0.0;
    for _ in 0..50 {
        g.step();
        top = top.max(g.f(0).pos.y);
    }
    assert!(top < 37.0, "rose to {top}");
}

#[test]
fn a_directional_air_dodge_travels_twenty_units() {
    for (stale, factor) in [(0, 1.0), (1, 0.933), (5, 0.667)] {
        for stick in [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-DIAGONAL, DIAGONAL)] {
            let mut g = Game::new();
            g.float(0, 0.0, 100.0, 1.0);
            g.f_mut(0).dodge_stale = stale;
            g.tap(0, with(Input::new(stick, 0), SHIELD));
            g.run(2);
            assert_eq!(g.f(0).frame, 3);
            let start = g.f(0).pos;
            g.run(16);
            close((g.f(0).pos - start).length(), 20.0 * factor, 0.02);
        }
    }
}

#[test]
fn directional_air_dodge_totals_depend_on_the_direction() {
    for (stick, total) in [
        (vec2(0.0, 1.0), 116),
        (vec2(DIAGONAL, DIAGONAL), 102),
        (vec2(-1.0, 0.0), 87),
        (vec2(-DIAGONAL, -DIAGONAL), 77),
        (vec2(0.0, -1.0), 71),
    ] {
        let mut g = Game::new();
        g.float(0, 0.0, 100.0, 1.0);
        g.tap(0, with(Input::new(stick, 0), SHIELD));
        assert_eq!(g.f(0).length, total, "{stick:?}");
    }
}

#[test]
fn air_dodge_landings() {
    let mut g = Game::new();
    g.float(0, 0.0, 2.0, 1.0);
    g.tap(0, SHIELD);
    g.until_action(0, Action::Land);
    assert_eq!(g.f(0).length, 10);

    let mut g = Game::new();
    g.float(0, 0.0, 2.0, 1.0);
    g.tap(0, with(Input::new(vec2(DIAGONAL, -DIAGONAL), 0), SHIELD));
    g.until_action(0, Action::Land);
    assert_eq!(g.f(0).length, 10, "a wavedash");
    let x = g.f(0).pos.x;
    g.run(10);
    assert!(g.f(0).pos.x > x + 5.0, "slides to {} from {x}", g.f(0).pos.x);

    let mut g = Game::new();
    g.float(0, 0.0, 14.0, 1.0);
    g.tap(0, with(Input::new(vec2(DIAGONAL, -DIAGONAL), 0), SHIELD));
    g.until_action(0, Action::Land);
    assert!((11..=19).contains(&g.f(0).length), "too high for a wavedash: {}", g.f(0).length);
}

#[test]
fn landing_ends_the_protection_of_an_air_dodge() {
    let wavedash = with(Input::new(vec2(DIAGONAL, -DIAGONAL), 0), SHIELD);
    for (input, height) in [(SHIELD, 1.0), (wavedash, 5.0)] {
        let mut g = Game::new();
        g.float(0, 0.0, height, 1.0);
        g.tap(0, input);
        let mut protected = false;
        while !g.f(0).grounded() {
            protected = g.f(0).intangible > 0;
            g.step();
        }
        assert!(protected, "lands during the intangible frames");
        assert_eq!((g.f(0).action, g.f(0).intangible), (Action::Land, 0));
    }
}

#[test]
fn a_tech_out_of_an_air_dodge_protects_no_longer_than_another() {
    let mut g = Game::new();
    g.float(0, 0.0, 3.0, 1.0);
    g.f_mut(0).start_late(Action::Tumble, 0);
    g.f_mut(0).tumble = true;
    g.f_mut(0).vel.y = -0.6;
    g.tap(0, SHIELD);
    g.until_action(0, Action::TechPlace);
    // Counted down once before the first frame.
    assert_eq!(g.f(0).intangible, consts::TECH_INTANGIBLE + 1);
}

/// Ticks between the end of a dodge, `ends` ticks from now, and the level it gives back for being over.
fn level_back_after(g: &mut Game, ends: u16) -> u32 {
    g.f_mut(0).dodge_stale = 3;
    g.f_mut(0).dodge_clock = 0;
    g.held[0] = NEUTRAL;
    g.until("the level given back", |g| g.f(0).dodge_stale == 2) - u32::from(ends)
}

#[test]
fn a_dodge_cut_short_by_a_ledge_or_a_tech_recovers_like_any_other() {
    let mut g = Game::new();
    g.float(0, -85.0, -10.0, 1.0);
    g.tap(0, with(LEFT, SHIELD));
    g.f_mut(0).frame = consts::AIR_DODGE_LEDGE;
    g.f_mut(0).pos = vec2(-85.0, -10.0);
    g.until_action(0, Action::LedgeSnap);
    let snap = g.f(0).length;
    assert_eq!(level_back_after(&mut g, snap), 60);

    for (stick, tech) in [(NEUTRAL, Action::TechPlace), (RIGHT, Action::TechRoll)] {
        let mut g = Game::new();
        g.float(0, 0.0, 3.0, 1.0);
        g.f_mut(0).start_late(Action::Tumble, 0);
        g.f_mut(0).tumble = true;
        g.f_mut(0).vel.y = -1.0;
        g.tap(0, SHIELD);
        g.held[0] = stick;
        g.until_action(0, tech);
        let length = g.f(0).length;
        assert_eq!(level_back_after(&mut g, length), 60, "{tech:?}");
    }
}

#[test]
fn a_wavedash_lands_on_a_soft_platform() {
    let mut g = Game::new();
    g.stand(0, 0.0, 47.2, 1.0);
    let floor = g.f(0).floor;
    g.tap(0, JUMP);
    g.held[0] = Input::new(vec2(DIAGONAL, -DIAGONAL), 0);
    g.tap(0, with(g.held[0], SHIELD));
    g.until_action(0, Action::Land);
    assert_eq!(g.f(0).floor, floor);
}

#[test]
fn an_air_dodge_out_of_a_tumble_turns_into_a_tech_near_the_ground() {
    for (height, techs) in [(3.0, true), (40.0, false)] {
        let mut g = Game::new();
        g.float(0, 0.0, height, 1.0);
        g.f_mut(0).start_late(Action::Tumble, 0);
        g.f_mut(0).tumble = true;
        g.f_mut(0).vel.y = -1.0;
        g.tap(0, SHIELD);
        assert_eq!(g.f(0).action, Action::AirDodge);
        g.until("the ground", |g| g.f(0).grounded());
        assert_eq!(g.f(0).action == Action::TechPlace, techs);
    }
}

// ---------------------------------------------------------------- grabs

/// Fighter 0 has just grabbed fighter 1, who has this percent.
fn grab(percent: f32) -> Game {
    let mut g = Game::new();
    g.face_off();
    g.f_mut(1).percent = percent;
    g.tap(0, GRAB);
    assert_eq!((g.f(0).mv, g.f(0).frame), (Slot::Grab as u8, 1));
    g.run(5);
    assert!(g.saw(|e| matches!(e, Event::Grabbed { attacker: 0, victim: 1, .. })));
    assert_eq!((g.f(0).action, g.f(1).action), (Action::GrabHold, Action::Grabbed));
    assert_eq!((g.f(0).partner, g.f(1).partner), (1, 0));
    g
}

#[test]
fn a_hold_lasts_longer_with_percent() {
    for (percent, hold) in [(0.0, 90), (100.0, 260)] {
        let mut g = grab(percent);
        let ticks = g.until("the release", |g| g.f(1).action == Action::GrabRelease);
        // The tick of the grab is the first one of the hold.
        assert_eq!(ticks + 1, hold);
        assert_eq!((g.f(0).action, g.f(0).length, g.f(1).length), (Action::GrabRelease, 29, 29));
        assert_eq!((g.f(0).vel.x, g.f(1).vel.x), (-1.9, 1.9));
        assert_eq!((g.f(0).partner, g.f(1).partner, g.f(1).grab_immunity), (NONE, NONE, 60));
        g.held = [JUMP; 4];
        g.run(29);
        assert_eq!(g.f(0).action, Action::GrabRelease);
        g.step();
        assert_eq!((g.f(0).action, g.f(1).action), (Action::JumpSquat, Action::JumpSquat), "neutral");
    }
}

#[test]
fn mashing_shortens_a_hold_but_never_below_nineteen_frames() {
    // The same button counts every second frame, another one every third.
    let mut g = grab(100.0);
    let before = g.f(1).hold;
    for _ in 0..3 {
        g.tap(1, ATTACK);
        g.tap(1, NEUTRAL);
    }
    close(before - g.f(1).hold, 6.0 + 3.0 * 14.4, 1e-3);

    let mut g = grab(100.0);
    let before = g.f(1).hold;
    g.tap(1, ATTACK);
    g.tap(1, NEUTRAL);
    g.tap(1, SPECIAL);
    close(before - g.f(1).hold, 3.0 + 14.4, 1e-3);

    let mut g = grab(100.0);
    let before = g.f(1).hold;
    // Pushed twice, released in between: 8 each. Going back from a diagonal does not count.
    for stick in [LEFT, NEUTRAL, tilt(-100, 100), LEFT] {
        g.tap(1, stick);
    }
    close(before - g.f(1).hold, 4.0 + 16.0, 1e-3);

    let mut g = grab(0.0);
    let mut ticks = 1;
    while g.f(1).action == Action::Grabbed {
        g.tap(1, if ticks % 2 == 0 { ATTACK } else { NEUTRAL });
        ticks += 1;
    }
    assert_eq!(ticks, 19);
    g = grab(0.0);
    for _ in 0..6 {
        g.tap(1, JUMP);
        g.tap(1, NEUTRAL);
    }
    g.until_action(1, Action::GrabRelease);
    assert!(!g.f(1).grounded() && g.f(1).vel.y > 0.0, "four jumps release upward");
}

#[test]
fn a_pummel_hurts_without_letting_go() {
    let mut g = grab(0.0);
    g.tap(0, ATTACK);
    let percent = g.f(1).percent;
    close(percent, 1.3 * 1.05 * 1.2, 1e-4);
    assert_eq!((g.f(0).mv, g.f(1).action), (Slot::Pummel as u8, Action::Grabbed));
    assert!(g.f(0).hitlag > 0 && g.f(0).hitlag == g.f(1).hitlag);
    assert_eq!(g.f(0).stale[0].mv, Slot::Pummel as u8);
    g.until_action(0, Action::GrabHold);
    assert_eq!((g.f(0).partner, g.f(1).partner), (1, 0));
}

#[test]
fn four_throws() {
    for (stick, slot, direction) in [
        (RIGHT, Slot::ThrowForward, vec2(1.0, 1.0)),
        (LEFT, Slot::ThrowBack, vec2(-1.0, 1.0)),
        (UP, Slot::ThrowUp, vec2(0.0, 1.0)),
        (DOWN, Slot::ThrowDown, vec2(1.0, 1.0)),
    ] {
        let mut g = grab(20.0);
        g.tap(0, stick);
        assert_eq!((g.f(0).mv, g.f(0).frame), (slot as u8, 1));
        for _ in 1..10 {
            assert!(g.f(0).intangible > 0, "the thrower is protected until the release");
            assert_eq!(g.f(1).action, Action::Grabbed);
            g.step();
        }
        assert_eq!(g.f(0).frame, 10);
        close(g.f(1).percent, 20.0 + 8.0 * 1.05 * 1.2, 1e-3);
        assert_eq!((g.f(1).action, g.f(1).hitlag, g.f(0).hitlag), (Action::Hitstun, 0, 0));
        assert_eq!((g.f(0).partner, g.f(1).partner), (NONE, NONE));
        let launch = g.f(1).launch;
        assert!(launch.x.abs() < 1e-3 || launch.x * direction.x > 0.0, "{slot:?} {launch:?}");
        assert!(launch.y > 0.0);
        g.step();
        assert_eq!(g.f(0).intangible, 0);
    }
}

#[test]
fn a_vertical_launch_turns_nobody_round() {
    // An up throw, thrown to each side: the victim goes on facing its thrower.
    for facing in [1.0, -1.0] {
        let mut g = Game::new();
        g.stand(0, -5.0 * facing, 0.0, facing);
        g.stand(1, 5.0 * facing, 0.0, -facing);
        g.start_move(0, Slot::Grab);
        g.until_action(1, Action::Grabbed);
        g.tap(0, UP);
        g.until_action(1, Action::Hitstun);
        assert_eq!((g.f(1).launch.x, g.f(1).facing), (0.0, -facing));
    }
    // An up tilt from in front, then from behind.
    for facing in [1.0, -1.0] {
        let mut g = Game::new();
        g.face_off();
        g.f_mut(1).facing = facing;
        g.start_move(0, Slot::TiltUp);
        g.until_hit();
        assert!(g.f(1).launch.y > 0.0);
        assert_eq!((g.f(1).launch.x, g.f(1).facing), (0.0, facing));
    }
}

/// The greatest distance, to a hundredth, at which a standing grab catches a fighter this high above the floor.
fn grab_range(height: f32) -> f32 {
    let caught = |distance: &i32| {
        let mut g = Game::new();
        let x = *distance as f32 / 100.0;
        g.stand(0, 0.0, 0.0, 1.0);
        g.stand(1, x, 0.0, -1.0);
        if height > 0.0 {
            g.float(1, x, height, -1.0);
        }
        g.start_move(0, Slot::Grab);
        g.f_mut(0).frame = 5;
        g.step();
        g.f(1).action == Action::Grabbed
    };
    (0..3000).rev().find(caught).expect("a grab that catches") as f32 / 100.0
}

#[test]
fn a_grab_reaches_airborne_fighters_with_half_its_radius() {
    let (standing, airborne) = (grab_range(0.0), grab_range(2.0));
    // The grab of the fixture is a circle of radius 4, level with the chest.
    close(standing - airborne, 2.0, 0.02);
}

#[test]
fn a_held_fighter_set_on_the_floor_has_landed() {
    // The holder is struck, or the held fighter is, by a hit that leaves it on the floor.
    for target in [0, 1] {
        let mut g = Game::with_fighters(&[0, 0, 0]);
        g.stand(0, -5.0, 0.0, 1.0);
        g.stand(2, -40.0, 0.0, 1.0);
        g.float(1, 2.0, 2.0, -1.0);
        let f = g.f_mut(1);
        (f.ledge_grabs, f.trumped, f.wall_jumps, f.footstools) = (3, true, 2, 1);
        f.trip_lock = 100;
        g.start_move(0, Slot::Grab);
        g.f_mut(0).frame = 5;
        g.step();
        assert_eq!((g.f(1).action, g.f(1).grounded()), (Action::Grabbed, true));

        let flat = g.hit(Slot::TiltForward);
        (flat.angle, flat.damage, flat.growth, flat.base) = (0, 12.0, 0.0, 30.0);
        let x = g.f(target).pos.x;
        let side = if target == 0 { 1.0 } else { -1.0 };
        g.stand(2, x - 10.0 * side, 0.0, side);
        g.start_move(2, Slot::TiltForward);
        g.until_hit();
        let f = g.f(1);
        let expected = if target == 0 { Action::Idle } else { Action::Hitstun };
        assert_eq!((f.action, f.grounded(), f.partner), (expected, true, NONE));
        assert_eq!((f.ledge_grabs, f.trumped, f.wall_jumps, f.footstools), (0, false, 0, 0), "struck: {target}");
    }
}

/// A forward throw that turns its victim over from frame 3 to frame 7, then hits it against the floor on frame 8.
fn slam() -> Game {
    let mut g = grab(20.0);
    let mv = g.mv(Slot::ThrowForward);
    let blow = HitDef { damage: 5.0, growth: 0.0, base: 0.0, ..HitDef::default() };
    mv.hitboxes.push(HitboxDef { hit: blow, ..mv.hitboxes[0].clone() });
    mv.events.insert(0, MoveEvent { frame: 8, when: When::Any, kind: EventKind::Blow(1) });
    let carry = |frame: u16| match frame {
        1..3 => Carry { at: vec2(8.0, 0.0), ..Carry::default() },
        3..8 => Carry { at: vec2(4.0, 20.0), middle: 1.0, grip: Grip::Carried, turn: 45.0 * f32::from(frame) },
        _ => Carry { at: vec2(10.0, 0.0), grip: Grip::Crushed, ..Carry::default() },
    };
    mv.carry = (1..=10).map(carry).collect();
    g.tap(0, RIGHT);
    g
}

#[test]
fn a_throw_turns_its_victim_and_puts_it_where_the_data_says() {
    let mut g = slam();
    let (x, height) = (g.f(0).pos.x, g.data.fighters[1].attributes.height);
    assert_eq!((g.f(1).grip, g.f(1).pos, g.f(1).grounded()), (Grip::Upright, vec2(x + 8.0, 0.0), true));
    g.step();
    for frame in 3..8u16 {
        g.step();
        let f = g.f(1);
        assert_eq!((f.grip, f.turn, f.grounded()), (Grip::Carried, 45.0 * f32::from(frame), false));
        assert_eq!(f.pos, vec2(x + 4.0, 20.0 - height * 0.5), "held by the middle");
        let shown = pose::pose(f, &g.data.fighters[1]);
        assert_eq!((shown.anim, shown.frame), (Anim::Carried as usize, 1.0 + 9.0 * f32::from(frame)));
    }
    g.step();
    assert_eq!((g.f(1).grip, g.f(1).pos, g.f(1).grounded()), (Grip::Crushed, vec2(x + 10.0, 0.0), true));
}

#[test]
fn a_blow_hurts_and_freezes_without_letting_go() {
    let mut g = slam();
    g.run(7);
    assert_eq!(g.f(0).frame, 8);
    close(g.f(1).percent, 20.0 + 5.0 * 1.05 * 1.2, 1e-3);
    let lag = g.f(0).hitlag;
    assert!(lag > 0 && lag == g.f(1).hitlag);
    assert_eq!((g.f(1).action, g.f(0).partner, g.f(1).partner), (Action::Grabbed, 1, 0));
    let at = g.f(1).pos;
    g.run(u32::from(lag));
    assert_eq!((g.f(0).frame, g.f(1).action, g.f(1).pos), (8, Action::Grabbed, at), "frozen in place");
    g.run(2);
    assert_eq!((g.f(0).frame, g.f(1).action), (10, Action::Hitstun));
    // Both hits, once each, and one entry in the stale queue.
    close(g.f(1).percent, 20.0 + 13.0 * 1.05 * 1.2, 1e-3);
    assert_eq!((g.f(0).stale[0].mv, g.f(0).stale[1].mv), (Slot::ThrowForward as u8, NONE));
    assert_eq!((g.f(1).grip, g.f(1).turn), (Grip::Upright, 0.0));
}

#[test]
fn a_command_grab_joins_the_throw_of_the_ground_where_it_caught_its_victim() {
    let mut g = Game::new();
    let grab = g.mv(Slot::Grab).hitboxes.clone();
    *g.mv(Slot::SpecialSide) = MoveDef {
        kind: MoveKind::Special,
        total: 40,
        hitboxes: grab,
        follow_up: Some(FollowUp { next: Slot::ThrowForward as u8, window: (1, 40), trigger: Trigger::Hit }),
        ..MoveDef::default()
    };
    // In the air the victim would be 10 units away on frame 2, on the ground on frame 6.
    let reel = |at: [f32; 9]| at.map(|x| Carry { at: vec2(x, 0.0), ..Carry::default() }).to_vec();
    g.mv(Slot::ThrowForward).carry = reel([14.0, 10.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0]);
    g.mv(Slot::ThrowForward).on_ground = Some(Slot::ThrowUp as u8);
    g.mv(Slot::ThrowUp).carry = reel([30.0, 26.0, 22.0, 18.0, 14.0, 10.0, 6.0, 4.0, 4.0]);
    g.face_off();
    let x = g.f(1).pos.x;
    assert_eq!(x - g.f(0).pos.x, 10.0);
    g.start_move(0, Slot::SpecialSide);
    g.until_action(1, Action::Grabbed);
    assert_eq!((g.f(0).mv, g.f(0).frame, g.f(1).pos.x), (Slot::ThrowUp as u8, 6, x));
}

#[test]
fn a_thrown_fighter_cannot_be_grabbed_again_at_once() {
    let mut g = grab(0.0);
    g.tap(0, UP);
    g.run(10);
    assert!(g.f(1).grab_immunity > 0);
    g.face_off();
    g.start_move(0, Slot::Grab);
    g.run(8);
    assert_eq!(g.f(1).action, Action::Idle);
}

#[test]
fn an_attack_beats_a_grab_and_takes_three_percent() {
    let mut g = Game::new();
    g.face_off();
    g.start_move(0, Slot::Grab);
    g.run(1);
    g.start_move(1, Slot::TiltForward);
    g.f_mut(0).trip_lock = 100;
    g.run(5);
    assert_eq!((g.f(0).action, g.f(1).action), (Action::Hitstun, Action::Move));
    close(g.f(0).percent, 12.6, 1e-4);
    assert_eq!(g.f(1).percent, 3.0);
}

#[test]
fn two_grabs_bounce_apart() {
    let mut g = Game::new();
    g.face_off();
    g.start_move(0, Slot::Grab);
    g.start_move(1, Slot::Grab);
    g.run(6);
    for i in 0..2 {
        assert_eq!((g.f(i).action, g.f(i).hitlag, g.f(i).length), (Action::Rebound, 10, 15));
        assert_eq!((g.f(i).percent, g.f(i).partner), (1.0, NONE));
    }
}

#[test]
fn a_third_fighter_breaks_a_grab_by_hitting_hard_enough() {
    for (damage, breaks) in [(5.0, false), (11.0, true)] {
        let mut g = Game::with_fighters(&[0, 0, 0]);
        g.stand(0, -5.0, 0.0, 1.0);
        g.stand(1, 5.0, 0.0, -1.0);
        g.stand(2, 14.0, 0.0, -1.0);
        g.start_move(0, Slot::Grab);
        g.run(6);
        assert_eq!(g.f(1).action, Action::Grabbed);
        g.hit(Slot::TiltForward).damage = damage;
        g.start_move(2, Slot::TiltForward);
        g.until_hit();
        assert_eq!(g.f(1).action != Action::Grabbed, breaks);
        g.step();
        assert_eq!(g.f(0).partner == NONE, breaks);
        if breaks {
            g.until("the grabber is free", |g| g.f(0).action == Action::Idle);
        }
    }
}

#[test]
fn pummelling_without_a_break_does_not_hold_forever() {
    for mash_every in [1, 2, 3, 7] {
        let mut g = grab(0.0);
        let mut frozen = 0;
        let mut ticks = 0;
        while g.f(1).action == Action::Grabbed && ticks < 1000 {
            g.held[0] = if ticks % mash_every == 0 { ATTACK } else { NEUTRAL };
            let before = g.f(1).percent;
            g.step();
            ticks += 1;
            frozen += u32::from(g.f(0).frozen);
            if g.saw(|e| matches!(e, Event::Hit { .. })) {
                assert!(g.f(1).percent > before, "a pummel without damage at {before}%");
            }
        }
        // 90 frames at 0%, the freezes, and the pummel that was going on when time ran out.
        let pummel = u32::from(g.mv(Slot::Pummel).total);
        assert!((89..=89 + pummel + 1).contains(&(ticks - frozen)), "{ticks} ticks, {frozen} of them frozen");
        assert_eq!((g.f(0).action, g.f(1).action), (Action::GrabRelease, Action::GrabRelease));
        assert_eq!((g.f(0).partner, g.f(1).partner), (NONE, NONE));
    }
}

#[test]
fn a_pummel_does_not_clank_with_a_third_fighter() {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.stand(0, -5.0, 0.0, 1.0);
    g.stand(1, 5.0, 0.0, -1.0);
    g.stand(2, 14.0, 0.0, -1.0);
    // Weak enough to leave the grab alone.
    g.hit(Slot::Jab).damage = 1.0;
    g.start_move(0, Slot::Grab);
    g.run(6);
    // Both hitboxes come out on the same tick, on the same spot.
    g.start_move(2, Slot::Jab);
    g.run(2);
    g.tap(0, ATTACK);
    assert_eq!((g.f(0).mv, g.f(2).frame), (Slot::Pummel as u8, 3));
    assert!(!g.saw(|e| matches!(e, Event::Clanked { .. })));
    assert_eq!((g.f(0).partner, g.f(1).partner, g.f(1).action), (1, 0, Action::Grabbed));
    g.run(60);
    assert_eq!((g.f(0).partner, g.f(1).partner), (1, 0));
}

#[test]
fn a_projectile_does_not_stop_a_pummel() {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.stand(0, -5.0, 0.0, 1.0);
    g.stand(1, 5.0, 0.0, -1.0);
    g.stand(2, 60.0, 0.0, -1.0);
    g.start_move(2, Slot::SpecialNeutral);
    g.until("the shot", |g| g.state.projectiles[0].active);
    g.start_move(0, Slot::Grab);
    g.run(6);
    assert_eq!(g.f(1).partner, 0);
    let target = g.f(0).pos + vec2(8.0, 7.0);
    g.state.projectiles[0].pos = target;
    g.state.projectiles[0].vel = Vec2::ZERO;
    // The shot meets the pummel only.
    g.f_mut(1).invincible = 60;
    g.tap(0, ATTACK);
    assert_eq!(g.f(0).mv, Slot::Pummel as u8);
    assert!(!g.saw(|e| matches!(e, Event::Clanked { .. })));
    assert_eq!((g.f(0).partner, g.f(1).partner), (1, 0));
}

#[test]
fn hitting_the_grabber_frees_its_target() {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.stand(0, -5.0, 0.0, 1.0);
    g.stand(1, 5.0, 0.0, -1.0);
    g.stand(2, -15.0, 0.0, 1.0);
    g.start_move(0, Slot::Grab);
    g.run(6);
    g.start_move(2, Slot::TiltForward);
    g.until_hit();
    assert_eq!(g.f(0).action, Action::Hitstun);
    assert_eq!((g.f(0).partner, g.f(1).partner, g.f(1).action), (NONE, NONE, Action::Idle));
}

#[test]
fn grabs_reach_through_shields_but_not_lying_fighters() {
    let mut g = Game::new();
    g.face_off();
    g.held[1] = SHIELD;
    g.run(3);
    g.start_move(0, Slot::Grab);
    g.run(6);
    assert_eq!(g.f(1).action, Action::Grabbed);

    let mut g = Game::new();
    g.face_off();
    g.f_mut(1).start_late(Action::Lying, 220);
    g.start_move(0, Slot::Grab);
    g.run(10);
    assert_eq!(g.f(1).action, Action::Lying);
}
