//! Brame's specials and the edges of his sword: what each of them is for, and what beats it.

use crate::common::{IDLE, Sim, arena, load, press, reach};
use content::Content;
use sim::data::Slot;
use sim::{Action, Input, vec2};

fn brame(content: &Content) -> usize {
    content.game.fighters.iter().position(|f| f.name == "Brame").expect("he is in the roster")
}

/// Damage and launch of the first hit of a move on a victim that stands `gap` away.
fn blow(content: &Content, victim: usize, slot: Slot, gap: f32) -> Option<(f32, f32)> {
    let mut sim = Sim::new(content, arena(content, brame(content), victim, 0.0, gap));
    sim.start(0, slot as u8);
    for _ in 0..60 {
        sim.tick(IDLE, IDLE);
        if sim.hit() {
            let f = &sim.state.fighters[1];
            return Some((f.percent, f.launch_speed));
        }
    }
    None
}

/// The mended part of the blade, next to the guard, is the strong one: he has to step in.
#[test]
fn smashes_hit_harder_close_than_at_the_tip() {
    let content = load();
    for victim in 0..content.game.fighters.len() {
        let slot = Slot::SmashForward;
        let (near, far) = reach(&content, brame(&content), victim, slot as u8).expect("it reaches");
        let close = blow(&content, victim, slot, near.max(10.0)).expect("hits up close");
        let tip = blow(&content, victim, slot, far - 0.5).expect("hits at the tip");
        assert!(close.0 > tip.0 * 1.15 && close.1 > tip.1, "victim {victim}: {close:?} close, {tip:?} at the tip");
    }
}

/// One rising cut: it lifts whoever is next to the guard, and only pokes at the tip.
#[test]
fn the_jab_is_a_single_cut_that_lifts_up_close() {
    let content = load();
    let me = brame(&content);
    let jab = &content.game.fighters[me].moves[Slot::Jab as usize];
    assert!(jab.follow_up.is_none());
    assert_eq!(jab.total, 22);
    assert!(jab.hitboxes.iter().all(|h| h.frames == (5, 7)));
    for victim in 0..content.game.fighters.len() {
        let close = blow(&content, victim, Slot::Jab, 8.0).expect("hits up close");
        let tip = (10..40).rev().find_map(|gap| blow(&content, victim, Slot::Jab, gap as f32));
        let tip = tip.expect("hits at the tip");
        assert!(close.0 > tip.0 * 1.4 && close.1 > tip.1, "victim {victim}: {close:?} close, {tip:?} at the tip");
    }
}

#[test]
fn the_bellow_is_stronger_next_to_his_mouth() {
    let content = load();
    for victim in 0..content.game.fighters.len() {
        let close = blow(&content, victim, Slot::SpecialNeutral, 10.0).expect("hits up close");
        let far = (15..40).rev().find_map(|gap| blow(&content, victim, Slot::SpecialNeutral, gap as f32));
        let far = far.expect("hits from afar");
        assert!(close.0 > far.0 + 3.0 && close.1 > far.1, "victim {victim}: {close:?} close, {far:?} away");
    }
}

/// A jab does not stop the Bellow. A smash does.
#[test]
fn the_bellow_shrugs_off_light_hits_only() {
    let content = load();
    let me = brame(&content);
    for foe in 0..content.game.fighters.len() {
        for (slot, survives) in [(Slot::Jab, true), (Slot::SmashForward, false)] {
            let mv = &content.game.fighters[foe].moves[slot as usize];
            let hits_on = mv.hitboxes.iter().map(|h| h.frames.0).min().expect("it hits");
            let (near, far) = reach(&content, foe, me, slot as u8).expect("it reaches");
            let mut sim = Sim::new(&content, arena(&content, me, foe, 0.0, (near + far) * 0.5));
            sim.state.fighters[1].facing = -1.0;
            // His armour is up from frame 5 to frame 15: the blow lands before the roar.
            let (mine, theirs) = (hits_on.saturating_sub(13), 13_u16.saturating_sub(hits_on));
            let mut struck = false;
            for tick in 0..45 {
                if tick == mine {
                    sim.start(0, Slot::SpecialNeutral as u8);
                }
                if tick == theirs {
                    sim.start(1, slot as u8);
                }
                sim.tick(IDLE, IDLE);
                if sim.state.fighters[0].percent > 0.0 && !struck {
                    struck = true;
                    let roars = sim.state.fighters[0].action == Action::Move;
                    assert_eq!(roars, survives, "foe {foe}, {}", slot.name());
                }
            }
            assert!(struck, "foe {foe}: {} misses", slot.name());
        }
    }
}

/// Antlers that catch someone throw them up, within reach of an aerial.
#[test]
fn rut_tosses_whoever_it_catches() {
    let content = load();
    let me = brame(&content);
    let follow = content.game.fighters[me].moves.iter().position(|m| m.name == "Tossed").expect("the toss");
    for victim in 0..content.game.fighters.len() {
        for gap in [10.0, 25.0, 40.0] {
            let mut sim = Sim::new(&content, arena(&content, me, victim, -30.0, gap));
            sim.tick(press(Slot::SpecialSide), IDLE);
            let (mut tossed, mut highest) = (false, 0.0_f32);
            for _ in 0..70 {
                sim.tick(IDLE, IDLE);
                let f = &sim.state.fighters[0];
                tossed |= f.action == Action::Move && usize::from(f.mv) == follow;
                highest = highest.max(sim.state.fighters[1].pos.y);
            }
            assert!(tossed && highest > 15.0, "victim {victim} at {gap}: tossed {tossed}, {highest} high");
        }
    }
}

