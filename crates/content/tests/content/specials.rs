//! Zibel's specials and her multi-hits: what each of them is for, on the ground and in the air.

use crate::common::{IDLE, Sim, arena, load, press};
use content::Content;
use sim::data::Slot;
use sim::{Action, vec2};

fn zibel(content: &Content) -> usize {
    content.game.fighters.iter().position(|f| f.name == "Zibel").expect("she is in the roster")
}

/// Percent dealt to the victim, and the move and frame of each hit.
fn hits(sim: &mut Sim, ticks: usize) -> Vec<(u8, u16)> {
    let mut hits = Vec::new();
    for _ in 0..ticks {
        sim.tick(IDLE, IDLE);
        if sim.hit() {
            let f = &sim.state.fighters[0];
            hits.push((f.mv, f.frame));
        }
    }
    hits
}

#[test]
fn up_special_on_the_ground_stays_there_and_hits_until_the_end() {
    let content = load();
    let me = zibel(&content);
    for victim in 0..content.game.fighters.len() {
        for gap in [-12.0, -6.0, 6.0, 12.0] {
            for percent in [0.0, 60.0, 130.0] {
                let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, gap));
                sim.state.fighters[1].percent = percent;
                sim.tick(press(Slot::SpecialUp), IDLE);
                let mut frames = Vec::new();
                while sim.state.fighters[0].action == Action::Move {
                    let f = &sim.state.fighters[0];
                    assert!(f.grounded() && f.pos.y == 0.0, "leaves the ground on frame {}", f.frame);
                    frames.extend(hits(&mut sim, 1).iter().map(|h| h.1));
                }
                let case = format!("victim {victim} at {gap}, {percent}%: {frames:?}");
                assert!(frames.len() >= 6, "{case}");
                assert_eq!(frames.last(), Some(&31), "the launcher misses {case}");
            }
        }
    }
}

#[test]
fn up_special_in_the_air_still_rises() {
    let content = load();
    let me = zibel(&content);
    let mut sim = Sim::new(&content, arena(&content, me, me, 0.0, 60.0));
    sim.lift(0, vec2(0.0, 20.0));
    sim.tick(press(Slot::SpecialUp), IDLE);
    let top = (0..40).fold(0.0_f32, |top, _| {
        sim.tick(IDLE, IDLE);
        top.max(sim.state.fighters[0].pos.y)
    });
    assert!(top > 50.0, "only up to {top}");
}

#[test]
fn side_special_goes_almost_as_far_in_the_air() {
    let content = load();
    let me = zibel(&content);
    let travel = |airborne: bool| {
        let mut sim = Sim::new(&content, arena(&content, me, me, -40.0, 110.0));
        if airborne {
            sim.lift(0, vec2(-40.0, 40.0));
        }
        sim.tick(press(Slot::SpecialSide), IDLE);
        (0..20).for_each(|_| sim.tick(IDLE, IDLE));
        sim.state.fighters[0].pos.x + 40.0
    };
    let (ground, air) = (travel(false), travel(true));
    assert!(ground > 42.0 && air > 36.0, "{ground} on the ground, {air} in the air");
}

#[test]
fn down_special_clears_both_sides() {
    let content = load();
    let me = zibel(&content);
    for gap in [-18.0, -8.0, 8.0, 18.0] {
        let mut sim = Sim::new(&content, arena(&content, me, me, 0.0, gap));
        sim.tick(press(Slot::SpecialDown), IDLE);
        assert_eq!(hits(&mut sim, 40).len(), 1, "victim at {gap}");
    }
}

/// The dive drags a victim down with it, and the landing sends it away.
#[test]
fn down_special_in_the_air_dives_into_a_splash() {
    let content = load();
    let me = zibel(&content);
    let splash = content.game.fighters[me].moves.iter().position(|m| m.name == "Splash").expect("a landing");
    for victim in 0..content.game.fighters.len() {
        for height in [0.0, 14.0] {
            let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, 16.0));
            sim.lift(0, vec2(0.0, 34.0));
            if height > 0.0 {
                sim.lift(1, vec2(16.0, height));
            }
            sim.tick(press(Slot::SpecialDown), IDLE);
            let hits = hits(&mut sim, 60);
            assert!(hits.len() >= 2, "victim {victim} at {height}: {hits:?}");
            assert_eq!(hits.last().map(|h| usize::from(h.0)), Some(splash), "victim {victim} at {height}: {hits:?}");
        }
    }
}

/// Every half turn hits, on either side, and nobody falls out before the last one.
#[test]
fn neutral_air_holds_its_victim_to_the_last_hit() {
    let content = load();
    let me = zibel(&content);
    let mut dropped = Vec::new();
    for victim in 0..content.game.fighters.len() {
        for gap in [-10.0, -5.0, 5.0, 10.0] {
            for (height, percent) in [(0.0, 0.0), (4.0, 60.0), (-4.0, 60.0), (0.0, 130.0)] {
                let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, gap));
                sim.lift(0, vec2(0.0, 60.0));
                sim.lift(1, vec2(gap, 60.0 + height));
                sim.state.fighters[1].percent = percent;
                sim.tick(press(Slot::AirNeutral), IDLE);
                let frames: Vec<u16> = hits(&mut sim, 60).iter().map(|h| h.1).collect();
                if frames.len() < 4 || frames.last().is_none_or(|last| *last < 20) {
                    dropped.push(format!("victim {victim} at {gap}, {height}, {percent}%: {frames:?}"));
                }
            }
        }
    }
    assert!(dropped.is_empty(), "{dropped:#?}");
}
