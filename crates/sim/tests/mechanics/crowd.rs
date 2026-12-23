//! Three or four fighters: several attacks, grabs and throws that meet on the same tick.

use crate::harness::*;
use sim::data::*;
use sim::state::Projectile;
use sim::*;

/// Fighter 1 stands between fighter 0 on its left and fighter 2 on its right, both turned toward it.
fn surrounded() -> Game {
    let mut g = Game::with_fighters(&[0, 0, 0]);
    g.stand(0, -10.0, 0.0, 1.0);
    g.stand(1, 0.0, 0.0, 1.0);
    g.stand(2, 10.0, 0.0, -1.0);
    // The attacks of both neighbours would stop each other.
    for slot in [Slot::TiltDown, Slot::TiltForward] {
        g.hit(slot).clank = Clank::Transcendent;
    }
    g
}

/// Starts a move that becomes active in this many ticks.
fn swing(g: &mut Game, i: usize, slot: Slot, ticks: u16) {
    g.start_move(i, slot);
    let first = g.mv(slot).hitboxes.first().map_or(1, |h| h.frames.0);
    g.f_mut(i).frame = first - ticks;
}

/// Both neighbours of fighter 1 strike it on the next tick.
fn strike_together(g: &mut Game, left: Slot, right: Slot) {
    swing(g, 0, left, 1);
    swing(g, 2, right, 1);
    g.step();
}

/// Fighter 1 has held its shield for a while.
fn shielding() -> Game {
    let mut g = surrounded();
    g.held[1] = SHIELD;
    g.run(20);
    assert_eq!(g.f(1).action, Action::Shield);
    g
}

fn count(g: &Game, wanted: impl Fn(&Event) -> bool) -> usize {
    g.events.as_slice().iter().filter(|e| wanted(e)).count()
}

/// A weak and a strong attack, from each side in turn.
const BOTH_WAYS: [(Slot, Slot); 2] = [(Slot::TiltDown, Slot::TiltForward), (Slot::TiltForward, Slot::TiltDown)];

// ---------------------------------------------------------------- shields

#[test]
fn a_shield_broken_by_one_hit_stays_broken_after_the_next() {
    for (left, right) in BOTH_WAYS {
        for breaker in [Slot::TiltDown, Slot::TiltForward] {
            let mut g = shielding();
            g.hit(breaker).shield_damage = 80.0;
            strike_together(&mut g, left, right);
            assert_eq!(g.f(1).action, Action::BreakLaunch, "{left:?}, {right:?}, broken by {breaker:?}");
            assert_eq!(count(&g, |e| matches!(e, Event::ShieldBroken { .. })), 1);
            assert_eq!(g.f(1).shield, 37.5);
            assert!(g.f(0).hitlag > 0 && g.f(2).hitlag > 0);
            g.until_action(1, Action::Dizzy);
        }
    }
}

#[test]
fn a_parry_answers_every_hit_of_its_tick() {
    for (left, right) in BOTH_WAYS {
        let mut g = shielding();
        g.held[1] = NEUTRAL;
        g.run(2);
        let shield = g.f(1).shield;
        strike_together(&mut g, left, right);
        assert_eq!(count(&g, |e| matches!(e, Event::Parried { victim: 1, .. })), 2);
        assert_eq!(count(&g, |e| matches!(e, Event::Shielded { .. })), 0);
        assert_eq!((g.f(1).action, g.f(1).shield), (Action::Idle, shield));
        // The longest freeze, which is the one of the strongest attack: 8 frames, and 11 or 14 more.
        assert_eq!(g.f(1).hitlag, 8 + 11);
        assert_eq!(g.f(if left == Slot::TiltForward { 0 } else { 2 }).hitlag, 8 + 14);
    }
}

