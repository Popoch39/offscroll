//! Moves with one version for the ground and one for the air.

use crate::harness::*;
use sim::combat::visible_hitboxes;
use sim::data::*;
use sim::*;

const GROUND_DAMAGE: f32 = 4.0;
const AIR_DAMAGE: f32 = 9.0;

fn on(frame: u16, when: When, kind: EventKind) -> MoveEvent {
    MoveEvent { frame, when, kind }
}

/// Fighter 0 with a side special of 60 frames that strikes from frame 3 to 60, in both states.
fn special(events: Vec<MoveEvent>) -> Game {
    let mut g = Game::new();
    let strike = g.mv(Slot::Jab).hitboxes[0].clone();
    let branch = |id, when, damage| {
        let hit = HitDef { damage, ..strike.hit };
        HitboxDef { id, when, frames: (3, 60), hit, ..strike.clone() }
    };
    let hitboxes = vec![branch(0, When::Ground, GROUND_DAMAGE), branch(1, When::Air, AIR_DAMAGE)];
    *g.mv(Slot::SpecialSide) = MoveDef {
        kind: MoveKind::Special,
        total: 60,
        landing: Landing::Continue,
        events,
        hitboxes,
        ..MoveDef::default()
    };
    g
}

/// Damage of the hitboxes that the training overlay shows.
fn shown(g: &Game) -> Vec<f32> {
    visible_hitboxes(&g.data, g.f(0)).map(|(h, _)| h.hit.damage).collect()
}

fn cues(g: &Game) -> Vec<u8> {
    let cue = |e: &Event| if let Event::Cue { cue, .. } = e { Some(*cue) } else { None };
    g.events.as_slice().iter().filter_map(cue).collect()
}

#[test]
fn each_state_has_its_own_events_and_hitboxes() {
    for (grounded, damage, heard) in [(true, GROUND_DAMAGE, [1, 3]), (false, AIR_DAMAGE, [2, 3])] {
        let mut g = special(vec![
            on(2, When::Ground, EventKind::Cue(1)),
            on(2, When::Air, EventKind::Cue(2)),
            on(2, When::Any, EventKind::Cue(3)),
        ]);
        if grounded {
            g.face_off();
        } else {
            g.float(0, -5.0, 100.0, 1.0);
            g.float(1, 5.0, 100.0, -1.0);
        }
        g.start_move(0, Slot::SpecialSide);
        g.run(2);
        assert_eq!((cues(&g), shown(&g)), (heard.to_vec(), vec![]));
        let Event::Hit { damage: dealt, .. } = g.until_hit() else { panic!("not hit") };
        close(dealt, damage * 1.05, 1e-4);
        assert_eq!((g.f(0).frame, shown(&g)), (3, vec![damage]));
    }
}

#[test]
fn events_of_one_frame_see_the_same_state() {
    let mut g = special(vec![
        on(5, When::Ground, EventKind::Velocity { x: None, y: Some(2.0) }),
        on(5, When::Air, EventKind::Cue(1)),
        on(6, When::Air, EventKind::Cue(2)),
    ]);
    g.stand(0, 0.0, 0.0, 1.0);
    g.start_move(0, Slot::SpecialSide);
    g.run(5);
    assert!(!g.f(0).grounded());
    assert_eq!((cues(&g), shown(&g)), (vec![], vec![AIR_DAMAGE]));
    g.step();
    assert_eq!(cues(&g), [2]);
}

/// Slides right at 2 units per frame, from 4.5 units before the right edge.
fn slide_off() -> Game {
    let mut g = special(vec![
        on(1, When::Any, EventKind::Velocity { x: Some(2.0), y: None }),
        on(1, When::Any, EventKind::Traction(0.0)),
        on(10, When::Ground, EventKind::Cue(1)),
        on(10, When::Air, EventKind::Cue(2)),
    ]);
    g.stand(0, 71.5, 0.0, 1.0);
    g.start_move(0, Slot::SpecialSide);
    g
}

