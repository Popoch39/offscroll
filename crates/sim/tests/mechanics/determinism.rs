//! Long random matches: identical replays, clean save and restore, and invariants that hold on every tick.

use crate::fixture;
use crate::harness::*;
use crate::slopes::underside;
use sim::data::*;
use sim::rng::Rng;
use sim::*;

/// Random players that mostly run at each other, with sticks held for a while and buttons pressed often.
struct Players {
    rng: Rng,
    held: [Input; MAX_FIGHTERS],
    /// Ticks left doing one single thing, which is what rare states need: lying still, holding a shield.
    calm: [u32; MAX_FIGHTERS],
    /// One match in three is mostly about grabs.
    grabs: bool,
}

impl Players {
    fn new(seed: u64) -> Players {
        Players {
            rng: Rng::new(seed ^ 0x5eed),
            held: [NEUTRAL; MAX_FIGHTERS],
            calm: [0; MAX_FIGHTERS],
            grabs: seed % 3 == 1,
        }
    }

    fn next(&mut self, state: &MatchState) -> [Input; MAX_FIGHTERS] {
        for i in 0..state.players() {
            if self.calm[i] > 0 {
                self.calm[i] -= 1;
                continue;
            }
            if self.rng.below(400) == 0 {
                self.calm[i] = 100 + self.rng.below(400);
                self.held[i] = if self.rng.chance(50) { NEUTRAL } else { SHIELD };
                continue;
            }
            if self.rng.below(120) == 0 {
                // Runs one way without a button, then stops, turns around or goes on mashing.
                self.calm[i] = 10 + self.rng.below(40);
                self.held[i] = [LEFT, RIGHT, NEUTRAL][self.rng.below(3) as usize];
                continue;
            }
            let other = (i + 1 + self.rng.below(state.players() as u32 - 1) as usize) % state.players();
            let toward = if state.fighters[other].pos.x > state.fighters[i].pos.x { 120 } else { -120 };
            if self.rng.chance(15) {
                let y = [0, 0, 120, -120, 90, -90, 50][self.rng.below(7) as usize];
                let x = [toward, toward, toward, -toward, 0, 0, toward / 3, -toward / 2][self.rng.below(8) as usize];
                self.held[i].stick = [x, y];
            }
            if self.rng.chance(3) {
                self.held[i].cstick = [self.rng.below(255) as u8 as i8, self.rng.below(255) as u8 as i8];
            } else if self.rng.chance(50) {
                self.held[i].cstick = [0, 0];
            }
            if self.rng.chance(20) {
                self.held[i].buttons =
                    if self.grabs && self.rng.chance(60) { GRAB.buttons } else { 1 << self.rng.below(7) };
            } else if self.rng.chance(5) {
                self.held[i].buttons = self.rng.below(128) as u16;
            } else if self.rng.chance(35) {
                self.held[i].buttons = 0;
            }
        }
        self.held
    }

    /// Now and then, drops a fighter into a situation that random play seldom reaches.
    fn disturb(&mut self, state: &mut MatchState) {
        if self.rng.below(300) != 0 || state.phase != Phase::Fight {
            return;
        }
        let kind = self.rng.below(7);
        let speed = 3.0 + self.rng.below(4) as f32;
        let first = self.rng.below(state.players() as u32) as usize;
        let both = [first, (first + 1) % state.players()];
        for i in both.into_iter().take(if kind == 0 { 2 } else { 1 }) {
            let f = &mut state.fighters[i];
            if f.action.is_absent() || f.partner != NONE || f.ledge != NONE {
                continue;
            }
            match kind {
                0 => {
                    f.leave_ground();
                    f.start(Action::Air, 0);
                    f.pos = vec2(-85.0 - i as f32 / 2.0, 6.0 * i as f32);
                    f.facing = 1.0;
                }
                1 => f.shield = 2.0,
                2 => f.percent = 180.0,
                3 => {
                    f.leave_ground();
                    f.start(Action::Air, 0);
                    f.pos = vec2(-84.0, -40.0);
                }
                4 if f.grounded() => f.start_late(Action::Lying, 220),
                5 if f.grounded() => {
                    // About to fall on the floor, with a tech and a direction.
                    f.leave_ground();
                    f.start_late(Action::Hitstun, 50);
                    f.pos.y += 8.0;
                    f.launch = vec2(0.0, -1.5);
                    f.launch_speed = 1.5;
                    f.tumble = true;
                    self.held[i] = with([LEFT, RIGHT, NEUTRAL][self.rng.below(3) as usize], SHIELD);
                    self.calm[i] = 12;
                }
                _ => {
                    f.leave_ground();
                    f.start_late(Action::Hitstun, 50);
                    f.pos.y = f.pos.y.max(0.0) + 60.0;
                    f.launch = vec2(0.0, speed);
                    f.launch_speed = speed;
                    f.tumble = true;
                }
            }
        }
    }
}

