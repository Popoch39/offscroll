//! The parts of the two fighters that only show in motion: signature mechanics, throws, counters, and long random matches.

use crate::common::{IDLE, Sim, arena, flat, load, press, reach};
use content::Content;
use sim::combat::visible_hitboxes;
use sim::data::{Effect, EventKind, Grip, Mechanic, MoveEvent, Slot, When};
use sim::{Action, Entrant, Event, Events, Input, MatchSetup, NONE, Rules, new_match, step, vec2};

/// A move with a ground version and an air version cuts what its dash crossed, once, and nothing before it.
#[test]
fn a_dash_cuts_only_where_it_passed() {
    let content = load();
    for (a, def) in content.game.fighters.iter().enumerate() {
        for (i, mv) in def.moves.iter().enumerate() {
            let two_versions = |w: When| mv.hitboxes.iter().any(|h| h.when == w);
            if !two_versions(When::Ground) && !two_versions(When::Air) {
                continue;
            }
            for airborne in [false, true] {
                let play = |gap: f32| {
                    let mut sim = Sim::new(&content, arena(&content, a, a, 0.0, gap));
                    if airborne {
                        sim.lift(0, vec2(0.0, 60.0));
                    }
                    sim.start(0, i as u8);
                    let (mut hits, mut cut) = (0, None);
                    for _ in 1..=mv.total {
                        if airborne && !sim.hit() && hits == 0 {
                            sim.lift(1, vec2(gap, sim.state.fighters[0].pos.y));
                        }
                        sim.tick(IDLE, IDLE);
                        hits += u32::from(sim.hit());
                        let me = &sim.state.fighters[0];
                        let shape = visible_hitboxes(&content.game, me).next().map(|(_, c)| c);
                        cut = cut.or(shape.map(|c| (me.pos.x, (c.a.x - c.b.x).abs())));
                    }
                    (hits, cut.expect("an active frame"))
                };
                let (_, (dash, length)) = play(-60.0);
                println!("{} {} airborne {airborne}: dash {dash:.1}, cut {length:.1}", def.name, mv.name);
                assert!(length <= dash + 0.1 && length > dash * 0.8, "dash {dash}, cut {length}");
                assert_eq!(play(dash * 0.5).0, 1, "{} on its path", mv.name);
                assert_eq!(play(-20.0).0, 0, "{} behind its start", mv.name);
            }
        }
    }
}

#[test]
fn a_bell_hit_rings_again() {
    let content = load();
    for (a, def) in content.game.fighters.iter().enumerate() {
        let Mechanic::Echo { projectile } = def.mechanic else { continue };
        let delay = def.projectiles[usize::from(projectile)].delay;
        let slot = Slot::TiltForward as u8;
        assert!(def.moves[usize::from(slot)].hitboxes.iter().all(|h| h.hit.effect == Effect::Toll));
        let (_, gap) = reach(&content, a, a, slot).expect("a reach");
        let mut sim = Sim::new(&content, arena(&content, a, a, 0.0, gap));
        sim.start(0, slot);
        let mut hits = Vec::new();
        for tick in 0..120u16 {
            sim.tick(IDLE, IDLE);
            if sim.hit() {
                hits.push(tick);
            }
        }
        let first = *hits.first().expect("the bell");
        assert!(sim.state.projectiles.iter().all(|p| !p.active), "the echo never fades");
        // Standing in the echo hurts: put the victim back where it was struck.
        let mut sim = Sim::new(&content, arena(&content, a, a, 0.0, gap));
        sim.start(0, slot);
        let (mut freed, mut second) = (first, None);
        for tick in 0..120u16 {
            sim.tick(IDLE, IDLE);
            if tick > first + 1 && sim.hit() {
                second = Some(tick);
                break;
            }
            if sim.state.fighters[1].hitlag > 0 {
                freed = tick + 1;
            }
            if tick > first {
                sim.lift(1, vec2(gap, 0.5));
            }
        }
        let second = second.expect("no echo");
        assert!(freed > first + 1, "a bell hit freezes its victim");
        assert_eq!(second - freed, delay + 1, "the echo came {} frames after the hitlag", second - freed);
    }
}

