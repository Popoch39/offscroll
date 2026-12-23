//! Ghanta's specials: what each of them is for, and what beats it.

use crate::common::{IDLE, Sim, arena, load, press};
use content::Content;
use sim::data::{EventKind, Grip, MoveEvent, MoveKind, Slot};
use sim::input::button;
use sim::{Action, Event, Input, NONE, vec2};

fn ghanta(content: &Content) -> usize {
    content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster")
}

fn move_named(content: &Content, name: &str) -> usize {
    content.game.fighters[ghanta(content)].moves.iter().position(|m| m.name == name).expect("a move of hers")
}

/// First and last active frames of a move, or the blows and the release of a throw, and its total.
fn frames(content: &Content, id: usize) -> (Vec<u16>, u16) {
    let mv = &content.game.fighters[ghanta(content)].moves[id];
    let acts = |e: &&MoveEvent| matches!(e.kind, EventKind::Blow(_) | EventKind::Release);
    let frames = if mv.kind == MoveKind::Throw {
        mv.events.iter().filter(acts).map(|e| e.frame).collect()
    } else {
        mv.hitboxes.iter().flat_map(|h| [h.frames.0, h.frames.1]).collect()
    };
    (frames, mv.total)
}

#[test]
fn the_hook_and_its_endings_keep_their_frames() {
    let content = load();
    assert_eq!(frames(&content, Slot::SpecialSide as usize), (vec![15, 24], 58));
    for (name, acts, total) in [
        ("Dead Reckoning", [26, 27], 54),
        ("Drop Anchor", [28, 30], 50),
        ("Man Overboard", [34, 36], 58),
        ("High Tide", [9, 34], 60),
    ] {
        assert_eq!(frames(&content, move_named(&content, name)), (acts.to_vec(), total), "{name}");
    }
    // As she plays it, from the press to the tick on which she can act again.
    let mut sim = Sim::new(&content, arena(&content, ghanta(&content), 0, -30.0, 90.0));
    sim.tick(press(Slot::SpecialSide), IDLE);
    let mut busy = 1;
    while sim.state.fighters[0].action == Action::Move {
        sim.tick(IDLE, IDLE);
        busy += 1;
    }
    assert_eq!(busy, 59);
}

fn grabbed(sim: &Sim) -> bool {
    sim.events.as_slice().iter().any(|e| matches!(e, Event::Grabbed { attacker: 0, victim: 1, .. }))
}

/// Active frames of each hitbox, first and last, then the total.
#[test]
fn ground_attacks_keep_their_frame_data() {
    type Row = (Slot, &'static [(u16, u16)], u16);
    const ROWS: [Row; 8] = [
        (Slot::Jab, &[(5, 6)], 23),
        (Slot::DashAttack, &[(11, 14), (15, 20)], 40),
        (Slot::TiltForward, &[(10, 12)], 36),
        (Slot::TiltUp, &[(7, 11)], 30),
        (Slot::TiltDown, &[(7, 9), (8, 9)], 25),
        (Slot::SmashForward, &[(20, 23), (20, 23)], 61),
        (Slot::SmashUp, &[(10, 14), (10, 14)], 47),
        (Slot::SmashDown, &[(11, 13), (12, 14)], 49),
    ];
    let content = load();
    let moves = &content.game.fighters[ghanta(&content)].moves;
    for (slot, frames, total) in ROWS {
        let mv = &moves[slot as usize];
        let active: Vec<_> = mv.hitboxes.iter().map(|h| h.frames).collect();
        assert_eq!((active.as_slice(), mv.total), (frames, total), "{}", mv.name);
    }
    let throw = &moves[Slot::ThrowDown as usize];
    let acts = throw.events.iter().filter(|e| matches!(e.kind, EventKind::Blow(_) | EventKind::Release));
    assert_eq!((acts.map(|e| e.frame).collect::<Vec<_>>(), throw.total), (vec![20, 36, 38], 52), "{}", throw.name);
}

/// Nobody is safe behind her: the bell lands in front, the floor shakes behind, and both send away from her.
#[test]
fn down_smash_hits_on_both_sides() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        for gap in [-12.0, -10.0, -8.0, 8.0, 10.0, 12.0, 14.0] {
            let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, gap));
            sim.start(0, Slot::SmashDown as u8);
            let hit = (0..20).any(|_| {
                sim.tick(IDLE, IDLE);
                sim.hit()
            });
            assert!(hit, "victim {victim} at {gap} is missed");
            (0..40).for_each(|_| sim.tick(IDLE, IDLE));
            let sent = sim.state.fighters[1].pos.x - gap;
            assert!(sent * gap > 0.0, "victim {victim} at {gap} is sent by {sent}");
        }
    }
}