#[test]
fn a_body_struck_through_a_small_shield_is_launched_whatever_the_shield_stops() {
    for (left, right) in BOTH_WAYS {
        for poke in [Slot::TiltDown, Slot::TiltForward] {
            let mut g = shielding();
            g.f_mut(1).shield = 20.0;
            // At the feet, below the shield.
            g.mv(poke).hitboxes[0].shapes[0] = math::Capsule::circle(vec2(8.0, 0.5), 1.5);
            strike_together(&mut g, left, right);
            assert_eq!(count(&g, |e| matches!(e, Event::Hit { .. })), 1, "{left:?}, {right:?}, {poke:?}");
            assert_eq!(count(&g, |e| matches!(e, Event::Shielded { .. })), 1);
            assert_eq!(g.f(1).action, Action::Hitstun, "{left:?}, {right:?}, {poke:?}");
            assert!(g.f(1).launch.x != 0.0 && g.f(1).shield < 18.0);
        }
    }
}

#[test]
fn the_launch_of_the_stronger_hit_has_no_protection_left_from_a_trip() {
    for (left, right) in BOTH_WAYS {
        let mut g = surrounded();
        let weak = g.hit(Slot::TiltDown);
        (weak.angle, weak.base, weak.trip) = (0, 70.0, 100);
        g.hit(Slot::TiltForward).angle = 45;
        strike_together(&mut g, left, right);
        assert_eq!(count(&g, |e| matches!(e, Event::Hit { victim: 1, .. })), 2);
        assert_eq!((g.f(1).action, g.f(1).intangible), (Action::Hitstun, 0));
    }
}

/// Strikes fighter 1 from both sides on one tick, and checks that the attack of `winner` launches it.
fn launched_by(mut g: Game, attacks: [Slot; 2], winner: usize) -> Game {
    strike_together(&mut g, attacks[0], attacks[1]);
    assert_eq!(count(&g, |e| matches!(e, Event::Hit { victim: 1, .. })), 2);
    let side = if winner == 0 { 1.0 } else { -1.0 };
    assert_eq!((usize::from(g.f(1).last_hit_by), g.f(1).launch.x.signum()), (winner, side), "{attacks:?}");
    g
}

/// Fighter 1 carries every stroke of this attacker.
fn painted(g: &mut Game, by: usize) {
    for mv in 0..3 {
        g.f_mut(1).strokes |= u128::from(mv + 1u8) << (8 * mv);
    }
    g.f_mut(1).strokes_by = by as u8;
    assert_eq!(g.f(1).stroke_count(), 3);
}

#[test]
fn a_signature_counts_when_the_stronger_of_two_hits_is_chosen() {
    // 14 alone, 21 when it spends the strokes, against 18.
    for signer in [0, 2] {
        for tick in 0..2 {
            let mut g = surrounded();
            g.state.tick += tick;
            g.state.fighters[signer].def = 1;
            for f in &mut g.data.fighters {
                f.moves[Slot::SmashForward as usize].hitboxes[0].hit.clank = Clank::Transcendent;
                let tilt = &mut f.moves[Slot::TiltForward as usize].hitboxes[0].hit;
                (tilt.damage, tilt.clank) = (18.0, Clank::Transcendent);
            }
            painted(&mut g, signer);
            let attacks = [Slot::SmashForward, Slot::TiltForward];
            let attacks = if signer == 0 { attacks } else { [attacks[1], attacks[0]] };
            let g = launched_by(g, attacks, signer);
            assert!(g.saw(|e| matches!(e, Event::Hit { signed: true, .. })));
            close(g.f(1).percent, 14.0 * 1.05 * 1.5 + 18.0 * 1.05, 1e-3);
            assert_eq!(g.f(1).stroke_count(), 0);
        }
    }
}

#[test]
fn a_weaker_hit_of_the_same_tick_does_not_wipe_a_complete_signature() {
    for signer in [0, 2] {
        let mut g = surrounded();
        for i in [0, 2] {
            g.state.fighters[i].def = 1;
        }
        for f in &mut g.data.fighters {
            for slot in [Slot::SmashForward, Slot::TiltDown] {
                f.moves[slot as usize].hitboxes[0].hit.clank = Clank::Transcendent;
            }
        }
        painted(&mut g, signer);
        let attacks = [Slot::SmashForward, Slot::TiltDown];
        let g = launched_by(g, if signer == 0 { attacks } else { [attacks[1], attacks[0]] }, signer);
        assert!(g.saw(|e| matches!(e, Event::Hit { signed: true, .. })), "signed by {signer}");
    }
}

