//! What belongs to the attack a player chose, whatever moves it goes through: its strokes, and its own speed.

use crate::harness::*;
use sim::data::*;
use sim::*;

/// Starts any move of fighter 0, the ones beyond the slots included.
fn start(g: &mut Game, id: usize) {
    let def = g.data.fighters[usize::from(g.f(0).def)].clone();
    let f = g.f_mut(0);
    f.start_move(id as u8, &def, 0, &mut Events::default());
    f.frame = 0;
}

fn ready(g: &mut Game) {
    g.face_off();
    for i in 0..2 {
        let f = g.f_mut(i);
        (f.hitlag, f.percent, f.trip_lock, f.pending_di) = (0, 0.0, 100, false);
        f.clear_launch();
    }
}

/// The painter with three jabs in a row, all with the button held, and moves up to `count`.
fn painter(count: usize) -> Game {
    let mut g = Game::with_fighters(&[1, 0]);
    g.data.fighters[1].mechanic = Mechanic::Signature { strokes: 16, damage: 1.5, knockback: 1.2 };
    let moves = &mut g.data.fighters[1].moves;
    let first = moves.len();
    let tilt = moves[Slot::TiltDown as usize].clone();
    moves.resize(count.max(first + 2), tilt);
    let jab = moves[Slot::Jab as usize].clone();
    let next = |id: usize, trigger| Some(FollowUp { next: id as u8, window: (8, 15), trigger });
    moves[first] = MoveDef { follow_up: next(first + 1, Trigger::Always), ..jab.clone() };
    moves[first + 1] = jab;
    moves[Slot::Jab as usize].follow_up = next(first, Trigger::Attack);
    g
}

#[test]
fn a_chain_paints_one_stroke_and_goes_stale_move_by_move() {
    let mut g = painter(0);
    ready(&mut g);
    g.held[0] = ATTACK;
    start(&mut g, Slot::Jab as usize);
    let mut hits = Vec::new();
    for _ in 0..90 {
        // Stays in reach, whatever the hits do.
        g.f_mut(1).pos = vec2(5.0, 0.0);
        g.f_mut(1).clear_launch();
        g.step();
        if g.saw(|e| matches!(e, Event::Hit { .. })) {
            hits.push(g.f(0).mv);
            assert_eq!(g.f(1).stroke_count(), 1, "after {hits:?}");
        }
        if hits.len() == 3 {
            break;
        }
    }
    let (first, second) = (Slot::COUNT as u8 + 1, Slot::COUNT as u8 + 2);
    assert_eq!(hits, [Slot::Jab as u8, first, second]);
    let stale: Vec<u8> = g.f(0).stale.iter().take(3).map(|s| s.mv).collect();
    assert_eq!(stale, [second, first, Slot::Jab as u8]);
}

#[test]
fn a_shot_fired_down_the_chain_paints_no_other_stroke() {
    let mut g = painter(0);
    let last = Slot::COUNT + 2;
    g.data.fighters[1].moves[last] = g.data.fighters[1].moves[Slot::SpecialNeutral as usize].clone();
    ready(&mut g);
    g.held[0] = ATTACK;
    start(&mut g, Slot::Jab as usize);
    g.until_hit();
    let percent = g.f(1).percent;
    g.until("the last jab", |g| usize::from(g.f(0).mv) == last);
    g.until("the shot", |g| g.state.projectiles[0].active);
    g.stand(1, g.state.projectiles[0].pos.x, 0.0, -1.0);
    g.f_mut(1).hitlag = 0;
    g.until("the shot lands", |g| g.f(1).percent > percent + 1.0);
    assert_eq!(g.f(1).stroke_count(), 1);
}

#[test]
fn every_move_id_paints_its_own_stroke() {
    let mut g = painter(255);
    // Any two of these are the same modulo 32, 64 or 128.
    for (count, id) in [40, 72, 104, 168, 232, 254].into_iter().enumerate() {
        for _ in 0..2 {
            ready(&mut g);
            start(&mut g, id);
            g.until_hit();
            assert_eq!(usize::from(g.f(1).stroke_count()), count + 1, "move {id}");
        }
    }
}

