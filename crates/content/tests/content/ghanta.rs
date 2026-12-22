//! Ghanta's specials: what each of them is for, and what beats it.

use crate::common::{IDLE, Sim, arena, load, press};
use content::Content;
use sim::data::Slot;
use sim::input::button;
use sim::{Action, Event, Input, NONE, vec2};

fn ghanta(content: &Content) -> usize {
    content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster")
}

fn grabbed(sim: &Sim) -> bool {
    sim.events.as_slice().iter().any(|e| matches!(e, Event::Grabbed { attacker: 0, victim: 1, .. }))
}

/// From arm's length to the end of the rope, on a body or on a shield, and always with the same end.
#[test]
fn side_special_reels_in_from_anywhere_and_through_shields() {
    let content = load();
    let me = ghanta(&content);
    let shield = Input::new(vec2(0.0, 0.0), button::SHIELD);
    for victim in 0..content.game.fighters.len() {
        for guard in [IDLE, shield] {
            for gap in [8.0, 14.0, 20.0, 30.0, 40.0, 52.0] {
                let case = format!("victim {victim} at {gap}, shield {}", guard == shield);
                let mut sim = Sim::new(&content, arena(&content, me, victim, -30.0, gap));
                sim.tick(press(Slot::SpecialSide), guard);
                let (mut caught, mut hits, mut last) = (false, 0, None);
                for _ in 0..110 {
                    sim.tick(IDLE, guard);
                    let [holder, held, ..] = &sim.state.fighters;
                    if grabbed(&sim) {
                        caught = true;
                        // Taken where it stood: the throw joins in where the bell is that far.
                        let moved = (held.pos.x - (-30.0 + gap)).abs();
                        assert!(moved < 7.0, "{case}: jumps by {moved}");
                    }
                    if held.action == Action::Grabbed {
                        let at = held.pos.x - holder.pos.x;
                        let step = last.map_or(0.0, |x: f32| (at - x).abs());
                        assert!(step < 9.0, "{case}: moves {step} in one tick");
                        last = Some(at);
                    }
                    hits += u32::from(sim.hit());
                }
                assert!(caught, "{case}: misses");
                // The echo of the bell may still catch a large body on its way out.
                assert!((2..=3).contains(&hits), "{case}: the bell, then the launch, not {hits} hits");
                assert!(sim.state.fighters[1].percent >= 13.0, "{case}: {}%", sim.state.fighters[1].percent);
                assert_eq!((sim.state.fighters[0].partner, sim.state.fighters[1].partner), (NONE, NONE), "{case}");
            }
        }
    }
}

/// It has to be a read: jumping over it leaves plenty of time to punish.
#[test]
fn side_special_misses_a_jump_and_pays_for_it() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        let mut sim = Sim::new(&content, arena(&content, me, victim, -30.0, 40.0));
        sim.tick(press(Slot::SpecialSide), IDLE);
        for tick in 0..45 {
            let jump = if (6..14).contains(&tick) { Input::new(vec2(0.0, 0.0), button::JUMP) } else { IDLE };
            sim.tick(IDLE, jump);
            assert!(!grabbed(&sim), "victim {victim} is caught in the air");
        }
        assert_eq!(sim.state.fighters[0].action, Action::Move, "she is still busy");
    }
}

#[test]
fn side_special_works_in_the_air_and_lets_go_of_the_sky() {
    let content = load();
    let me = ghanta(&content);
    let mut sim = Sim::new(&content, arena(&content, me, 0, -30.0, 35.0));
    sim.lift(0, vec2(-30.0, 60.0));
    sim.lift(1, vec2(5.0, 60.0));
    sim.tick(press(Slot::SpecialSide), IDLE);
    let mut caught = false;
    for _ in 0..200 {
        sim.tick(IDLE, IDLE);
        caught |= grabbed(&sim);
    }
    assert!(caught, "misses a target that falls beside her");
    assert!(sim.state.fighters[0].grounded(), "hangs in the air");
}

/// The blow up close, the sound further away.
#[test]
fn neutral_special_strikes_near_and_carries_far() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        let damage = |gap: f32| {
            let mut sim = Sim::new(&content, arena(&content, me, victim, -40.0, gap));
            sim.tick(press(Slot::SpecialNeutral), IDLE);
            (0..60).for_each(|_| sim.tick(IDLE, IDLE));
            sim.state.fighters[1].percent
        };
        let (near, far) = (damage(14.0), damage(60.0));
        assert!(near >= 13.0 && far >= 6.0 && far < near, "victim {victim}: {near} near, {far} far");
    }
}

/// The bell at the end of the rope is the sweetspot. The arm that swings it still hits, for less, down to her body.
#[test]
fn forward_air_hits_all_along_the_arm_and_hardest_at_the_bell() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        let blows: Vec<f32> = (4..=60)
            .map(|gap| {
                let mut sim = Sim::new(&content, arena(&content, me, victim, -30.0, 40.0));
                sim.lift(0, vec2(-30.0, 60.0));
                sim.lift(1, vec2(-30.0 + gap as f32 * 0.5, 60.0));
                sim.tick(press(Slot::AirForward), IDLE);
                (0..20).for_each(|_| sim.tick(IDLE, IDLE));
                sim.state.fighters[1].percent
            })
            .collect();
        let case = format!("victim {victim}: {blows:?}");
        let reach = blows.iter().rposition(|b| *b > 0.0).expect("it hits") + 1;
        assert!(blows[..reach].iter().all(|b| *b > 0.0), "a hole along the arm, {case}");
        let (near, tip) = (blows[0], blows[reach - 1]);
        assert!(near < 0.8 * tip, "no sourspot, {case}");
        assert!(blows[..reach].is_sorted(), "weaker further out, {case}");
    }
}

/// Whoever stands in the whirl is still there when the bell comes down.
#[test]
fn down_special_gathers_then_crushes() {
    let content = load();
    let me = ghanta(&content);
    let mut dropped = Vec::new();
    for victim in 0..content.game.fighters.len() {
        for gap in [6.0, 10.0, 14.0, 18.0] {
            for percent in [0.0, 60.0, 120.0] {
                let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, gap));
                sim.state.fighters[1].percent = percent;
                sim.tick(press(Slot::SpecialDown), IDLE);
                let mut frames = Vec::new();
                while sim.state.fighters[0].action == Action::Move {
                    sim.tick(IDLE, IDLE);
                    if sim.hit() {
                        frames.push(sim.state.fighters[0].frame);
                    }
                }
                if !frames.iter().any(|f| *f >= 31) {
                    dropped.push(format!("victim {victim} at {gap}, {percent}%: {frames:?}"));
                }
            }
        }
    }
    assert!(dropped.is_empty(), "{dropped:#?}");
}

#[test]
fn down_special_goes_through_a_weak_blow() {
    let content = load();
    let me = ghanta(&content);
    let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, 12.0));
    sim.state.fighters[1].facing = -1.0;
    sim.tick(press(Slot::SpecialDown), IDLE);
    (0..5).for_each(|_| sim.tick(IDLE, IDLE));
    sim.start(1, Slot::Jab as u8);
    let mut armored = false;
    for _ in 0..12 {
        sim.tick(IDLE, IDLE);
        armored |= sim.events.as_slice().iter().any(|e| matches!(e, Event::Armored { victim: 0, .. }));
    }
    assert!(armored && sim.state.fighters[0].action == Action::Move, "{:?}", sim.state.fighters[0].action);
}
