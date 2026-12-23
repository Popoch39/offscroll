//! Searches what links into what. The attacker here is better than any player: it dashes or jumps on the exact frame,
//! and starts a ground move out of a run without stopping. What it cannot do, nobody can.

use std::thread;

use crate::balance::survive;
use crate::common::{IDLE, Sim, arena, load, press};
use content::Content;
use sim::data::{MoveKind, Slot};
use sim::input::button;
use sim::{Action, Event, Fighter, Input, MatchState, combat, vec2};

/// Longest wait for a second hit.
const PATIENCE: u32 = 90;

#[derive(Clone, Copy, Debug)]
struct Plan {
    /// Frames spent dashing at the victim.
    chase: u32,
    /// Jump, and frames in the air before the attack.
    jump: Option<(bool, u32)>,
}

fn plans(kind: MoveKind) -> Vec<Plan> {
    let chases = [0, 3, 6, 10, 15, 21];
    if kind != MoveKind::Aerial {
        return chases.iter().map(|&chase| Plan { chase, jump: None }).collect();
    }
    let jumps = [(true, 0), (true, 5), (true, 10), (false, 0), (false, 6), (false, 12), (false, 20)];
    chases.iter().flat_map(|&chase| jumps.map(|j| Plan { chase, jump: Some(j) })).collect()
}

fn free(action: Action) -> bool {
    use Action::*;
    matches!(action, Idle | Walk | Dash | Run | RunStop | Turn | Crouch | Air | AirJump)
}

/// Plays on from a hit, and returns the state right after `mv` connects while the victim is still in hitstun.
fn link(content: &Content, from: MatchState, mv: u8, plan: Plan, di: Input) -> Option<MatchState> {
    chase(content, from, mv, plan, |victim| matches!(victim.action, Action::Hitstun | Action::Grabbed).then_some(di))
}

/// The same against a victim that answers with `reply`, for as long as it gives one.
fn chase(
    content: &Content,
    from: MatchState,
    mv: u8,
    plan: Plan,
    reply: impl Fn(&Fighter) -> Option<Input>,
) -> Option<MatchState> {
    let mut sim = Sim::new(content, from);
    let def = &content.game.fighters[usize::from(from.fighters[0].def)];
    let kind = def.moves[usize::from(mv)].kind;
    let (mut chased, mut airborne, mut started) = (0, 0, false);
    for _ in 0..PATIENCE {
        let di = reply(&sim.state.fighters[1])?;
        let me = &sim.state.fighters[0];
        let side = (sim.state.fighters[1].pos.x - me.pos.x).signum();
        let toward = vec2(side, 0.0);
        let mut input = Input::new(toward, 0);
        if started || !free(me.action) || me.hitlag > 0 {
            if me.action == Action::JumpSquat && plan.jump.is_some_and(|(short, _)| !short) {
                input = Input::new(toward, button::JUMP);
            }
        } else if let Some((_, wait)) = plan.jump {
            if me.grounded() {
                if chased >= plan.chase {
                    input = Input::new(toward, button::JUMP);
                }
                chased += 1;
            } else {
                airborne += 1;
                if airborne > wait {
                    sim.state.fighters[0].facing = if mv == Slot::AirBack as u8 { -side } else { side };
                    sim.start(0, mv);
                    started = true;
                }
            }
        } else if me.grounded() {
            if chased >= plan.chase {
                sim.state.fighters[0].facing = side;
                sim.start(0, mv);
                started = true;
                if kind == MoveKind::Smash {
                    input = IDLE;
                }
            }
            chased += 1;
        }
        sim.tick(input, di);
        let connected = sim.events.as_slice().iter().any(|e| {
            matches!(e, Event::Hit { attacker: 0, victim: 1, .. } | Event::Grabbed { attacker: 0, victim: 1, .. })
        });
        if started && connected {
            return Some(sim.state);
        }
        if started && free(sim.state.fighters[0].action) {
            return None;
        }
    }
    None
}

/// First contact, at the best of a few distances, with the victim at `percent`.
fn open(content: &Content, a: usize, v: usize, mv: u8, percent: f32) -> Vec<MatchState> {
    let kind = content.game.fighters[a].moves[usize::from(mv)].kind;
    let mut found = Vec::new();
    for gap in [4.0, 8.0, 12.0, 18.0, 26.0] {
        let gap = if mv == Slot::AirBack as u8 { -gap } else { gap };
        let mut sim = Sim::new(content, arena(content, a, v, -gap / 2.0, gap));
        sim.state.fighters[1].percent = percent;
        if kind == MoveKind::Aerial {
            sim.lift(0, vec2(-gap / 2.0, 6.0));
        }
        let throw = kind == MoveKind::Throw;
        sim.start(0, if throw { Slot::Grab as u8 } else { mv });
        for _ in 0..70 {
            let holding = throw && sim.state.fighters[0].action == Action::GrabHold;
            sim.tick(if holding { press(Slot::ALL[usize::from(mv)]) } else { IDLE }, IDLE);
            if sim.hit() {
                found.push(sim.state);
                break;
            }
        }
    }
    found
}