/// The fixture with what a short run would seldom meet, and a sloped underside every other time.
fn busy_data(seed: u64) -> GameData {
    let mut data = fixture::data();
    if seed % 2 == 1 {
        data.stages[0].solids = vec![underside()];
    }
    for f in &mut data.fighters {
        let jab = &mut f.moves[Slot::Jab as usize].hitboxes[0].hit;
        (jab.angle, jab.base, jab.trip) = (0, 60.0, 40);
        // Carried overhead, crushed on the floor by a blow, then thrown.
        for slot in [Slot::ThrowForward, Slot::ThrowDown] {
            let mv = &mut f.moves[slot as usize];
            let hit = HitDef { damage: 5.0, ..HitDef::default() };
            mv.hitboxes.push(HitboxDef { hit, ..mv.hitboxes[0].clone() });
            mv.events.insert(0, MoveEvent { frame: 6, when: When::Any, kind: EventKind::Blow(1) });
            let up = Carry { at: vec2(4.0, 20.0), middle: 1.0, grip: Grip::Carried, turn: 90.0 };
            let down = Carry { at: vec2(10.0, 0.0), grip: Grip::Crushed, ..Carry::default() };
            mv.carry = vec![up, up, up, up, up, down];
        }
    }
    data
}

fn random_match(seed: u64) -> (GameData, MatchState) {
    let data = busy_data(seed);
    let mut entrants = [None; MAX_FIGHTERS];
    let players = 2 + seed as usize % 3;
    for (i, slot) in entrants.iter_mut().take(players).enumerate() {
        *slot = Some(Entrant { fighter: ((seed as usize + i) % 3) as u8, ..Entrant::default() });
    }
    let rules = Rules {
        stocks: 2 + (seed / 4 % 3) as u8,
        time: if seed.is_multiple_of(4) { 40 } else { 0 },
        final_smash: seed.is_multiple_of(2),
        ..Rules::default()
    };
    let state = new_match(&data, &MatchSetup { stage: 0, rules, entrants, seed });
    (data, state)
}

fn finite(f: &Fighter) -> bool {
    let vectors = [f.pos, f.last_pos, f.vel, f.launch, f.launch_decay, f.dodge_direction, f.shield_tilt, f.sdi_queued];
    let numbers = [
        f.percent,
        f.push,
        f.facing,
        f.stride,
        f.move_gravity,
        f.move_drift,
        f.move_traction,
        f.counter_damage,
        f.power,
        f.power_knockback,
        f.staleness,
        f.rise_speed,
        f.rise_after,
        f.shield,
        f.clock.total,
        f.clock.left,
        f.launch_speed,
        f.sdi_scale,
        f.roll_direction,
        f.hold,
        f.hold_damage,
        f.stats.dealt,
        f.stats.taken,
    ];
    vectors.iter().all(|v| v.is_finite()) && numbers.iter().all(|n| n.is_finite())
}

/// Actions a player can leave at will, or that end with the situation around them.
fn is_open_ended(action: Action) -> bool {
    matches!(
        action,
        Action::Idle
            | Action::Walk
            | Action::Run
            | Action::Crouch
            | Action::Air
            | Action::AirJump
            | Action::Tumble
            | Action::Helpless
            | Action::Shield
            | Action::Out
            | Action::Dead
    )
}

