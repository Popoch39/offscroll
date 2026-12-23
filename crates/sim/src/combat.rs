//! Who hits whom: clanks, shields, counters, grabs, and what each hit does.

use std::cmp::Ordering;

use crate::consts::*;
use crate::data::*;
use crate::events::{Event, Events};
use crate::fighter::{self, body};
use crate::flow::bottom_line;
use crate::input::button;
use crate::knockback::{self as kb, HitstunClock, KnockbackInput, ShieldClass};
use crate::math::{Capsule, Vec2, angle_of, polar, sign, vec2};
use crate::projectile;
use crate::state::*;

/// Where a hit comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Fighter(u8),
    Projectile(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub source: Source,
    /// Fighter credited with the damage.
    pub owner: u8,
    pub victim: u8,
    pub def: HitDef,
    pub at: Vec2,
    pub mv: u8,
    /// See `Fighter::attack`.
    pub attack: u8,
    pub class: ShieldClass,
    /// Smash and special moves can spend a `Mechanic` bonus.
    pub heavy: bool,
    /// Smash charge and move bonuses, before staleness.
    pub base_damage: f32,
    pub stale: f32,
    /// Percent of the owner when the hit landed, for rage.
    pub owner_percent: f32,
    /// Enters the owner's stale queue.
    pub first: bool,
    pub knockback_scale: f32,
    pub short_hop: bool,
    /// Spends the strokes of a `Mechanic::Signature`. Its bonus is already counted.
    pub signed: bool,
    /// Horizontal launch direction.
    pub direction: f32,
    pub outcome: Outcome,
    /// Fighter who held the victim when the tick was judged, whatever has happened to it since.
    pub holder: u8,
}

impl Hit {
    /// Everything but the 1v1 bonus.
    fn damage(&self) -> f32 {
        self.base_damage * self.stale * if self.short_hop { SHORT_HOP_DAMAGE } else { 1.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Strike,
    Shield,
    Counter,
    /// Touched an invincible body: only the attacker feels it.
    Invincible,
    Wind,
}

/// Most hits resolved in one tick. Extra ones land on the next tick.
const MAX_HITS: usize = 32;

#[derive(Debug)]
struct Hits {
    list: [Option<Hit>; MAX_HITS],
    len: usize,
}

impl Hits {
    fn push(&mut self, hit: Hit) -> bool {
        if self.len == MAX_HITS {
            return false;
        }
        self.list[self.len] = Some(hit);
        self.len += 1;
        true
    }
}

pub fn resolve(data: &GameData, stage: &StageDef, state: &mut MatchState, events: &mut Events) {
    // Every meeting is found before any is settled, or the first ones would spare the attacks of the last ones.
    let mut clashes = Clashes::default();
    clank_fighters(data, state, events, &mut clashes);
    projectile::clank(data, state, events, &mut clashes);
    settle(data, state, events, &clashes);

    // Everything is gathered before anything is applied, so two attacks can trade.
    let mut hits = Hits { list: [None; MAX_HITS], len: 0 };
    gather_fighter_hits(data, state, &clashes, &mut hits);
    gather_projectile_hits(data, stage, state, &clashes, &mut hits, events);
    let reaches = gather_grabs(data, state);

    let list = &mut hits.list[..hits.len];
    order(list, state);
    if sign_hits(data, state, list) {
        order(list, state);
    }
    let mut struck = Struck::default();
    let mut counted = [false; MAX_FIGHTERS];
    // From the last: a body counts more than a shield in the stale queue.
    for hit in list.iter_mut().rev().flatten() {
        if hit.outcome == Outcome::Strike {
            struck.any |= 1 << hit.victim;
            if let Source::Fighter(a) = hit.source {
                struck.by[usize::from(hit.victim)] |= 1 << a;
            }
        }
        if let (Source::Fighter(a), Outcome::Strike | Outcome::Shield) = (hit.source, hit.outcome) {
            // One queue entry per use of a move, whatever the number of hits and victims.
            hit.first &= !counted[usize::from(a)];
            counted[usize::from(a)] |= hit.first;
        }
    }
    let mut shields = Shields::default();
    for hit in list.iter().flatten() {
        apply(data, stage, state, events, &mut shields, *hit);
    }
    resolve_grabs(data, state, events, reaches, &struck);
}

/// Attacks and shots that met on this tick, and what comes of it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Clashes {
    /// Bit per fighter that each fighter's attack has to spare until the next tick, whoever goes on.
    pub fighters: [u8; MAX_FIGHTERS],
    pub projectiles: [u8; MAX_PROJECTILES],
    /// Bit per fighter that each fighter's attack has met without beating: it is spent for them.
    spent: [u8; MAX_FIGHTERS],
    stopped: [Option<Stop>; MAX_FIGHTERS],
    pub destroyed: [bool; MAX_PROJECTILES],
}

/// How an attack that did not win a meeting ends. The strongest of its meetings decides.
#[derive(Clone, Copy, Debug)]
struct Stop {
    damage: f32,
    hitlag: u16,
    rebounds: bool,
}

impl Clashes {
    /// The attack of this fighter met one at least as strong. The freeze is the one of the stronger attack.
    pub fn stop(&mut self, fighter: usize, hit: &HitDef, strongest: f32, players: usize) {
        let hitlag = kb::hitlag(strongest, 1.0, hit.effect == Effect::Electric, false, false, players);
        let rebounds = hit.clank != Clank::Trample;
        let before = self.stopped[fighter].unwrap_or(Stop { damage: 0.0, hitlag: 0, rebounds: false });
        self.stopped[fighter] = Some(Stop {
            damage: before.damage.max(strongest),
            hitlag: before.hitlag.max(hitlag),
            rebounds: before.rebounds || rebounds,
        });
    }
}

/// What the shield of each fighter has already done on this tick, as bits per fighter.
#[derive(Clone, Copy, Debug, Default)]
struct Shields {
    parried: u8,
    broken: u8,
}

/// Who was struck on this tick, as bits per fighter.
#[derive(Clone, Copy, Debug, Default)]
struct Struck {
    any: u8,
    /// For each victim, the fighters whose own attack hit it.
    by: [u8; MAX_FIGHTERS],
}

/// The strongest smash or special of a fighter on a victim that carries all its strokes spends them. Judged before any
/// hit lands: the bonus counts in the order, and no other hit of this tick can wipe the strokes first.
fn sign_hits(data: &GameData, state: &MatchState, hits: &mut [Option<Hit>]) -> bool {
    let mut signed = [0u8; MAX_FIGHTERS];
    for hit in hits.iter_mut().rev().flatten() {
        let (v, o) = (usize::from(hit.victim), usize::from(hit.owner));
        let mechanic = data.fighters[usize::from(state.fighters[o].def)].mechanic;
        let Mechanic::Signature { strokes, damage, knockback } = mechanic else { continue };
        let victim = &state.fighters[v];
        let complete = victim.strokes_by == hit.owner && victim.stroke_count() >= strokes.min(MAX_STROKES);
        if complete && hit.heavy && hit.outcome == Outcome::Strike && signed[o] & 1 << v == 0 {
            signed[o] |= 1 << v;
            hit.signed = true;
            hit.base_damage *= damage;
            hit.knockback_scale *= knockback;
        }
    }
    signed != [0; MAX_FIGHTERS]
}

/// Shields first, so a body struck on the same tick is launched whatever its shield has stopped. Then weakest first, so
/// the strongest of several hits on one victim decides its launch. The first hit on a counter decides its answer, so
/// those go the other way. Equal hits take turns with the tick, so no player slot is favoured.
fn order(hits: &mut [Option<Hit>], state: &MatchState) {
    let flip = if odd(state.tick) { u8::MAX } else { 0 };
    let key = |h: &Hit| {
        let (rank, way) = match h.outcome {
            Outcome::Shield => (0, 1.0),
            Outcome::Counter => (1, -1.0),
            Outcome::Strike | Outcome::Invincible | Outcome::Wind => (2, 1.0),
        };
        // Two shots of the same fighter: the oldest first.
        let serial = match h.source {
            Source::Fighter(_) => 0,
            Source::Projectile(p) => state.projectiles[usize::from(p)].serial,
        };
        let strength = [h.damage() * way, (h.def.base + h.def.growth) * way];
        (rank, strength, (h.owner ^ flip, h.victim ^ flip, serial))
    };
    hits.sort_unstable_by(|a, b| {
        let (Some(a), Some(b)) = (a, b) else { return Ordering::Equal };
        let (x, y) = (key(a), key(b));
        let [strength, knockback] = [0, 1].map(|i| x.1[i].total_cmp(&y.1[i]));
        x.0.cmp(&y.0).then(strength).then(knockback).then(x.2.cmp(&y.2))
    });
}

/// Settles a perfect tie between two fighters without always favouring the same player.
pub(crate) fn odd(tick: u32) -> bool {
    tick & 1 == 1
}

// ---------------------------------------------------------------- shapes

/// Active hitboxes of a fighter in the world, as (hitbox, current shape, swept shape).
fn active_hitboxes<'a>(
    data: &'a GameData,
    f: &Fighter,
) -> impl Iterator<Item = (&'a HitboxDef, Capsule, Capsule)> + use<'a> {
    let def = &data.fighters[usize::from(f.def)];
    let (frame, pos, last_pos, facing, grounded) = (f.frame, f.pos, f.last_pos, f.facing, f.grounded());
    let live = f.action == Action::Move && f.hitlag == 0 && !f.frozen && !f.charging;
    let hitboxes = if live { def.moves.get(usize::from(f.mv)).map_or(&[][..], |m| &m.hitboxes) } else { &[] };
    let active = move |h: &&HitboxDef| frame >= h.frames.0 && frame <= h.frames.1 && h.when.allows(grounded);
    hitboxes.iter().filter(active).filter_map(move |h| {
        let index = usize::from(frame - h.frames.0);
        let shape = h.shapes.get(index).or(h.shapes.last())?.placed(pos, facing);
        let swept = match index.checked_sub(1).and_then(|i| h.shapes.get(i)) {
            Some(before) => {
                let before = before.placed(last_pos, facing);
                Capsule { a: before.center(), b: shape.center(), r: before.r.min(shape.r) }
            }
            None => shape,
        };
        Some((h, shape, swept))
    })
}

/// Hitboxes for the training mode display.
pub fn visible_hitboxes<'a>(
    data: &'a GameData,
    f: &Fighter,
) -> impl Iterator<Item = (&'a HitboxDef, Capsule)> + use<'a> {
    let mut shown = *f;
    shown.hitlag = 0;
    shown.frozen = false;
    active_hitboxes(data, &shown).map(|(h, shape, _)| (h, shape))
}

/// Hurtboxes of a fighter in the world.
pub fn hurtboxes<'a>(data: &'a GameData, f: &Fighter) -> impl Iterator<Item = Capsule> + use<'a> {
    let def = &data.fighters[usize::from(f.def)];
    let pose = crate::pose::pose(f, def);
    let (pos, facing) = (f.pos, f.facing);
    let shapes = def.animations.get(pose.anim).map_or(&[][..], |a| a.hurtboxes_at(pose.frame));
    shapes.iter().map(move |c| c.placed(pos, facing))
}