/// How many times in a row a move connects with a victim that never gets to act.
fn chain(content: &Content, a: usize, v: usize, mv: u8, percent: f32, di: Input, most: usize) -> usize {
    let kind = content.game.fighters[a].moves[usize::from(mv)].kind;
    let mut best = 0;
    for start in open(content, a, v, mv, percent) {
        let mut state = start;
        let mut length = 1;
        while length < most {
            let next = plans(kind).into_iter().find_map(|plan| link(content, state, mv, plan, di));
            let Some(next) = next else { break };
            state = next;
            length += 1;
        }
        best = best.max(length);
    }
    best
}

/// Holding away, up, or in: the victim picks the best one.
fn defences() -> [Input; 3] {
    [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)].map(|stick| Input::new(stick, 0))
}

fn repeats(kind: MoveKind) -> bool {
    !matches!(kind, MoveKind::Grab | MoveKind::Pummel | MoveKind::Throw | MoveKind::Getup | MoveKind::LedgeAttack)
}

#[test]
fn no_move_is_an_infinite() {
    const LIMIT: usize = 7;
    let content = &load();
    let fighters = content.game.fighters.len();
    let longest: Vec<(String, f32, usize)> = thread::scope(|scope| {
        let mut jobs = Vec::new();
        for a in 0..fighters {
            for v in 0..fighters {
                jobs.push(scope.spawn(move || {
                    let mut rows = Vec::new();
                    for (i, mv) in content.game.fighters[a].moves.iter().enumerate() {
                        if !repeats(mv.kind) || mv.hitboxes.is_empty() {
                            continue;
                        }
                        for percent in [0.0, 25.0, 50.0, 80.0, 120.0] {
                            let survives = |di| chain(content, a, v, i as u8, percent, di, LIMIT);
                            let length = defences().into_iter().map(survives).min().unwrap_or(0);
                            let name = format!("{} on {}", mv.name, content.game.fighters[v].name);
                            rows.push((name, percent, length));
                        }
                    }
                    rows
                }));
            }
        }
        jobs.into_iter().flat_map(|j| j.join().expect("a finished search")).collect()
    });
    for (name, percent, length) in longest.iter().filter(|r| r.2 > 1) {
        println!("  {name}: {length} in a row from {percent}%");
    }
    let endless: Vec<_> = longest.iter().filter(|r| r.2 >= LIMIT).collect();
    assert!(endless.is_empty(), "infinites: {endless:?}");
}

/// From the closest range to the middle of the first hits, whoever is caught takes the last and strongest one.
#[test]
fn a_final_smash_never_drops_its_victim() {
    let content = &load();
    let fighters = content.game.fighters.len();
    let mut dropped = Vec::new();
    for a in 0..fighters {
        let mv = &content.game.fighters[a].moves[Slot::FinalSmash as usize];
        let strongest = mv.hitboxes.iter().map(|h| h.hit.damage).fold(0.0, f32::max);
        for v in 0..fighters {
            for gap in [0.0, 4.0, 8.0, 12.0, 16.0, 20.0, 24.0] {
                let mut sim = Sim::new(content, arena(content, a, v, -20.0, gap));
                sim.start(0, Slot::FinalSmash as u8);
                let mut worst: f32 = 0.0;
                for _ in 0..200 {
                    let before = sim.state.fighters[1].percent;
                    sim.tick(IDLE, IDLE);
                    worst = worst.max(sim.state.fighters[1].percent - before);
                }
                if worst < strongest {
                    dropped.push((mv.name.as_str(), content.game.fighters[v].name.as_str(), gap));
                }
            }
        }
    }
    assert!(dropped.is_empty(), "the last hit misses: {dropped:?}");
}

#[test]
fn a_fresh_shield_covers_its_owner() {
    let content = &load();
    let hold = Input::new(vec2(0.0, 0.0), button::SHIELD);
    for v in 0..content.game.fighters.len() {
        let mut sim = Sim::new(content, arena(content, 0, v, -60.0, 60.0));
        for tick in 1..=18 {
            sim.tick(IDLE, hold);
            let f = &sim.state.fighters[1];
            let Some(shield) = combat::shield_shape(&content.game, f) else { continue };
            // Past the first frames the body has settled into its guard.
            if tick < 6 {
                continue;
            }
            for body in combat::hurtboxes(&content.game, f) {
                let far = (body.a - shield.a).length().max((body.b - shield.a).length()) + body.r;
                let name = &content.game.fighters[v].name;
                assert!(far <= shield.r, "{name} sticks out of the shield by {:.1} on tick {tick}", far - shield.r);
            }
        }
    }
}