#[test]
fn the_weakness_of_a_short_hop_counts_when_the_stronger_of_two_hits_is_chosen() {
    // 10 on paper, 8.5 out of a short hop, against 9.
    for hopper in [0, 2] {
        let mut g = surrounded();
        g.hit(Slot::TiltDown).damage = 9.0;
        let attacks = [Slot::TiltForward, Slot::TiltDown];
        let attacks = if hopper == 0 { attacks } else { [attacks[1], attacks[0]] };
        swing(&mut g, 0, attacks[0], 1);
        swing(&mut g, 2, attacks[1], 1);
        g.f_mut(hopper).short_hop_attack = true;
        g.step();
        close(g.f(1).percent, (8.5 + 9.0) * 1.05, 1e-3);
        assert_eq!(usize::from(g.f(1).last_hit_by), 2 - hopper);
        assert_eq!(g.f(1).launch.x.signum(), hopper as f32 - 1.0);
    }
}

// ---------------------------------------------------------------- counters

#[test]
fn a_counter_answers_the_stronger_of_two_hits_and_faces_it() {
    for (left, right) in BOTH_WAYS {
        let mut g = surrounded();
        g.start_move(1, Slot::SpecialDown);
        g.run(6);
        strike_together(&mut g, left, right);
        let side = if left == Slot::TiltForward { -1.0 } else { 1.0 };
        assert_eq!((g.f(1).percent, g.f(1).facing), (0.0, side));
        close(g.f(1).counter_damage, 10.0 * 1.05 * 1.3, 1e-3);
        assert_eq!((g.f(0).hitlag, g.f(1).hitlag, g.f(2).hitlag), (12, 12, 12));
    }
}

#[test]
fn a_counter_faces_its_attacker_even_when_the_hit_launches_backward() {
    for direction in [Direction::Forward, Direction::Backward, Direction::Away, Direction::Toward] {
        for facing in [1.0, -1.0] {
            let mut g = Game::new();
            g.face_off();
            g.f_mut(1).facing = facing;
            g.hit(Slot::TiltForward).direction = direction;
            g.start_move(1, Slot::SpecialDown);
            g.run(5);
            g.start_move(0, Slot::TiltForward);
            g.until("the counter", |g| g.saw(|e| matches!(e, Event::Countered { fighter: 1, .. })));
            assert_eq!(g.f(1).facing, -1.0, "{direction:?}, from {facing}");
            g.until_hit();
        }
    }
}

// ---------------------------------------------------------------- grabs

#[test]
fn a_grab_does_not_undo_a_parry_a_shield_break_or_a_counter() {
    // Fighter 1 parries, breaks or counters the attack of fighter 2 while fighter 0 grabs it.
    let mut parry = shielding();
    parry.held[1] = NEUTRAL;
    parry.run(2);
    let mut broken = shielding();
    broken.hit(Slot::TiltForward).shield_damage = 80.0;
    let mut counter = surrounded();
    counter.start_move(1, Slot::SpecialDown);
    counter.run(6);
    let answer = Slot::COUNT as u8;
    for (mut g, action) in [(parry, Action::Idle), (broken, Action::BreakLaunch), (counter, Action::Move)] {
        strike_together(&mut g, Slot::Grab, Slot::TiltForward);
        assert_eq!((g.f(1).action, g.f(1).partner, g.f(0).partner), (action, NONE, NONE));
        assert!(action != Action::Move || g.f(1).mv == answer);
        assert_eq!(g.f(0).action, Action::Move, "a missed grab");
    }
}