pub fn shield_shape(data: &GameData, f: &Fighter) -> Option<Capsule> {
    let up = matches!(f.action, Action::Shield | Action::ShieldStun);
    let parrying = f.action == Action::ShieldDrop && f.frame <= PARRY_WINDOW;
    if !up && !parrying {
        return None;
    }
    let a = &data.fighters[usize::from(f.def)].attributes;
    let share = if parrying { 1.0 } else { SHIELD_MIN_SIZE + f.shield / SHIELD_MAX * (1.0 - SHIELD_MIN_SIZE) };
    let center = f.pos + vec2(0.0, a.height * 0.5) + f.shield_tilt * (a.shield_radius * SHIELD_TILT);
    Some(Capsule::circle(center, a.shield_radius * share))
}

fn can_parry(f: &Fighter) -> bool {
    f.action == Action::ShieldDrop && f.frame >= 1 && f.frame <= PARRY_WINDOW && f.parry_lock == 0
}

fn touch(shape: Capsule, swept: Capsule, target: Capsule) -> Option<Vec2> {
    if shape.overlaps(target) {
        Some(shape.contact(target))
    } else if swept.overlaps(target) {
        Some(swept.contact(target))
    } else {
        None
    }
}

// ---------------------------------------------------------------- damage

/// Damage of a fighter's hitbox with charge and move bonuses, before staleness.
fn base_damage(f: &Fighter, hit: &HitDef) -> f32 {
    let charge = 1.0 + CHARGE_BONUS * f32::from(f.charge.min(CHARGE_FRAMES)) / f32::from(CHARGE_FRAMES);
    let damage = if f.counter_damage > 0.0 { f.counter_damage } else { hit.damage };
    damage * charge * f.power
}

pub fn stale_of(f: &Fighter, mv: u8) -> f32 {
    kb::stale_multiplier(f.stale.iter().map(|s| (s.mv == mv && s.mv != NONE, s.on_shield)))
}

fn push_stale(f: &mut Fighter, mv: u8, on_shield: bool) {
    f.stale.rotate_right(1);
    f.stale[0] = StaleMove { mv, on_shield };
}

/// Damage used by clanks, hitlag and shields: everything but the 1v1 bonus.
pub(crate) fn attack_damage(f: &Fighter, hit: &HitDef) -> f32 {
    base_damage(f, hit) * f.staleness * if f.short_hop_attack { SHORT_HOP_DAMAGE } else { 1.0 }
}

// ---------------------------------------------------------------- clanks

fn is_ground_attack(f: &Fighter, def: &FighterDef) -> bool {
    f.grounded()
        && f.action == Action::Move
        && def.moves.get(usize::from(f.mv)).is_some_and(|m| m.kind != MoveKind::Aerial)
}

/// Two grounded attacks meeting: both rebound, or the clearly stronger one goes through.
fn clank_fighters(data: &GameData, state: &MatchState, events: &mut Events, clashes: &mut Clashes) {
    for i in 0..MAX_FIGHTERS {
        for j in i + 1..MAX_FIGHTERS {
            let (a, b) = (&state.fighters[i], &state.fighters[j]);
            // A pummel or a throw goes on whatever its hitbox meets.
            let ground = |f: &Fighter| f.partner == NONE && is_ground_attack(f, &data.fighters[usize::from(f.def)]);
            if !a.is_present() || !b.is_present() || !ground(a) || !ground(b) {
                continue;
            }
            let clanks = |h: &HitboxDef| h.kind == HitKind::Strike && h.hit.clank != Clank::Transcendent;
            let mut meeting = None;
            'search: for (ha, sa, wa) in active_hitboxes(data, a).filter(|(h, ..)| clanks(h)) {
                for (hb, sb, wb) in active_hitboxes(data, b).filter(|(h, ..)| clanks(h)) {
                    let used = a.hit_mask[usize::from(ha.group & 7)] & 1 << j != 0
                        || b.hit_mask[usize::from(hb.group & 7)] & 1 << i != 0;
                    if !used && (sa.overlaps(sb) || wa.overlaps(wb)) {
                        meeting = Some((ha.hit, hb.hit, sa.contact(sb)));
                        break 'search;
                    }
                }
            }
            let Some((ha, hb, at)) = meeting else { continue };
            let (da, db) = (attack_damage(a, &ha), attack_damage(b, &hb));
            let strongest = da.max(db);
            events.push(Event::Clanked { at, damage: strongest });
            for (me, other, mine, theirs, hit) in [(i, j, da, db, ha), (j, i, db, da, hb)] {
                clashes.fighters[me] |= 1 << other;
                if mine - theirs <= CLANK_DIFFERENCE {
                    clashes.spent[me] |= 1 << other;
                    clashes.stop(me, &hit, strongest, state.players());
                }
            }
        }
    }
}