/// Plays a throw on from its first blow until it lets go.
fn released(content: &Content, from: MatchState) -> MatchState {
    let mut sim = Sim::new(content, from);
    while sim.state.fighters[1].action == Action::Grabbed {
        sim.tick(IDLE, IDLE);
    }
    sim.state
}

#[test]
fn everyone_has_a_throw_that_combos() {
    let content = &load();
    let fighters = content.game.fighters.len();
    for a in 0..fighters {
        for v in 0..fighters {
            let combos =
                [Slot::ThrowForward, Slot::ThrowBack, Slot::ThrowUp, Slot::ThrowDown].into_iter().any(|throw| {
                    let blows = open(content, a, v, throw as u8, 10.0);
                    let starts: Vec<_> = blows.into_iter().map(|s| released(content, s)).collect();
                    defences().into_iter().all(|di| {
                        starts.iter().any(|&s| {
                            let next = Slot::AirNeutral as u8;
                            plans(MoveKind::Aerial).into_iter().any(|p| link(content, s, next, p, di).is_some())
                        })
                    })
                });
            let [attacker, victim] = [a, v].map(|i| &content.game.fighters[i].name);
            assert!(combos, "no throw of {attacker} leads to anything on {victim}");
        }
    }
}

/// Ghanta's hook, neutral on the stick, right after the slam lets go of its victim: caught close, halfway and far.
fn slammed(content: &Content, a: usize, v: usize, x: f32, percent: f32) -> Vec<MatchState> {
    [8.0, 20.0, 34.0]
        .into_iter()
        .map(|gap| {
            let mut sim = Sim::new(content, arena(content, a, v, x, gap));
            sim.state.fighters[1].percent = percent;
            sim.start(0, Slot::SpecialSide as u8);
            while sim.state.fighters[1].action != Action::Grabbed {
                assert_eq!(sim.state.fighters[0].action, Action::Move, "misses from {gap}");
                sim.tick(IDLE, IDLE);
            }
            released(content, sim.state)
        })
        .collect()
}

/// Whether the move itself landed, not an echo left by the one before.
fn struck(state: &MatchState) -> bool {
    state.fighters[0].connected
}

fn ferrywoman(content: &Content) -> usize {
    content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster")
}

const AFTER_A_SLAM: [Slot; 7] =
    [Slot::AirNeutral, Slot::AirForward, Slot::AirBack, Slot::AirUp, Slot::TiltUp, Slot::SmashUp, Slot::SpecialUp];

#[test]
fn a_slam_combos_at_low_and_mid_percent() {
    let content = &load();
    let a = ferrywoman(content);
    let mut dropped = Vec::new();
    for v in 0..content.game.fighters.len() {
        for percent in [0.0, 20.0, 40.0, 60.0] {
            let starts = slammed(content, a, v, 0.0, percent);
            let links: Vec<_> = AFTER_A_SLAM
                .into_iter()
                .filter(|next| {
                    let kind = content.game.fighters[a].moves[*next as usize].kind;
                    // From any distance, whatever the victim holds.
                    starts.iter().all(|&s| {
                        defences().into_iter().all(|di| {
                            let mut tries = plans(kind).into_iter();
                            tries.any(|p| link(content, s, *next as u8, p, di).is_some_and(|s| struck(&s)))
                        })
                    })
                })
                .map(Slot::name)
                .collect();
            println!("  slam on {} at {percent}%: {links:?}", content.game.fighters[v].name);
            if links.is_empty() {
                dropped.push((v, percent));
            }
        }
    }
    assert!(dropped.is_empty(), "the slam leads to nothing: {dropped:?}");
}

/// Whether a victim that has just been struck, and holds `di` until it can recover, is lost.
fn dies(content: &Content, from: MatchState, di: Input) -> bool {
    let mut sim = Sim::new(content, from);
    for _ in 0..300 {
        let victim = &sim.state.fighters[1];
        let input = if victim.hitlag > 0 { di } else { survive(victim) };
        sim.tick(IDLE, input);
        if sim.events.as_slice().iter().any(|e| matches!(e, Event::Knockout { fighter: 1, .. })) {
            return true;
        }
    }
    false
}