/// Held, a smash waits before its blow for as long as the button is, then hits harder.
#[test]
fn smashes_charge_before_they_hit() {
    let content = load();
    let me = ghanta(&content);
    for (slot, gap) in [(Slot::SmashForward, 12.0), (Slot::SmashUp, 4.0), (Slot::SmashDown, 10.0)] {
        let blow = |held: u32| {
            let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, gap));
            sim.start(0, slot as u8);
            let hold = Input::new(vec2(0.0, 0.0), button::ATTACK);
            let mut charged = 0;
            for tick in 1..120 {
                sim.tick(if charged < held { hold } else { IDLE }, IDLE);
                charged += u32::from(sim.state.fighters[0].charging);
                if sim.hit() {
                    return (tick, sim.state.fighters[1].percent);
                }
            }
            panic!("{} held for {held} frames never hits", slot.name());
        };
        let ((soon, light), (late, heavy)) = (blow(0), blow(40));
        println!("{}: {light}% on tick {soon}, {heavy}% on tick {late}", slot.name());
        assert!((soon + 39..=soon + 41).contains(&late), "{}: tick {late} after {soon}", slot.name());
        assert!(heavy > light * 1.2, "{}: {heavy}% after {light}%", slot.name());
    }
}

/// Blocked, her two quick tilts leave her open for less time than the 12 and 16 frames they used to.
#[test]
fn down_tilt_and_up_tilt_are_safer_on_shield() {
    let content = load();
    let me = ghanta(&content);
    let shield = Input::new(vec2(0.0, 0.0), button::SHIELD);
    for victim in 0..content.game.fighters.len() {
        for (slot, before) in [(Slot::TiltDown, 12), (Slot::TiltUp, 16)] {
            let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, 7.0));
            (0..10).for_each(|_| sim.tick(IDLE, shield));
            sim.start(0, slot as u8);
            let (mut blocked, mut open) = (false, 0);
            while sim.state.fighters[0].action == Action::Move {
                sim.tick(IDLE, shield);
                let stunned = sim.state.fighters[1].action == Action::ShieldStun;
                blocked |= stunned;
                open += u32::from(blocked && !stunned);
            }
            println!("{} on {victim}: open for {open} frames", slot.name());
            assert!(blocked, "{} on {victim} is not blocked", slot.name());
            assert!(open < before, "{} on {victim}: open for {open} frames", slot.name());
        }
    }
}

