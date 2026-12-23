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
        ("Drop Anchor", [28, 30], 53),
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
type Row = (Slot, &'static [(u16, u16)], u16);

fn check_frames(content: &Content, rows: &[Row]) {
    for &(slot, frames, total) in rows {
        let mv = &content.game.fighters[ghanta(content)].moves[slot as usize];
        let active: Vec<_> = mv.hitboxes.iter().map(|h| h.frames).collect();
        assert_eq!((active.as_slice(), mv.total), (frames, total), "{}", mv.name);
    }
}

#[test]
fn attacks_keep_their_frame_data() {
    const ROWS: [Row; 10] = [
        (Slot::Jab, &[(5, 6)], 23),
        (Slot::DashAttack, &[(11, 14), (15, 20)], 40),
        (Slot::TiltForward, &[(10, 12)], 36),
        (Slot::TiltUp, &[(7, 11)], 30),
        (Slot::TiltDown, &[(7, 9), (8, 9)], 25),
        (Slot::SmashForward, &[(20, 23), (20, 23)], 61),
        (Slot::SmashUp, &[(10, 14), (10, 14)], 47),
        (Slot::SmashDown, &[(11, 13), (12, 14)], 49),
        (Slot::SpecialNeutral, &[(13, 16)], 47),
        (Slot::SpecialDown, &[(9, 26), (9, 26), (31, 34), (31, 33)], 64),
    ];
    let content = load();
    check_frames(&content, &ROWS);
    let throw = &content.game.fighters[ghanta(&content)].moves[Slot::ThrowDown as usize];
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

/// Whoever jumps over the bell toward her lands a blow before she can act again, cast straight or down from the air.
#[test]
fn a_missed_hook_is_punished_out_of_a_jump() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        for (height, gap) in [0.0, 16.0, 22.0, 28.0].into_iter().flat_map(|h| [20.0, 30.0, 40.0].map(|gap| (h, gap))) {
            let punishes = |(near, jump, wait): (f32, u32, u32)| {
                let mut state = arena(&content, me, victim, -30.0, gap);
                state.fighters[1].facing = -1.0;
                let mut sim = Sim::new(&content, state);
                if height > 0.0 {
                    sim.lift(0, vec2(-30.0, height));
                }
                let aim = if height > 0.0 { DIAGONAL } else { press(Slot::SpecialSide) };
                sim.tick(Input { buttons: button::SPECIAL, ..aim }, IDLE);
                for tick in 1.. {
                    let [her, me, ..] = &sim.state.fighters;
                    // Over to her, no further than asked, then down.
                    let apart = her.pos.x - me.pos.x;
                    let drift = if apart.abs() > near { apart.signum() } else { 0.0 };
                    let fall = if me.vel.y < 0.0 { -1.0 } else { 0.0 };
                    let buttons = match tick {
                        t if t >= jump + wait => button::ATTACK,
                        t if t >= jump => button::JUMP,
                        _ => 0,
                    };
                    let stick = if tick < jump { vec2(0.0, 0.0) } else { vec2(drift, fall) };
                    sim.tick(IDLE, Input::new(stick, buttons));
                    let struck = |e: &Event| matches!(e, Event::Hit { attacker: 1, victim: 0, .. });
                    if grabbed(&sim) || !matches!(sim.state.fighters[0].action, Action::Move | Action::Land) {
                        return sim.events.as_slice().iter().any(struck);
                    }
                }
                false
            };
            // Straight, she stays where she was. Down from the air, she lands, crouched under a blow that comes right over
            // her: it takes one from the side.
            let spots: &[f32] = if height > 0.0 { &[6.0, 12.0, 18.0] } else { &[6.0] };
            let plans = spots
                .iter()
                .flat_map(|&near| (2..=14).flat_map(move |jump| (6..40).map(move |wait| (near, jump, wait))));
            let found = plans.into_iter().find(|&p| punishes(p));
            println!("victim {victim} at {gap}, cast from {height}: jump and attack {found:?}");
            assert!(found.is_some(), "victim {victim} at {gap}, cast from {height}, cannot punish");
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

/// Forward and down, for a fighter facing right.
const DIAGONAL: Input = Input { stick: [90, -90], ..IDLE };

fn mirrored(i: Input, facing: f32) -> Input {
    Input { stick: [i.stick[0] * facing as i8, i.stick[1]], ..i }
}

/// Her above the floor, about to cast at a victim that stands `gap` away on the side she faces.
fn overhead(content: &Content, victim: usize, height: f32, gap: f32, facing: f32) -> Sim<'_> {
    let mut sim = Sim::new(content, arena(content, ghanta(content), victim, 0.0, gap * facing));
    sim.lift(0, vec2(0.0, height));
    sim.state.fighters[0].facing = facing;
    sim
}

#[test]
fn the_aimed_hook_keeps_the_frames_of_the_straight_one() {
    let content = load();
    assert_eq!(frames(&content, move_named(&content, "Sounding Line")), (vec![15, 24], 58));
    assert_eq!(frames(&content, move_named(&content, "Deep Haul")), (vec![26, 27], 54));
    let landing = |name| content.game.fighters[ghanta(&content)].moves[move_named(&content, name)].landing_lag;
    assert_eq!(landing("Sounding Line"), 30);
}

/// Aimed by the press, or by a stick that gets there before the bell leaves. Never on the ground.
#[test]
fn the_hook_goes_down_only_in_the_air_and_with_the_stick() {
    let content = load();
    let aimed = move_named(&content, "Sounding Line");
    let straight = Slot::SpecialSide as usize;
    let cast = |height: f32, from: u32, stick: Input| {
        let mut sim = overhead(&content, 0, height, 70.0, 1.0);
        if height == 0.0 {
            sim.state = arena(&content, ghanta(&content), 0, 0.0, 70.0);
        }
        let press = press(Slot::SpecialSide);
        sim.tick(if from == 1 { Input { buttons: press.buttons, ..stick } } else { press }, IDLE);
        for frame in 2..=14 {
            // Let go after two frames: an aimed hook stays aimed.
            sim.tick(if (from..from + 2).contains(&frame) { stick } else { IDLE }, IDLE);
        }
        let f = &sim.state.fighters[0];
        assert_eq!((f.frame, f.attack), (14, Slot::SpecialSide as u8), "from {height}, aimed on frame {from}");
        usize::from(f.mv)
    };
    let shallow = Input { stick: [110, -30], ..IDLE };
    let steep = Input { stick: [30, -110], ..IDLE };
    let up = Input { stick: [90, 90], ..IDLE };
    for (height, from, stick, expected) in [
        (60.0, 1, DIAGONAL, aimed),
        (60.0, 6, DIAGONAL, aimed),
        (60.0, 12, DIAGONAL, aimed),
        (60.0, 13, DIAGONAL, straight),
        (60.0, 6, IDLE, straight),
        (60.0, 6, shallow, straight),
        (60.0, 6, steep, straight),
        (60.0, 6, up, straight),
        (0.0, 1, DIAGONAL, straight),
        (0.0, 6, DIAGONAL, straight),
        // Lands during the wind-up.
        (4.0, 1, DIAGONAL, straight),
    ] {
        assert_eq!(cast(height, from, stick), expected, "from {height}, {:?} on frame {from}", stick.stick);
    }
}

/// Of every size, on either side, near or far, and all the way up without a jump. The stick still chooses the ending.
#[test]
fn the_aimed_hook_reels_in_from_the_floor() {
    let content = load();
    let [aimed, haul, back, up] =
        ["Sounding Line", "Deep Haul", "Man Overboard", "High Tide"].map(|name| move_named(&content, name));
    let endings = [
        (IDLE, haul, 1.0),
        (press(Slot::ThrowForward), haul, 1.0),
        // Still held where it aimed.
        (DIAGONAL, haul, 1.0),
        (Input { stick: [85, -90], ..IDLE }, haul, 1.0),
        (press(Slot::ThrowBack), back, -1.0),
        (press(Slot::ThrowUp), up, 0.0),
        (press(Slot::ThrowDown), Slot::ThrowDown as usize, 1.0),
    ];
    for victim in 0..content.game.fighters.len() {
        let middle = content.game.fighters[victim].attributes.height * 0.5;
        let (mut worst_catch, mut worst_step) = (0.0f32, 0.0f32);
        for (height, gap) in [
            (16.0, 8.0),
            (16.0, 14.0),
            (12.0, 8.0),
            (12.0, 12.0),
            (24.0, 12.0),
            (24.0, 20.0),
            (32.0, 20.0),
            (32.0, 26.0),
        ] {
            for (stick, ending, way) in endings {
                for facing in [1.0, -1.0] {
                    let case = format!("victim {victim}, {height} up, {gap} away, {:?}, {facing}", stick.stick);
                    let mut sim = overhead(&content, victim, height, gap, facing);
                    let center = |sim: &Sim| {
                        let f = &sim.state.fighters[1];
                        f.pos + vec2(0.0, if f.grip == Grip::Carried || f.pos.y == 0.0 { middle } else { 0.0 })
                    };
                    sim.tick(mirrored(Input { buttons: button::SPECIAL, ..DIAGONAL }, facing), IDLE);
                    let (mut last, mut caught, mut launched) = (center(&sim), false, None);
                    for _ in 0..130 {
                        let holds = |sim: &Sim| sim.state.fighters[1].action == Action::Grabbed;
                        let (held, grip) = (holds(&sim), sim.state.fighters[1].grip);
                        let casting = usize::from(sim.state.fighters[0].mv) == aimed;
                        let input = if casting { DIAGONAL } else { stick };
                        sim.tick(if launched.is_none() { mirrored(input, facing) } else { IDLE }, IDLE);
                        let [holder, body, ..] = &sim.state.fighters;
                        if grabbed(&sim) {
                            caught = true;
                            assert_eq!(usize::from(holder.mv), haul, "{case}");
                            worst_catch = worst_catch.max((center(&sim) - last).length());
                        } else if held && holds(&sim) && grip == body.grip {
                            worst_step = worst_step.max((center(&sim) - last).length());
                        } else if held && launched.is_none() {
                            launched = (!holds(&sim)).then_some((usize::from(holder.mv), body.launch));
                        }
                        if holds(&sim) {
                            let bottom = |c: sim::math::Capsule| c.a.y.min(c.b.y) - c.r;
                            let lowest =
                                sim::combat::hurtboxes(&content.game, body).map(bottom).fold(f32::MAX, f32::min);
                            assert!(lowest > -1.5, "{case}: {lowest} into the floor on frame {}", holder.frame);
                        }
                        last = center(&sim);
                    }
                    assert!(caught, "{case}: misses");
                    let (mv, launch) = launched.unwrap_or_else(|| panic!("{case}: never let go"));
                    assert_eq!(mv, ending, "{case}");
                    let along = launch.x * facing;
                    let sideways = if way == 0.0 { along.abs() < 0.1 } else { along * way > 0.0 };
                    assert!(sideways && launch.y > 0.0, "{case}: launched {launch:?}");
                    assert_eq!((sim.state.fighters[0].partner, sim.state.fighters[1].partner), (NONE, NONE), "{case}");
                }
            }
        }
        println!(
            "victim {victim} from the floor: {worst_catch:.1} at the catch, then up to {worst_step:.1} in one tick"
        );
        assert!(worst_catch < 14.0 && worst_step < 14.0, "victim {victim}: {worst_catch}, {worst_step}");
    }
}

/// The same push of the stick would make her fall fast, and land before the bell leaves.
#[test]
fn aiming_the_hook_does_not_make_her_fall_fast() {
    let content = load();
    for already in [false, true] {
        let mut sim = overhead(&content, 0, 45.0, 70.0, 1.0);
        sim.state.fighters[0].vel.y = -0.5;
        if already {
            sim.tick(Input { stick: [0, -120], ..IDLE }, IDLE);
            assert!(sim.state.fighters[0].fast_fall);
        }
        sim.tick(Input { buttons: button::SPECIAL, ..DIAGONAL }, IDLE);
        (0..13).for_each(|_| sim.tick(DIAGONAL, IDLE));
        let f = &sim.state.fighters[0];
        assert!(!f.fast_fall && f.frame == 14 && f.pos.y > 15.0, "{already}: {} up, frame {}", f.pos.y, f.frame);
    }
}

/// The stick, held only until she leaves, chooses the side. Without it she goes almost straight up.
#[test]
fn up_special_leans_where_the_stick_points() {
    let content = load();
    let me = ghanta(&content);
    for facing in [1.0, -1.0] {
        let rise = |stick: f32| {
            let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, 70.0));
            sim.lift(0, vec2(0.0, 40.0));
            sim.state.fighters[0].facing = facing;
            sim.tick(Input::new(vec2(stick * facing, 1.0), button::SPECIAL), IDLE);
            let from = sim.state.fighters[0].pos;
            while sim.state.fighters[0].frame < 9 {
                sim.tick(Input::new(vec2(stick * facing, 1.0), 0), IDLE);
            }
            while sim.state.fighters[0].vel.y > 0.0 {
                sim.tick(IDLE, IDLE);
            }
            assert_eq!(sim.state.fighters[0].mv, Slot::SpecialUp as u8);
            let to = sim.state.fighters[0].pos - from;
            vec2(to.x * facing, to.y)
        };
        let (back, neutral, forward) = (rise(-0.6), rise(0.0), rise(0.6));
        println!("facing {facing}: back {back:?}, neutral {neutral:?}, forward {forward:?}");
        assert!(neutral.x.abs() < 0.1 * neutral.y, "neutral drifts away: {neutral:?}");
        assert!(forward.x > 0.4 * forward.y, "forward stays above her: {forward:?}");
        assert!(back.x < -0.4 * back.y, "back stays above her: {back:?}");
    }
}

