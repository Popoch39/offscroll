use crate::harness::*;
use sim::data::*;
use sim::math::{angle_of, polar};
use sim::*;

/// Ticks until each fighter jumps, both holding the button.
fn first_jumps(g: &mut Game) -> [u32; 2] {
    g.held[0] = JUMP;
    g.held[1] = JUMP;
    let mut ticks = [0; 2];
    for tick in 1..200 {
        g.step();
        for (i, seen) in ticks.iter_mut().enumerate() {
            if *seen == 0 && matches!(g.f(i).action, Action::JumpSquat | Action::AirJump) {
                *seen = tick;
            }
        }
    }
    ticks
}

/// Fighter 0 uses a move on fighter 1, who has this percent. Stops on the tick of the hit.
fn strike(slot: Slot, percent: f32) -> (Game, Event) {
    let mut g = Game::new();
    g.face_off();
    land_hit(g.start_with(slot, percent))
}

fn land_hit(mut g: Game) -> (Game, Event) {
    let event = g.until_hit();
    (g, event)
}

impl Game {
    fn start_with(mut self, slot: Slot, percent: f32) -> Game {
        self.f_mut(1).percent = percent;
        // No random trip.
        self.f_mut(1).trip_lock = 100;
        self.start_move(0, slot);
        self
    }
}

#[track_caller]
fn hit_values(event: Event) -> (f32, f32, u16) {
    match event {
        Event::Hit { damage, knockback, hitlag, .. } => (damage, knockback, hitlag),
        other => panic!("not a hit: {other:?}"),
    }
}

#[test]
fn a_hit_follows_the_reference_vector() {
    let (mut g, event) = strike(Slot::TiltForward, 0.0);
    assert_eq!(g.f(0).frame, 5, "the hitbox comes out on frame 5");
    let (damage, knockback, hitlag) = hit_values(event);
    close(damage, 10.5, 1e-4);
    close(knockback, 57.020, 2e-3);
    assert_eq!(hitlag, 12);
    // 1.2 in one against one, on the percent only.
    close(g.f(1).percent, 12.6, 1e-4);
    assert_eq!((g.f(1).action, g.f(1).length, g.f(1).tumble), (Action::Hitstun, 21, false));

    // Both freeze for the same 12 frames.
    let (a, b) = (g.f(0).pos, g.f(1).pos);
    for _ in 0..12 {
        g.step();
        assert_eq!((g.f(0).pos, g.f(1).pos, g.f(0).frame, g.f(1).frame), (a, b, 5, 0));
    }
    g.step();
    assert_eq!((g.f(0).frame, g.f(1).frame), (6, 1));
    // Low Sakurai angle: slides along the ground at 0.8 of the launch speed.
    close(g.f(1).pos.x - b.x, 57.020 * 0.03 * 0.8, 1e-3);
    assert_eq!(g.f(1).pos.y, 0.0);
}

#[test]
fn frame_advantage_is_hitstun_minus_recovery() {
    let (mut g, _) = strike(Slot::TiltForward, 0.0);
    // 12 frames of hitlag, then 20 frames of recovery against 21 of hitstun, and the next frame is free.
    assert_eq!(first_jumps(&mut g), [12 + 20 + 1, 12 + 21 + 1]);
}

#[test]
fn a_strong_hit_tumbles_for_the_reference_hitstun() {
    let (mut g, event) = strike(Slot::SmashForward, 100.0);
    let (_, knockback, hitlag) = hit_values(event);
    close(knockback, 181.992, 2e-3);
    assert_eq!((hitlag, g.f(1).length, g.f(1).tumble), (15, 46, true));
    let speed = 181.992 * 0.03;
    close(g.f(1).launch.x, polar(38.0, speed).x, 1e-3);
    close(g.f(1).launch.y, polar(38.0, speed).y + 5.0 * (0.087 - 0.075), 1e-3);
    g.f_mut(1).pos.x = -150.0;
    g.run(15 + 46);
    assert_eq!((g.f(1).action, g.f(1).frame), (Action::Hitstun, 46));
    g.step();
    assert_eq!(g.f(1).action, Action::Tumble);
}

#[test]
fn the_speed_up_of_tumble_hitstun_does_not_change_the_path() {
    let (mut g, _) = strike(Slot::SmashForward, 100.0);
    g.f_mut(1).pos = vec2(-150.0, 60.0);
    g.run(15);
    let f = *g.f(1);
    let (mut pos, mut launch, mut fall) = (f.pos, f.launch, 0.0f32);
    let mut path = vec![pos];
    for _ in 0..80 {
        pos += launch + vec2(0.0, fall);
        launch = sim::knockback::decay(launch, f.launch_decay, 1.0);
        fall = (fall - 0.087).max(-1.5);
        path.push(pos);
    }
    for _ in 0..46 {
        g.step();
        let p = g.f(1).pos;
        let off = path.windows(2).map(|w| {
            let near = sim::math::closest_on_segment(p, w[0], w[1]);
            (near - p).length()
        });
        let off = off.fold(f32::INFINITY, f32::min);
        assert!(off < 0.35, "{off} away from the path at {p:?}");
    }
    // 46 real frames cover the 72 physics frames of the original hitstun.
    let done = path.iter().position(|q| q.x > g.f(1).pos.x).unwrap_or(0);
    assert!((71..=73).contains(&done), "{done} physics frames");
}

#[test]
fn rage_and_crouch_scale_knockback() {
    let kb = |setup: &dyn Fn(&mut Game)| {
        let mut g = Game::new();
        g.face_off();
        setup(&mut g);
        hit_values(land_hit(g.start_with(Slot::SmashForward, 100.0)).1)
    };
    close(kb(&|g| g.f_mut(0).percent = 150.0).1, 200.191, 2e-3);
    let crouched = kb(&|g| {
        g.held[1] = tilt(0, -120);
        g.f_mut(1).start_late(Action::Crouch, 0);
        g.f_mut(1).input.stick = vec2(0.0, -1.0);
    });
    close(crouched.1, 181.992 * 0.85, 2e-3);
    assert_eq!(crouched.2, 10, "15 frames of hitlag * 0.67");
}