/// Blocked, the charge leaves him open.
#[test]
fn rut_on_a_shield_can_be_punished() {
    let content = load();
    let me = brame(&content);
    let shield = Input::new(vec2(0.0, 0.0), sim::input::button::SHIELD);
    for victim in 0..content.game.fighters.len() {
        let mut sim = Sim::new(&content, arena(&content, me, victim, -30.0, 25.0));
        sim.tick(press(Slot::SpecialSide), shield);
        let (mut blocked, mut free) = (false, None);
        for tick in 0..90 {
            sim.tick(IDLE, shield);
            let [attacker, guard, ..] = &sim.state.fighters;
            blocked |= guard.action == Action::ShieldStun;
            if blocked && guard.action == Action::Shield && free.is_none() {
                free = Some((tick, attacker.action));
            }
        }
        let (_, busy) = free.expect("the shield holds and recovers");
        assert_eq!(busy, Action::Move, "victim {victim}: he is already free");
    }
}

/// The sword drags them down with it, and the roots throw them back up.
#[test]
fn the_oak_falls_from_the_air_and_strikes_again_on_the_floor() {
    let content = load();
    let me = brame(&content);
    let roots = content.game.fighters[me].moves.iter().position(|m| m.name == "Roots").expect("the landing");
    let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, 6.0));
    sim.lift(0, vec2(0.0, 45.0));
    sim.tick(press(Slot::SpecialDown), IDLE);
    let (mut landed, mut hits) = (false, 0);
    for _ in 0..70 {
        sim.tick(IDLE, IDLE);
        landed |= usize::from(sim.state.fighters[0].mv) == roots && sim.state.fighters[0].grounded();
        hits += u32::from(sim.hit());
    }
    assert!(landed && hits >= 1, "landed {landed}, {hits} hits");
    assert!(sim.state.fighters[1].percent >= 8.0);
}

/// Down air spikes with the point of the sword.
#[test]
fn scythe_spikes_on_its_first_active_frames() {
    let content = load();
    let me = brame(&content);
    for victim in 0..content.game.fighters.len() {
        // From a victim level with him to one just within reach under his feet.
        let spiked = (0..200).any(|i| {
            let (below, aside) = ((i / 5) as f32, (i % 5) as f32 * 3.0 - 6.0);
            let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, aside));
            sim.lift(0, vec2(0.0, 60.0));
            sim.lift(1, vec2(aside, 60.0 - below));
            sim.start(0, Slot::AirDown as u8);
            (0..30).any(|_| {
                sim.tick(IDLE, IDLE);
                sim.hit() && sim.state.fighters[1].launch.y < -1.0
            })
        });
        assert!(spiked, "victim {victim} is never sent down");
    }
}

/// Back air hits behind him and leaves him looking at what he hit.
#[test]
fn second_glance_turns_him_around() {
    let content = load();
    let mut sim = Sim::new(&content, arena(&content, brame(&content), 0, 0.0, 60.0));
    sim.lift(0, vec2(0.0, 60.0));
    let before = sim.state.fighters[0].facing;
    sim.start(0, Slot::AirBack as u8);
    for _ in 0..12 {
        sim.tick(IDLE, IDLE);
    }
    assert_eq!(sim.state.fighters[0].facing, -before);
}

/// The names of the moves that hit, when special is pressed, then again `again` ticks later.
fn double_special(content: &Content, victim: usize, slot: Slot, gap: f32, again: u32) -> Vec<String> {
    let me = brame(content);
    let mut sim = Sim::new(content, arena(content, me, victim, 0.0, gap));
    let special = Input::new(vec2(0.0, 0.0), sim::input::button::SPECIAL);
    let mut names = Vec::new();
    sim.tick(press(slot), IDLE);
    for tick in 0..80 {
        sim.tick(if (again..again + 3).contains(&tick) { special } else { IDLE }, IDLE);
        if sim.hit() {
            names.push(content.game.fighters[me].moves[usize::from(sim.state.fighters[0].mv)].name.clone());
        }
    }
    names
}

/// Pressing special again is worth it: the second blow follows the first.
#[test]
fn special_again_follows_up() {
    let content = load();
    for victim in 0..content.game.fighters.len() {
        for (slot, second, gaps) in [
            (Slot::SpecialNeutral, "The Answer", [10.5, 20.25]),
            (Slot::SpecialDown, "Uprooted", [6.0, 12.0]),
        ] {
            for gap in gaps {
                let names = double_special(&content, victim, slot, gap, 34);
                assert_eq!(names.len(), 2, "{slot:?} on {victim} at {gap}: {names:?}");
                assert_eq!(names[1], second, "{slot:?} on {victim} at {gap}");
            }
        }
    }
}

/// The scoop at his feet brings whoever stands in front of him into the blade, up to the last hit.
#[test]
fn crown_catches_whoever_stands_in_front() {
    let content = load();
    for victim in 0..content.game.fighters.len() {
        for gap in [4.5, 7.5, 9.75] {
            let mut sim = Sim::new(&content, arena(&content, brame(&content), victim, 0.0, gap));
            sim.start(0, Slot::SmashUp as u8);
            (0..60).for_each(|_| sim.tick(IDLE, IDLE));
            let f = &sim.state.fighters[1];
            assert!(f.percent > 15.0, "victim {victim} at {gap} only takes {}", f.percent);
        }
    }
}
