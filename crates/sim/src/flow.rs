//! The match around the fighters: setup, tick order, KOs, respawns, timer and result.

use crate::combat;
use crate::consts::*;
use crate::data::{Bounds, GameData, StageDef};
use crate::events::{Event, Events, Knockout};
use crate::fighter::{self, Ctx, Interaction, Interactions};
use crate::input::{Command, Controls, Input};
use crate::math::{Vec2, vec2};
use crate::projectile;
use crate::rng::Rng;
use crate::state::*;

#[derive(Clone, Copy, Debug, Default)]
pub struct Entrant {
    /// Index into `GameData::fighters`.
    pub fighter: u8,
    pub controls: Controls,
}

#[derive(Clone, Copy, Debug)]
pub struct MatchSetup {
    pub stage: u8,
    pub rules: Rules,
    pub entrants: [Option<Entrant>; MAX_FIGHTERS],
    pub seed: u64,
}

/// Builds the state before the first tick. Entrants must fill the first slots.
pub fn new_match(data: &GameData, setup: &MatchSetup) -> MatchState {
    let stage = &data.stages[usize::from(setup.stage)];
    let mut rules = setup.rules;
    rules.players = setup.entrants.iter().flatten().count() as u8;
    let mut state = MatchState {
        stage: setup.stage,
        rules,
        rng: Rng::new(setup.seed),
        time_left: u32::from(rules.time) * TICKS_PER_SECOND,
        phase: if rules.training { Phase::Fight } else { Phase::Countdown },
        ..MatchState::default()
    };
    for (i, entrant) in setup.entrants.iter().enumerate() {
        let Some(entrant) = entrant else { continue };
        let def = &data.fighters[usize::from(entrant.fighter)];
        let spawn = stage.spawns.get(i).copied().unwrap_or_default();
        let f = &mut state.fighters[i];
        f.def = entrant.fighter;
        f.controls = entrant.controls;
        f.stocks = rules.stocks.max(1);
        f.pos = spawn;
        f.last_pos = spawn;
        f.facing = if spawn.x > 0.0 { -1.0 } else { 1.0 };
        f.touch_ground(floor_under(stage, spawn), def);
        f.start(Action::Idle, 0);
    }
    state
}

fn floor_under(stage: &StageDef, p: Vec2) -> u8 {
    stage
        .floors
        .iter()
        .position(|fl| (fl.y - p.y).abs() < 0.01 && p.x >= fl.x0 && p.x <= fl.x1)
        .map_or(NONE, |i| i as u8)
}

/// Advances the match by one tick (1/60 s).
pub fn step(data: &GameData, state: &mut MatchState, inputs: &[Input; MAX_FIGHTERS], events: &mut Events) {
    events.clear();
    if state.phase == Phase::Over {
        return;
    }
    let stage = &data.stages[usize::from(state.stage)];
    state.tick += 1;
    state.phase_ticks = state.phase_ticks.saturating_add(1);
    count_down(state, events);

    for (f, input) in state.fighters.iter_mut().zip(inputs) {
        if f.action != Action::Out {
            let frozen = f.hitlag > 0;
            f.input.read(*input, &f.controls, frozen);
        }
    }

    let before = state.fighters;
    let mut interactions = Interactions::default();
    for i in 0..MAX_FIGHTERS {
        let mut ctx = Ctx {
            data,
            stage,
            rules: state.rules,
            others: &before,
            me: i,
            locked: state.phase == Phase::Countdown,
            events,
            rng: &mut state.rng,
            tick: state.tick,
            interactions: &mut interactions,
        };
        fighter::update(&mut state.fighters[i], &mut ctx);
    }
    for interaction in interactions.iter() {
        interact(data, stage, state, interaction, events);
    }
    share_ledges(stage, state);
    projectile::update(data, stage, state, events);
    combat::push_apart(data, stage, state);
    combat::resolve(data, stage, state, events);

    let tick = state.tick;
    let rules = state.rules;
    for i in 0..state.players() {
        if state.phase == Phase::Fight {
            combat::passive_meter(&mut state.fighters[i], rules, tick);
        }
        offscreen_damage(&mut state.fighters[i], stage.camera);
        between_stocks(data, stage, state, i, events);
        blast_lines(stage, state, i, events);
    }
    finish(data, state, events);
}

fn count_down(state: &mut MatchState, events: &mut Events) {
    if state.phase != Phase::Countdown {
        return;
    }
    let left = COUNTDOWN.saturating_sub(state.phase_ticks);
    if left == 0 {
        set_phase(state, Phase::Fight);
        events.push(Event::Countdown(0));
    } else if left.is_multiple_of(60) || state.phase_ticks == 1 {
        events.push(Event::Countdown(left.div_ceil(60) as u8));
    }
}