#[test]
fn a_signature_never_needs_more_strokes_than_a_fighter_can_carry() {
    let mut g = painter(255);
    g.data.fighters[1].mechanic = Mechanic::Signature { strokes: 200, damage: 1.5, knockback: 1.2 };
    for id in 100..120 {
        ready(&mut g);
        start(&mut g, id);
        g.until_hit();
    }
    assert_eq!(g.f(1).stroke_count(), 16);
    ready(&mut g);
    start(&mut g, Slot::SmashForward as usize);
    assert!(matches!(g.until_hit(), Event::Hit { signed: true, .. }));
    assert_eq!(g.f(1).stroke_count(), 0);
}

/// Fighter 0 in the air, in a side special that sets these speeds.
fn rush(events: Vec<MoveEvent>) -> Game {
    let mut g = Game::new();
    let mv = g.mv(Slot::SpecialSide);
    mv.events = events;
    mv.events.push(MoveEvent { frame: 1, when: When::Any, kind: EventKind::Air { gravity: 0.0, drift: 0.0 } });
    mv.total = 20;
    g.float(0, -40.0, 100.0, 1.0);
    g.start_move(0, Slot::SpecialSide);
    g
}

fn at(frame: u16, kind: EventKind) -> MoveEvent {
    MoveEvent { frame, when: When::Any, kind }
}

#[test]
fn a_move_keeps_the_speed_it_sets_in_the_air() {
    let friction = |g: &Game| g.data.fighters[0].attributes.air_friction;
    let mut g = rush(vec![
        at(3, EventKind::Velocity { x: Some(5.0), y: Some(0.0) }),
        at(12, EventKind::Velocity { x: Some(0.6), y: None }),
    ]);
    g.run(2);
    let start = g.f(0).pos.x;
    g.step();
    close(g.f(0).pos.x - start, 5.0 - friction(&g), 1e-3);
    g.run(8);
    // 9 frames, each a little slower.
    close(g.f(0).pos.x - start, 9.0 * 5.0 - 45.0 * friction(&g), 1e-2);
    let before = g.f(0).pos.x;
    g.step();
    close(g.f(0).pos.x - before, 0.6 - friction(&g), 1e-3);

    let mut g = rush(vec![at(3, EventKind::Aim { speed: 12.0, angle: 90.0, spread: 0.0 })]);
    g.run(2);
    let start = g.f(0).pos.y;
    g.step();
    close(g.f(0).pos.y - start, 12.0, 1e-3);
}

#[test]
fn the_speed_of_a_move_ends_with_it() {
    let mut g = rush(vec![at(15, EventKind::Velocity { x: Some(8.0), y: Some(0.0) })]);
    g.run(20);
    assert!(g.f(0).vel.x > 7.0);
    g.step();
    assert_eq!(g.f(0).action, Action::Air);
    let before = g.f(0).pos.x;
    g.step();
    assert!(g.f(0).pos.x - before <= 2.5 && g.f(0).vel.x <= 2.5, "{}", g.f(0).vel.x);
}

#[test]
fn wind_never_accelerates_anyone_without_limit() {
    // A steady wind behind a fighter who floats, then behind one whose move goes at 5.
    for (events, limit) in [(vec![], 2.5), (vec![at(1, EventKind::Velocity { x: Some(5.0), y: None })], 5.0)] {
        let mut g = rush(events);
        g.mv(Slot::SpecialSide).total = 200;
        g.start_move(0, Slot::SpecialSide);
        g.float(0, -200.0, 100.0, 1.0);
        g.start_move(0, Slot::SpecialSide);
        for _ in 0..60 {
            g.f_mut(0).vel += vec2(3.0, 4.0);
            let before = g.f(0).pos;
            g.step();
            let moved = g.f(0).pos - before;
            assert!(moved.x <= limit + 1e-3 && moved.y <= 10.0 + 1e-3, "{moved:?} over {limit}");
            assert!(g.f(0).vel.x <= limit && g.f(0).vel.y <= 10.0, "{:?}", g.f(0).vel);
            g.f_mut(0).pos = vec2(-200.0, 100.0);
        }
    }
}