/// Straight out of a shield, it comes out on the same frame as ever, armored, and leaves her helpless if it misses.
#[test]
fn up_special_out_of_shield_keeps_its_frame_data() {
    let content = load();
    let me = ghanta(&content);
    let mv = &content.game.fighters[me].moves[Slot::SpecialUp as usize];
    let active: Vec<_> = mv.hitboxes.iter().map(|h| h.frames).collect();
    assert_eq!((active.as_slice(), mv.total), (&[(9, 13), (14, 25)][..], 49));

    let shield = Input::new(vec2(0.0, 0.0), button::SHIELD);
    let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, 70.0));
    (0..10).for_each(|_| sim.tick(shield, IDLE));
    sim.tick(Input::new(vec2(0.0, 1.0), button::SHIELD | button::SPECIAL), IDLE);
    let mut armored = Vec::new();
    while sim.state.fighters[0].action == Action::Move {
        let f = &sim.state.fighters[0];
        if f.armor_left > 0 {
            armored.push(f.frame);
        }
        sim.tick(IDLE, IDLE);
    }
    assert_eq!((armored.first(), armored.last()), (Some(&5), Some(&12)), "armor");
    assert_eq!(sim.state.fighters[0].action, Action::Helpless);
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

/// The sound brings whoever it reaches closer, on either side of her, and slides a shield the same way.
#[test]
fn the_wave_draws_in() {
    let content = load();
    let me = ghanta(&content);
    let shield = Input::new(vec2(0.0, 0.0), button::SHIELD);
    for victim in 0..content.game.fighters.len() {
        for guard in [IDLE, shield] {
            for facing in [1.0, -1.0] {
                let case = format!("victim {victim}, shield {}, facing {facing}", guard == shield);
                let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, 50.0 * facing));
                sim.state.fighters[0].facing = facing;
                sim.tick(press(Slot::SpecialNeutral), guard);
                let (mut struck, mut nearest) = (false, 50.0f32);
                for _ in 0..90 {
                    sim.tick(IDLE, guard);
                    struck |= sim.hit()
                        || sim.events.as_slice().iter().any(|e| matches!(e, Event::Shielded { victim: 1, .. }));
                    nearest = nearest.min(sim.state.fighters[1].pos.x * facing);
                }
                println!("{case}: {:.1} closer", 50.0 - nearest);
                assert!(struck, "{case}: no wave");
                assert!(50.0 - nearest > if guard == shield { 0.5 } else { 8.0 }, "{case}: only down to {nearest}");
            }
        }
    }
}