fn check(data: &GameData, before: &MatchState, state: &MatchState) {
    let fighters = &state.fighters;
    // Someone who loses their target is free on the next tick.
    let empty_handed = |f: &Fighter| f.action == Action::GrabHold && f.partner == NONE;
    let mut both = before.fighters.iter().zip(fighters);
    assert!(!both.any(|(old, new)| empty_handed(old) && empty_handed(new)), "holding nobody");
    for (i, f) in fighters.iter().enumerate() {
        assert!(finite(f), "fighter {i} is not finite: {f:?}");
        assert!((0.0..=999.0).contains(&f.percent), "percent {}", f.percent);
        assert!((0.0..=50.0).contains(&f.shield) || f.action == Action::Shield, "shield {}", f.shield);
        assert!(f.facing.abs() == 1.0, "facing {}", f.facing);
        assert!((0.0..360.0).contains(&f.heading), "heading {}", f.heading);
        if f.ledge != NONE || matches!(f.action, Action::Bounce | Action::Lying | Action::Land | Action::Dead) {
            assert_eq!(f.heading, Fighter::default().heading, "a heading left over in {:?}", f.action);
        }
        assert!(f.hitlag <= f.hitlag_total, "hitlag {} of {}", f.hitlag, f.hitlag_total);

        if let Some(other) = fighters.get(usize::from(f.partner)) {
            assert_eq!(usize::from(other.partner), i, "one-sided link: {:?} and {:?}", f.action, other.action);
            let held = |f: &Fighter| f.action == Action::Grabbed;
            assert!(held(f) != held(other), "{:?} with {:?}", f.action, other.action);
        } else {
            assert_eq!(f.partner, NONE);
            assert!(!matches!(f.action, Action::Grabbed), "held by nobody");
        }

        assert_eq!(f.action.is_on_ledge(), f.ledge != NONE, "{:?} with ledge {}", f.action, f.ledge);
        if f.ledge != NONE && f.action == Action::LedgeHang {
            let rivals = fighters.iter().filter(|o| o.ledge == f.ledge && o.action == Action::LedgeHang).count();
            assert_eq!(rivals, 1, "a shared ledge");
        }

        if let Some(floor) = data.stages[0].floors.get(usize::from(f.floor)) {
            assert_eq!(f.pos.y, floor.y, "{:?} off its floor", f.action);
            assert!(f.pos.x >= floor.x0 && f.pos.x <= floor.x1, "{:?} beside its floor", f.action);
        } else {
            assert_eq!(f.floor, NONE);
            let ground_only = [Action::Idle, Action::Walk, Action::Dash, Action::Run, Action::Shield, Action::Land];
            assert!(!ground_only.contains(&f.action), "{:?} in the air", f.action);
        }
    }
    for p in state.projectiles.iter().filter(|p| p.active) {
        assert!(p.pos.is_finite() && p.vel.is_finite() && p.power.is_finite(), "{p:?}");
    }
}