/// Applies what the meetings of this tick have decided.
fn settle(data: &GameData, state: &mut MatchState, events: &mut Events, clashes: &Clashes) {
    for (i, f) in state.fighters.iter_mut().enumerate() {
        for mask in &mut f.hit_mask {
            *mask |= clashes.spent[i];
        }
        let Some(stop) = clashes.stopped[i] else { continue };
        if stop.rebounds {
            f.start_late(Action::Rebound, kb::rebound(stop.damage));
            f.vel.x = -f.facing * CLANK_RECOIL;
        }
        f.hitlag = stop.hitlag;
        f.hitlag_total = stop.hitlag;
    }
    for p in (0..MAX_PROJECTILES).filter(|p| clashes.destroyed[*p]) {
        projectile::end(data, state, p, events);
    }
}

// ---------------------------------------------------------------- gathering

fn target_matches(target: Target, victim: &Fighter) -> bool {
    match target {
        Target::Any => true,
        Target::Grounded => victim.grounded(),
        Target::Airborne => !victim.grounded(),
    }
}

fn gather_fighter_hits(data: &GameData, state: &mut MatchState, clashes: &Clashes, hits: &mut Hits) {
    for a in 0..MAX_FIGHTERS {
        let attacker = state.fighters[a];
        if attacker.action != Action::Move {
            continue;
        }
        let def = &data.fighters[usize::from(attacker.def)];
        let Some(mv) = def.moves.get(usize::from(attacker.mv)) else { continue };
        for v in 0..MAX_FIGHTERS {
            let victim = state.fighters[v];
            // A throw hits the held fighter when it lets go, and a pummel hits nobody else.
            let held_by_me = attacker.partner == v as u8;
            let pummels = mv.kind == MoveKind::Pummel;
            let spared = (held_by_me && mv.kind == MoveKind::Throw) || (pummels && !held_by_me);
            if v == a || !victim.is_present() || spared || clashes.fighters[a] & 1 << v != 0 {
                continue;
            }
            let mut best: Option<(u8, u8, Hit)> = None;
            for (h, shape, swept) in active_hitboxes(data, &attacker) {
                let used = attacker.hit_mask[usize::from(h.group & 7)] & 1 << v != 0;
                if h.kind == HitKind::Grab || used || best.as_ref().is_some_and(|(id, ..)| *id <= h.id) {
                    continue;
                }
                // A pummel cannot miss.
                let touched = if pummels {
                    Some((Outcome::Strike, shape.contact(Capsule::circle(center_of(data, &victim), 0.0))))
                } else {
                    outcome(data, &victim, &h.hit, shape, swept)
                };
                let Some((outcome, at)) = touched else { continue };
                let outcome = match (h.kind, outcome) {
                    (HitKind::Wind, Outcome::Invincible) => continue,
                    (HitKind::Wind, _) => Outcome::Wind,
                    _ => outcome,
                };
                let mut direction = match h.hit.direction {
                    Direction::Forward => attacker.facing,
                    Direction::Backward => -attacker.facing,
                    Direction::Away | Direction::Toward => {
                        let away = sign(victim.pos.x - attacker.pos.x);
                        let away = if away == 0.0 { attacker.facing } else { away };
                        if h.hit.direction == Direction::Toward { -away } else { away }
                    }
                };
                let mut hit_def = h.hit;
                if hit_def.angle == 362 {
                    (hit_def.angle, direction) = aimed(center_of(data, &victim) - shape.center());
                } else if (363..=368).contains(&hit_def.angle) {
                    (hit_def, direction) = autolink(hit_def, &attacker, shape.center(), center_of(data, &victim));
                }
                let class = match mv.kind {
                    MoveKind::Smash => ShieldClass::Smash,
                    MoveKind::Aerial => ShieldClass::Aerial,
                    _ => ShieldClass::Normal,
                };
                let hit = Hit {
                    source: Source::Fighter(a as u8),
                    owner: a as u8,
                    victim: v as u8,
                    def: hit_def,
                    at,
                    mv: attacker.mv,
                    attack: attacker.attack,
                    class,
                    heavy: matches!(mv.kind, MoveKind::Smash | MoveKind::Special),
                    base_damage: base_damage(&attacker, &h.hit),
                    stale: attacker.staleness,
                    owner_percent: attacker.percent,
                    first: !attacker.counted,
                    knockback_scale: attacker.power_knockback,
                    short_hop: attacker.short_hop_attack,
                    signed: false,
                    direction,
                    outcome,
                    holder: held_by(&victim),
                };
                best = Some((h.id, h.group, hit));
            }
            if let Some((_, group, hit)) = best
                && hits.push(hit)
            {
                state.fighters[a].hit_mask[usize::from(group & 7)] |= 1 << v;
            }
        }
    }
}

/// The fighter who holds this one, `NONE` for nobody.
fn held_by(f: &Fighter) -> u8 {
    if f.action == Action::Grabbed { f.partner } else { NONE }
}

/// Angle and speed that carry the victim along with a moving multi-hit.
fn autolink(mut hit: HitDef, attacker: &Fighter, center: Vec2, victim: Vec2) -> (HitDef, f32) {
    // What it covered on this tick: along an underside, the speed still points up.
    let moved = attacker.pos - attacker.last_pos;
    let pull = (center - victim) * AUTOLINK_PULL + moved * AUTOLINK_FOLLOW;
    let speed = pull.length();
    let (angle, direction) = aimed(pull);
    hit.angle = angle;
    hit.set = 0.0;
    hit.growth = 0.0;
    hit.base = (speed / LAUNCH_SPEED).clamp(AUTOLINK_KNOCKBACK.0, AUTOLINK_KNOCKBACK.1);
    (hit, direction)
}

fn center_of(data: &GameData, f: &Fighter) -> Vec2 {
    f.pos + vec2(0.0, data.fighters[usize::from(f.def)].attributes.height * 0.5)
}

/// Launch angle and side that follow a vector. Straight up when it is too short to have a direction.
fn aimed(v: Vec2) -> (u16, f32) {
    let side = if v.x < 0.0 { -1.0 } else { 1.0 };
    let angle = if v.length() > 1e-3 { angle_of(v.faced(side)).round() as u16 % 360 } else { 90 };
    (angle, side)
}

/// What a hitbox touches first on a victim: shield, counter, then body.
fn outcome(data: &GameData, victim: &Fighter, hit: &HitDef, shape: Capsule, swept: Capsule) -> Option<(Outcome, Vec2)> {
    if victim.action.is_respawning() || victim.is_untouchable() {
        return None;
    }
    if let Some(shield) = shield_shape(data, victim)
        && (victim.action != Action::ShieldDrop || can_parry(victim))
        && let Some(at) = touch(shape, swept, shield)
    {
        return Some((Outcome::Shield, at));
    }
    if !target_matches(hit.target, victim) {
        return None;
    }
    let at = hurtboxes(data, victim).find_map(|body| touch(shape, swept, body))?;
    if victim.invincible > 0 {
        Some((Outcome::Invincible, at))
    } else if victim.counter_left > 0 && hit.damage > 0.0 {
        Some((Outcome::Counter, at))
    } else {
        Some((Outcome::Strike, at))
    }
}