#[test]
fn moves_get_stale_and_fresh_again() {
    let mut g = Game::new();
    let mut damages = Vec::new();
    for slot in [Slot::TiltForward, Slot::TiltForward, Slot::TiltForward, Slot::TiltUp, Slot::TiltForward] {
        g.face_off();
        g.f_mut(1).percent = 0.0;
        g.f_mut(1).trip_lock = 100;
        g.f_mut(0).hitlag = 0;
        g.f_mut(1).hitlag = 0;
        g.start_move(0, slot);
        damages.push(hit_values(g.until_hit()).0);
    }
    close(damages[0], 10.5, 1e-4);
    close(damages[1], 10.0 * (1.0 - 0.09), 1e-4);
    close(damages[2], 10.0 * (1.0 - 0.09 - 0.08545), 1e-4);
    close(damages[3], 6.0 * 1.05, 1e-4);
    close(damages[4], 10.0 * (1.0 - 0.08545 - 0.07635 - 0.0679), 1e-4);
}

#[test]
fn a_multi_hit_enters_the_stale_queue_once() {
    let mut g = Game::new();
    g.float(0, -5.0, 100.0, 1.0);
    g.float(1, 5.0, 100.0, -1.0);
    g.start_move(0, Slot::AirDown);
    let mut hits = 0;
    for _ in 0..60 {
        g.step();
        hits += g.events.as_slice().iter().filter(|e| matches!(e, Event::Hit { .. })).count();
    }
    assert!(hits >= 3, "{hits} hits, one every 5 frames");
    assert_eq!(g.f(0).stale.iter().filter(|s| s.mv == Slot::AirDown as u8).count(), 1);
}

#[test]
fn an_autolink_carries_the_victim_along_on_both_sides() {
    for side in [1.0, -1.0] {
        let mut g = Game::new();
        g.float(0, -5.0 * side, 100.0, side);
        g.float(1, 5.0 * side, 100.0, -side);
        g.f_mut(0).vel = vec2(1.0 * side, 0.0);
        g.start_move(0, Slot::AirDown);
        g.until_hit();
        assert!(g.f(1).launch.x * side > 0.0, "{:?} on side {side}", g.f(1).launch);
    }
}

#[test]
fn angle_362_goes_from_the_hitbox_to_the_body() {
    let mut g = Game::new();
    g.mv(Slot::AirNeutral).hitboxes[0].hit =
        HitDef { angle: 362, base: 60.0, growth: 0.0, damage: 5.0, ..HitDef::default() };
    g.float(0, -5.0, 100.0, 1.0);
    // The body is above and in front of the hitbox.
    g.float(1, 5.0, 104.0, -1.0);
    g.start_move(0, Slot::AirNeutral);
    g.until_hit();
    let from = g.f(0).pos + vec2(8.0, 7.0);
    let expected = angle_of(g.f(1).pos + vec2(0.0, 7.5) - from);
    close(angle_of(g.f(1).launch), expected, 1.5);
}

#[test]
fn short_hop_aerials_deal_less_damage() {
    for (short, damage) in [(true, 8.0 * 1.05 * 0.85), (false, 8.0 * 1.05)] {
        let mut g = Game::new();
        g.float(0, -5.0, 100.0, 1.0);
        g.float(1, 5.0, 100.0, -1.0);
        g.f_mut(0).short_hop = short;
        g.start_move(0, Slot::AirNeutral);
        close(hit_values(g.until_hit()).0, damage, 1e-4);
    }
}

#[test]
fn a_jump_with_a_buffered_attack_is_a_short_hop_aerial() {
    let mut g = Game::new();
    g.held[0] = with(JUMP, ATTACK);
    g.run(4);
    let f = g.f(0);
    assert_eq!((f.action, f.mv, f.frame), (Action::Move, Slot::AirNeutral as u8, 1));
    assert!(f.short_hop && f.short_hop_attack);
}

#[test]
fn smash_charge_raises_damage_up_to_40_percent() {
    // Held ticks after the charge frame, damage factor, ticks spent charging.
    for (held, factor, ticks) in [(0, 1.0, 0), (30, 1.2, 30), (60, 1.4, 60), (100, 1.4, 100), (300, 1.4, 180)] {
        let mut g = Game::new();
        g.face_off();
        g.start_move(0, Slot::SmashForward);
        g.held[0] = ATTACK;
        g.run(8);
        assert!(g.f(0).charging);
        let mut spent = 0;
        for _ in 0..held {
            g.step();
            spent += 1;
            if !g.f(0).charging {
                break;
            }
        }
        g.held[0] = NEUTRAL;
        let start = spent;
        let mut left = 0;
        let event = loop {
            g.step();
            left += 1;
            if let Some(event) = g.events.as_slice().iter().find(|e| matches!(e, Event::Hit { .. })) {
                break *event;
            }
        };
        close(hit_values(event).0, 14.0 * 1.05 * factor, 1e-3);
        assert_eq!(start + left, ticks + 7, "held {held}");
    }
}

#[test]
fn directional_influence_turns_the_launch_and_changes_its_speed() {
    let launch = |stick: Vec2| {
        let (mut g, _) = strike(Slot::SmashForward, 100.0);
        g.held[1] = Input::new(stick, 0);
        g.run(15);
        g.f(1).launch
    };
    let free = launch(Vec2::ZERO);
    let angle = angle_of(free);
    let turned = launch(polar(angle + 90.0, 1.0));
    close(angle_of(turned) - angle, 9.74, 0.05);
    close(turned.length() / free.length(), 1.0 + 0.095 * polar(angle + 90.0, 1.0).y, 1e-2);
    let down = launch(polar(angle - 90.0, 1.0));
    close(angle_of(down) - angle, -9.74, 0.05);
    close(down.length() / free.length(), 1.0 + 0.08 * polar(angle - 90.0, 1.0).y, 1e-2);
}