#[test]
fn random_matches_stay_sound_and_replay_to_the_same_state() {
    let mut seen = std::collections::BTreeMap::new();
    let mut ended = 0;
    for seed in 0..120 {
        let (data, mut state) = random_match(seed);
        let mut players = Players::new(seed);
        let mut events = Events::default();
        // A second run resumes from a save taken at a random tick, again and again.
        let mut replay = state;
        let mut since = [(0u16, 0u32); MAX_FIGHTERS];
        for tick in 0..6000 {
            let inputs = players.next(&state);
            players.disturb(&mut state);
            // The save goes through the disturbed state, or both runs would differ from here on.
            if state.hash() != replay.hash() || players.rng.chance(2) {
                replay = state;
            }
            let before = state;
            step(&data, &mut state, &inputs, &mut events);
            let mut other_events = Events::default();
            step(&data, &mut replay, &inputs, &mut other_events);
            assert_eq!(state.hash(), replay.hash(), "seed {seed}, tick {tick}");
            assert_eq!(events.as_slice(), other_events.as_slice());
            check(&data, &before, &state);
            for (f, (serial, ticks)) in state.fighters.iter().zip(&mut since) {
                if f.action_serial != *serial {
                    *seen.entry(format!("{:?}", f.action)).or_insert(0) += 1;
                }
                *ticks = if f.action_serial == *serial { *ticks + 1 } else { 0 };
                *serial = f.action_serial;
                assert!(*ticks < 2500 || is_open_ended(f.action), "seed {seed}: stuck in {:?}", f.action);
            }
            if state.phase == Phase::Over {
                ended += 1;
                break;
            }
        }
    }
    assert!(ended >= 60, "only {ended} matches reached a result");
    let missing: Vec<_> = [
        "Dash",
        "Run",
        "RunStop",
        "RunTurn",
        "Turn",
        "Crouch",
        "JumpSquat",
        "Land",
        "Air",
        "AirJump",
        "PlatformDrop",
        "WallJump",
        "Helpless",
        "Move",
        "GrabHold",
        "Rebound",
        "Shield",
        "ShieldStun",
        "ShieldDrop",
        "SpotDodge",
        "RollForward",
        "RollBack",
        "AirDodge",
        "Hitstun",
        "Tumble",
        "Bounce",
        "Lying",
        "JabLock",
        "GetupStand",
        "GetupRoll",
        "TechPlace",
        "TechRoll",
        "Trip",
        "Grabbed",
        "GrabRelease",
        "BreakLaunch",
        "BreakStand",
        "Dizzy",
        "LedgeSnap",
        "LedgeHang",
        "LedgeGetup",
        "LedgeRoll",
        "LedgeJump",
        "LedgeTrumped",
        "Dead",
        "StarKo",
        "ScreenKo",
        "RespawnDescent",
        "RespawnWait",
        "Taunt",
        "Out",
    ]
    .into_iter()
    .filter(|name| !seen.contains_key(*name))
    .collect();
    assert!(missing.is_empty(), "never reached: {missing:?} among {seen:?}");
}

#[test]
fn rolling_back_eight_ticks_changes_nothing() {
    for seed in 1000..1010 {
        let (data, mut state) = random_match(seed);
        let mut players = Players::new(seed);
        let mut events = Events::default();
        let mut history = Vec::new();
        for _ in 0..2000 {
            let inputs = players.next(&state);
            history.push((state, inputs));
            step(&data, &mut state, &inputs, &mut events);
            if history.len() >= 8 {
                let recent = &history[history.len() - 8..];
                let mut again = recent[0].0;
                for (_, inputs) in recent {
                    step(&data, &mut again, inputs, &mut events);
                }
                assert_eq!(again.hash(), state.hash());
            }
        }
    }
}

/// The same fight seen in a mirror, with the players in each other's slot.
fn mirrored(f: &Fighter) -> Fighter {
    let swap = |i: u8| if i < 2 { 1 - i } else { i };
    let floor = |i: u8| [0, 2, 1, 3].get(usize::from(i)).copied().unwrap_or(i);
    let mut m = *f;
    for v in [&mut m.pos, &mut m.last_pos, &mut m.vel, &mut m.launch, &mut m.dodge_direction] {
        *v = v.faced(-1.0);
    }
    m.shield_tilt = m.shield_tilt.faced(-1.0);
    m.sdi_queued = m.sdi_queued.faced(-1.0);
    m.push = -m.push;
    m.facing = -m.facing;
    m.roll_direction = -m.roll_direction;
    m.last_hit_by = swap(m.last_hit_by);
    m.strokes_by = swap(m.strokes_by);
    m.partner = swap(m.partner);
    m.ledge = swap(m.ledge);
    // One bit per victim slot.
    for mask in &mut m.hit_mask {
        *mask = (*mask & !3) | ((*mask & 1) << 1) | ((*mask >> 1) & 1);
    }
    m.floor = floor(m.floor);
    m.drop_floor = floor(m.drop_floor);
    let input = &mut m.input;
    input.now = [flip(input.raw()).to_bits()];
    for v in [&mut input.stick, &mut input.cstick, &mut input.dodge_stick].into_iter().chain(&mut input.press_stick) {
        *v = v.faced(-1.0);
    }
    input.push_age.reverse();
    input.last_side = -input.last_side;
    input.dash_side = -input.dash_side;
    m
}