#[test]
fn four_different_moves_then_a_stamp() {
    let content = load();
    for (a, def) in content.game.fighters.iter().enumerate() {
        let Mechanic::Signature { strokes, .. } = def.mechanic else { continue };
        let slots = [Slot::Jab, Slot::TiltForward, Slot::TiltUp, Slot::TiltDown, Slot::SmashForward];
        assert_eq!(usize::from(strokes) + 1, slots.len());
        let (mut painted, mut by) = (0, NONE);
        for (i, slot) in slots.into_iter().enumerate() {
            // Same victim, moved to a distance at which this move connects.
            let state = (2..=30).find_map(|gap| {
                let mut state = arena(&content, a, a, 0.0, gap as f32);
                (state.fighters[1].strokes, state.fighters[1].strokes_by) = (painted, by);
                let mut sim = Sim::new(&content, state);
                sim.start(0, slot as u8);
                (0..60).any(|_| {
                    sim.tick(IDLE, IDLE);
                    let signed = |e: &Event| matches!(e, Event::Hit { signed: true, .. });
                    assert!(i == 4 || !sim.events.as_slice().iter().any(signed), "{} spends the strokes", slot.name());
                    sim.hit()
                });
                let signed = sim.events.as_slice().iter().any(|e| matches!(e, Event::Hit { signed: true, .. }));
                (sim.hit() && signed == (i == 4)).then_some(sim.state)
            });
            let victim = &state.unwrap_or_else(|| panic!("{} never signs", slot.name())).fighters[1];
            assert_eq!(usize::from(victim.stroke_count()), (i + 1) % 5, "{}", slot.name());
            (painted, by) = (victim.strokes, victim.strokes_by);
        }
    }
}

/// At a ledge the held body hangs over the void, and is never pushed into the side of the stage.
#[test]
fn every_throw_works_at_a_ledge() {
    let content = load();
    let floor = content.game.stages[usize::from(flat(&content))].floors[0];
    for (a, v) in (0..3).flat_map(|a| (0..3).map(move |v| (a, v))) {
        for slot in [Slot::ThrowForward, Slot::ThrowBack, Slot::ThrowUp, Slot::ThrowDown] {
            for at in [floor.x0 + 2.0, floor.x1 - 9.0] {
                let name = format!("{a} {} on {v} from {at}", slot.name());
                let mut sim = Sim::new(&content, arena(&content, a, v, at, 8.0));
                sim.start(0, Slot::Grab as u8);
                let (mut held, mut thrown) = (0, 0);
                for _ in 0..120 {
                    let holding = sim.state.fighters[0].action == Action::GrabHold;
                    let was_held = sim.state.fighters[1].action == Action::Grabbed;
                    sim.tick(if holding { press(slot) } else { IDLE }, IDLE);
                    let victim = &sim.state.fighters[1];
                    thrown += u32::from(was_held && victim.action == Action::Hitstun);
                    held += u32::from(victim.action == Action::Grabbed);
                    let over = victim.pos.x > floor.x0 && victim.pos.x < floor.x1;
                    let buried = victim.action == Action::Grabbed && over && victim.pos.y < floor.y - 8.0;
                    assert!(!buried, "{name}: at {:?}", victim.pos);
                }
                assert!(held > 0 && thrown == 1, "{name}: held {held} ticks, thrown {thrown} times");
                assert_ne!(sim.state.fighters[1].action, Action::Grabbed, "{name}");
                assert_eq!((sim.state.fighters[0].partner, sim.state.fighters[1].partner), (NONE, NONE), "{name}");
            }
        }
    }
}