fn gather_projectile_hits(
    data: &GameData,
    stage: &StageDef,
    state: &mut MatchState,
    clashes: &Clashes,
    hits: &mut Hits,
    events: &mut Events,
) {
    for p in 0..MAX_PROJECTILES {
        let shot = state.projectiles[p];
        let Some(def) = projectile::definition(data, &shot) else { continue };
        if !shot.active || shot.age <= def.delay {
            continue;
        }
        let shape = projectile::shape(def, &shot);
        let swept = Capsule { a: shot.last_pos, b: shot.pos, r: shape.r };
        // Closest to where the shot comes from first, so a shot that cannot pierce stops on the right body.
        let mut victims = [0, 1, 2, 3];
        victims.sort_unstable_by(|&a: &usize, &b| {
            let distance = |v: usize| (center_of(data, &state.fighters[v]) - shot.last_pos).length_squared();
            distance(a).total_cmp(&distance(b)).then(if odd(state.tick) { b.cmp(&a) } else { a.cmp(&b) })
        });
        for v in victims {
            let victim = state.fighters[v];
            let spared = (shot.hit_mask | clashes.projectiles[p]) & 1 << v != 0;
            if !victim.is_present() || v == usize::from(shot.owner) || spared {
                continue;
            }
            let Some((outcome, at)) = outcome(data, &victim, &def.hit, shape, swept) else { continue };
            // Being drawn in must not save anyone from a launch that KOs.
            if def.hit.direction == Direction::Toward && leaves(stage, &victim, &data.fighters[usize::from(victim.def)])
            {
                continue;
            }
            let stale = stale_of(&state.fighters[usize::from(shot.owner)], shot.mv);
            let reflectable = def.reflectable && def.hit.damage * shot.power * stale <= REFLECT_MAX_DAMAGE;
            if victim.reflect_left > 0 && outcome != Outcome::Shield && reflectable {
                projectile::reflect(data, state, p, v, events);
                break;
            }
            let along = sign(shot.vel.x);
            let away = sign(victim.pos.x - shot.pos.x);
            let owner = &state.fighters[usize::from(shot.owner)];
            let toward = sign(owner.pos.x - victim.pos.x);
            let direction = match def.hit.direction {
                Direction::Toward if toward != 0.0 => toward,
                Direction::Toward => -owner.facing,
                Direction::Away if away != 0.0 => away,
                Direction::Backward => -shot.facing,
                _ if along != 0.0 => along,
                _ => shot.facing,
            };
            let hit = Hit {
                source: Source::Projectile(p as u8),
                owner: shot.owner,
                victim: v as u8,
                def: def.hit,
                at,
                mv: shot.mv,
                attack: shot.attack,
                class: ShieldClass::Projectile,
                heavy: true,
                base_damage: def.hit.damage * shot.power,
                stale,
                owner_percent: state.fighters[usize::from(shot.owner)].percent,
                first: !shot.counted,
                knockback_scale: 1.0,
                short_hop: false,
                signed: false,
                direction,
                outcome,
                holder: held_by(&victim),
            };
            if hits.push(hit) {
                state.projectiles[p].hit_mask |= 1 << v;
            }
            if !def.pierces {
                break;
            }
        }
    }
}

// ---------------------------------------------------------------- applying

fn apply(
    data: &GameData,
    stage: &StageDef,
    state: &mut MatchState,
    events: &mut Events,
    shields: &mut Shields,
    hit: Hit,
) {
    let players = state.players();
    let electric = hit.def.effect == Effect::Electric;
    let damage = hit.damage();

    match hit.outcome {
        Outcome::Strike => strike(data, stage, state, events, hit, damage),
        Outcome::Shield => block(data, state, events, shields, &hit, damage),
        Outcome::Counter => {
            let v = usize::from(hit.victim);
            let def = &data.fighters[usize::from(state.fighters[v].def)];
            let counter = def.moves.get(usize::from(state.fighters[v].mv)).and_then(|m| {
                m.events.iter().find_map(|e| match e.kind {
                    EventKind::Counter { multiplier, min, max, next, .. } => Some((multiplier, min, max, next)),
                    _ => None,
                })
            });
            // Toward the attacker, wherever its hit launches. A shot may come from far behind its owner.
            let toward = match hit.source {
                Source::Fighter(a) => sign(state.fighters[usize::from(a)].pos.x - state.fighters[v].pos.x),
                Source::Projectile(_) if hit.def.direction == Direction::Toward => hit.direction,
                Source::Projectile(_) => -hit.direction,
            };
            if let Some((multiplier, min, max, next)) = counter {
                let f = &mut state.fighters[v];
                f.facing = if toward != 0.0 { toward } else { f.facing };
                f.chain_move(next, def, v, events);
                f.frame = 0;
                f.counter_damage = (damage * multiplier).clamp(min, max);
                // One more: it is counted down before the first frame after the freeze.
                f.intangible = f.intangible.max(COUNTER_INTANGIBLE + 1);
                f.hitlag = COUNTER_HITLAG;
                f.hitlag_total = COUNTER_HITLAG;
                events.push(Event::Countered { fighter: hit.victim, at: hit.at });
            }
            freeze_source(state, hit.source, COUNTER_HITLAG);
        }
        Outcome::Invincible => {
            let lag = kb::hitlag(damage, hit.def.hitlag, electric, false, false, players);
            freeze_source(state, hit.source, lag);
            events.push(Event::Armored { victim: hit.victim, at: hit.at });
        }
        Outcome::Wind => {
            let v = &mut state.fighters[usize::from(hit.victim)];
            let push = polar(f32::from(hit.def.angle % 360), hit.def.base * LAUNCH_SPEED).faced(hit.direction);
            if v.partner != NONE {
                // Held in place.
            } else if v.grounded() {
                v.push = push.x;
            } else {
                v.vel += push;
            }
        }
    }
    if let Source::Projectile(p) = hit.source {
        projectile::after_hit(data, state, usize::from(p), events);
    }
}

fn freeze_source(state: &mut MatchState, source: Source, frames: u16) {
    match source {
        Source::Fighter(a) => {
            let f = &mut state.fighters[usize::from(a)];
            if frames > f.hitlag {
                f.hitlag = frames;
                f.hitlag_total = frames;
            }
            // In a trade, the attack may be over already.
            f.connected |= f.action == Action::Move;
        }
        Source::Projectile(_) => {}
    }
}

fn credit(state: &mut MatchState, hit: &Hit, on_shield: bool) {
    if !hit.first {
        return;
    }
    if let Source::Projectile(p) = hit.source {
        // Each shot counts once, even when it hits several fighters on the same tick.
        let shot = &mut state.projectiles[usize::from(p)];
        if shot.counted {
            return;
        }
        shot.counted = true;
    } else {
        // In a trade, the attack may be over already.
        let f = &mut state.fighters[usize::from(hit.owner)];
        f.counted |= f.action == Action::Move;
    }
    push_stale(&mut state.fighters[usize::from(hit.owner)], hit.mv, on_shield);
}

