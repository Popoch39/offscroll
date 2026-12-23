//! What the numbers in `data/fighters` are worth in a match. Run with `--nocapture` to read the tables.

use crate::common::{IDLE, Sim, arena, flat, load, press, reach};
use content::Content;
use sim::data::{Attributes, Effect, HitDef, Mechanic, MoveKind, Slot};
use sim::events::Knockout;
use sim::input::button;
use sim::math::Capsule;
use sim::{Action, Event, Fighter, Input, Vec2, vec2};

/// Adds a fighter with the middleweight attributes of the reference, and returns its index.
fn add_middleweight(content: &mut Content) -> usize {
    let mut dummy = content.game.fighters[0].clone();
    dummy.attributes = Attributes::default();
    content.game.fighters.push(dummy);
    content.game.fighters.len() - 1
}

#[test]
fn every_attack_can_connect() {
    let content = load();
    let mut whiffs = Vec::new();
    for (a, def) in content.game.fighters.iter().enumerate() {
        println!("{}", def.name);
        for (i, mv) in def.moves.iter().enumerate() {
            let counter = mv.events.iter().any(|e| matches!(e.kind, sim::data::EventKind::Counter { .. }));
            if matches!(mv.kind, MoveKind::Throw | MoveKind::Pummel) || counter {
                continue;
            }
            for v in 0..content.game.fighters.len() {
                let gaps = reach(&content, a, v, i as u8);
                println!("  {:<18} against {:<8} {gaps:?}", mv.name, content.game.fighters[v].name);
                let Some((nearest, _)) = gaps else {
                    panic!("{} {} never hits {}", def.name, mv.name, content.game.fighters[v].name);
                };
                // Nobody is safe by standing against a big fighter.
                let forward = [Slot::Jab, Slot::TiltForward, Slot::SmashForward, Slot::Grab].map(|s| s as usize);
                let touching = def.attributes.half_width + content.game.fighters[v].attributes.half_width;
                if forward.contains(&i) && nearest > touching + 2.0 {
                    whiffs.push(format!("{} {} from {nearest}", def.name, mv.name));
                }
            }
        }
    }
    assert!(whiffs.is_empty(), "misses a fighter standing against it: {whiffs:?}");
}

// ---------------------------------------------------------------- KO percents

/// What a player does to survive: drift back, then spend the jump and the up special when too low.
pub fn survive(f: &Fighter) -> Input {
    let toward = -f.pos.x.signum();
    let free = matches!(f.action, Action::Air | Action::AirJump | Action::Tumble);
    if free && f.pos.y < -10.0 && f.jumps_left > 0 {
        Input::new(vec2(toward, 0.0), button::JUMP)
    } else if free && f.pos.y < -30.0 && f.vel.y <= 0.0 {
        Input::new(vec2(toward * 0.5, 1.0), button::SPECIAL)
    } else {
        Input::new(vec2(toward, 0.0), 0)
    }
}

/// The same fighters, with every hitbox stretched over whoever stands next to them: the first one listed, the
/// sweetspot, always connects.
fn sweetspots(mut content: Content) -> Content {
    for mv in content.game.fighters.iter_mut().flat_map(|f| &mut f.moves) {
        for h in &mut mv.hitboxes {
            h.shapes.fill(Capsule { a: vec2(0.0, 0.0), b: vec2(0.0, 0.0), r: 60.0 });
        }
    }
    content
}

/// Lowest percent at which a sweetspot sends a victim standing at `x` past a side or the top, without DI.
fn ko_percent(content: &Content, attacker: usize, victim: usize, mv: u8, x: f32) -> Option<u32> {
    ko_percent_from(content, attacker, victim, Slot::Grab, mv, x)
}