#[test]
fn no_influence_on_a_hit_that_does_not_tumble() {
    let (mut g, _) = strike(Slot::TiltForward, 0.0);
    let before = g.f(1).launch;
    g.held[1] = tilt(80, 80);
    g.run(12);
    assert_eq!(g.f(1).launch, before);
}

#[test]
fn smash_di_moves_two_units_every_four_frames() {
    let mut g = Game::new();
    g.float(0, -5.0, 100.0, 1.0);
    g.float(1, 5.0, 100.0, -1.0);
    g.hit(Slot::AirNeutral).damage = 30.0;
    g.start_move(0, Slot::AirNeutral);
    g.until_hit();
    let start = g.f(1).pos;
    g.held[1] = RIGHT;
    g.step();
    assert_eq!(g.f(1).pos, start, "nothing on the first frame of hitlag");
    g.held[1] = NEUTRAL;
    g.step();
    g.held[1] = RIGHT;
    g.step();
    close(g.f(1).pos.x - start.x, 2.0, 1e-4);
    g.held[1] = NEUTRAL;
    g.step();
    g.held[1] = UP;
    g.step();
    assert_eq!(g.f(1).pos.y, start.y, "too early, kept for later");
    g.run(2);
    close(g.f(1).pos.y - start.y, 2.0, 1e-4);
    // Holding does nothing more.
    let held = g.f(1).pos;
    g.run(5);
    assert_eq!(g.f(1).pos, held);
}

#[test]
fn smash_di_of_a_grounded_target_is_horizontal() {
    let up_on_frame = |frame: u32| {
        let (mut g, _) = strike(Slot::SmashForward, 0.0);
        let y = g.f(1).pos.y;
        g.run(frame - 1);
        g.held[1] = UP;
        g.run(3);
        g.f(1).pos.y - y
    };
    close(up_on_frame(2), 2.0, 1e-4);
    assert_eq!(up_on_frame(3), 0.0);
}

#[test]
fn an_electric_hit_freezes_longer() {
    let mut g = Game::new();
    g.face_off();
    g.hit(Slot::TiltForward).effect = Effect::Electric;
    g.start_move(0, Slot::TiltForward);
    assert_eq!(hit_values(g.until_hit()).2, ((10.5f32 * 0.65 + 6.0) * 1.5) as u16);
}

#[test]
fn landing_during_an_aerial_costs_its_lag_unless_it_autocancels() {
    // The neutral aerial has 6 frames of lag and autocancels on frames 1-2 and from 39.
    for (frame, lag) in [(2, 1), (3, 6), (38, 6), (39, 1)] {
        let mut g = Game::new();
        g.float(0, 70.0, 60.0, 1.0);
        g.start_move(0, Slot::AirNeutral);
        g.run(frame - 1);
        let y = g.f(0).pos.y;
        g.f_mut(0).pos.y -= y - 0.01;
        g.f_mut(0).vel.y = -0.5;
        g.f_mut(0).fall_frames = 0;
        g.step();
        assert_eq!((g.f(0).action, g.f(0).length), (Action::Land, lag), "landing on frame {frame}");
    }
}

#[test]
fn landing_lag_of_zero_does_not_lock_the_fighter() {
    let mut g = Game::new();
    g.mv(Slot::AirNeutral).landing_lag = 0;
    g.float(0, 0.0, 6.0, 1.0);
    g.start_move(0, Slot::AirNeutral);
    g.until_action(0, Action::Land);
    g.run(2);
    assert_eq!(g.f(0).action, Action::Idle);
}

#[test]
fn clanking_attacks_both_rebound() {
    let mut g = Game::new();
    // Hitboxes meet, bodies are out of reach.
    g.stand(0, -10.0, 0.0, 1.0);
    g.stand(1, 10.0, 0.0, -1.0);
    g.start_move(0, Slot::TiltForward);
    g.start_move(1, Slot::TiltForward);
    g.run(5);
    assert!(g.saw(|e| matches!(e, Event::Clanked { .. })));
    for i in 0..2 {
        // floor((10 + 4) * 15 / 8) after the freeze of the stronger attack.
        assert_eq!((g.f(i).action, g.f(i).length, g.f(i).hitlag, g.f(i).percent), (Action::Rebound, 26, 12, 0.0));
    }
    assert_eq!(first_jumps(&mut g), [12 + 26 + 1; 2]);
}

#[test]
fn a_much_stronger_attack_goes_through_and_hits_on_the_next_frame() {
    let mut g = Game::new();
    g.hit(Slot::TiltForward).damage = 20.0;
    g.stand(0, -6.0, 0.0, 1.0);
    g.stand(1, 6.0, 0.0, -1.0);
    g.start_move(0, Slot::TiltForward);
    g.f_mut(0).frame = 1;
    g.start_move(1, Slot::TiltDown);
    g.run(4);
    assert!(g.saw(|e| matches!(e, Event::Clanked { .. })));
    assert_eq!((g.f(1).action, g.f(1).percent), (Action::Rebound, 0.0));
    assert_eq!((g.f(0).action, g.f(0).hitlag), (Action::Move, 0));
    g.step();
    assert!(g.saw(|e| matches!(e, Event::Hit { attacker: 0, victim: 1, .. })));
    assert_eq!(g.f(0).percent, 0.0);
}