fn block(data: &GameData, state: &mut MatchState, events: &mut Events, shields: &mut Shields, hit: &Hit, damage: f32) {
    let players = state.players();
    let v = usize::from(hit.victim);
    let def = &data.fighters[usize::from(state.fighters[v].def)];
    let electric = hit.def.effect == Effect::Electric;
    let (parried, broken) = (shields.parried & 1 << v != 0, shields.broken & 1 << v != 0);
    let parried = parried || can_parry(&state.fighters[v]);
    let lag = kb::hitlag(damage, hit.def.hitlag, electric, true, false, players);
    let melee = matches!(hit.source, Source::Fighter(_));
    let (push_defender, push_attacker) = kb::shield_pushback(damage, hit.class, hit.def.shieldstun, parried);
    credit(state, hit, true);

    let f = &mut state.fighters[v];
    if !broken {
        f.push = push_defender * hit.direction;
    }
    if broken {
        // The shield is gone: this hit only stops its attacker.
    } else if parried {
        shields.parried |= 1 << v;
        f.start_late(Action::Idle, 0);
        f.shield_tilt = Vec2::ZERO;
        let freeze = lag.saturating_add_signed(match (melee, hit.def.indirect) {
            (true, false) => PARRY_HITLAG_DIRECT,
            (true, true) => PARRY_HITLAG_INDIRECT,
            (false, _) => PARRY_HITLAG_PROJECTILE,
        });
        f.hitlag = freeze.max(f.hitlag);
        f.hitlag_total = f.hitlag;
        f.intangible = f.intangible.max(1);
        events.push(Event::Parried { attacker: hit.owner, victim: hit.victim, at: hit.at });
    } else {
        f.shield -= (damage + hit.def.shield_damage) * SHIELD_DAMAGE;
        if f.shield <= 0.0 {
            shields.broken |= 1 << v;
            fighter::break_shield(f, v, def, events);
        } else {
            let stun = kb::shieldstun(damage, hit.class, hit.def.shieldstun);
            // Two hits on the same frame: the longer stun wins.
            let same_tick = f.action == Action::ShieldStun && f.frame == 0 && !f.frozen;
            let stun = if same_tick { stun.max(f.length) } else { stun };
            f.start_late(Action::ShieldStun, stun);
            f.blocked_hits = f.blocked_hits.saturating_add(1);
            f.shield_regen_delay = SHIELD_REGEN_DELAY;
            f.hitlag = lag.max(f.hitlag);
            f.hitlag_total = f.hitlag;
            f.sdi_clock = 0;
            f.sdi_count = 0;
            f.sdi_queued = Vec2::ZERO;
            events.push(Event::Shielded { attacker: hit.owner, victim: hit.victim, at: hit.at, damage });
        }
    }
    freeze_source(state, hit.source, lag + if parried && melee { PARRY_HITLAG_ATTACKER } else { 0 });
    if let Source::Fighter(a) = hit.source {
        state.fighters[usize::from(a)].push = -push_attacker * hit.direction;
    }
}

fn strike(data: &GameData, stage: &StageDef, state: &mut MatchState, events: &mut Events, hit: Hit, damage: f32) {
    let players = state.players();
    let rules = state.rules;
    let (v, o) = (usize::from(hit.victim), usize::from(hit.owner));
    let electric = hit.def.effect == Effect::Electric;

    let owner_def = &data.fighters[usize::from(state.fighters[o].def)];
    if let Mechanic::Signature { strokes, .. } = owner_def.mechanic {
        let strokes = strokes.min(MAX_STROKES);
        let f = &mut state.fighters[v];
        if f.strokes_by != hit.owner {
            f.strokes = 0;
            f.strokes_by = hit.owner;
        }
        if hit.signed {
            f.strokes = 0;
        } else if f.stroke_count() < strokes {
            f.paint_stroke(hit.attack);
        }
    }

    credit(state, &hit, false);
    let bonus = if players == 2 && !rules.training { ONE_VS_ONE_DAMAGE } else { 1.0 };
    let dealt = damage * bonus;
    let tick = state.tick;

    let owner = &mut state.fighters[o];
    owner.stats.dealt += dealt;
    gain_meter(owner, rules, dealt * METER_DEALT);

    let victim_def = &data.fighters[usize::from(state.fighters[v].def)];
    let a = &victim_def.attributes;
    let f = &mut state.fighters[v];
    let crouching = f.action == Action::Crouch;
    let before = f.percent;
    f.percent = (f.percent + dealt).min(MAX_PERCENT);
    f.stats.taken += dealt;
    gain_meter(f, rules, dealt * METER_TAKEN);
    f.last_hit_by = hit.owner;
    f.last_hit_tick = tick;

    let modifiers = kb::rage(hit.owner_percent)
        * if crouching { CROUCH_KNOCKBACK } else { 1.0 }
        * rules.launch_rate
        * hit.knockback_scale;
    let knockback = kb::knockback(KnockbackInput {
        percent: (before + damage).min(MAX_PERCENT),
        base_damage: hit.base_damage,
        stale: hit.stale,
        weight: if hit.def.weight_independent { 100.0 } else { a.weight },
        growth: hit.def.growth,
        base: hit.def.base,
        set: hit.def.set,
        modifiers,
    });
    let lag = kb::hitlag(damage, hit.def.hitlag, electric, false, crouching, players);

    let armored = match f.armor {
        Armor::None => false,
        Armor::Super => true,
        Armor::Damage(limit) => damage <= limit,
        Armor::Knockback(limit) => knockback <= limit,
    };
    let harmless = knockback <= 0.0;
    // A pummel never breaks its own grab. Someone else has to hit hard enough.
    let held = hit.holder != NONE && {
        let mine = hit.holder == hit.owner;
        if !mine {
            f.hold_damage += damage;
        }
        mine || (damage < GRAB_BREAK_SINGLE && f.hold_damage < GRAB_BREAK_TOTAL)
    };
    if armored || harmless || held {
        if lag > f.hitlag && (held || !harmless) {
            f.hitlag = lag;
            f.hitlag_total = lag;
        }
        if armored {
            events.push(Event::Armored { victim: hit.victim, at: hit.at });
        } else {
            events.push(hit_event(&hit, damage, 0.0, 0.0, lag, false));
        }
        freeze_source(state, hit.source, lag);
        echo(data, state, &hit);
        return;
    }

    // A lying fighter hit weakly stays down.
    let downed = matches!(f.action, Action::Lying | Action::JabLock | Action::Bounce);
    let locks = downed
        && f.jab_locks < JAB_LOCK_MAX
        && knockback >= JAB_LOCK_KB
        && !kb::causes_tumble(knockback)
        && (hit.def.angle == 361 || hit.def.angle <= 30 || hit.def.angle >= 150);
    if locks {
        let locks = f.jab_locks + 1;
        let (short, long) = JAB_LOCK_FRAMES;
        f.start_late(Action::JabLock, if knockback >= JAB_LOCK_LONG_KB { long } else { short });
        f.jab_locks = locks;
        f.vel = vec2(hit.direction * knockback * LAUNCH_SPEED * JAB_LOCK_SLIDE, 0.0);
        f.hitlag = lag;
        f.hitlag_total = lag;
        events.push(hit_event(&hit, damage, knockback, 0.0, lag, false));
        freeze_source(state, hit.source, lag);
        echo(data, state, &hit);
        return;
    }

    let grounded = f.grounded();
    let mut angle = kb::launch_angle(hit.def.angle, knockback, grounded);
    let tumble = kb::causes_tumble(knockback);
    let meteor = kb::is_meteor(angle);
    let mut untechable = false;
    let mut stays_grounded = grounded && (angle == 0.0 || angle >= 180.0);
    if grounded && tumble && angle > 180.0 {
        // Bounces off the floor. Slower, but the hitstun does not change.
        angle = 360.0 - angle;
        untechable = true;
        stays_grounded = false;
    }
    let mut launch = kb::launch_velocity(knockback, angle, stays_grounded, a.gravity, hit.def.weight_independent)
        .faced(hit.direction);
    if stays_grounded {
        launch.y = 0.0;
    } else if untechable {
        launch *= METEOR_BOUNCE;
    }

    let is_set = hit.def.set > 0.0;
    let hitstun = kb::hitstun(knockback, hit.def.hitstun, is_set);
    let consecutive = f.consecutive_hits.saturating_add(1);
    let trips = stays_grounded
        && !meteor
        && f.action != Action::Trip
        && knockback > TRIP_KB
        && f.trip_lock == 0
        && state.rng.chance(TRIP_CHANCE + u32::from(hit.def.trip));
    release_ties(state, v);
    let f = &mut state.fighters[v];
    let frozen = f.hitlag.max(lag);
    if !stays_grounded && grounded {
        f.leave_ground();
        f.jumps_left = f.jumps_left.max(a.air_jumps);
        f.pos.y += 0.01;
    }
    if trips {
        f.start_late(Action::Trip, TRIP_MAX);
        f.intangible = TRIP_INTANGIBLE + 1;
        f.trip_lock = TRIP_COOLDOWN;
    } else {
        f.start_late(Action::Hitstun, hitstun);
        // Whatever protects it began on this very tick: a trip, a parry or a broken shield.
        f.intangible = 0;
    }
    f.clear_launch();
    f.vel = Vec2::ZERO;
    f.push = 0.0;
    f.jump_rise = 0;
    f.fast_fall = false;
    f.air_dodged = false;
    f.specials_spent = 0;
    f.airtime = 0;
    f.ledge_grabs = 0;
    f.ledge_lock = LEDGE_LOCKOUT_HIT;
    f.jab_locks = 0;
    f.hitlag = frozen;
    f.hitlag_total = frozen;
    if launch.x != 0.0 {
        f.facing = -sign(launch.x);
    }
    if trips {
        f.vel.x = launch.x;
        events.push(hit_event(&hit, damage, knockback, angle_of(launch), lag, false));
        freeze_source(state, hit.source, lag);
        echo(data, state, &hit);
        return;
    }
    f.launch = launch;
    f.launch_decay = kb::launch_decay(launch);
    f.launch_speed = launch.length();
    f.aim_body();
    f.tumble = tumble;
    // Fixed knockback is never sped up.
    f.clock = if is_set { HitstunClock::steady() } else { HitstunClock::tumble(knockback, hit.def.hitstun) };
    f.vertical = tumble && kb::is_vertical(angle);
    f.meteor = meteor && !grounded;
    f.untechable = untechable;
    f.hit_effect = hit.def.effect;
    f.sdi_scale = hit.def.sdi;
    f.sdi_clock = SDI_INTERVAL;
    f.sdi_count = 0;
    f.sdi_queued = Vec2::ZERO;
    f.sdi_ground = grounded;
    f.consecutive_hits = consecutive;
    f.pending_di = frozen > 0;
    if frozen == 0 && tumble {
        f.launch = kb::influence(f.launch, f.input.stick);
        f.launch_decay = kb::launch_decay(f.launch);
        f.launch_speed = f.launch.length();
    }

    let lethal = will_die(stage, f, victim_def);
    events.push(hit_event(&hit, damage, knockback, angle_of(launch), lag, lethal));
    freeze_source(state, hit.source, lag);
    echo(data, state, &hit);
}