fn flip(input: Input) -> Input {
    let [x, y] = input.stick;
    let [cx, cy] = input.cstick;
    Input { stick: [-x, y], cstick: [-cx, cy], ..input }
}

#[test]
fn neither_player_slot_nor_side_has_an_advantage() {
    for seed in 0..100u64 {
        let data = busy_data(seed);
        let fighter = |id: u64| Some(Entrant { fighter: (id % 3) as u8, ..Entrant::default() });
        let (a, b) = (fighter(seed), fighter(seed / 3));
        let rules = Rules { time: 0, stocks: 99, ..Rules::default() };
        let setup = |entrants| MatchSetup { stage: 0, rules, entrants, seed };
        let mut state = new_match(&data, &setup([a, b, None, None]));
        let mut mirror = new_match(&data, &setup([b, a, None, None]));
        // Complete ties go to one slot on odd ticks and to the other on even ones. One tick apart, the mirror
        // gives them to the same fighter.
        mirror.tick += 1;
        let mut players = Players::new(seed);
        let mut events = Events::default();
        for tick in 0..4000 {
            let inputs = players.next(&state).map(|mut input| {
                // -128 has no mirror image.
                input.cstick[0] = input.cstick[0].max(-127);
                input
            });
            // Random trips would be drawn in another order when both fighters are hit at once.
            for f in state.fighters.iter_mut().chain(&mut mirror.fighters) {
                f.trip_lock = 9;
            }
            step(&data, &mut state, &inputs, &mut events);
            step(&data, &mut mirror, &[flip(inputs[1]), flip(inputs[0]), NEUTRAL, NEUTRAL], &mut events);
            for i in 0..2 {
                let mut expected = mirrored(&state.fighters[i]);
                let got = &mirror.fighters[1 - i];
                expected.last_hit_tick = got.last_hit_tick;
                expected.stats.out_at = got.stats.out_at;
                assert_eq!(*got, expected, "seed {seed}, tick {tick}, fighter {i}");
            }
        }
    }
}

/// The same fighter when the players have taken these slots.
fn seated(f: &Fighter, slots: [usize; MAX_FIGHTERS]) -> Fighter {
    let seat = |i: u8| slots.get(usize::from(i)).map_or(i, |&slot| slot as u8);
    let mut m = *f;
    for player in [&mut m.last_hit_by, &mut m.strokes_by, &mut m.partner] {
        *player = seat(*player);
    }
    for mask in &mut m.hit_mask {
        *mask = (0..MAX_FIGHTERS).filter(|i| *mask & 1 << i != 0).fold(0, |bits, i| bits | 1 << slots[i]);
    }
    m
}

/// Shots of one player. Which place each one takes in the array does not matter, nor which of two that left on the
/// same tick came first.
fn shots(state: &MatchState, owner: usize) -> Vec<sim::state::Projectile> {
    let active = state.projectiles.iter().filter(|p| p.active && usize::from(p.owner) == owner);
    let mut shots: Vec<_> = active.copied().collect();
    shots.sort_by(|a, b| {
        (a.age, a.wait).cmp(&(b.age, b.wait)).then(a.pos.x.total_cmp(&b.pos.x)).then(a.pos.y.total_cmp(&b.pos.y))
    });
    shots
}

/// The fields that differ, on one line.
fn difference(a: &Fighter, b: &Fighter) -> String {
    let (a, b) = (format!("{a:#?}"), format!("{b:#?}"));
    let lines = a.lines().zip(b.lines()).filter(|(x, y)| x != y);
    lines.map(|(x, y)| format!("[{} / {}] ", x.trim(), y.trim())).collect()
}

/// The first player who is not in the same state in both matches, and what differs.
fn apart(state: &MatchState, twin: &MatchState, slots: [usize; MAX_FIGHTERS]) -> Option<String> {
    (0..state.players()).find_map(|i| {
        let mut expected = seated(&state.fighters[i], slots);
        let got = &twin.fighters[slots[i]];
        expected.last_hit_tick = got.last_hit_tick;
        let same = |(a, b): (&sim::state::Projectile, &sim::state::Projectile)| {
            (a.pos, a.vel, a.wait, a.age, a.life, a.power, a.counted)
                == (b.pos, b.vel, b.wait, b.age, b.life, b.power, b.counted)
        };
        let (mine, theirs) = (shots(state, i), shots(twin, slots[i]));
        let equal = *got == expected && mine.len() == theirs.len() && mine.iter().zip(&theirs).all(same);
        (!equal).then(|| format!("player {i}: {}", difference(&expected, got)))
    })
}