#[test]
fn every_throw_launches_the_held_fighter_once() {
    let content = load();
    let fighters = content.game.fighters.len();
    for a in 0..fighters {
        for v in 0..fighters {
            for slot in [Slot::ThrowForward, Slot::ThrowBack, Slot::ThrowUp, Slot::ThrowDown] {
                let name =
                    format!("{} {} on {}", content.game.fighters[a].name, slot.name(), content.game.fighters[v].name);
                let mut sim = Sim::new(&content, arena(&content, a, v, 0.0, 8.0));
                sim.start(0, Slot::Grab as u8);
                let (mut caught, mut hits, mut held, mut above) = (false, 0, None, None);
                for _ in 0..200 {
                    let holding = sim.state.fighters[0].action == Action::GrabHold;
                    sim.tick(if holding { press(slot) } else { IDLE }, IDLE);
                    caught |= sim.events.as_slice().iter().any(|e| matches!(e, Event::Grabbed { attacker: 0, .. }));
                    hits += sim.events.as_slice().iter().filter(|e| matches!(e, Event::Hit { victim: 1, .. })).count();
                    let [thrower, victim, ..] = &sim.state.fighters;
                    if victim.action == Action::Grabbed {
                        let height = content.game.fighters[v].attributes.height;
                        let middle = if victim.grip == Grip::Carried { height * 0.5 } else { 0.0 };
                        let at = victim.pos + vec2(0.0, middle) - thrower.pos;
                        // Held means close, even tossed up: the body never leaves the reach of the next blow.
                        assert!(at.length() < 48.0, "{name}: held {at:?} away on frame {}", thrower.frame);
                        let bottom = |c: sim::math::Capsule| c.a.y.min(c.b.y) - c.r;
                        let lowest = sim::combat::hurtboxes(&content.game, victim).map(bottom).fold(f32::MAX, f32::min);
                        assert!(lowest > -1.5, "{name}: {lowest} into the floor on frame {}", thrower.frame);
                        // The picture halfway to the slam still shows the carried body, on its way down.
                        let now = (victim.grip, lowest, victim.pos.y);
                        if let Some((Grip::Carried, last, from)) = above.replace(now)
                            && victim.grip == Grip::Crushed
                        {
                            let halfway = last + (victim.pos.y - from) * 0.5;
                            assert!(halfway > -1.5, "{name}: {halfway} into the floor before frame {}", thrower.frame);
                        }
                        // The feet are no longer the held point when the grip changes.
                        if let Some((grip, last)) = held.replace((victim.grip, at))
                            && grip == victim.grip
                        {
                            let step = (at - last).length();
                            assert!(step < 14.0, "{name}: moves {step} on frame {}", thrower.frame);
                        }
                    }
                }
                assert!(caught, "{name}: no grab");
                // The blows, then the release. A bell that throws also rings.
                let hitboxes = &content.game.fighters[a].moves[slot as usize].hitboxes;
                let rings = usize::from(hitboxes[0].hit.effect == Effect::Toll);
                assert!((hitboxes.len()..=hitboxes.len() + rings).contains(&hits), "{name}: {hits} hits");
                let damage: f32 = hitboxes.iter().map(|h| h.hit.damage).sum();
                let percent = sim.state.fighters[1].percent;
                assert!(percent >= damage && percent < damage * 1.5, "{name}: {percent}% for {damage}");
            }
        }
    }
}

#[test]
fn counters_answer_a_hit() {
    let content = load();
    for (a, def) in content.game.fighters.iter().enumerate() {
        for (i, mv) in def.moves.iter().enumerate() {
            let counter = mv.events.iter().find_map(|e| match e.kind {
                EventKind::Counter { next, .. } => Some((e.frame, next)),
                _ => None,
            });
            let Some((from, next)) = counter else { continue };
            // The victim swings into it: any forward tilt that is active once the counter is up.
            let slot = Slot::TiltForward as usize;
            let active = content.game.fighters[a].moves[slot].hitboxes[0].frames.0;
            let (_, gap) = reach(&content, a, a, slot as u8).expect("a reach");
            let mut sim = Sim::new(&content, arena(&content, a, a, 0.0, gap * 0.8));
            sim.state.fighters[1].facing = -1.0;
            let lead = i32::from(from) + 3 - i32::from(active);
            let (mut countered, mut answered) = (false, false);
            for tick in 0..90 {
                if tick == (-lead).max(0) {
                    sim.start(0, i as u8);
                }
                if tick == lead.max(0) {
                    sim.start(1, slot as u8);
                }
                sim.tick(IDLE, IDLE);
                countered |= sim.events.as_slice().iter().any(|e| matches!(e, Event::Countered { fighter: 0, .. }));
                answered |= countered && sim.hit();
                if countered && !answered {
                    assert_eq!(sim.state.fighters[0].percent, 0.0);
                }
            }
            assert!(countered, "{} {} never triggers", def.name, mv.name);
            assert!(
                answered,
                "{} {} misses the attacker with {}",
                def.name,
                mv.name,
                def.moves[usize::from(next)].name
            );
        }
    }
}

/// Buttons mashed by a player with no plan. Holds each input for a few frames so that every move comes out.
struct Monkey {
    seed: u64,
    held: Input,
    left: u32,
}

impl Monkey {
    fn next(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 32) as u32
    }

    fn input(&mut self) -> Input {
        if self.left == 0 {
            self.left = 1 + self.next() % 12;
            let stick = vec2((self.next() % 3) as f32 - 1.0, (self.next() % 3) as f32 - 1.0);
            let strength = [0.5, 1.0][(self.next() % 2) as usize];
            let buttons = if self.next().is_multiple_of(3) { 0 } else { 1 << (self.next() % 7) };
            self.held = Input::new(stick * strength, buttons);
        }
        self.left -= 1;
        self.held
    }
}