/// The same for a throw that comes out of `grab`, a normal grab or a command grab.
fn ko_percent_from(content: &Content, attacker: usize, victim: usize, grab: Slot, mv: u8, x: f32) -> Option<u32> {
    let kind = content.game.fighters[attacker].moves[usize::from(mv)].kind;
    let slot = Slot::ALL[usize::from(mv)];
    let throw = kind == MoveKind::Throw;
    // Whichever way the move goes, it goes toward the near edge.
    let (gap, facing) = match slot {
        Slot::AirBack => (10.0, -1.0),
        Slot::ThrowBack => (-10.0, -1.0),
        _ => (10.0, 1.0),
    };
    let kos = |percent: u32| {
        let mut sim = Sim::new(content, arena(content, attacker, victim, x - gap, gap));
        sim.state.fighters[1].percent = percent as f32;
        if kind == MoveKind::Aerial {
            sim.lift(0, vec2(x - gap, 20.0));
        }
        sim.state.fighters[0].facing = facing;
        sim.start(0, if throw { grab as u8 } else { mv });
        let mut hit = false;
        for _ in 0..300 {
            let mut input = IDLE;
            // A normal grab waits for the throw, a command grab takes the one asked for on its way.
            let held = sim.state.fighters[0].action == Action::GrabHold
                || (grab != Slot::Grab && sim.state.fighters[1].action == Action::Grabbed);
            if throw && held {
                input = press(slot);
                input.stick[0] *= facing as i8;
            }
            let victim = if hit { survive(&sim.state.fighters[1]) } else { IDLE };
            sim.tick(input, victim);
            hit |= sim.hit();
            let ko = sim.events.as_slice().iter().find_map(|e| match e {
                Event::Knockout { fighter: 1, kind, .. } => Some(*kind != Knockout::Bottom),
                _ => None,
            });
            if let Some(launched) = ko {
                return launched;
            }
        }
        assert!(hit, "{} never connects", content.game.fighters[attacker].moves[usize::from(mv)].name);
        false
    };
    if !kos(300) {
        return None;
    }
    let (mut low, mut high) = (0, 300);
    while low < high {
        let middle = (low + high) / 2;
        if kos(middle) { high = middle } else { low = middle + 1 }
    }
    Some(high)
}