#[test]
fn a_move_that_leaves_the_edge_goes_on_in_the_air() {
    let mut g = slide_off();
    g.run(4);
    assert_eq!((g.f(0).grounded(), shown(&g)), (true, vec![GROUND_DAMAGE]));
    g.step();
    let f = g.f(0);
    assert_eq!((f.action, f.frame, f.grounded(), f.jumps_left), (Action::Move, 5, false, 1));
    close(f.pos.x, 81.5, 1e-4);
    assert_eq!(shown(&g), [AIR_DAMAGE]);
    g.run(5);
    assert_eq!(cues(&g), [2]);
    assert!(g.f(0).pos.y < 0.0 && g.f(0).vel.x > 1.5);

    // A move that ends in landing lag stops at the edge.
    let mut g = slide_off();
    g.mv(Slot::SpecialSide).landing = Landing::Lag;
    g.run(10);
    assert_eq!((g.f(0).pos.x, g.f(0).grounded(), cues(&g)), (80.0, true, vec![1]));
}

/// Fighter 1 stays within reach of both hitboxes and shrugs off every hit.
fn hits_on_a_statue(g: &mut Game, ticks: u32) -> Vec<f32> {
    let mut hits = Vec::new();
    for _ in 0..ticks {
        let at = g.f(0).pos + vec2(8.0, 0.0);
        g.float(1, at.x, at.y, -1.0);
        g.f_mut(1).hitlag = 0;
        g.step();
        hits.extend(g.events.as_slice().iter().filter_map(|e| match e {
            Event::Hit { damage, .. } => Some(damage / 1.05),
            _ => None,
        }));
    }
    hits
}

#[test]
fn changing_state_never_gives_a_second_hit() {
    let mut g = slide_off();
    let hits = hits_on_a_statue(&mut g, 40);
    assert!(!g.f(0).grounded() && g.f(0).action == Action::Move);
    assert_eq!(hits.len(), 1, "{hits:?}");
    close(hits[0], GROUND_DAMAGE, 1e-3);

    // Only the version that is live can hit again.
    let mut g = slide_off();
    g.stand(0, 0.0, 0.0, 1.0);
    g.start_move(0, Slot::SpecialSide);
    g.mv(Slot::SpecialSide).hitboxes[1].rehit = 4;
    assert_eq!(hits_on_a_statue(&mut g, 30).len(), 1);
}

#[test]
fn landing_in_the_middle_of_a_move_switches_to_the_ground() {
    let mut g = special(vec![on(1, When::Any, EventKind::Cue(9))]);
    g.float(0, 0.0, 5.0, 1.0);
    g.start_move(0, Slot::SpecialSide);
    let mut switched = 0;
    while g.f(0).action == Action::Move && g.f(0).frame < 60 {
        let before = g.f(0).frame;
        g.step();
        let f = g.f(0);
        assert_eq!(f.frame, before + 1, "landing costs no frame");
        if f.frame >= 3 {
            assert_eq!(shown(&g), [if f.grounded() { GROUND_DAMAGE } else { AIR_DAMAGE }], "frame {}", f.frame);
        }
        if f.grounded() && switched == 0 {
            switched = f.frame;
        }
    }
    assert!((4..30).contains(&switched), "{switched}");

    // The hit in the air counts for the ground.
    g.float(0, 0.0, 5.0, 1.0);
    g.start_move(0, Slot::SpecialSide);
    let hits = hits_on_a_statue(&mut g, 40);
    assert!(g.f(0).grounded());
    assert_eq!(hits.len(), 1, "{hits:?}");
    close(hits[0] * 1.05, AIR_DAMAGE * 1.05, 1e-3);
}

#[test]
fn a_save_taken_around_the_switch_replays_the_same() {
    for save in 1..12 {
        let mut g = slide_off();
        g.run(save);
        let saved = g.state;
        let rest = |g: &mut Game| {
            let mut hashes = Vec::new();
            for _ in 0..80 {
                g.step();
                hashes.push(g.state.hash());
            }
            hashes
        };
        let first = rest(&mut g);
        g.state = saved;
        assert_eq!(rest(&mut g), first, "saved on tick {save}");
    }
}