fn hit_event(hit: &Hit, damage: f32, knockback: f32, angle: f32, hitlag: u16, lethal: bool) -> Event {
    Event::Hit {
        attacker: hit.owner,
        victim: hit.victim,
        at: hit.at,
        damage,
        knockback,
        angle,
        effect: hit.def.effect,
        hitlag,
        lethal,
        signed: hit.signed,
    }
}

fn gain_meter(f: &mut Fighter, rules: Rules, points: f32) {
    if rules.final_smash && f.meter_ready == 0 {
        f.meter = (f.meter + points.round() as u16).min(FINAL_SMASH_METER);
        if f.meter == FINAL_SMASH_METER {
            f.meter_ready = FINAL_SMASH_HOLD;
        }
    }
}

pub fn passive_meter(f: &mut Fighter, rules: Rules, tick: u32) {
    if tick.is_multiple_of(METER_TICKS) {
        gain_meter(f, rules, 1.0);
    }
    if f.meter_ready > 0 {
        f.meter_ready -= 1;
        if f.meter_ready == 0 {
            f.meter = 0;
        }
    }
}

/// Leaves a ledge, and a grab on both sides.
pub(crate) fn release_ties(state: &mut MatchState, i: usize) {
    let partner = usize::from(state.fighters[i].partner);
    state.fighters[i].ledge = NONE;
    state.fighters[i].partner = NONE;
    if let Some(other) = state.fighters.get_mut(partner)
        && usize::from(other.partner) == i
    {
        other.partner = NONE;
    }
}

/// Bell hits ring again, a delay after the victim leaves hitlag.
fn echo(data: &GameData, state: &mut MatchState, hit: &Hit) {
    if hit.def.effect != Effect::Toll || !matches!(hit.source, Source::Fighter(_)) {
        return;
    }
    let owner = state.fighters[usize::from(hit.owner)];
    if let Mechanic::Echo { projectile } = data.fighters[usize::from(owner.def)].mechanic {
        projectile::spawn(data, state, hit.owner, projectile, hit.at, 0.0, Some(hit));
    }
}

/// About to be launched, or on its way to a blast line.
fn leaves(stage: &StageDef, f: &Fighter, def: &FighterDef) -> bool {
    f.action == Action::Hitstun && (f.hitlag > 0 && f.pending_di || will_die(stage, f, def))
}

/// Follows the launch without DI until it crosses a blast line, touches ground, or loses its speed.
fn will_die(stage: &StageDef, f: &Fighter, def: &FighterDef) -> bool {
    if !f.tumble {
        return false;
    }
    let a = &def.attributes;
    let (mut pos, mut own, mut launch, mut clock) = (f.pos, f.vel.y, f.launch, f.clock);
    let (gravity, limit) =
        if f.vertical { (a.launch_gravity, VERTICAL_LAUNCH_FALL_SPEED) } else { (a.gravity, a.fall_speed) };
    let bottom = bottom_line(stage, f);
    for _ in f.frame..f.length {
        let mut steps = clock.advance();
        while steps > 0.0 {
            let dt = steps.min(1.0);
            steps -= dt;
            let from = pos;
            pos += (launch + vec2(0.0, own)) * dt;
            launch = kb::decay(launch, f.launch_decay, dt);
            own = (own - gravity * dt).max(-limit);
            if pos.x < stage.blast.left || pos.x > stage.blast.right || pos.y > stage.blast.top {
                return true;
            }
            if pos.y < bottom {
                return true;
            }
            let lands = |fl: &Floor| from.y >= fl.y && pos.y < fl.y && pos.x > fl.x0 && pos.x < fl.x1;
            if stage.floors.iter().any(lands) {
                return false;
            }
        }
    }
    false
}

// ---------------------------------------------------------------- throws

/// What one hitbox of a throw does to the fighter it holds, whatever its shape. None without anyone to hit.
fn hit_held(data: &GameData, state: &mut MatchState, by: u8, hitbox: u8) -> Option<Hit> {
    let attacker = state.fighters[usize::from(by)];
    let victim = attacker.partner;
    let held = |v: &Fighter| v.action == Action::Grabbed && v.partner == by;
    if !state.fighters.get(usize::from(victim)).is_some_and(held) {
        return None;
    }
    let def = &data.fighters[usize::from(attacker.def)];
    let hit = def.moves.get(usize::from(attacker.mv))?.hitboxes.get(usize::from(hitbox))?.hit;
    // Everyone has moved since the last tick: the hit lands where the hands are now.
    place(data, state, usize::from(victim));
    let direction = match hit.direction {
        Direction::Backward | Direction::Toward => -attacker.facing,
        _ => attacker.facing,
    };
    Some(Hit {
        source: Source::Fighter(by),
        owner: by,
        victim,
        def: hit,
        at: center_of(data, &state.fighters[usize::from(victim)]),
        mv: attacker.mv,
        attack: attacker.attack,
        class: ShieldClass::Normal,
        heavy: false,
        base_damage: hit.damage,
        stale: attacker.staleness,
        owner_percent: attacker.percent,
        first: !attacker.counted,
        knockback_scale: 1.0,
        short_hop: false,
        signed: false,
        direction,
        outcome: Outcome::Strike,
        holder: by,
    })
}

/// The `Blow` event of a throw: hurts the held fighter, freezes both, and keeps hold of it.
pub fn blow(data: &GameData, stage: &StageDef, state: &mut MatchState, by: u8, hitbox: u8, events: &mut Events) {
    if let Some(hit) = hit_held(data, state, by, hitbox) {
        apply(data, stage, state, events, &mut Shields::default(), hit);
    }
}