/// Up close, the blow decides: the sound that follows it never brings the victim back.
#[test]
fn the_blow_of_neutral_special_sends_away() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        for gap in [10.0, 14.0, 18.0, 24.0] {
            for percent in [0.0, 40.0, 80.0] {
                let mut sim = Sim::new(&content, arena(&content, me, victim, -40.0, gap));
                sim.state.fighters[1].percent = percent;
                sim.tick(press(Slot::SpecialNeutral), IDLE);
                let mut farthest = 0.0f32;
                for _ in 0..70 {
                    sim.tick(IDLE, IDLE);
                    farthest = farthest.max(sim.state.fighters[1].pos.x + 40.0);
                }
                let case = format!("victim {victim} at {gap}, {percent}%");
                assert!(farthest > gap + 25.0, "{case}: out to {farthest}");
            }
        }
    }
}

/// Struck by its own sound sent back, a Ghanta comes toward the one who sent it back.
#[test]
fn a_reflected_wave_draws_toward_the_reflector() {
    let content = load();
    let me = ghanta(&content);
    let mut sim = Sim::new(&content, arena(&content, me, me, -25.0, 50.0));
    sim.state.fighters[1].facing = -1.0;
    sim.tick(press(Slot::SpecialNeutral), IDLE);
    let (mut reflected, mut struck, mut nearest) = (false, false, 50.0f32);
    for tick in 0..110 {
        // Her reflector is up on frames 7 to 18, when the wave comes in.
        sim.tick(IDLE, if tick == 13 { press(Slot::SpecialNeutral) } else { IDLE });
        let events = sim.events.as_slice();
        reflected |= events.iter().any(|e| matches!(e, Event::Reflected { fighter: 1, .. }));
        struck |= reflected && events.iter().any(|e| matches!(e, Event::Hit { attacker: 1, victim: 0, .. }));
        nearest = nearest.min(sim.state.fighters[1].pos.x - sim.state.fighters[0].pos.x);
    }
    assert!(reflected, "the wave is not sent back");
    assert_eq!(sim.state.fighters[1].percent, 0.0);
    assert!(struck && nearest < 42.0, "struck {struck}, still {nearest} away");
}