/// From arm's length to the end of the rope, on a body or on a shield, and always with the same end.
#[test]
fn side_special_reels_in_from_anywhere_and_through_shields() {
    let content = load();
    let me = ghanta(&content);
    let shield = Input::new(vec2(0.0, 0.0), button::SHIELD);
    for victim in 0..content.game.fighters.len() {
        for guard in [IDLE, shield] {
            for gap in [6.0, 10.5, 15.0, 22.5, 30.0, 39.0] {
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

/// From either side, and even once she has walked past her victim. A shield slides the same way.
#[test]
fn an_echo_draws_in_from_both_sides() {
    let content = load();
    let me = ghanta(&content);
    let shield = Input::new(vec2(0.0, 0.0), button::SHIELD);
    for victim in 0..content.game.fighters.len() {
        for guard in [IDLE, shield] {
            for owner in [-20.0, 20.0] {
                let case = format!("victim {victim}, shield {}, her at {owner}", guard == shield);
                let mut sim = Sim::new(&content, arena(&content, me, victim, -16.0, 16.0));
                sim.start(0, Slot::TiltForward as u8);
                while !sim.hit() {
                    sim.tick(IDLE, IDLE);
                }
                while sim.state.fighters[1].hitlag > 0 {
                    sim.tick(IDLE, IDLE);
                }
                // Back where it was struck, with her on the chosen side.
                let mut placed = arena(&content, me, victim, owner, -owner);
                placed.projectiles = sim.state.projectiles;
                placed.fighters[1].facing = -1.0;
                sim.state = placed;
                let (mut struck, mut farthest) = (false, 0.0f32);
                for _ in 0..60 {
                    sim.tick(IDLE, guard);
                    struck |= sim.hit()
                        || sim.events.as_slice().iter().any(|e| matches!(e, Event::Shielded { victim: 1, .. }));
                    farthest = farthest.max(sim.state.fighters[1].pos.x * owner.signum());
                }
                println!("{case}: {farthest:.1} closer");
                assert!(struck, "{case}: no echo");
                assert!(farthest > if guard == shield { 0.5 } else { 5.0 }, "{case}: only {farthest} closer");
            }
        }
    }
}

/// The stick, held before the catch or pushed once the victim is in hand, chooses the throw. By default, a slam on the
/// ground, and a forward throw in the air.
#[test]
fn side_special_throws_where_the_stick_points() {
    let content = load();
    let me = ghanta(&content);
    let [pull, slam, back, up] =
        ["Dead Reckoning", "Drop Anchor", "Man Overboard", "High Tide"].map(|name| move_named(&content, name));
    let height_of = |victim: usize| content.game.fighters[victim].attributes.height;
    let throws = [
        (IDLE, slam, vec2(1.0, 1.0)),
        (press(Slot::ThrowForward), slam, vec2(1.0, 1.0)),
        (press(Slot::ThrowBack), back, vec2(-1.0, 1.0)),
        (press(Slot::ThrowUp), up, vec2(0.0, 1.0)),
        (press(Slot::ThrowDown), Slot::ThrowDown as usize, vec2(1.0, 1.0)),
    ];
    for victim in 0..content.game.fighters.len() {
        for (aim, thrown_by, way) in throws {
            for (gap, height) in [(6.0, 0.0), (15.0, 0.0), (39.0, 0.0), (26.0, 60.0)] {
                let thrown_by = if thrown_by == slam && height > 0.0 { pull } else { thrown_by };
                for (facing, late) in [(1.0, false), (1.0, true), (-1.0, false), (-1.0, true)] {
                    let stick = aim.stick;
                    let case = format!("victim {victim} at {gap}, {height} up, stick {stick:?}, {facing}, {late}");
                    let turned = |i: Input| Input { stick: [i.stick[0] * facing as i8, i.stick[1]], ..i };
                    let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, gap * facing));
                    sim.state.fighters[0].facing = facing;
                    if height > 0.0 {
                        sim.lift(0, vec2(0.0, height));
                        sim.lift(1, vec2(gap * facing, height));
                    }
                    sim.tick(turned(press(Slot::SpecialSide)), IDLE);
                    let (mut last, mut launched) = (None, None);
                    for tick in 0..130 {
                        let f = &sim.state.fighters[0];
                        let ready =
                            if late { [pull, slam].contains(&usize::from(f.mv)) && f.frame >= 20 } else { tick > 12 };
                        let held = sim.state.fighters[1].action == Action::Grabbed;
                        sim.tick(if ready && launched.is_none() { turned(aim) } else { IDLE }, IDLE);
                        let [holder, body, ..] = &sim.state.fighters;
                        if body.action == Action::Grabbed {
                            let bottom = |c: sim::math::Capsule| c.a.y.min(c.b.y) - c.r;
                            let lowest =
                                sim::combat::hurtboxes(&content.game, body).map(bottom).fold(f32::MAX, f32::min);
                            assert!(lowest > -1.5, "{case}: {lowest} into the floor on frame {}", holder.frame);
                            let middle = if body.grip == Grip::Carried { height_of(victim) * 0.5 } else { 0.0 };
                            let at = body.pos + vec2(0.0, middle) - holder.pos;
                            // The feet are no longer the held point when the grip changes.
                            if let Some((grip, from)) = last.replace((body.grip, at))
                                && grip == body.grip
                            {
                                let step = (at - from).length();
                                assert!(step < 14.0, "{case}: moves {step} on frame {} of {}", holder.frame, holder.mv);
                            }
                        } else if held && launched.is_none() {
                            launched = Some((usize::from(holder.mv), body.launch));
                            assert_eq!(usize::from(holder.attack), Slot::SpecialSide as usize, "{case}");
                        }
                    }
                    let (mv, launch) = launched.unwrap_or_else(|| panic!("{case}: never let go"));
                    assert_eq!(mv, thrown_by, "{case}");
                    let along = launch.x * facing;
                    let sideways = if way.x == 0.0 { along.abs() < 0.1 } else { along * way.x > 0.0 };
                    assert!(sideways && launch.y > 0.0, "{case}: launched {launch:?}");
                    assert_eq!((sim.state.fighters[0].partner, sim.state.fighters[1].partner), (NONE, NONE), "{case}");
                }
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

/// Whoever jumps over the bell toward her lands a blow before she can act again.
#[test]
fn a_missed_hook_is_punished_out_of_a_jump() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        for gap in [20.0, 30.0, 40.0] {
            let punishes = |(jump, wait): (u32, u32)| {
                let mut state = arena(&content, me, victim, -30.0, gap);
                state.fighters[1].facing = -1.0;
                let mut sim = Sim::new(&content, state);
                sim.tick(press(Slot::SpecialSide), IDLE);
                for tick in 1.. {
                    let [her, me, ..] = &sim.state.fighters;
                    // Over to her, no further, then down.
                    let apart = her.pos.x - me.pos.x;
                    let drift = if apart.abs() > 6.0 { apart.signum() } else { 0.0 };
                    let fall = if me.vel.y < 0.0 { -1.0 } else { 0.0 };
                    let buttons = match tick {
                        t if t >= jump + wait => button::ATTACK,
                        t if t >= jump => button::JUMP,
                        _ => 0,
                    };
                    let stick = if tick < jump { vec2(0.0, 0.0) } else { vec2(drift, fall) };
                    sim.tick(IDLE, Input::new(stick, buttons));
                    let struck = |e: &Event| matches!(e, Event::Hit { attacker: 1, victim: 0, .. });
                    if grabbed(&sim) || sim.state.fighters[0].action != Action::Move {
                        return sim.events.as_slice().iter().any(struck);
                    }
                }
                false
            };
            let found = (2..=14).flat_map(|jump| (6..40).map(move |wait| (jump, wait))).find(|&p| punishes(p));
            println!("victim {victim} at {gap}: jump and attack {found:?}");
            assert!(found.is_some(), "victim {victim} at {gap} cannot punish");
        }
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
        for gap in [4.5, 7.5, 10.5, 13.5] {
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