#[test]
fn kill_moves_kill_when_they_should() {
    let mut content = sweetspots(load());
    let fighters = content.game.fighters.len();
    let middle = add_middleweight(&mut content);
    let mut wrong = Vec::new();
    for a in 0..fighters {
        println!("{}: KO percent on a middleweight, at the ledge and at the centre", content.game.fighters[a].name);
        for slot in Slot::ALL {
            let mv = &content.game.fighters[a].moves[*slot as usize];
            let damages = mv.hitboxes.iter().any(|h| h.hit.damage > 0.0);
            if !damages || matches!(mv.kind, MoveKind::Pummel | MoveKind::Getup | MoveKind::LedgeAttack) {
                continue;
            }
            let edge = ko_percent(&content, a, middle, *slot as u8, 72.0);
            let centre = ko_percent(&content, a, middle, *slot as u8, 0.0);
            println!("  {:<18} {:<14} {edge:?} {centre:?}", mv.name, slot.name());
            let expected = match slot {
                Slot::SmashForward => 45..=105,
                Slot::SmashUp | Slot::SmashDown => 60..=135,
                Slot::TiltForward | Slot::AirBack | Slot::AirForward => 75..=175,
                // Combo tools must not close stocks early.
                Slot::Jab | Slot::TiltDown | Slot::ThrowDown => 150..=u32::MAX,
                _ => 40..=u32::MAX,
            };
            let percent = edge.unwrap_or(u32::MAX);
            if !expected.contains(&percent) {
                wrong.push(format!("{} at the ledge: {percent}%, expected {expected:?}", mv.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Pressed back or up, Ghanta's hook is a finisher: it KOs sooner than the throw it looks like.
#[test]
fn the_hook_throws_harder_than_a_grab() {
    let mut content = sweetspots(load());
    let ghanta = content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster");
    let middle = add_middleweight(&mut content);
    for (slot, x, range) in [(Slot::ThrowBack, 72.0, 90..=105), (Slot::ThrowUp, 0.0, 120..=140)] {
        let [normal, hook] = [Slot::Grab, Slot::SpecialSide]
            .map(|grab| ko_percent_from(&content, ghanta, middle, grab, slot as u8, x).expect("it KOs"));
        println!("{}: {normal}% out of a grab, {hook}% out of a hook", slot.name());
        assert!(hook + 10 <= normal && range.contains(&hook), "{}: {hook}% against {normal}%", slot.name());
    }
}

/// Her forward smash is the huge one, her up smash ends combos.
#[test]
fn ghanta_smashes_ko_when_they_should() {
    let mut content = sweetspots(load());
    let middle = add_middleweight(&mut content);
    let me = content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster");
    for (slot, expected) in [(Slot::SmashForward, 45..=59), (Slot::SmashUp, 76..=84), (Slot::SmashDown, 60..=74)] {
        let percent = ko_percent(&content, me, middle, slot as u8, 72.0);
        println!("{} at the ledge: {percent:?}", slot.name());
        assert!(percent.is_some_and(|p| expected.contains(&p)), "{}: {percent:?}, not {expected:?}", slot.name());
    }
}

/// The echo of a bell hit draws its victim back in: it must never do so to one that the hit alone KOs.
#[test]
fn an_echo_never_prevents_a_ko() {
    let ringing = sweetspots(load());
    let mut silent = sweetspots(load());
    for def in &mut silent.game.fighters {
        def.mechanic = Mechanic::None;
    }
    for (a, def) in ringing.game.fighters.iter().enumerate() {
        if !matches!(def.mechanic, Mechanic::Echo { .. }) {
            continue;
        }
        let tolls = |s: &&Slot| def.moves[**s as usize].hitboxes.iter().any(|h| h.hit.effect == Effect::Toll);
        for slot in Slot::ALL.iter().filter(tolls) {
            let kind = def.moves[*slot as usize].kind;
            if matches!(kind, MoveKind::Pummel | MoveKind::Getup | MoveKind::LedgeAttack) {
                continue;
            }
            for victim in 0..ringing.game.fighters.len() {
                for x in [72.0, 0.0] {
                    let [with, without] =
                        [&ringing, &silent].map(|c| ko_percent(c, a, victim, *slot as u8, x).unwrap_or(u32::MAX));
                    let name = &def.moves[*slot as usize].name;
                    assert!(with <= without, "{name} on {victim} from {x}: {with}% with its echo, {without}% without");
                }
            }
        }
    }
}

/// Lowest percent from which nothing brings a middleweight back from a spike, both fighters in the air at `from`. It
/// holds the stick toward the stage, and spends its jump and its up special at the best of several moments.
fn spike_ko_percent(content: &Content, attacker: usize, victim: usize, from: Vec2) -> u32 {
    let returns = |percent: u32, jump_after: u32, up_after: u32| {
        let mut sim = Sim::new(content, arena(content, attacker, victim, from.x, 0.0));
        sim.lift(0, from);
        sim.lift(1, from);
        sim.state.fighters[1].percent = percent as f32;
        sim.start(0, Slot::AirDown as u8);
        let (mut hit, mut free) = (false, 0);
        for _ in 0..300 {
            let f = &sim.state.fighters[1];
            free += u32::from(hit && matches!(f.action, Action::Air | Action::AirJump | Action::Tumble));
            let input = match free {
                0 => Input::new(vec2(-1.0, 0.0), 0),
                n if n == jump_after => Input::new(vec2(-1.0, 0.0), button::JUMP),
                n if n >= jump_after + up_after => Input::new(vec2(-0.5, 1.0), button::SPECIAL),
                _ => Input::new(vec2(-1.0, 0.0), 0),
            };
            sim.tick(IDLE, if hit { input } else { IDLE });
            hit |= sim.hit();
            if sim.events.as_slice().iter().any(|e| matches!(e, Event::Knockout { fighter: 1, .. })) {
                return false;
            }
            let f = &sim.state.fighters[1];
            if hit && (f.grounded() || f.action.is_on_ledge()) {
                return true;
            }
        }
        panic!("neither back nor KO'd");
    };
    let saved = |percent| [1, 8, 16].iter().any(|jump| [4, 12, 20, 30].iter().any(|up| returns(percent, *jump, *up)));
    (0..=200).rev().find(|p| saved(*p)).map_or(0, |p| p + 1)
}

/// Her down air used to spike with growth 76 and base 24. And like any bell hit it leaves an echo, which must not bring
/// its victim back.
#[test]
fn ghanta_spikes_much_harder_than_she_did() {
    let mut content = sweetspots(load());
    let middle = add_middleweight(&mut content);
    let me = content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster");
    for from in [vec2(100.0, 20.0), vec2(100.0, 0.0), vec2(100.0, -20.0)] {
        let after = spike_ko_percent(&content, me, middle, from);
        let mechanic = std::mem::replace(&mut content.game.fighters[me].mechanic, Mechanic::None);
        let silent = spike_ko_percent(&content, me, middle, from);
        content.game.fighters[me].mechanic = mechanic;
        let hit = content.game.fighters[me].moves[Slot::AirDown as usize].hitboxes[0].hit;
        content.game.fighters[me].moves[Slot::AirDown as usize].hitboxes[0].hit =
            HitDef { growth: 76.0, base: 24.0, ..hit };
        let before = spike_ko_percent(&content, me, middle, from);
        content.game.fighters[me].moves[Slot::AirDown as usize].hitboxes[0].hit = hit;
        println!("spiked from {from:?}: KO from {before}% before, {after}% now, {silent}% without the echo");
        assert!(after + 15 <= before, "from {from:?}: {after}% after {before}%");
        assert!(after <= silent, "from {from:?}: {after}% with the echo, {silent}% without");
    }
}

// ---------------------------------------------------------------- recovery

/// Where a fighter starts its fall, right of the stage, and whether it gets back.
fn recovers(content: &Content, fighter: usize, x: f32, y: f32) -> bool {
    let specials: Vec<bool> = vec![false, true];
    for &side in &specials {
        for jump_at in [0u32, 8, 16] {
            for side_at in if side { &[2u32, 14, 28][..] } else { &[0][..] } {
                for up_after in [0u32, 8, 16, 26, 38] {
                    let mut sim = Sim::new(content, arena(content, fighter, fighter, 0.0, -60.0));
                    sim.lift(0, vec2(x, y));
                    sim.state.fighters[0].facing = -1.0;
                    let toward = vec2(-1.0, 0.0);
                    let (mut jumped, mut sided, mut up, mut since) = (false, !side, false, 0u32);
                    for tick in 0..400u32 {
                        let free = matches!(sim.state.fighters[0].action, Action::Air | Action::AirJump);
                        since = if jumped && free { since + 1 } else { 0 };
                        let input = if !jumped && tick >= jump_at {
                            jumped = true;
                            Input::new(toward, button::JUMP)
                        } else if jumped && !sided && free && since >= *side_at {
                            sided = true;
                            Input::new(toward, button::SPECIAL)
                        } else if jumped && sided && !up && free && since > up_after {
                            up = true;
                            Input::new(vec2(-0.5, 1.0), button::SPECIAL)
                        } else {
                            Input::new(toward, 0)
                        };
                        sim.tick(input, IDLE);
                        let f = &sim.state.fighters[0];
                        if f.action.is_on_ledge() || f.grounded() {
                            return true;
                        }
                        if sim.events.as_slice().iter().any(|e| matches!(e, Event::Knockout { fighter: 0, .. })) {
                            break;
                        }
                    }
                }
            }
        }
    }
    false
}

/// What `recovery_reach` measures for each fighter of the roster, as decided: launching anyone sideways must pay.
const REACHES: [[f32; 4]; 3] = [[185.0, 165.0, 150.0, 90.0], [155.0, 135.0, 115.0, 80.0], [160.0, 140.0, 125.0, 85.0]];

/// Lowest point, 40 units away from the ledge, from which a fighter gets back with its jump and specials.
fn recovery_depth(content: &Content, fighter: usize) -> f32 {
    (0..28).map(|i| i as f32 * -5.0).take_while(|&y| recovers(content, fighter, 120.0, y)).last().unwrap_or(5.0)
}

/// Farthest distance from the ledge from which a fighter gets back, falling from each of these heights.
fn recovery_reach(content: &Content, fighter: usize) -> [f32; 4] {
    [0.0, -30.0, -50.0, -70.0].map(|y| {
        let back = |d: &f32| recovers(content, fighter, 80.0 + d, y);
        (1..=60).rev().map(|i| i as f32 * 5.0).find(back).unwrap_or(0.0)
    })
}

#[test]
fn everyone_recovers_and_the_heavy_less() {
    let mut content = load();
    // The side blast zones, 160 units from the ledge, would hide how far a fighter really gets.
    let stage = usize::from(flat(&content));
    content.game.stages[stage].blast.right = 1000.0;
    let mut reaches = Vec::new();
    for (i, def) in content.game.fighters.iter().enumerate() {
        let reach = recovery_reach(&content, i);
        println!("{}: back from {reach:?} units away, at heights 0, -30, -50 and -70", def.name);
        let close = reach.iter().zip(REACHES[i]).all(|(got, wanted)| (got - wanted).abs() <= 10.0);
        assert!(close, "{} gets back from {reach:?}, expected {:?}", def.name, REACHES[i]);
        reaches.push((def.attributes.weight, reach));
    }
    reaches.sort_by(|a, b| b.0.total_cmp(&a.0));
    let shorter = |a: &[f32; 4], b: &[f32; 4]| a.iter().zip(b).all(|(a, b)| a < b);
    assert!(reaches.is_sorted_by(|a, b| shorter(&a.1, &b.1)), "heavier fighters recover from farther: {reaches:?}");

    let mut depths = Vec::new();
    for (i, def) in content.game.fighters.iter().enumerate() {
        let depth = recovery_depth(&content, i);
        println!("{}: back from {depth}, 40 units away from the ledge", def.name);
        assert!((-95.0..=-35.0).contains(&depth), "{} recovers from {depth}", def.name);
        depths.push((def.attributes.weight, depth));
    }
    depths.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(depths.is_sorted_by(|a, b| a.1 <= b.1), "heavier fighters recover better: {depths:?}");
}