#[test]
fn a_struck_fighter_is_not_grabbed_and_a_blocking_one_is() {
    let mut g = surrounded();
    strike_together(&mut g, Slot::Grab, Slot::TiltDown);
    assert_eq!((g.f(1).action, g.f(0).partner), (Action::Hitstun, NONE));

    let mut g = shielding();
    strike_together(&mut g, Slot::Grab, Slot::TiltDown);
    assert_eq!((g.f(1).action, g.f(0).action, g.f(1).hitlag), (Action::Grabbed, Action::GrabHold, 0));
}

#[test]
fn the_nearest_of_two_grabbers_gets_the_fighter() {
    for (left, right, winner) in [(-9.0, 10.0, 0), (-10.0, 9.0, 2)] {
        let mut g = surrounded();
        g.stand(0, left, 0.0, 1.0);
        g.stand(2, right, 0.0, -1.0);
        strike_together(&mut g, Slot::Grab, Slot::Grab);
        let loser = 2 - winner;
        assert_eq!((usize::from(g.f(1).partner), g.f(winner).partner), (winner, 1));
        assert_eq!((g.f(loser).action, g.f(loser).partner), (Action::Move, NONE));
    }
}

// ---------------------------------------------------------------- throws, with a third fighter around

/// Fighter 0 throws fighter 1 forward: a blow on frame 5, the release on frame 10. Fighter 2 is behind the victim.
fn throwing(frame: u16) -> Game {
    let mut g = surrounded();
    let mv = g.mv(Slot::ThrowForward);
    let blow = HitDef { damage: 5.0, growth: 0.0, base: 0.0, ..HitDef::default() };
    mv.hitboxes.push(HitboxDef { hit: blow, ..mv.hitboxes[0].clone() });
    mv.events.insert(0, MoveEvent { frame: 5, when: When::Any, kind: EventKind::Blow(1) });
    swing(&mut g, 0, Slot::Grab, 1);
    g.step();
    assert_eq!(g.f(1).action, Action::Grabbed);
    g.tap(0, RIGHT);
    while g.f(0).frame < frame {
        g.step();
    }
    assert_eq!((g.f(0).mv, g.f(0).frame), (Slot::ThrowForward as u8, frame));
    let x = g.f(1).pos.x + 10.0;
    g.stand(2, x, 0.0, -1.0);
    g
}

/// Damage of the throw and of its blow on a fighter at 0%.
const THROW: f32 = 8.0 * 1.05;
const BLOW: f32 = 5.0 * 1.05;

#[test]
fn a_weak_hit_on_a_fighter_being_thrown_only_hurts() {
    // Between the grab and the blow, on the tick of the blow, and between the blow and the release.
    for frame in [2, 4, 6] {
        let mut g = throwing(frame);
        swing(&mut g, 2, Slot::TiltDown, 1);
        g.step();
        assert!(g.saw(|e| matches!(e, Event::Hit { attacker: 2, victim: 1, .. })), "frame {frame}");
        assert_eq!((g.f(1).action, g.f(0).partner, g.f(1).partner), (Action::Grabbed, 1, 0));
        g.until_action(1, Action::Hitstun);
        assert_eq!((g.f(0).frame, g.f(0).partner, g.f(1).partner), (10, NONE, NONE));
        close(g.f(1).percent, THROW + BLOW + 5.0 * 1.05, 1.0);
        assert!(g.f(1).launch.x > 0.0, "thrown to the right");
    }
}

#[test]
fn a_hard_hit_takes_a_fighter_out_of_a_throw() {
    for frame in [2, 4, 6] {
        let mut g = throwing(frame);
        g.hit(Slot::TiltForward).damage = 12.0;
        swing(&mut g, 2, Slot::TiltForward, 1);
        g.step();
        assert_eq!((g.f(1).action, g.f(0).partner, g.f(1).partner), (Action::Hitstun, NONE, NONE));
        assert!(g.f(1).launch.x < 0.0, "launched by the hit");
        let percent = g.f(1).percent;
        g.until_action(0, Action::Idle);
        assert_eq!(g.f(1).percent, percent, "the rest of the throw touches nobody");
    }
}