/// The `Release` event of a throw: hits the held fighter with the move's first hitbox.
pub fn throw(data: &GameData, stage: &StageDef, state: &mut MatchState, by: u8, events: &mut Events) {
    let Some(mut hit) = hit_held(data, state, by, 0) else { return };
    hit.def.hitlag = 0.0;
    hit.holder = NONE;
    let victim = hit.victim;
    let thrower = &mut state.fighters[usize::from(by)];
    thrower.partner = NONE;
    // The rest of the throw cannot hit the same fighter again.
    for mask in &mut thrower.hit_mask {
        *mask |= 1 << victim;
    }
    let v = &mut state.fighters[usize::from(victim)];
    v.partner = NONE;
    v.grab_immunity = GRAB_IMMUNITY;
    v.leave_ground();
    apply(data, stage, state, events, &mut Shields::default(), hit);
}

// ---------------------------------------------------------------- grabs

/// The fighter each grab reaches on this tick, `NONE` for no one. The nearest one when there are several.
fn gather_grabs(data: &GameData, state: &MatchState) -> [u8; MAX_FIGHTERS] {
    let mut reaches = [NONE; MAX_FIGHTERS];
    for (a, reach) in reaches.iter_mut().enumerate() {
        let attacker = &state.fighters[a];
        if attacker.action != Action::Move || attacker.partner != NONE {
            continue;
        }
        let mut nearest = f32::INFINITY;
        for (_, shape, swept) in active_hitboxes(data, attacker).filter(|(h, ..)| h.kind == HitKind::Grab) {
            for (v, victim) in state.fighters.iter().enumerate() {
                let distance = gap(attacker, victim);
                let size = if victim.grounded() { 1.0 } else { GRAB_AIRBORNE_SIZE };
                let [shape, swept] = [shape, swept].map(|s| Capsule { r: s.r * size, ..s });
                let closer = distance < nearest || (distance == nearest && odd(state.tick));
                if v != a
                    && closer
                    && can_be_grabbed(victim)
                    && hurtboxes(data, victim).any(|b| touch(shape, swept, b).is_some())
                {
                    nearest = distance;
                    *reach = v as u8;
                }
            }
        }
    }
    reaches
}

fn gap(a: &Fighter, b: &Fighter) -> f32 {
    (a.pos.x - b.pos.x).abs()
}

fn resolve_grabs(
    data: &GameData,
    state: &mut MatchState,
    events: &mut Events,
    mut reaches: [u8; MAX_FIGHTERS],
    struck: &Struck,
) {
    for (a, reach) in reaches.iter_mut().enumerate() {
        let v = *reach;
        if v == NONE {
            continue;
        }
        if struck.any & 1 << a != 0 {
            // The attack beats the grab, but its owner pays for having been caught.
            if struck.by[a] & 1 << v != 0 {
                let f = &mut state.fighters[usize::from(v)];
                f.percent = (f.percent + GRAB_BEATEN_DAMAGE).min(MAX_PERCENT);
                f.stats.taken += GRAB_BEATEN_DAMAGE;
            }
            *reach = NONE;
        } else if struck.any & 1 << v != 0
            || state.fighters[a].action != Action::Move
            || !can_be_grabbed(&state.fighters[usize::from(v)])
        {
            *reach = NONE;
        }
    }
    let mutual = |a: usize| reaches.get(usize::from(reaches[a])).is_some_and(|&back| usize::from(back) == a);
    for a in 0..MAX_FIGHTERS {
        let v = reaches[a];
        if v == NONE {
            continue;
        }
        let vi = usize::from(v);
        if mutual(a) {
            // Both grabbed each other: they bounce apart.
            if a < vi {
                let at = state.fighters[a].pos.lerp(state.fighters[vi].pos, 0.5) + vec2(0.0, 8.0);
                for i in [a, vi] {
                    let f = &mut state.fighters[i];
                    f.percent = (f.percent + GRAB_CLASH_DAMAGE).min(MAX_PERCENT);
                    f.start_late(Action::Rebound, GRAB_CLASH.1);
                    f.hitlag = GRAB_CLASH.0;
                    f.hitlag_total = GRAB_CLASH.0;
                    f.vel = vec2(-f.facing * GRAB_CLASH_RECOIL, 0.0);
                }
                events.push(Event::Clanked { at, damage: GRAB_CLASH_DAMAGE });
            }
            continue;
        }
        // A grab fails when its user or its target is caught up in another one, and the nearest of two grabbers wins.
        let caught = reaches.contains(&(a as u8));
        let mine = gap(&state.fighters[a], &state.fighters[vi]);
        let beaten = (0..MAX_FIGHTERS).any(|b| {
            let theirs = gap(&state.fighters[b], &state.fighters[vi]);
            b != a && reaches[b] == v && (theirs < mine || (theirs == mine && (b < a) != odd(state.tick)))
        });
        if caught || beaten || mutual(vi) {
            continue;
        }
        seize(data, state, events, a, vi);
        let f = &state.fighters[vi];
        let at = f.pos + vec2(0.0, body(f, &data.fighters[usize::from(f.def)]).height * 0.6);
        events.push(Event::Grabbed { attacker: a as u8, victim: v, at });
    }
    hold(data, state, events);
}

/// Fighter `a` takes hold of fighter `v`. A command grab goes straight on to its own throw.
fn seize(data: &GameData, state: &mut MatchState, events: &mut Events, a: usize, v: usize) {
    let apart = (state.fighters[v].pos - state.fighters[a].pos).faced(state.fighters[a].facing);
    let middle = data.fighters[usize::from(state.fighters[v].def)].attributes.height * 0.5;
    let holder = &mut state.fighters[a];
    let def = &data.fighters[usize::from(holder.def)];
    let follow_up = def.moves.get(usize::from(holder.mv)).and_then(|m| m.follow_up);
    if let Some(next) = follow_up.filter(|f| f.trigger == Trigger::Hit) {
        holder.chain_move(next.next, def, a, events);
        // The one it goes on to can differ on the ground.
        holder.frame = def.moves.get(usize::from(holder.mv)).map_or(0, |throw| reeled_from(throw, apart, middle));
    } else {
        holder.start_late(Action::GrabHold, 0);
    }
    holder.partner = v as u8;
    holder.vel = Vec2::ZERO;
    let facing = holder.facing;
    let f = &mut state.fighters[v];
    f.start_late(Action::Grabbed, 0);
    f.clear_launch();
    f.vel = Vec2::ZERO;
    f.push = 0.0;
    f.jump_rise = 0;
    f.hitlag = 0;
    f.partner = a as u8;
    f.facing = -facing;
    f.hold = (GRAB_HOLD_BASE + GRAB_HOLD_PER_PERCENT * f.percent).floor();
    f.hold_ticks = 0;
    f.hold_damage = 0.0;
    f.mash_jumps = 0;
    f.mash_lock = 0;
    f.restore_air_options(&data.fighters[usize::from(f.def)]);
}

/// Frames of a command throw to skip, so that it takes its victim from where it was caught: a short cast is reeled in
/// sooner than a long one. Never past the first thing the throw does to the victim, nor into the choice of another throw.
/// `apart` goes from the feet of the holder to those of the victim, whose middle is `middle` above.
fn reeled_from(throw: &MoveDef, apart: Vec2, middle: f32) -> u16 {
    let acts = |e: &&MoveEvent| matches!(e.kind, EventKind::Blow(_) | EventKind::Release);
    let first = throw.events.iter().find(acts).map_or(0, |e| e.frame);
    let first = throw.choice.map_or(first, |c| first.min(c.window.0));
    let off = |c: &Carry| (c.at - vec2(0.0, middle * c.middle) - apart).length();
    // `carry` starts on frame 1. A cast at full length skips nothing, not even what happens on that frame.
    let reel = (1..first).zip(&throw.carry);
    reel.min_by(|a, b| off(a.1).total_cmp(&off(b.1))).map_or(0, |(frame, _)| if frame == 1 { 0 } else { frame })
}