#[test]
fn a_transcendent_attack_never_clanks_and_a_trample_never_rebounds() {
    for (clank, first, second) in
        [(Clank::Transcendent, Action::Move, Action::Move), (Clank::Trample, Action::Move, Action::Rebound)]
    {
        let mut g = Game::new();
        g.stand(0, -10.0, 0.0, 1.0);
        g.stand(1, 10.0, 0.0, -1.0);
        g.start_move(0, Slot::TiltForward);
        g.start_move(1, Slot::TiltUp);
        g.hit(Slot::TiltForward).clank = clank;
        g.run(5);
        assert_eq!((g.f(0).action, g.f(1).action), (first, second), "{clank:?}");
    }
}

#[test]
fn aerials_trade_and_both_fighters_take_the_full_hit() {
    let mut g = Game::new();
    g.float(0, -5.0, 100.0, 1.0);
    g.float(1, 5.0, 100.0, -1.0);
    g.f_mut(0).percent = 60.0;
    g.f_mut(1).percent = 60.0;
    g.start_move(0, Slot::AirNeutral);
    g.start_move(1, Slot::AirNeutral);
    g.run(3);
    let hits = g.events.as_slice().iter().filter(|e| matches!(e, Event::Hit { .. })).count();
    assert_eq!(hits, 2);
    let (a, b) = (*g.f(0), *g.f(1));
    assert_eq!((a.action, b.action), (Action::Hitstun, Action::Hitstun));
    assert_eq!((a.percent, a.length, a.hitlag, a.launch), (b.percent, b.length, b.hitlag, b.launch.faced(-1.0)));
}

#[test]
fn armor_takes_the_damage_without_the_knockback() {
    for (armor, slot, holds) in [
        (Armor::Super, Slot::SmashForward, true),
        (Armor::Damage(11.0), Slot::TiltForward, true),
        (Armor::Damage(10.0), Slot::TiltForward, false),
        (Armor::Knockback(58.0), Slot::TiltForward, true),
        (Armor::Knockback(57.0), Slot::TiltForward, false),
    ] {
        let mut g = Game::new();
        g.face_off();
        g.start_move(1, Slot::SpecialSide);
        g.f_mut(1).armor = armor;
        g.f_mut(1).armor_left = 30;
        g.start_move(0, slot);
        g.until("the hit", |g| g.f(1).percent > 0.0);
        assert_eq!(g.f(1).action == Action::Move, holds, "{armor:?}");
        assert!(g.f(1).hitlag > 0 && g.f(1).hitlag == g.f(0).hitlag);
        assert_eq!(g.saw(|e| matches!(e, Event::Armored { victim: 1, .. })), holds);
    }
}

#[test]
fn an_invincible_body_only_freezes_the_attacker_and_an_intangible_one_does_nothing() {
    let mut g = Game::new();
    g.face_off();
    g.f_mut(1).invincible = 60;
    g.start_move(0, Slot::TiltForward);
    g.run(5);
    assert_eq!((g.f(0).hitlag, g.f(1).hitlag, g.f(1).percent), (12, 0, 0.0));

    let mut g = Game::new();
    g.face_off();
    g.f_mut(1).intangible = 60;
    g.start_move(0, Slot::TiltForward);
    g.run(5);
    assert_eq!((g.f(0).hitlag, g.f(1).percent), (0, 0.0));
}

#[test]
fn a_counter_answers_with_the_incoming_damage() {
    // Incoming damage, answer: 1.3 times, at least 8 and at most 50.
    for (incoming, answer) in [(10.0, 10.5 * 1.3), (2.0, 8.0), (60.0, 50.0)] {
        let mut g = Game::new();
        g.face_off();
        g.hit(Slot::TiltForward).damage = incoming;
        g.start_move(1, Slot::SpecialDown);
        g.run(5);
        g.start_move(0, Slot::TiltForward);
        g.until("the counter", |g| g.saw(|e| matches!(e, Event::Countered { fighter: 1, .. })));
        assert_eq!(g.f(1).percent, 0.0);
        close(g.f(1).counter_damage, answer, 1e-3);
        let (damage, ..) = hit_values(g.until_hit());
        close(damage, answer * 1.05, 1e-3);
        assert!(g.f(0).percent > 0.0);
    }
}

#[test]
fn a_counter_freezes_for_twelve_frames_and_protects_eight_more() {
    let mut g = Game::new();
    g.face_off();
    g.start_move(1, Slot::SpecialDown);
    g.run(5);
    g.start_move(0, Slot::TiltForward);
    g.until("the counter", |g| g.saw(|e| matches!(e, Event::Countered { fighter: 1, .. })));
    assert_eq!((g.f(0).hitlag, g.f(1).hitlag), (12, 12));
    // Out of reach, so the answer freezes nobody.
    g.stand(0, -60.0, 0.0, 1.0);
    g.run(12);
    let protected = (1..=20).filter(|_| {
        g.step();
        g.f(1).intangible > 0
    });
    assert_eq!(protected.count(), 8);
}

#[test]
fn a_projectile_freezes_only_its_target() {
    let mut g = Game::new();
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 0.0, 0.0, -1.0);
    g.tap(0, SPECIAL);
    g.run(10);
    assert!(g.state.projectiles.iter().all(|p| !p.active));
    g.step();
    assert!(g.saw(|e| matches!(e, Event::Fired { fighter: 0, projectile: 0, .. })));
    let (damage, _, hitlag) = hit_values(g.until_hit());
    close(damage, 6.3, 1e-4);
    assert_eq!((g.f(1).hitlag, g.f(0).hitlag), (hitlag, 0));
    assert!(g.state.projectiles.iter().all(|p| !p.active), "spent");
    assert_eq!(g.f(0).stale[0].mv, Slot::SpecialNeutral as u8);
}