#[test]
fn nothing_touches_a_thrower_before_the_release() {
    for frame in [2, 4, 6, 9] {
        let mut g = throwing(frame);
        let x = g.f(0).pos.x - 10.0;
        g.stand(2, x, 0.0, 1.0);
        // Too far to reach the victim.
        g.mv(Slot::TiltForward).hitboxes[0].frames.1 = 5;
        swing(&mut g, 2, Slot::TiltForward, 1);
        g.step();
        assert_eq!((g.f(0).percent, g.f(0).action), (0.0, Action::Move), "frame {frame}");
        let released = if frame == 9 { 0 } else { g.until_action(1, Action::Hitstun) };
        assert_eq!((g.f(0).frame, g.f(1).action), (10, Action::Hitstun), "{released} ticks later");
    }
}

#[test]
fn on_the_tick_of_the_release_the_throw_comes_first_then_the_hit() {
    for hard in [false, true] {
        let mut g = throwing(9);
        let slot = if hard { Slot::TiltForward } else { Slot::TiltDown };
        swing(&mut g, 2, slot, 1);
        g.step();
        let damage = if hard { 10.0 } else { 5.0 };
        close(g.f(1).percent, THROW + BLOW + damage * 1.05, 1.0);
        assert_eq!((g.f(1).action, g.f(0).partner, g.f(1).partner), (Action::Hitstun, NONE, NONE));
        assert!(g.f(1).launch.x < 0.0 && g.f(1).hitlag > 0, "the last hit decides the launch");
        assert_eq!((g.f(0).action, g.f(1).last_hit_by), (Action::Move, 2));
    }
}

#[test]
fn nobody_grabs_a_thrower_or_its_victim() {
    for frame in [2, 4, 6, 9] {
        for side in [1.0, -1.0] {
            let mut g = throwing(frame);
            let x = if side > 0.0 { g.f(1).pos.x + 10.0 } else { g.f(0).pos.x - 10.0 };
            g.stand(2, x, 0.0, -side);
            swing(&mut g, 2, Slot::Grab, 1);
            g.step();
            assert_eq!((g.f(2).action, g.f(2).partner), (Action::Move, NONE), "frame {frame}, side {side}");
            assert_eq!(g.f(1).partner, if frame == 9 { NONE } else { 0 });
        }
    }
}

#[test]
fn one_weak_hit_on_a_holder_and_its_victim_frees_the_victim_without_launching_it() {
    // The same picture with the victim in a slot before its holder, then after it.
    for (holder, victim) in [(0, 1), (1, 0)] {
        for tick in 0..2 {
            let mut g = Game::with_fighters(&[0, 0, 0]);
            g.state.tick += tick;
            g.stand(holder, -10.0, 0.0, 1.0);
            g.stand(victim, 0.0, 0.0, -1.0);
            swing(&mut g, holder, Slot::Grab, 1);
            g.step();
            assert_eq!(g.f(victim).action, Action::Grabbed);
            g.stand(2, 14.0, 0.0, -1.0);
            g.mv(Slot::TiltDown).hitboxes[0].shapes[0] = math::Capsule::circle(vec2(16.0, 7.0), 14.0);
            swing(&mut g, 2, Slot::TiltDown, 1);
            g.step();
            assert_eq!(count(&g, |e| matches!(e, Event::Hit { attacker: 2, .. })), 2);
            assert_eq!(g.f(holder).action, Action::Hitstun);
            assert_ne!(g.f(victim).action, Action::Hitstun, "{holder} holds {victim}");
            assert_eq!((g.f(holder).partner, g.f(victim).partner), (NONE, NONE));
        }
    }
}

// ---------------------------------------------------------------- clanks

/// The orders in which three players can take their slots.
const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