/// Whoever is behind her once the hits are over has time for a forward smash, the slowest blow there is.
#[test]
fn avoided_specials_are_punished() {
    let content = load();
    let me = ghanta(&content);
    for slot in [Slot::SpecialNeutral, Slot::SpecialDown] {
        let hitboxes = &content.game.fighters[me].moves[slot as usize].hitboxes;
        let last = hitboxes.iter().map(|h| h.frames.1).max().expect("it hits");
        for victim in 0..content.game.fighters.len() {
            let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, 80.0));
            sim.tick(press(slot), IDLE);
            while sim.state.fighters[0].frame < last {
                sim.tick(IDLE, IDLE);
            }
            sim.state.fighters[1].pos.x = -14.0;
            sim.state.fighters[1].last_pos.x = -14.0;
            sim.tick(IDLE, IDLE);
            sim.start(1, Slot::SmashForward as u8);
            let mut punished = false;
            while sim.state.fighters[0].action == Action::Move && !punished {
                sim.tick(IDLE, IDLE);
                punished = sim.events.as_slice().iter().any(|e| matches!(e, Event::Hit { victim: 0, .. }));
            }
            assert!(punished, "{slot:?}: victim {victim} is too late");
        }
    }
}

/// The bell at the end of the rope is the sweetspot. The arm that swings it still hits, for less, down to her body.
#[test]
fn forward_and_back_air_hit_all_along_the_arm_and_hardest_at_the_bell() {
    let content = load();
    let me = ghanta(&content);
    let sides = [(Slot::AirForward, 1.0), (Slot::AirBack, -1.0)];
    for (slot, side, facing) in sides.into_iter().flat_map(|(slot, side)| [(slot, side, side), (slot, side, -side)]) {
        for victim in 0..content.game.fighters.len() {
            let blows: Vec<f32> = (4..=60)
                .map(|gap| {
                    let mut sim = Sim::new(&content, arena(&content, me, victim, -30.0, 40.0));
                    sim.lift(0, vec2(-30.0, 60.0));
                    sim.lift(1, vec2(-30.0 + side * gap as f32 * 0.5, 60.0));
                    sim.state.fighters[1].facing = facing;
                    sim.tick(press(slot), IDLE);
                    (0..20).for_each(|_| sim.tick(IDLE, IDLE));
                    sim.state.fighters[1].percent
                })
                .collect();
            let turned_away = facing == side;
            let case = format!("{} on victim {victim}, turned away {turned_away}: {blows:?}", slot.name());
            let reach = blows.iter().rposition(|b| *b > 0.0).expect("it hits") + 1;
            assert!(blows[..reach].iter().all(|b| *b > 0.0), "a hole along the arm, {case}");
            let (near, tip) = (blows[0], blows[reach - 1]);
            // Up close and turned away from her, a long head hangs right where the bell passes.
            assert!(turned_away || near < 0.8 * tip, "no sourspot, {case}");
            assert!(blows[..reach].is_sorted(), "weaker further out, {case}");
        }
    }
}