#[test]
fn a_reflected_projectile_comes_back_stronger() {
    let mut g = Game::new();
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 0.0, 0.0, -1.0);
    g.start_move(0, Slot::SpecialNeutral);
    g.run(18);
    g.start_move(1, Slot::SpecialSide);
    g.until("the reflection", |g| g.saw(|e| matches!(e, Event::Reflected { fighter: 1, .. })));
    let shot = *g.state.projectiles.iter().find(|p| p.active).expect("still flying");
    assert_eq!((shot.owner, shot.power, shot.reflections), (1, 1.4, 1));
    close(shot.vel.x, -2.6, 1e-5);
    let event = g.until_hit();
    assert!(matches!(event, Event::Hit { attacker: 1, victim: 0, .. }));
    close(hit_values(event).0, 6.0 * 1.4 * 1.05, 1e-3);
    assert_eq!(g.f(1).percent, 0.0);
}

#[test]
fn a_reflected_projectile_belongs_to_the_reflecting_move() {
    // Its lifetime starts again, whatever was left, and does not add up over several reflections.
    for (lifetime, left) in [(0.5, 30), (1.0, 60), (1.25, 75)] {
        let mut g = Game::new();
        g.mv(Slot::SpecialSide).events[0].kind = EventKind::Reflect { frames: 20, damage: 1.4, speed: 1.3, lifetime };
        g.stand(0, -40.0, 0.0, 1.0);
        g.stand(1, 0.0, 0.0, -1.0);
        // Both used their own neutral special many times. Neither matters once reflected.
        for i in 0..2 {
            g.f_mut(i).stale = [state::StaleMove { mv: Slot::SpecialNeutral as u8, on_shield: false }; 9];
        }
        g.start_move(0, Slot::SpecialNeutral);
        g.run(18);
        g.start_move(1, Slot::SpecialSide);
        g.until("the reflection", |g| g.saw(|e| matches!(e, Event::Reflected { fighter: 1, .. })));
        let shot = *g.state.projectiles.iter().find(|p| p.active).expect("still flying");
        assert_eq!((shot.life - shot.age, shot.mv), (left, Slot::SpecialSide as u8));
        // Fresh: this is the first hit of the reflecting move.
        close(hit_values(g.until_hit()).0, 6.0 * 1.4 * 1.05, 1e-3);
        assert_eq!(g.f(1).stale[0].mv, Slot::SpecialSide as u8);
        assert_eq!(g.f(0).stale[0].mv, Slot::SpecialNeutral as u8);
    }
}

#[test]
fn a_projectile_too_strong_for_the_reflector_goes_through() {
    let mut g = Game::new();
    g.data.fighters[0].projectiles[0].hit.damage = 60.0;
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 0.0, 0.0, -1.0);
    g.start_move(0, Slot::SpecialNeutral);
    g.run(18);
    g.start_move(1, Slot::SpecialSide);
    g.until_hit();
    assert!(g.f(1).percent > 0.0);
    // Struck: the reflector is over with the move.
    assert_eq!((g.f(1).action, g.f(1).reflect_left), (Action::Hitstun, 0));
}

#[test]
fn attacks_and_projectiles_meet() {
    // Attack damage, is the shot destroyed, does the attack rebound.
    for (damage, destroyed, rebounds) in [(10.0, true, true), (20.0, true, false)] {
        let mut g = Game::new();
        g.hit(Slot::TiltForward).damage = damage;
        shoot_at_a_tilt(&mut g);
        assert_eq!(g.state.projectiles.iter().all(|p| !p.active), destroyed, "{damage}");
        assert_eq!(g.f(1).action == Action::Rebound, rebounds, "{damage}");
        assert_eq!(g.f(1).percent, 0.0);
    }
    // A much stronger shot stops the attack and hits on the next frame.
    let mut g = Game::new();
    g.data.fighters[0].projectiles[0].hit.damage = 30.0;
    shoot_at_a_tilt(&mut g);
    assert_eq!((g.f(1).action, g.f(1).percent), (Action::Rebound, 0.0));
    g.until("the shot", |g| g.f(1).percent > 0.0);
}

fn shoot_at_a_tilt(g: &mut Game) {
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 0.0, 0.0, -1.0);
    g.start_move(0, Slot::SpecialNeutral);
    g.until("the shot in range", |g| g.state.projectiles[0].active && g.state.projectiles[0].pos.x > -18.0);
    g.start_move(1, Slot::TiltForward);
    g.f_mut(1).frame = 4;
    g.until("the clank", |g| g.saw(|e| matches!(e, Event::Clanked { .. })));
}

#[test]
fn equal_projectiles_destroy_each_other() {
    let mut g = Game::new();
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 40.0, 0.0, -1.0);
    g.start_move(0, Slot::SpecialNeutral);
    g.start_move(1, Slot::SpecialNeutral);
    g.until("the clank", |g| g.saw(|e| matches!(e, Event::Clanked { .. })));
    assert!(g.state.projectiles.iter().all(|p| !p.active));
}

#[test]
fn a_meteor_sends_an_airborne_target_down() {
    let mut g = Game::new();
    g.float(0, -5.0, 100.0, 1.0);
    g.float(1, 5.0, 100.0, -1.0);
    g.f_mut(1).percent = 60.0;
    g.start_move(0, Slot::AirForward);
    g.until_hit();
    assert!(g.f(1).meteor && g.f(1).launch.y < -2.4 && !g.f(1).untechable);
}

/// The bottom line is higher for a meteor: the hit must know it, or its KO passes for an ordinary blow.
#[test]
fn a_meteor_that_kos_is_announced_as_lethal() {
    let mut outcomes = Vec::new();
    for percent in (0..=200).step_by(10) {
        let mut g = Game::new();
        g.step();
        g.float(0, 145.0, 0.0, 1.0);
        g.float(1, 155.0, 0.0, -1.0);
        g.f_mut(1).percent = percent as f32;
        g.start_move(0, Slot::AirForward);
        let event = g.until_hit();
        assert!(g.f(1).meteor);
        let Event::Hit { lethal, .. } = event else { unreachable!() };
        while g.f(1).action == Action::Hitstun {
            g.step();
        }
        let dies = g.f(1).action == Action::Dead;
        assert_eq!(lethal, dies, "at {percent}%");
        outcomes.push(dies);
    }
    assert!(outcomes.contains(&true) && outcomes.contains(&false), "{outcomes:?}");
}