fn set_phase(state: &mut MatchState, phase: Phase) {
    state.phase = phase;
    state.phase_ticks = 0;
}

fn interact(data: &GameData, stage: &StageDef, state: &mut MatchState, interaction: Interaction, events: &mut Events) {
    match interaction {
        Interaction::Footstool { by, victim } => {
            combat::release_ties(state, usize::from(victim));
            let v = &mut state.fighters[usize::from(victim)];
            let at = v.pos;
            v.clear_launch();
            if v.grounded() {
                v.vel = Vec2::ZERO;
                v.start_late(Action::Hitstun, FOOTSTOOL_STUN);
            } else {
                v.jump_rise = 0;
                v.fast_fall = false;
                v.vel = vec2(0.0, -FOOTSTOOL_PUSH);
                v.start_late(Action::Tumble, 0);
                v.tumble = true;
                v.aim_body();
            }
            events.push(Event::Footstooled { fighter: by, victim, at });
        }
        Interaction::Trump { victim } => {
            let v = &mut state.fighters[usize::from(victim)];
            let escapes = [Command::Attack, Command::Special, Command::Jump, Command::Shield];
            let safe = match v.action {
                // An option buffered during the snap goes through.
                Action::LedgeSnap => escapes.into_iter().any(|c| v.input.wants(c)),
                Action::LedgeHang => false,
                // Left the ledge on this very tick.
                _ => true,
            };
            if !safe {
                trump(v);
            } else if v.action == Action::LedgeSnap {
                v.trump_pending = true;
            }
        }
        Interaction::Fire { by, id, offset, angle } => {
            let f = &state.fighters[usize::from(by)];
            let at = f.pos + offset.faced(f.facing);
            projectile::spawn(data, state, by, id, at, angle, None);
            events.push(Event::Fired { fighter: by, projectile: id, at });
        }
        Interaction::Release { by } => combat::throw(data, stage, state, by, events),
        Interaction::Blow { by, hitbox } => combat::blow(data, stage, state, by, hitbox, events),
    }
}

pub(crate) fn trump(v: &mut Fighter) {
    let away = -v.facing;
    v.ledge = NONE;
    v.leave_ground();
    v.intangible = 0;
    v.trumped = true;
    v.ledge_lock = LEDGE_TRUMP as u8;
    v.vel = vec2(away * LEDGE_TRUMP_SPEED, LEDGE_TRUMP_RISE);
    v.start_late(Action::LedgeTrumped, LEDGE_TRUMP);
}

/// Two fighters reached the same ledge on the same tick: the one that was closer keeps it.
fn share_ledges(stage: &StageDef, state: &mut MatchState) {
    for i in 0..MAX_FIGHTERS {
        for j in i + 1..MAX_FIGHTERS {
            let (a, b) = (state.fighters[i], state.fighters[j]);
            let arrives = |f: &Fighter| f.action == Action::LedgeSnap && f.frame == 0;
            let Some(ledge) = stage.ledges.get(usize::from(a.ledge)) else { continue };
            if a.ledge != b.ledge || !arrives(&a) || !arrives(&b) {
                continue;
            }
            let distance = |f: &Fighter| (f.last_pos - ledge.corner).length_squared();
            let (da, db) = (distance(&a), distance(&b));
            let first_wins = da < db || (da == db && combat::odd(state.tick));
            trump(&mut state.fighters[if first_wins { j } else { i }]);
        }
    }
}

/// Slow damage for camping outside the camera.
fn offscreen_damage(f: &mut Fighter, camera: Bounds) {
    if !f.is_present() || f.action.is_respawning() || camera.contains(f.pos) {
        f.offscreen = 0;
        return;
    }
    f.offscreen += 1;
    if f.offscreen == OFFSCREEN_DAMAGE_TICKS {
        f.offscreen = 0;
        if f.percent < OFFSCREEN_DAMAGE_MAX {
            f.percent += OFFSCREEN_DAMAGE;
        }
    }
}

// ---------------------------------------------------------------- KOs

/// Height below which a fighter is KO'd: higher for one that a strong meteor sends down.
pub fn bottom_line(stage: &StageDef, f: &Fighter) -> f32 {
    if f.meteor && f.action == Action::Hitstun && f.launch_speed >= METEOR_KO_SPEED {
        stage.blast.bottom.max(stage.camera.bottom - METEOR_KO_MARGIN)
    } else {
        stage.blast.bottom
    }
}