#[test]
fn aerials_keep_their_frame_data() {
    const ROWS: [Row; 5] = [
        (Slot::AirNeutral, &[(6, 10), (11, 22)], 44),
        (Slot::AirForward, &[(12, 15), (12, 15)], 46),
        (Slot::AirBack, &[(9, 12), (9, 12)], 41),
        (Slot::AirUp, &[(9, 13)], 42),
        (Slot::AirDown, &[(14, 18), (19, 53)], 69),
    ];
    check_frames(&load(), &ROWS);
}

/// Her down air sends down only as the fall begins, and only who is in the air. After that, everyone goes up.
#[test]
fn down_air_spikes_on_its_first_active_frames() {
    let content = load();
    let me = ghanta(&content);
    for victim in 0..content.game.fighters.len() {
        // Above ground, from level with her to well under her, then on the floor.
        let blow = |below: f32, aside: f32, grounded: bool| {
            let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, aside));
            let height = if grounded { below } else { 100.0 };
            sim.lift(0, vec2(0.0, height));
            if !grounded {
                sim.lift(1, vec2(aside, height - below));
            }
            sim.start(0, Slot::AirDown as u8);
            for _ in 0..53 {
                sim.tick(IDLE, IDLE);
                if sim.hit() {
                    let (f, v) = (&sim.state.fighters[0], &sim.state.fighters[1]);
                    return (f.mv == Slot::AirDown as u8).then_some((f.frame, v.launch.y, v.meteor));
                }
            }
            None
        };
        let (mut spikes, mut late, mut bounces) = (0, 0, 0);
        for (below, aside) in (0..60).flat_map(|b| [-3.0, 0.0, 3.0].map(|x| (b as f32, x))) {
            let case = format!("victim {victim}, {below} below and {aside} aside");
            match blow(below, aside, false) {
                Some((14..=18, up, meteor)) => {
                    assert!(up < -1.0 && meteor, "{case}: sent {up} by the spike");
                    spikes += 1;
                }
                Some((frame, up, meteor)) => {
                    assert!(up > 0.0 && !meteor, "{case}: sent {up} on frame {frame}");
                    late += 1;
                }
                None => {}
            }
            if let Some((frame, up, meteor)) = blow(below, aside, true) {
                assert!(up >= 0.0 && !meteor, "{case}, on the floor: sent {up} on frame {frame}");
                bounces += 1;
            }
        }
        println!("victim {victim}: {spikes} spikes, {late} late hits, {bounces} on the floor");
        assert!(spikes > 0 && late > 0 && bounces > 0, "{spikes} {late} {bounces}");
    }
}