#[test]
fn a_meteor_bounces_a_grounded_target_that_cannot_tech() {
    let (mut g, event) = strike(Slot::SmashDown, 60.0);
    let (_, knockback, _) = hit_values(event);
    assert!(knockback >= 80.0);
    assert_eq!(g.f(1).length, sim::knockback::hitstun(knockback, 0.0, false), "hitstun does not change");
    close(g.f(1).launch.y, knockback * 0.03 * 0.95, 1e-3);
    assert!(g.f(1).untechable && !g.f(1).grounded() && !g.f(1).meteor);

    // Too weak to tumble: hitstun only.
    g = Game::new();
    g.hit(Slot::SmashDown).base = 20.0;
    g.face_off();
    g = land_hit(g.start_with(Slot::SmashDown, 0.0)).0;
    assert_eq!((g.f(1).action, g.f(1).tumble, g.f(1).grounded()), (Action::Hitstun, false, true));
    close(g.f(1).launch.length(), 0.0, 1e-3);
}

#[test]
fn a_hit_without_knockback_only_freezes_the_attacker() {
    let mut g = Game::new();
    g.face_off();
    *g.hit(Slot::TiltForward) = HitDef { damage: 5.0, growth: 0.0, ..HitDef::default() };
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    assert_eq!((g.f(1).action, g.f(1).hitlag), (Action::Idle, 0));
    assert!(g.f(0).hitlag > 0 && g.f(1).percent > 0.0);
}

#[test]
fn set_knockback_ignores_percent_and_is_not_sped_up() {
    let mut g = Game::new();
    *g.hit(Slot::TiltForward) = HitDef { damage: 5.0, angle: 45, set: 100.0, ..HitDef::default() };
    for percent in [0.0, 200.0] {
        g.face_off();
        g.f_mut(1).hitlag = 0;
        g.f_mut(0).hitlag = 0;
        g.f_mut(1).percent = percent;
        g.start_move(0, Slot::TiltForward);
        let knockback = hit_values(g.until_hit()).1;
        close(knockback, 51.0 * 200.0 / 198.0 * 1.4 + 18.0, 1e-2);
        assert_eq!(g.f(1).length, (knockback * 0.4) as u16 - 1);
        assert!(g.f(1).tumble);
        let hitlag = u32::from(g.f(1).hitlag);
        g.run(hitlag);
        let (x, vx) = (g.f(1).pos.x, g.f(1).launch.x);
        g.step();
        close(g.f(1).pos.x - x, vx, 1e-4);
    }
}

#[test]
fn hitting_two_fighters_counts_as_one_use_of_the_move() {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.stand(0, 0.0, 0.0, 1.0);
    g.stand(1, 9.0, 0.0, -1.0);
    g.stand(2, 11.0, 0.0, -1.0);
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    assert!(g.f(1).percent > 0.0 && g.f(2).percent > 0.0);
    close(g.f(1).percent, 10.5, 1e-4);
    assert_eq!(g.f(0).stale.iter().filter(|s| s.mv != NONE).count(), 1);
}

#[test]
fn a_late_or_weaker_hitbox_loses_to_the_lowest_id() {
    let mut g = Game::new();
    let sweet = g.mv(Slot::TiltForward).hitboxes[0].clone();
    let mut sour = sweet.clone();
    sour.id = 1;
    sour.hit.damage = 3.0;
    g.mv(Slot::TiltForward).hitboxes = vec![sour, sweet];
    g.face_off();
    g.start_move(0, Slot::TiltForward);
    close(hit_values(g.until_hit()).0, 10.5, 1e-4);
}

#[test]
fn holding_attack_goes_on_to_the_next_hit_of_a_jab() {
    let mut g = Game::new();
    let next = Slot::COUNT as u8;
    g.mv(Slot::Jab).follow_up = Some(FollowUp { next, window: (8, 15), trigger: Trigger::Attack });
    g.held[0] = ATTACK;
    g.run(7);
    assert_eq!((g.f(0).mv, g.f(0).frame), (Slot::Jab as u8, 7));
    g.step();
    assert_eq!((g.f(0).mv, g.f(0).frame), (next, 1));
}

#[test]
fn specials_turn_around_and_b_reverse() {
    let mut g = Game::new();
    g.float(0, 0.0, 100.0, 1.0);
    g.f_mut(0).vel.x = 0.5;
    g.tap(0, LEFT);
    g.run(3);
    g.tap(0, SPECIAL);
    assert_eq!((g.f(0).mv, g.f(0).facing), (Slot::SpecialNeutral as u8, -1.0));
    assert!(g.f(0).vel.x > 0.0, "momentum is kept");

    let mut g = Game::new();
    g.float(0, 0.0, 100.0, 1.0);
    g.f_mut(0).vel.x = 0.5;
    g.tap(0, SPECIAL);
    g.tap(0, LEFT);
    assert_eq!(g.f(0).facing, -1.0);
    assert!(g.f(0).vel.x < 0.0, "momentum is flipped");
}

#[test]
fn a_real_stick_takes_three_ticks_to_b_reverse_and_a_slow_push_does_not() {
    for side in [1.0, -1.0] {
        for (way, reversed) in [
            (&[-120][..], true),
            (&[-60, -100], true),
            (&[-35, -60, -100], true),
            // Too slow, then too late.
            (&[-32, -45, -60, -100], false),
            (&[0, 0, 0, -120], false),
        ] {
            let mut g = Game::new();
            g.float(0, 0.0, 100.0, side);
            g.f_mut(0).vel.x = 0.5 * side;
            g.tap(0, SPECIAL);
            for x in way {
                g.tap(0, tilt(x * side as i8, 0));
            }
            g.run(3);
            let f = g.f(0);
            assert_eq!((f.mv, f.facing == -side), (Slot::SpecialNeutral as u8, reversed), "{way:?}");
            assert_eq!(f.vel.x * side < 0.0, reversed, "{way:?}");
        }
    }
}