fn brawl(content: &Content, stage: u8, seed: u64) -> (u64, u32) {
    let entrant = |i: usize| Some(Entrant { fighter: (i % content.game.fighters.len()) as u8, ..Entrant::default() });
    let rules = Rules { stocks: 99, final_smash: true, ..Rules::default() };
    let setup = MatchSetup { stage, rules, entrants: [entrant(0), entrant(1), entrant(2), entrant(3)], seed };
    let mut state = new_match(&content.game, &setup);
    let mut events = Events::default();
    let mut monkeys = [1, 2, 3, 4].map(|i| Monkey { seed: seed * 4 + i, held: IDLE, left: 0 });
    let mut hits = 0;
    for tick in 0..7200 {
        let inputs = [0, 1, 2, 3].map(|i| {
            let input = monkeys[i].input();
            let x = state.fighters[i].pos.x;
            // Near the edge it at least wants to live, or the match is a series of falls.
            if x.abs() < 55.0 { input } else { Input::new(vec2(-x.signum(), 1.0), input.buttons) }
        });
        // Going back and playing the same frames again must land on the same state.
        if tick % 97 == 0 {
            let mut again = state;
            step(&content.game, &mut again, &inputs, &mut events);
            step(&content.game, &mut state, &inputs, &mut events);
            assert_eq!(again.hash(), state.hash(), "tick {tick}");
        } else {
            step(&content.game, &mut state, &inputs, &mut events);
        }
        hits += events.as_slice().iter().filter(|e| matches!(e, Event::Hit { .. })).count() as u32;
        for f in &state.fighters {
            assert!(f.pos.x.is_finite() && f.pos.y.is_finite() && f.percent.is_finite(), "tick {tick}: {f:?}");
            let bounds = content.game.stages[usize::from(stage)].blast;
            let near =
                f.pos.x.abs() < bounds.right * 2.0 && f.pos.y > bounds.bottom * 2.0 && f.pos.y < bounds.top * 3.0;
            assert!(near || !f.is_present(), "tick {tick}: lost at {:?} in {:?}", f.pos, f.action);
            let def = &content.game.fighters[usize::from(f.def)];
            assert!(f.mv == NONE || usize::from(f.mv) < def.moves.len());
        }
    }
    (state.hash(), hits)
}

#[test]
fn two_minutes_of_random_play_stay_sound_and_repeat_exactly() {
    let content = load();
    let mut total = 0;
    for stage in 0..content.game.stages.len() as u8 {
        for seed in 1..=4 {
            let first = brawl(&content, stage, seed);
            assert_eq!(first, brawl(&content, stage, seed));
            println!("stage {stage}, seed {seed}: {} hits", first.1);
            total += first.1;
        }
    }
    assert!(total > 300, "only {total} hits, too few to prove anything");
}

/// The underside of a stage carries a recovery outward, up to the ledge, instead of ending it.
#[test]
fn a_recovery_under_the_stage_slides_to_the_ledge() {
    let content = load();
    let stage = flat(&content);
    let corner = content.game.stages[usize::from(stage)].ledges[0].corner;
    let mut failed = Vec::new();
    for (i, def) in content.game.fighters.iter().enumerate() {
        for side in [-1.0, 1.0] {
            // Holding outward helps: from deeper under the stage, the rise runs out without it.
            // Held before it leaves, the stick would aim a recovery that turns this far straight out, past the ledge.
            let aims = |e: &&MoveEvent| matches!(e.kind, EventKind::Aim { spread, .. } if spread > 20.0);
            let held_from = def.moves[Slot::SpecialUp as usize].events.iter().find(aims).map_or(0, |e| e.frame);
            for (under, lean) in [(4.0, 0.0), (4.0, 1.0), (10.0, 0.0), (10.0, 1.0), (20.0, 1.0)] {
                let mut sim = Sim::new(&content, arena(&content, i, i, 0.0, 20.0));
                sim.lift(0, vec2(side * (corner.x.abs() - under), -45.0));
                sim.state.fighters[0].facing = -side;
                sim.start(0, Slot::SpecialUp as u8);
                let caught = (0..60).any(|_| {
                    let held = sim.state.fighters[0].frame >= held_from;
                    sim.tick(if held { Input::new(vec2(side * lean, 0.0), 0) } else { IDLE }, IDLE);
                    sim.state.fighters[0].action == Action::LedgeSnap
                });
                if !caught {
                    failed.push(format!("{} from {under} under side {side}, stick {lean}", def.name));
                }
            }
        }
    }
    assert!(failed.is_empty(), "no ledge for {failed:#?}");
}