/// Whether she lands before the plunge or at the end of it.
#[test]
fn down_air_lands_with_twenty_frames_of_lag() {
    let content = load();
    let me = ghanta(&content);
    let landing = content.game.fighters[me].moves.iter().find(|m| m.name == "Drowned").expect("her landing");
    assert_eq!((landing.hitboxes[0].frames, landing.total), ((1, 3), 20));
    for (height, plunging) in [(0.6, false), (30.0, true)] {
        let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, 60.0));
        sim.lift(0, vec2(0.0, height));
        sim.start(0, Slot::AirDown as u8);
        while !sim.state.fighters[0].grounded() {
            sim.tick(IDLE, IDLE);
        }
        assert_eq!(sim.state.fighters[0].action == Action::Move, plunging, "from {height}");
        let mut lag = 0;
        while matches!(sim.state.fighters[0].action, Action::Move | Action::Land) {
            sim.tick(IDLE, IDLE);
            lag += 1;
        }
        assert!((19..=21).contains(&lag), "from {height}: {lag} frames");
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

/// The whirl reaches at least this far in front of her and behind her, and nobody it touches gets away.
#[test]
fn down_special_draws_in_from_afar() {
    let content = load();
    let me = ghanta(&content);
    let mut dropped = Vec::new();
    for victim in 0..content.game.fighters.len() {
        for percent in [0.0, 60.0, 120.0] {
            let (mut behind, mut front) = (0.0f32, 0.0f32);
            for step in -70..=70 {
                let gap = step as f32 * 0.5;
                let mut sim = Sim::new(&content, arena(&content, me, victim, 0.0, gap));
                sim.state.fighters[1].percent = percent;
                sim.tick(press(Slot::SpecialDown), IDLE);
                let (mut gathered, mut crushed) = (false, false);
                while sim.state.fighters[0].action == Action::Move {
                    sim.tick(IDLE, IDLE);
                    gathered |= sim.hit() && sim.state.fighters[0].frame < 31;
                    crushed |= sim.hit() && sim.state.fighters[0].frame >= 31;
                }
                if gathered {
                    (behind, front) = (behind.min(gap), front.max(gap));
                    if !crushed {
                        dropped.push(format!("victim {victim} at {gap}, {percent}%"));
                    }
                }
            }
            println!("victim {victim}, {percent}%: gathered from {behind} to {front}");
            // It was -21 to 9 on the smallest body before the pull reached further.
            assert!(behind <= -25.0 && front >= 15.0, "victim {victim}, {percent}%: only {behind} to {front}");
        }
    }
    assert!(dropped.is_empty(), "{dropped:#?}");
}