#[test]
fn an_up_special_works_once_and_leaves_the_fighter_helpless() {
    let mut g = Game::new();
    g.float(0, 0.0, 60.0, 1.0);
    g.tap(0, with(UP, SPECIAL));
    assert_eq!(g.f(0).mv, Slot::SpecialUp as u8);
    assert_eq!(g.until_action(0, Action::Helpless), 30);
    g.held[0] = with(UP, SPECIAL);
    g.run(5);
    assert_eq!(g.f(0).action, Action::Helpless);
    g.held[0] = NEUTRAL;
    g.until_action(0, Action::Land);
    assert_eq!(g.f(0).length, 20);
    assert_eq!(g.f(0).specials_spent, 0);
}

#[test]
fn a_signature_is_painted_then_spent() {
    let mut g = Game::with_fighters(&[1, 0]);
    for (count, slot) in [Slot::Jab, Slot::TiltDown, Slot::TiltDown, Slot::TiltUp].into_iter().enumerate() {
        reset(&mut g);
        g.start_move(0, slot);
        g.until_hit();
        // The same move twice paints a single stroke.
        assert_eq!(g.f(1).stroke_count(), [1, 2, 2, 3][count]);
    }
    reset(&mut g);
    g.start_move(0, Slot::TiltForward);
    assert!(matches!(g.until_hit(), Event::Hit { signed: false, .. }), "a tilt does not spend it");
    reset(&mut g);
    g.start_move(0, Slot::SmashForward);
    let Event::Hit { signed: true, damage, .. } = g.until_hit() else { panic!("not signed") };
    close(damage, 14.0 * 1.05 * 1.5, 1e-3);
    assert_eq!(g.f(1).stroke_count(), 0);
}

fn reset(g: &mut Game) {
    g.face_off();
    for i in 0..2 {
        let f = g.f_mut(i);
        (f.hitlag, f.percent, f.trip_lock, f.pending_di) = (0, 0.0, 100, false);
        f.clear_launch();
    }
}

#[test]
fn a_bell_rings_again_where_it_struck() {
    let mut g = Game::with_fighters(&[2, 0]);
    g.face_off();
    g.start_move(0, Slot::TiltForward);
    let Event::Hit { at, effect: Effect::Toll, .. } = g.until_hit() else { panic!("no toll") };
    let echo = *g.state.projectiles.iter().find(|p| p.active).expect("an echo");
    assert_eq!((echo.def, echo.pos, echo.mv), (1, at, Slot::TiltForward as u8));
    g.run(12 + 5);
    g.stand(1, at.x, 0.0, -1.0);
    let before = g.f(1).percent;
    let again = g.until("the second ring", |g| g.f(1).percent > before);
    assert_eq!(12 + 5 + again, 12 + 17, "after 12 frames of hitlag and a wait of 16");
}

/// A bell hit whose victim is back where it was struck, a few ticks before the echo. Returns that place.
fn before_the_echo(g: &mut Game) -> f32 {
    g.face_off();
    g.start_move(0, Slot::TiltForward);
    let Event::Hit { at, .. } = g.until_hit() else { panic!("no hit") };
    g.run(12 + 5);
    g.stand(1, at.x, 0.0, -1.0);
    at.x
}

#[test]
fn an_echo_waits_for_the_end_of_the_hitlag() {
    for hitlag in [0.5, 1.0, 2.0] {
        let mut g = Game::with_fighters(&[2, 0]);
        g.data.fighters[2].moves[Slot::TiltForward as usize].hitboxes[0].hit.hitlag = hitlag;
        g.face_off();
        g.start_move(0, Slot::TiltForward);
        let Event::Hit { at, .. } = g.until_hit() else { panic!("no hit") };
        g.until("the end of the hitlag", |g| g.f(1).hitlag == 0);
        g.stand(1, at.x, 0.0, -1.0);
        let before = g.f(1).percent;
        assert_eq!(g.until("the echo", |g| g.f(1).percent > before), 17, "hitlag x{hitlag}");
    }
}

#[test]
fn an_echo_draws_toward_where_its_owner_is_now() {
    for (owner, facing) in [(-30.0, 1.0), (-30.0, -1.0), (30.0, 1.0), (30.0, -1.0)] {
        let mut g = Game::with_fighters(&[2, 0]);
        let at = before_the_echo(&mut g);
        g.stand(0, owner, 0.0, facing);
        g.until_hit();
        assert!(g.f(1).launch.x * (owner - at) > 0.0, "owner at {owner} facing {facing}: {:?}", g.f(1).launch);
        assert!(g.state.projectiles.iter().all(|p| !p.active), "it leaves nothing behind");
    }
}

#[test]
fn an_echo_on_its_owner_sends_behind_her() {
    for facing in [1.0, -1.0] {
        let mut g = Game::with_fighters(&[2, 0]);
        let at = before_the_echo(&mut g);
        // Too late for the bodies to push each other apart.
        g.run(11);
        g.stand(0, at, 0.0, facing);
        g.f_mut(0).pos = vec2(at, 40.0);
        g.f_mut(0).leave_ground();
        g.until_hit();
        assert_eq!(g.f(0).pos.x, g.f(1).pos.x);
        assert!(g.f(1).launch.x * facing < 0.0);
    }
}