fn blast_lines(stage: &StageDef, state: &mut MatchState, i: usize, events: &mut Events) {
    let f = state.fighters[i];
    if !f.is_present() || f.action.is_respawning() {
        return;
    }
    let (p, blast) = (f.pos, stage.blast);
    let launched = matches!(f.action, Action::Hitstun | Action::Tumble);
    let kind = if p.x < blast.left || p.x > blast.right {
        Knockout::Side
    } else if p.y < bottom_line(stage, &f) {
        Knockout::Bottom
    } else if p.y > blast.top && launched && f.launch_speed >= TOP_KO_SPEED {
        if f.launch_speed > STAR_KO_SPEED || state.rules.training {
            Knockout::Top
        } else if state.rng.chance(SCREEN_KO_CHANCE) {
            Knockout::Screen
        } else {
            Knockout::Star
        }
    } else {
        return;
    };
    if state.phase == Phase::Countdown {
        return;
    }
    knock_out(state, i, kind, events);
}

fn knock_out(state: &mut MatchState, i: usize, kind: Knockout, events: &mut Events) {
    let tick = state.tick;
    let f = state.fighters[i];
    let credited =
        f.last_hit_by != NONE && usize::from(f.last_hit_by) != i && tick - f.last_hit_tick <= KO_CREDIT_TICKS;
    let by = if credited { f.last_hit_by } else { NONE };
    events.push(Event::Knockout { fighter: i as u8, by, at: f.pos, kind });
    let decided = state.phase == Phase::Finish;
    if credited && !decided {
        let kos = &mut state.fighters[usize::from(by)].stats.kos;
        *kos = kos.saturating_add(1);
    }
    let endless = state.rules.training;
    combat::release_ties(state, i);
    let f = &mut state.fighters[i];
    if !decided {
        f.stats.falls = f.stats.falls.saturating_add(1);
        f.stats.self_destructs = f.stats.self_destructs.saturating_add(u8::from(!credited));
        if !endless {
            f.stocks -= 1;
            if f.stocks == 0 {
                f.stats.out_at = tick;
            }
        }
    }
    let (action, frames) = match kind {
        Knockout::Star => (Action::StarKo, STAR_KO_FRAMES),
        Knockout::Screen => (Action::ScreenKo, STAR_KO_FRAMES),
        _ => (Action::Dead, RESPAWN_DELAY),
    };
    f.start_late(action, frames);
    f.clear_launch();
    f.vel = Vec2::ZERO;
    f.push = 0.0;
    f.percent = 0.0;
    f.stale = [StaleMove::default(); 9];
    f.strokes = 0;
    f.strokes_by = NONE;
    f.last_hit_by = NONE;
    f.floor = NONE;
    f.ledge_grabs = 0;
    f.trumped = false;
    f.wall_jumps = 0;
    f.footstools = 0;
    f.consecutive_hits = 0;
    f.hitlag = 0;
    f.jump_rise = 0;
    f.dodge_stale = 0;
    f.shield = SHIELD_MAX;
}