/// The armor is up on frame 3, and not one frame sooner.
#[test]
fn down_special_goes_through_a_weak_blow() {
    let content = load();
    let me = ghanta(&content);
    for (lands_on, holds) in [(1, false), (2, false), (3, true)] {
        let mut sim = Sim::new(&content, arena(&content, me, 0, 0.0, 12.0));
        sim.state.fighters[1].facing = -1.0;
        sim.start(1, Slot::Jab as u8);
        let startup = content.game.fighters[0].moves[Slot::Jab as usize].hitboxes[0].frames.0;
        (0..startup - lands_on).for_each(|_| sim.tick(IDLE, IDLE));
        sim.start(0, Slot::SpecialDown as u8);
        let (mut armored, mut struck) = (false, false);
        for _ in 0..lands_on {
            sim.tick(IDLE, IDLE);
            let events = sim.events.as_slice();
            armored |= events.iter().any(|e| matches!(e, Event::Armored { victim: 0, .. }));
            struck |= events.iter().any(|e| matches!(e, Event::Hit { victim: 0, .. }));
        }
        let f = &sim.state.fighters[0];
        assert_eq!((armored, struck), (holds, !holds), "struck on frame {lands_on}: {:?} {}", f.action, f.frame);
        assert_eq!(f.action == Action::Move, holds, "struck on frame {lands_on}");
    }
}