#[test]
fn an_echo_slides_a_shield_toward_its_owner() {
    for owner in [-30.0, 30.0] {
        let mut g = Game::with_fighters(&[2, 0]);
        let at = before_the_echo(&mut g);
        g.stand(0, owner, 0.0, 1.0);
        g.held[1] = SHIELD;
        assert!(matches!(g.until_hit(), Event::Shielded { attacker: 0, victim: 1, .. }));
        g.run(20);
        assert!((g.f(1).pos.x - at) * owner.signum() > 0.5, "from {at} to {}", g.f(1).pos.x);
    }
}

#[test]
fn a_counter_faces_the_owner_of_an_echo() {
    for owner in [-30.0, 30.0] {
        let mut g = Game::with_fighters(&[2, 0]);
        before_the_echo(&mut g);
        g.stand(0, owner, 0.0, 1.0);
        g.start_move(1, Slot::SpecialDown);
        g.until("the counter", |g| g.saw(|e| matches!(e, Event::Countered { fighter: 1, .. })));
        assert_eq!(g.f(1).facing, owner.signum());
    }
}

#[test]
fn a_bell_hit_on_a_shield_and_an_echo_leave_no_echo() {
    let mut g = Game::with_fighters(&[2, 0]);
    g.data.fighters[2].projectiles[1].hit.effect = Effect::Toll;
    before_the_echo(&mut g);
    g.until_hit();
    assert!(g.state.projectiles.iter().all(|p| !p.active));

    let mut g = Game::with_fighters(&[2, 0]);
    g.face_off();
    g.held[1] = SHIELD;
    g.run(5);
    g.start_move(0, Slot::TiltForward);
    assert!(matches!(g.until_hit(), Event::Shielded { .. }));
    assert!(g.state.projectiles.iter().all(|p| !p.active));
}

/// The echo of a first hit is still waiting when a second one launches its victim to a KO, on any tick of the wait.
#[test]
fn an_echo_never_saves_its_victim_from_a_ko() {
    let falls = |rings: bool, wait: u32| {
        let mut g = Game::with_fighters(&[2, 0]);
        if !rings {
            g.data.fighters[2].mechanic = Mechanic::None;
        }
        let at = before_the_echo(&mut g);
        g.run(wait);
        g.stand(0, at - 8.0, 0.0, 1.0);
        g.stand(1, at, 0.0, -1.0);
        g.f_mut(1).percent = 200.0;
        g.start_move(0, Slot::TiltForward);
        let struck = g.until("the second hit", |g| g.saw(|e| matches!(e, Event::Hit { damage, .. } if *damage > 5.0)));
        let stocks = g.f(1).stocks;
        (0..150)
            .any(|_| {
                g.step();
                g.f(1).stocks < stocks
            })
            .then_some(struck)
    };
    for wait in 0..12 {
        assert!(falls(false, wait).is_some(), "{wait}: a KO without the echo");
        assert!(falls(true, wait).is_some(), "{wait}: saved by the echo");
    }
}

/// Entries of the forward tilt in the stale queue of fighter 0.
fn tilts_counted(g: &Game) -> usize {
    g.f(0).stale.iter().filter(|s| s.mv == Slot::TiltForward as u8).count()
}

#[test]
fn a_move_and_its_echo_enter_the_stale_queue_once() {
    let mut g = Game::with_fighters(&[2, 0]);
    g.face_off();
    g.start_move(0, Slot::TiltForward);
    let Event::Hit { at, .. } = g.until_hit() else { unreachable!() };
    assert_eq!(tilts_counted(&g), 1);
    g.run(17);
    g.stand(1, at.x, 0.0, -1.0);
    let before = g.f(1).percent;
    g.until("the second ring", |g| g.f(1).percent > before);
    assert_eq!(tilts_counted(&g), 1);
}

#[test]
fn a_move_that_only_met_an_invincible_body_first_still_counts_once() {
    let mut g = Game::with_fighters(&[2, 0, 0]);
    g.stand(0, -5.0, 0.0, 1.0);
    g.stand(1, 5.0, 0.0, -1.0);
    g.stand(2, 60.0, 0.0, -1.0);
    g.f_mut(1).invincible = 200;
    g.start_move(0, Slot::TiltForward);
    g.until("the first contact", |g| g.f(0).hitlag > 0);
    assert_eq!(tilts_counted(&g), 0);
    g.stand(2, 5.0, 0.0, -1.0);
    let Event::Hit { victim: 2, at, .. } = g.until_hit() else { panic!("struck someone else") };
    assert_eq!(tilts_counted(&g), 1);
    g.run(17);
    g.stand(2, at.x, 0.0, -1.0);
    let before = g.f(2).percent;
    g.until("the second ring", |g| g.f(2).percent > before);
    assert_eq!(tilts_counted(&g), 1);
}

#[test]
fn the_final_smash_meter_fills_and_drains() {
    let rules = Rules { time: 0, final_smash: true, ..Rules::default() };
    let mut g = Game::with_rules(&[0, 0], rules);
    g.face_off();
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    let passive = (g.state.tick / 15 - 179 / 15) as u16;
    // 12.6%: 9 points per percent taken, 3 per percent dealt.
    assert_eq!((g.f(1).meter, g.f(0).meter), (113 + passive, 38 + passive));

    g.f_mut(0).meter = 1999;
    g.run(15);
    assert_eq!(g.f(0).meter, 2000);
    let mut spent = g.state;
    let left = u32::from(g.f(0).meter_ready);
    g.run(left);
    assert_eq!((g.f(0).meter, g.f(0).meter_ready), (0, 0), "drained after 20 s");
    std::mem::swap(&mut g.state, &mut spent);
    g.f_mut(0).start_late(Action::Idle, 0);
    g.f_mut(0).hitlag = 0;
    g.tap(0, SPECIAL);
    assert_eq!((g.f(0).mv, g.f(0).meter, g.f(0).meter_ready), (Slot::FinalSmash as u8, 0, 0));
}