#[test]
fn three_attacks_that_meet_are_settled_together_whatever_the_slots() {
    // Slot of the attack on the left, in the middle and on the right, and who is stopped.
    let cases = [
        // Each one meets an equal.
        ([Slot::TiltForward; 3], [true, true, true]),
        // The middle one is much stronger than both.
        ([Slot::TiltDown, Slot::SmashForward, Slot::TiltDown], [true, false, true]),
        // It stops against its equal, which it could not do if it went through the weak one first.
        ([Slot::TiltDown, Slot::SmashForward, Slot::SmashForward], [true, true, true]),
    ];
    for (attacks, stopped) in cases {
        for order in ORDERS {
            let mut g = Game::with_fighters(&[0, 0, 0]);
            g.hit(Slot::SmashForward).damage = 20.0;
            // The middle one reaches both others, who do not reach each other.
            let places = [(-20.0, 1.0), (0.0, 1.0), (20.0, -1.0)];
            let wide = math::Capsule { a: vec2(-10.0, 7.0), b: vec2(10.0, 7.0), r: 4.0 };
            for (role, i) in order.into_iter().enumerate() {
                let (x, facing) = places[role];
                g.stand(i, x, 0.0, facing);
            }
            let middle = attacks[1];
            for slot in [Slot::TiltForward, Slot::TiltDown, Slot::SmashForward] {
                g.mv(slot).charge = None;
                if slot == middle {
                    g.mv(slot).hitboxes[0].shapes = vec![wide];
                }
            }
            for (role, i) in order.into_iter().enumerate() {
                swing(&mut g, i, attacks[role], 1);
            }
            g.step();
            let got = order.map(|i| g.f(i).action == Action::Rebound);
            assert_eq!(got, stopped, "{attacks:?} in slots {order:?}");
            assert_eq!(order.map(|i| g.f(i).percent), [0.0; 3]);
        }
    }
}

#[test]
fn a_shot_that_meets_two_shots_stops_both() {
    // One shot in the middle meets one from each side. Whatever the order of the array, all three are gone.
    for order in ORDERS {
        let mut g = Game::with_fighters(&[0, 0, 0]);
        for (role, i) in order.into_iter().enumerate() {
            g.stand(i, [-60.0, 0.0, 60.0][role], 0.0, 1.0);
        }
        for (role, i) in order.into_iter().enumerate() {
            let shot = Projectile {
                active: true,
                owner: i as u8,
                mv: Slot::SpecialNeutral as u8,
                pos: vec2([-3.0, 0.0, 3.0][role], 100.0),
                last_pos: vec2([-3.0, 0.0, 3.0][role], 100.0),
                vel: vec2(0.01, 0.0),
                life: 60,
                ..Projectile::default()
            };
            g.state.projectiles[i] = shot;
        }
        g.step();
        assert!(g.state.projectiles.iter().all(|p| !p.active), "slots {order:?}");
    }
}

#[test]
fn an_attack_that_meets_an_attack_and_a_shot_clanks_with_both() {
    for order in ORDERS {
        let mut g = Game::with_fighters(&[0, 0, 0]);
        let [left, right, archer] = order;
        g.stand(left, -10.0, 0.0, 1.0);
        g.stand(right, 10.0, 0.0, -1.0);
        g.stand(archer, 60.0, 0.0, -1.0);
        let at = vec2(-3.0, 9.0);
        g.state.projectiles[0] = Projectile {
            active: true,
            owner: archer as u8,
            mv: Slot::SpecialNeutral as u8,
            pos: at,
            last_pos: at,
            vel: vec2(-0.01, 0.0),
            life: 60,
            ..Projectile::default()
        };
        swing(&mut g, left, Slot::TiltForward, 1);
        swing(&mut g, right, Slot::TiltForward, 1);
        g.step();
        assert_eq!((g.f(left).action, g.f(right).action), (Action::Rebound, Action::Rebound), "{order:?}");
        assert!(!g.state.projectiles[0].active, "{order:?}");
        assert_eq!((g.f(left).percent, g.f(right).percent), (0.0, 0.0));
    }
}