/// At high percent the slam is a guess. Nothing after it KOs for certain: a victim that holds the right way survives, or
/// is out of reach before she gets there. But one whose escape she guesses, here a jump as soon as it can, is lost.
#[test]
fn a_slam_leads_to_a_ko_on_a_read_and_never_for_certain() {
    let content = &load();
    let a = ferrywoman(content);
    let mut wrong = Vec::new();
    for v in 0..content.game.fighters.len() {
        for percent in [90.0, 100.0, 110.0] {
            let mut reads = 0;
            for x in [0.0, 20.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0] {
                let start = slammed(content, a, v, x, percent)[1];
                let follow_ups = || {
                    AFTER_A_SLAM.into_iter().flat_map(|next| {
                        let plans = plans(content.game.fighters[a].moves[next as usize].kind);
                        plans.into_iter().map(move |plan| (next as u8, plan))
                    })
                };
                let certain = defences().into_iter().all(|di| {
                    let mut hits = follow_ups().filter_map(|(mv, plan)| link(content, start, mv, plan, di));
                    hits.any(|hit| struck(&hit) && defences().into_iter().all(|second| dies(content, hit, second)))
                });
                let read = defences().into_iter().any(|di| {
                    let jumps = |victim: &Fighter| {
                        let ready = matches!(victim.action, Action::Tumble | Action::Air) && victim.jumps_left > 0;
                        Some(if ready { Input { buttons: button::JUMP, ..di } } else { di })
                    };
                    let mut hits = follow_ups().filter_map(|(mv, plan)| chase(content, start, mv, plan, jumps));
                    hits.any(|hit| struck(&hit) && dies(content, hit, di))
                });
                reads += u32::from(read);
                if certain {
                    wrong.push(format!("{v} at {percent}% from {x}: certain"));
                }
            }
            println!("  slam on {v} at {percent}%: a read KOs from {reads} places of 9");
            if reads == 0 {
                wrong.push(format!("{v} at {percent}%: no KO"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

const FOLLOW_UPS: [Slot; 6] =
    [Slot::AirNeutral, Slot::AirForward, Slot::AirBack, Slot::AirUp, Slot::TiltUp, Slot::Grab];

/// The moves that a starter leads to at a percent, whichever way the victim holds.
fn follow_ups(content: &Content, a: usize, v: usize, starter: Slot, percent: f32) -> Vec<&'static str> {
    let def = &content.game.fighters[a];
    let starts = open(content, a, v, starter as u8, percent);
    let holds = |next: &Slot| {
        let kind = def.moves[*next as usize].kind;
        defences().into_iter().all(|di| {
            starts.iter().any(|&s| plans(kind).into_iter().any(|p| link(content, s, *next as u8, p, di).is_some()))
        })
    };
    FOLLOW_UPS.iter().filter(|next| holds(next)).map(|next| next.name()).collect()
}

#[test]
fn the_neutral_air_of_ghanta_starts_combos_on_everyone() {
    let content = &load();
    let fighters = &content.game.fighters;
    let me = fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster");
    let mut dropped = Vec::new();
    for (v, victim) in fighters.iter().enumerate() {
        for percent in [0.0, 20.0, 40.0] {
            let links = follow_ups(content, me, v, Slot::AirNeutral, percent);
            println!("  {} at {percent}%: {links:?}", victim.name);
            if links.is_empty() {
                dropped.push(format!("{} at {percent}%", victim.name));
            }
        }
    }
    assert!(dropped.is_empty(), "neutral air leads to nothing on {dropped:?}");
}

/// Her answers up close, on every fighter and not only on the next one of the roster.
#[test]
fn ghanta_starts_combos_from_the_ground() {
    let content = &load();
    let a = content.game.fighters.iter().position(|f| f.name == "Ghanta").expect("she is in the roster");
    let percents = [0.0, 20.0, 40.0, 60.0];
    let mut wrong = Vec::new();
    for (v, victim) in content.game.fighters.iter().enumerate() {
        // Before her rework, up tilt led to something at 0% only, and down tilt at two of these percents at most.
        for (starter, least) in [(Slot::ThrowDown, 4), (Slot::TiltUp, 2), (Slot::TiltDown, 3)] {
            let mut linked = 0;
            for percent in percents {
                let links = follow_ups(content, a, v, starter, percent);
                println!("  {} on {} at {percent}%: {links:?}", starter.name(), victim.name);
                linked += usize::from(!links.is_empty());
            }
            if linked < least {
                wrong.push(format!("{} on {}: {linked} of {percents:?}", starter.name(), victim.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn everyone_has_a_combo_starter() {
    let content = &load();
    let fighters = content.game.fighters.len();
    for a in 0..fighters {
        let def = &content.game.fighters[a];
        let mut found = 0;
        for starter in [
            Slot::TiltUp,
            Slot::TiltDown,
            Slot::AirNeutral,
            Slot::AirUp,
            Slot::DashAttack,
            Slot::ThrowDown,
            Slot::ThrowUp,
        ] {
            for percent in [0.0, 20.0, 40.0, 60.0] {
                let links = follow_ups(content, a, (a + 1) % fighters, starter, percent);
                if !links.is_empty() {
                    println!("  {} {} at {percent}%: {links:?}", def.name, starter.name());
                    found += 1;
                }
            }
        }
        assert!(found > 0, "{} has no true combo", def.name);
    }
}