/// Whoever is caught in a rise stays in it when the underside turns it into a slide.
#[test]
fn a_slide_under_the_stage_keeps_its_victim_to_the_last_hit() {
    let content = load();
    let stage = flat(&content);
    let corner = content.game.stages[usize::from(stage)].ledges[0].corner;
    let slot = Slot::SpecialUp as u8;
    for (i, def) in content.game.fighters.iter().enumerate() {
        let hitboxes = &def.moves[usize::from(slot)].hitboxes;
        if !hitboxes.iter().any(|h| (363..=368).contains(&h.hit.angle)) {
            continue;
        }
        let last = hitboxes.iter().map(|h| h.frames.0).max().expect("a hitbox");
        for side in [-1.0, 1.0] {
            for under in [35.0, 20.0] {
                for (ahead, above) in [(0.0, 0.0), (2.25, 1.5), (2.25, -1.5)] {
                    let mut sim = Sim::new(&content, arena(&content, i, i, 0.0, 20.0));
                    let x = side * (corner.x.abs() - under);
                    sim.lift(0, vec2(x, -45.0));
                    sim.lift(1, vec2(x + ahead * side, -45.0 + above));
                    sim.state.fighters[0].facing = side;
                    sim.start(0, slot);
                    let mut hits = Vec::new();
                    for _ in 0..90 {
                        sim.tick(IDLE, IDLE);
                        if sim.hit() {
                            hits.push(sim.state.fighters[0].frame);
                        }
                    }
                    // Any frame of the last hitbox will do: the body can slip back into it a frame or two late.
                    assert!(
                        hits.last() >= Some(&last),
                        "{} from {under} under, side {side}, victim {ahead} {above}: {hits:?}",
                        def.name
                    );
                }
            }
        }
    }
}

/// Sliding turns the rise outward. It adds no height, treats both sides alike, and is only for recoveries on a slope.
#[test]
fn a_slide_under_the_stage_is_fair() {
    let content = load();
    let play = |fighter: usize, slot: Slot, x: f32, y: f32, facing: f32| {
        // The other fighter stands out of reach, at the same distance from both sides.
        let away = if x == 0.0 { 60.0 } else { 0.0 };
        let mut sim = Sim::new(&content, arena(&content, fighter, fighter, 0.0, away));
        sim.lift(0, vec2(x, y));
        sim.state.fighters[0].facing = facing;
        sim.start(0, slot as u8);
        if slot != Slot::SpecialUp {
            sim.state.fighters[0].vel.y = 3.0;
        }
        let mut path = Vec::new();
        for _ in 0..60 {
            sim.tick(IDLE, IDLE);
            if sim.state.fighters[0].action == Action::LedgeSnap {
                break;
            }
            path.push((sim.state.fighters[0].pos, sim.state.fighters[0].vel));
        }
        path
    };
    for (i, def) in content.game.fighters.iter().enumerate() {
        for x in [30.0, 50.0, 60.0, 70.0, 76.0] {
            let (left, right) = (play(i, Slot::SpecialUp, -x, -45.0, 1.0), play(i, Slot::SpecialUp, x, -45.0, -1.0));
            assert_eq!(left.len(), right.len(), "{} from {x}", def.name);
            for (a, b) in left.iter().zip(&right) {
                assert!((a.0 - b.0.faced(-1.0)).length() < 1e-3, "{} from {x}: {a:?} and {b:?}", def.name);
            }
            let free = play(i, Slot::SpecialUp, -120.0, -45.0, 1.0);
            for (slid, free) in left.iter().zip(&free) {
                assert!(slid.0.y <= free.0.y + 1e-3, "{} from {x} gains height: {slid:?} for {free:?}", def.name);
                assert!(slid.1.length() <= free.1.length() + 1e-3, "{} from {x} gains speed", def.name);
            }
        }
        let head = -17.0 - def.attributes.height;
        let stopped = |path: &[(sim::Vec2, sim::Vec2)]| {
            let touch = path.iter().position(|(_, v)| v.y > 1.0).expect("a rise");
            let still = path[touch..].iter().filter(|(_, v)| v.y > 0.0).count();
            assert!(still < 6, "{} keeps rising for {still} frames", def.name);
        };
        stopped(&play(i, Slot::SpecialUp, 0.0, head - 5.0, 1.0));
        let aerial = play(i, Slot::AirNeutral, -40.0, head - 5.0, 1.0);
        stopped(&aerial);
        assert!(aerial.iter().all(|(at, _)| (at.x + 40.0).abs() < 2.0), "{} slides with an aerial", def.name);
    }
}