fn can_be_grabbed(f: &Fighter) -> bool {
    f.is_present()
        && f.grab_immunity == 0
        && f.intangible == 0
        && f.invincible == 0
        && f.partner == NONE
        && !f.action.is_respawning()
        && !f.action.is_on_ledge()
        && !matches!(f.action, Action::Grabbed | Action::Lying | Action::Bounce | Action::JabLock)
}

pub(crate) fn hold_is_over(held: &Fighter) -> bool {
    held.hold <= 0.0 && held.hold_ticks >= GRAB_MIN_HOLD
}

/// Puts a held fighter in the hands of its holder.
fn place(data: &GameData, state: &mut MatchState, v: usize) {
    let holder = state.fighters[usize::from(state.fighters[v].partner)];
    let def = &data.fighters[usize::from(holder.def)];
    let carry = match (holder.action, def.moves.get(usize::from(holder.mv))) {
        (Action::Move, Some(mv)) if !mv.carry.is_empty() => {
            mv.carry[usize::from(holder.frame.saturating_sub(1)).min(mv.carry.len() - 1)]
        }
        _ => Carry { at: def.attributes.hold, ..Carry::default() },
    };
    let floors = &data.stages[usize::from(state.stage)].floors;
    let lowest = |f: &Fighter| hurtboxes(data, f).map(|c| c.a.y.min(c.b.y) - c.r).fold(f32::MAX, f32::min);
    let f = &mut state.fighters[v];
    let from = lowest(f);
    let middle = data.fighters[usize::from(f.def)].attributes.height * 0.5;
    let offset = carry.at - vec2(0.0, middle * carry.middle);
    f.pos = holder.pos + offset.faced(holder.facing);
    let over_floor = floors.get(usize::from(holder.floor)).is_some_and(|fl| f.pos.x >= fl.x0 && f.pos.x <= fl.x1);
    if offset.y > 0.0 || !over_floor {
        f.floor = NONE;
    } else if f.floor != holder.floor {
        f.touch_ground(holder.floor, &data.fighters[usize::from(f.def)]);
    }
    // The floor stops what the hands push lower.
    if f.floor != NONE {
        f.pos.y = holder.pos.y;
    }
    (f.grip, f.turn) = (carry.grip, carry.turn);
    // Neither do the hands push a long body through it, nor through solid ground it was above when the holder is in the air.
    if f.grip == Grip::Carried {
        let above = |fl: &&Floor| !fl.soft && f.pos.x >= fl.x0 && f.pos.x <= fl.x1 && from >= fl.y - HELD_FLOOR_SLACK;
        let floor = if holder.grounded() {
            over_floor.then_some(holder.pos.y)
        } else {
            floors.iter().filter(above).map(|fl| fl.y).reduce(f32::max)
        };
        if let Some(y) = floor {
            f.pos.y += (y - lowest(f)).max(0.0);
        }
    }
}

/// Keeps held fighters in place, and lets them go when the hold ends.
fn hold(data: &GameData, state: &mut MatchState, events: &mut Events) {
    for a in 0..MAX_FIGHTERS {
        let holder = state.fighters[a];
        let lost = |v: &Fighter| v.action != Action::Grabbed || usize::from(v.partner) != a;
        if holder.action != Action::Grabbed && state.fighters.get(usize::from(holder.partner)).is_some_and(lost) {
            state.fighters[a].partner = NONE;
        }
    }
    for v in 0..MAX_FIGHTERS {
        let victim = state.fighters[v];
        if victim.action != Action::Grabbed {
            continue;
        }
        let by = usize::from(victim.partner);
        let holder = state.fighters.get(by).copied().unwrap_or_default();
        let still_held = holder.partner == v as u8 && matches!(holder.action, Action::GrabHold | Action::Move);
        if !still_held {
            let f = &mut state.fighters[v];
            f.partner = NONE;
            f.grab_immunity = GRAB_IMMUNITY;
            if f.grounded() {
                f.touch_ground(f.floor, &data.fighters[usize::from(f.def)]);
                f.start_late(Action::Idle, 0);
            } else {
                f.start_late(Action::Air, 0);
            }
            continue;
        }
        place(data, state, v);
        let f = &mut state.fighters[v];
        if holder.frozen {
            continue;
        }
        f.hold -= 1.0;
        f.hold_ticks = f.hold_ticks.saturating_add(1);
        if holder.action != Action::GrabHold || !hold_is_over(f) {
            continue;
        }
        // Mashed out: neutral for both.
        let away = holder.facing;
        f.partner = NONE;
        f.grab_immunity = GRAB_IMMUNITY;
        if f.mash_jumps >= GRAB_RELEASE_JUMPS || f.floor == NONE {
            f.leave_ground();
            f.vel = vec2(away * GRAB_RELEASE_AIR.x, GRAB_RELEASE_AIR.y);
        } else {
            f.touch_ground(f.floor, &data.fighters[usize::from(f.def)]);
            f.vel = vec2(away * GRAB_RELEASE_SPEED, 0.0);
        }
        f.start_late(Action::GrabRelease, GRAB_RELEASE);
        let at = f.pos + vec2(0.0, 8.0);
        let h = &mut state.fighters[by];
        h.partner = NONE;
        h.vel = vec2(-away * GRAB_RELEASE_SPEED, 0.0);
        h.start_late(Action::GrabRelease, GRAB_RELEASE);
        events.push(Event::GrabBroken { fighter: v as u8, at });
    }
}

/// Grounded fighters cannot stand inside each other.
pub fn push_apart(data: &GameData, stage: &StageDef, state: &mut MatchState) {
    // The strongest push to each side. Pushing one pair after the other would favour some slots in a crowd.
    let mut pushes = [(0.0f32, 0.0f32); MAX_FIGHTERS];
    for i in 0..MAX_FIGHTERS {
        for j in i + 1..MAX_FIGHTERS {
            let (a, b) = (&state.fighters[i], &state.fighters[j]);
            let solid = |f: &Fighter| {
                f.is_present()
                    && f.grounded()
                    && f.hitlag == 0
                    && !f.frozen
                    && f.intangible == 0
                    && f.partner == NONE
                    && !f.action.is_on_ledge()
            };
            if !solid(a) || !solid(b) || a.floor != b.floor {
                continue;
            }
            let width = |f: &Fighter| data.fighters[usize::from(f.def)].attributes.half_width;
            let gap = b.pos.x - a.pos.x;
            let overlap = width(a) + width(b) - gap.abs();
            if overlap <= 0.0 {
                continue;
            }
            // On the exact same spot, each one goes back where it came from, or else toward its own back. Two fighters
            // parked there and facing the same way are an exact tie: the tick decides who goes left.
            let came_from = b.last_pos.x - a.last_pos.x;
            let side = if gap != 0.0 {
                sign(gap)
            } else if came_from != 0.0 {
                sign(came_from)
            } else if a.facing != b.facing || odd(state.tick) {
                a.facing
            } else {
                -a.facing
            };
            let push = (overlap * 0.5).min(PUSH_APART) * side;
            for (f, dx) in [(i, -push), (j, push)] {
                pushes[f] = (pushes[f].0.min(dx), pushes[f].1.max(dx));
            }
        }
    }
    for (f, (left, right)) in state.fighters.iter_mut().zip(pushes) {
        if let Some(floor) = stage.floors.get(usize::from(f.floor)).filter(|_| (left, right) != (0.0, 0.0)) {
            f.pos.x = (f.pos.x + (left + right)).clamp(floor.x0, floor.x1);
        }
    }
}

/// Holding shield also counts as a tech press on the floor, so this stays public for the AI.
pub fn is_shielding(f: &Fighter) -> bool {
    f.input.holds(button::SHIELD)
}