/// Star KO flight, waiting, the way down on the platform, and leaving it.
fn between_stocks(data: &GameData, stage: &StageDef, state: &mut MatchState, i: usize, events: &mut Events) {
    let alone = state.phase == Phase::Finish;
    let f = &mut state.fighters[i];
    let def = &data.fighters[usize::from(f.def)];
    let home = stage.respawns.get(i).copied().unwrap_or(vec2(0.0, 60.0));
    match f.action {
        Action::StarKo | Action::ScreenKo => {
            f.frame += 1;
            if f.frame > f.length {
                f.start(Action::Dead, RESPAWN_DELAY);
            }
        }
        Action::Dead => {
            f.frame += 1;
            if f.frame <= f.length || alone {
                return;
            }
            if f.stocks == 0 {
                f.start_late(Action::Out, 0);
                return;
            }
            f.start(Action::RespawnDescent, RESPAWN_DESCENT);
            f.restore_air_options(def);
            f.pos = vec2(home.x, stage.camera.top);
            f.last_pos = f.pos;
            f.facing = if home.x > 0.0 { -1.0 } else { 1.0 };
            events.push(Event::Respawned { fighter: i as u8, at: home });
        }
        Action::RespawnDescent => {
            f.frame += 1;
            let t = f32::from(f.frame.min(f.length)) / f32::from(f.length);
            let eased = 1.0 - (1.0 - t) * (1.0 - t);
            f.pos.y = stage.camera.top + (home.y - stage.camera.top) * eased;
            if f.frame > f.length {
                f.start(Action::RespawnWait, RESPAWN_WAIT);
                f.pos = home;
                f.input.clear();
            }
        }
        Action::RespawnWait => {
            f.frame += 1;
            let raw = f.input;
            let moved = raw.pressed != 0 || raw.stick.length() > RESPAWN_LEAVE_STICK || raw.cstick != Vec2::ZERO;
            if moved || f.frame > f.length {
                let (early, late) = RESPAWN_INVINCIBLE;
                let shrinking = f32::from(RESPAWN_WAIT - RESPAWN_GRACE);
                let waited = (f32::from(f.frame.saturating_sub(RESPAWN_GRACE)) / shrinking).min(1.0);
                let protection = f32::from(early) + (f32::from(late) - f32::from(early)) * waited;
                f.leave_ground();
                f.jumps_left = def.attributes.air_jumps;
                f.invincible = protection as u16 + 1;
                f.start_late(Action::Air, 0);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- result

fn finish(data: &GameData, state: &mut MatchState, events: &mut Events) {
    match state.phase {
        Phase::Countdown | Phase::Over => {}
        Phase::Finish => {
            if state.phase_ticks >= FINISH {
                set_phase(state, Phase::Over);
            }
        }
        Phase::Fight => {
            if state.rules.training {
                return;
            }
            let players = state.players();
            let alive = state.fighters[..players].iter().filter(|f| f.stocks > 0).count();
            if alive <= 1 && players > 1 {
                match state.fighters[..players].iter().position(|f| f.stocks > 0) {
                    Some(winner) => declare(state, winner as u8, events),
                    None => last_stock_tie(data, state, events),
                }
                return;
            }
            if state.rules.time == 0 || state.sudden_death {
                return;
            }
            state.time_left = state.time_left.saturating_sub(1);
            if state.time_left == 0 {
                time_up(data, state, events);
            }
        }
    }
}

fn declare(state: &mut MatchState, winner: u8, events: &mut Events) {
    state.winner = winner;
    set_phase(state, Phase::Finish);
    events.push(Event::MatchEnded { winner });
}

/// The last fighters fell on the same tick.
fn last_stock_tie(data: &GameData, state: &mut MatchState, events: &mut Events) {
    let tick = state.tick;
    let tied = tied_mask(state, |f| f.stats.out_at == tick);
    if state.sudden_death {
        let nth = state.rng.below(tied.count_ones());
        let winner = (0..MAX_FIGHTERS as u8).filter(|i| tied & 1 << i != 0).nth(nth as usize).unwrap_or(0);
        declare(state, winner, events);
    } else {
        begin_sudden_death(data, state, tied, events);
    }
}

fn time_up(data: &GameData, state: &mut MatchState, events: &mut Events) {
    let best = state.fighters[..state.players()].iter().map(|f| f.stocks).max().unwrap_or(0);
    let tied = tied_mask(state, |f| f.stocks == best);
    if tied.count_ones() == 1 {
        declare(state, tied.trailing_zeros() as u8, events);
    } else {
        begin_sudden_death(data, state, tied, events);
    }
}

fn tied_mask(state: &MatchState, tied: impl Fn(&Fighter) -> bool) -> u8 {
    let list = state.fighters[..state.players()].iter().enumerate();
    list.filter(|(_, f)| tied(f)).fold(0, |mask, (i, _)| mask | 1 << i)
}

/// One stock each at 300%.
fn begin_sudden_death(data: &GameData, state: &mut MatchState, tied: u8, events: &mut Events) {
    let stage = &data.stages[usize::from(state.stage)];
    state.sudden_death = true;
    state.projectiles = [Projectile::default(); MAX_PROJECTILES];
    for i in 0..state.players() {
        let old = state.fighters[i];
        // What is held stays known, so it does not count as a fresh press.
        let mut f =
            Fighter { def: old.def, controls: old.controls, stats: old.stats, input: old.input, ..Fighter::default() };
        f.input.clear();
        f.action_serial = old.action_serial;
        f.stats.stocks_before_sudden_death = old.stocks;
        if tied & 1 << i != 0 {
            let spawn = stage.spawns.get(i).copied().unwrap_or_default();
            f.stocks = 1;
            f.percent = SUDDEN_DEATH_PERCENT;
            f.pos = spawn;
            f.last_pos = spawn;
            f.facing = if spawn.x > 0.0 { -1.0 } else { 1.0 };
            f.touch_ground(floor_under(stage, spawn), &data.fighters[usize::from(f.def)]);
            f.start_late(Action::Idle, 0);
        }
        state.fighters[i] = f;
    }
    set_phase(state, Phase::Countdown);
    events.push(Event::SuddenDeath);
}
