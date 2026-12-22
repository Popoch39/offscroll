//! What happens once per frame of an action must not happen again on a tick where hitlag held that frame.

use crate::harness::*;
use sim::data::*;
use sim::*;

/// A forward tilt that hits every 5 frames from 5 to 20, against a victim that stays in reach.
fn drill(shielded: bool) -> Game {
    let mut g = Game::new();
    let hitbox = &mut g.mv(Slot::TiltForward).hitboxes[0];
    hitbox.frames = (5, 20);
    hitbox.rehit = 5;
    hitbox.hit = HitDef { damage: 2.0, growth: 0.0, base: 5.0, ..HitDef::default() };
    g.face_off();
    if shielded {
        g.held[1] = SHIELD;
        g.run(5);
    }
    g.start_move(0, Slot::TiltForward);
    g
}

#[test]
fn a_rehit_strikes_once_per_interval_and_the_move_ends() {
    // floor(2.1 * 0.65 + 6) frames of hitlag on a body, floor((2.1 * 0.65 + 6) * 0.67) on a shield.
    for (shielded, hitlag) in [(false, 7), (true, 4)] {
        let mut g = drill(shielded);
        let mut hits = Vec::new();
        let mut ticks = 0;
        while g.f(0).action == Action::Move && ticks < 200 {
            g.step();
            ticks += 1;
            for event in g.events.as_slice() {
                match event {
                    Event::Hit { hitlag, .. } if !shielded => assert_eq!(*hitlag, 7),
                    Event::Shielded { .. } if shielded => {}
                    _ => continue,
                }
                hits.push((ticks, g.f(0).frame));
            }
        }
        let expected: Vec<_> = (0..4).map(|n| (5 + n * (hitlag + 5), 5 + 5 * n as u16)).collect();
        assert_eq!(hits, expected, "shielded: {shielded}");
        // 25 frames, 4 freezes, and free on the next tick.
        assert_eq!(ticks, 25 + 4 * hitlag + 1, "shielded: {shielded}");
    }
}

#[test]
fn an_attack_hits_nobody_new_while_it_is_frozen() {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.face_off();
    g.stand(2, 60.0, 0.0, -1.0);
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    let hitlag = g.f(0).hitlag;
    // Walks into the frozen attack.
    let at = g.f(1).pos.x + 1.0;
    g.stand(2, at, 0.0, -1.0);
    for _ in 0..hitlag {
        g.step();
        assert_eq!((g.f(0).frame, g.f(2).percent), (5, 0.0));
    }
    g.step();
    assert_eq!(g.f(0).frame, 6);
    assert!(g.f(2).percent > 0.0, "the hitbox is still out on frame 6");
}

#[test]
fn a_piercing_shot_strikes_once_per_interval() {
    let mut g = Game::new();
    let shot = &mut g.data.fighters[0].projectiles[0];
    shot.pierces = true;
    shot.rehit = 5;
    shot.speed = 0.0;
    shot.gravity = 0.0;
    shot.lifetime = 22;
    shot.hit = HitDef { damage: 2.0, growth: 0.0, base: 5.0, ..HitDef::default() };
    g.stand(0, -40.0, 0.0, 1.0);
    g.stand(1, 40.0, 0.0, -1.0);
    g.start_move(0, Slot::SpecialNeutral);
    g.until("the shot", |g| g.state.projectiles[0].active);
    let x = g.state.projectiles[0].pos.x;
    assert_eq!(g.state.projectiles[0].age, 1);
    let mut ages = Vec::new();
    while g.state.projectiles[0].active {
        // Stays in the way, whatever the hits do.
        g.stand(1, x, 0.0, -1.0);
        g.step();
        if g.saw(|e| matches!(e, Event::Hit { victim: 1, .. })) {
            ages.push(g.state.projectiles[0].age);
        }
    }
    assert_eq!(ages, [2, 5, 10, 15, 20]);
}

#[test]
fn nobody_is_pushed_during_hitlag() {
    let mut g = Game::new();
    g.stand(0, 0.0, 0.0, 1.0);
    g.stand(1, 5.0, 0.0, -1.0);
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    let (a, b) = (g.f(0).pos, g.f(1).pos);
    let hitlag = u32::from(g.f(0).hitlag);
    g.run(hitlag);
    assert_eq!((g.f(0).pos, g.f(1).pos), (a, b));
}

#[test]
fn events_of_a_move_run_once_even_on_a_frame_held_by_hitlag_or_by_a_charge() {
    let mut g = Game::new();
    g.mv(Slot::TiltForward).events =
        (1..=25).map(|n| MoveEvent { frame: n, when: When::Any, kind: EventKind::Cue(n as u8) }).collect();
    g.mv(Slot::SmashForward).events =
        (1..=50).map(|n| MoveEvent { frame: n, when: When::Any, kind: EventKind::Cue(n as u8) }).collect();
    g.mv(Slot::SmashForward).charge = Some(1);
    for (slot, total) in [(Slot::TiltForward, 25), (Slot::SmashForward, 50)] {
        g.face_off();
        g.f_mut(0).hitlag = 0;
        g.start_move(0, slot);
        g.held[0] = ATTACK;
        let mut cues = Vec::new();
        for tick in 0..150 {
            if tick == 30 {
                g.held[0] = NEUTRAL;
            }
            g.step();
            cues.extend(g.events.as_slice().iter().filter_map(|e| match e {
                Event::Cue { fighter: 0, cue } => Some(*cue),
                _ => None,
            }));
        }
        assert_eq!(cues, (1..=total).collect::<Vec<u8>>(), "{slot:?}");
    }
}

#[test]
fn a_hold_does_not_run_down_during_the_freeze_of_a_pummel() {
    let mut g = Game::new();
    g.face_off();
    g.start_move(0, Slot::Grab);
    g.run(6);
    g.tap(0, ATTACK);
    let hold = g.f(1).hold;
    let hitlag = u32::from(g.f(0).hitlag);
    assert!(hitlag > 0);
    g.run(hitlag);
    assert_eq!(g.f(1).hold, hold);
    g.step();
    assert_eq!(g.f(1).hold, hold - 1.0);
}

#[test]
fn a_later_hit_during_shield_hitlag_sets_its_own_stun() {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.face_off();
    g.stand(2, 15.0, 0.0, -1.0);
    g.held[1] = SHIELD;
    g.run(5);
    g.start_move(0, Slot::TiltForward);
    g.start_move(2, Slot::TiltDown);
    g.f_mut(2).frame = 1;
    // The tilt lands on tick 3 for 5.25 damage, the other one on tick 5 for 10.5.
    g.run(3);
    assert_eq!((g.f(1).action, g.f(1).length), (Action::ShieldStun, 6));
    g.run(2);
    assert_eq!((g.f(1).action, g.f(1).length), (Action::ShieldStun, 10));
    // And the weaker one coming second.
    g = Game::with_fighters(&[0, 0, 0]);
    g.face_off();
    g.stand(2, 15.0, 0.0, -1.0);
    g.held[1] = SHIELD;
    g.run(5);
    g.start_move(0, Slot::TiltForward);
    g.start_move(2, Slot::TiltDown);
    g.f_mut(0).frame = 3;
    g.run(2);
    assert_eq!(g.f(1).length, 10);
    g.run(2);
    assert_eq!(g.f(1).length, 6);
}