/// Plays a match twice, with the players in other slots the second time. Returns the first tick that differs, and what.
/// Reversed slots, one tick apart, give every exact tie to the same player: nothing may differ. In another order, a tick
/// may only differ by an exact tie, so it must come out the same on a tick of the other parity.
fn seats_matter(seed: u64, slots: [usize; MAX_FIGHTERS], players: usize, ticks: u32) -> Option<(u32, String)> {
    let reversed = (0..players).all(|i| slots[i] == players - 1 - i);
    let data = busy_data(seed);
    let mut other = busy_data(seed);
    let mut entrants = [None; MAX_FIGHTERS];
    let mut moved = [None; MAX_FIGHTERS];
    for i in 0..players {
        let entrant = Some(Entrant { fighter: ((seed as usize + i) % 3) as u8, ..Entrant::default() });
        (entrants[i], moved[slots[i]]) = (entrant, entrant);
        other.stages[0].spawns[slots[i]] = data.stages[0].spawns[i];
        other.stages[0].respawns[slots[i]] = data.stages[0].respawns[i];
    }
    let rules = Rules { time: 0, stocks: 99, ..Rules::default() };
    let mut state = new_match(&data, &MatchSetup { stage: 0, rules, entrants, seed });
    let mut twin = new_match(&other, &MatchSetup { stage: 0, rules, entrants: moved, seed });
    twin.tick += u32::from(reversed);
    let mut hands = Players::new(seed);
    let mut events = Events::default();
    for tick in 0..ticks {
        let inputs = hands.next(&state);
        let mut swapped = [NEUTRAL; MAX_FIGHTERS];
        for i in 0..MAX_FIGHTERS {
            swapped[slots[i]] = inputs[i];
        }
        // Random trips would be drawn in another order when two fighters are hit at once.
        for f in state.fighters.iter_mut().chain(&mut twin.fighters) {
            f.trip_lock = 9;
        }
        step(&data, &mut state, &inputs, &mut events);
        let before = twin;
        step(&other, &mut twin, &swapped, &mut events);
        let Some(what) = apart(&state, &twin, slots) else { continue };
        if reversed {
            return Some((tick, what));
        }
        twin = before;
        twin.tick ^= 1;
        step(&other, &mut twin, &swapped, &mut events);
        if apart(&state, &twin, slots).is_some() {
            return Some((tick, what));
        }
        println!("exact tie: seed {seed}, {slots:?}, tick {tick}, {what}");
        twin.tick = state.tick;
        for (f, slot) in state.fighters.iter().zip(slots) {
            twin.fighters[slot].last_hit_tick = f.last_hit_tick;
        }
    }
    None
}

#[test]
fn three_or_four_players_can_take_any_slot() {
    let mut differ = Vec::new();
    for seed in 0..60u64 {
        let trios = [[2, 1, 0, 3], [1, 2, 0, 3], [1, 0, 2, 3]].map(|slots| (3, slots));
        let quartets = [[3, 2, 1, 0], [2, 0, 3, 1], [0, 2, 1, 3]].map(|slots| (4, slots));
        for (players, slots) in trios.into_iter().chain(quartets) {
            if let Some((tick, what)) = seats_matter(seed, slots, players, 4000) {
                differ.push((seed, slots, tick, what));
            }
        }
    }
    assert!(differ.is_empty(), "{} matches differ: {differ:?}", differ.len());
}

#[test]
fn every_input_bit_pattern_is_accepted() {
    let (data, mut state) = random_match(3);
    let mut rng = Rng::new(99);
    let mut events = Events::default();
    for _ in 0..5000 {
        let inputs = [(); MAX_FIGHTERS].map(|()| Input::from_bits(rng.draw()));
        let before = state;
        step(&data, &mut state, &inputs, &mut events);
        check(&data, &before, &state);
    }
}
