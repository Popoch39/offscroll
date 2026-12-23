//! Chooses an attack by trying each one on a copy of the fighter and looking at what it would hit.

use crate::arsenal::{Arsenal, Reach};
use crate::lab::{Lab, World, is_busy, is_offstage};
use crate::recover;
use crate::script::Script;
use crate::sight::{Foe, HORIZON};
use crate::skill::Skill;
use sim::combat;
use sim::data::{Direction, HitDef, HitKind, MoveKind, OnGround, ProjectileDef, Slot, Target};
use sim::input::button::{ATTACK, GRAB, JUMP, SPECIAL};
use sim::knockback::{self as kb, KnockbackInput, ShieldClass};
use sim::math::{Capsule, sign};
use sim::rng::Rng;
use sim::{Action, Fighter, Vec2, vec2};

/// Longest attack followed to its end.
const PATIENCE: u16 = 70;
/// Stick far enough for a direction, too short for a smash, a dash or a tap jump.
const TILT: f32 = 0.6;
/// Chance lost for each tick the opponent has to get away.
const ESCAPE: f32 = 0.03;
/// Points an attack loses for each recent miss.
const MISSED: f32 = 2.5;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Hunt<'a> {
    pub world: &'a World<'a>,
    pub me: &'a Fighter,
    pub foe: &'a Foe,
    pub arsenal: &'a Arsenal,
    pub skill: &'a Skill,
    /// Projectiles are worth throwing.
    pub shots: bool,
    /// Error on the worth of an attack, in points of damage.
    pub doubt: f32,
    /// Moves that missed lately. The opponent expects them.
    pub missed: [u8; 4],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    pub script: Script,
    /// Expected damage gained over damage risked.
    pub score: f32,
    /// Tick of the first hit.
    pub hit_at: u16,
    /// Lands before the opponent can do anything about it.
    pub sure: bool,
    pub shot: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stance {
    Standing,
    Running,
    Shielding,
    Airborne,
}

fn stance(f: &Fighter) -> Stance {
    match f.action {
        Action::Shield | Action::ShieldStun | Action::ShieldDrop => Stance::Shielding,
        Action::Dash | Action::Run => Stance::Running,
        _ if f.grounded() => Stance::Standing,
        _ => Stance::Airborne,
    }
}

// ---------------------------------------------------------------- candidates

const GROUND: u8 = 26;
const AIR: u8 = 14;
const TILTS: [(Slot, Vec2); 4] = [
    (Slot::Jab, vec2(0.0, 0.0)),
    (Slot::TiltForward, vec2(TILT, 0.0)),
    (Slot::TiltUp, vec2(0.0, TILT)),
    (Slot::TiltDown, vec2(0.0, -TILT)),
];
const SMASHES: [(Slot, Vec2); 3] =
    [(Slot::SmashForward, vec2(1.0, 0.0)), (Slot::SmashUp, vec2(0.0, 1.0)), (Slot::SmashDown, vec2(0.0, -1.0))];
const SPECIALS: [(Slot, Vec2); 4] = [
    (Slot::SpecialNeutral, vec2(0.0, 0.0)),
    (Slot::SpecialSide, vec2(TILT, 0.0)),
    (Slot::SpecialDown, vec2(0.0, -TILT)),
    (Slot::SpecialUp, vec2(0.0, TILT)),
];
const AERIALS: [Slot; 5] = [Slot::AirNeutral, Slot::AirForward, Slot::AirBack, Slot::AirUp, Slot::AirDown];

impl Hunt<'_> {
    /// Side of the opponent a few ticks from now.
    fn side(&self) -> f32 {
        let dx = self.foe.at(6).body.center().x - self.me.pos.x;
        if dx == 0.0 { self.me.facing } else { sign(dx) }
    }

    /// Whether a move could touch the opponent, with some slack around its own reach.
    fn covers(&self, slot: Slot, facing: f32, delay: u16, slack: Vec2) -> bool {
        let grounded = self.me.grounded() && !AERIALS.contains(&slot);
        let Some(reach) = self.arsenal.get(slot, grounded) else { return false };
        let Reach { first, last, .. } = *reach;
        [first, first.midpoint(last), last].into_iter().any(|frame| {
            let moment = self.foe.at(delay + frame);
            let gap = (moment.body.center() - self.me.pos).faced(facing);
            let half = vec2((moment.body.a.x - moment.body.b.x).abs(), (moment.body.a.y - moment.body.b.y).abs()) * 0.5;
            let (x, y) = (half.x + moment.body.r + slack.x, half.y + moment.body.r + slack.y);
            let drift = (self.me.vel.x * facing * f32::from(frame)).clamp(-12.0, 12.0) + reach.travel;
            gap.x > reach.back - x - drift.abs()
                && gap.x < reach.front + x + drift.max(0.0)
                && gap.y > reach.low - y - reach.travel
                && gap.y < reach.high + y + reach.travel
        })
    }

    fn aerial_stick(&self, slot: Slot, facing: f32) -> Vec2 {
        match slot {
            Slot::AirForward => vec2(TILT * facing, 0.0),
            Slot::AirBack => vec2(-TILT * facing, 0.0),
            Slot::AirUp => vec2(0.0, TILT),
            Slot::AirDown => vec2(0.0, -TILT),
            _ => Vec2::ZERO,
        }
    }

    fn on_ground(&self, i: u8, stance: Stance) -> Option<Script> {
        let side = self.side();
        let me = self.me;
        let held = me.input.stick;
        let ahead = vec2(side, 0.0);
        let close = vec2(5.0, 6.0);
        let hop = &self.world.data.fighters[usize::from(me.def)].attributes;
        let new = Script::new();
        // A stick already pushed cannot be flicked again.
        let loose = |busy: bool| if busy { new.then(Vec2::ZERO, 0, 1) } else { new };
        let running = stance == Stance::Running;
        match i {
            0..=3 if stance == Stance::Standing || me.action == Action::Run && self.skill.pace.0 <= 6 => {
                let (slot, stick) = TILTS[usize::from(i)];
                let facing = if slot == Slot::TiltForward { side } else { me.facing };
                // Crouching is the shortest way out of a run.
                let start = if running { new.then(vec2(0.0, -1.0), 0, 1) } else { new };
                self.covers(slot, facing, 0, close).then(|| start.then(stick.faced(side), ATTACK, 1))
            }
            4..=6 => {
                let (slot, stick) = SMASHES[usize::from(i) - 4];
                if stance != Stance::Standing && slot != Slot::SmashUp {
                    return None;
                }
                let facing = if slot == Slot::SmashForward { side } else { me.facing };
                let stick = stick.faced(side);
                let stuck = held.x * stick.x + held.y * stick.y >= 0.2;
                self.covers(slot, facing, 0, close).then(|| loose(stuck).then(stick, ATTACK, 1))
            }
            7 if !running => {
                let turn = if me.facing == side { Vec2::ZERO } else { vec2(side * 0.7, 0.0) };
                self.covers(Slot::Grab, side, 0, close).then(|| new.then(turn, GRAB, 1))
            }
            8 if running => self
                .covers(Slot::DashAttack, me.facing, 0, vec2(12.0, 6.0))
                .then(|| new.then(vec2(me.facing, 0.0), ATTACK, 1)),
            9 if running => self
                .covers(Slot::DashGrab, me.facing, 0, vec2(14.0, 6.0))
                .then(|| new.then(vec2(me.facing, 0.0), GRAB, 1)),
            8 | 9 if stance == Stance::Standing => {
                let (slot, press) = if i == 8 { (Slot::DashAttack, ATTACK) } else { (Slot::DashGrab, GRAB) };
                self.covers(slot, side, 3, vec2(26.0, 6.0))
                    .then(|| loose(held.x * side >= 0.2).then(ahead, 0, 3).then(ahead, press, 1))
            }
            10..=14 => {
                let slot = AERIALS[usize::from(i) - 10];
                let stick = self.aerial_stick(slot, me.facing);
                self.covers(slot, me.facing, 3, vec2(18.0, hop.short_hop))
                    .then(|| new.then(stick, JUMP | ATTACK, 1).drifting(side))
            }
            // Falling aerials, safer on shield.
            15..=17 => {
                let slot = AERIALS[usize::from(i) - 15];
                let stick = self.aerial_stick(slot, me.facing);
                self.covers(slot, me.facing, 14, vec2(28.0, hop.short_hop))
                    .then(|| new.then(ahead * TILT, JUMP, 1).then(ahead, 0, 11).then(stick, ATTACK, 1).drifting(side))
            }
            // Full hops, for targets high above.
            18..=20 => {
                let slot = [Slot::AirUp, Slot::AirNeutral, Slot::AirForward][usize::from(i) - 18];
                let stick = self.aerial_stick(slot, me.facing);
                let above = self.foe.at(16).body.center().y - me.pos.y > hop.short_hop;
                (above && self.covers(slot, me.facing, 12, vec2(20.0, hop.full_hop)))
                    .then(|| new.then(ahead * TILT, JUMP, 5).then(ahead, 0, 5).then(stick, ATTACK, 1).drifting(side))
            }
            21..=23 => self.special(usize::from(i) - 21, side),
            // The only special that comes out of a shield.
            25 if stance == Stance::Shielding => self.special(3, side),
            // Time for a full charge: the opponent is stunned.
            24 if stance == Stance::Standing && usize::from(self.foe.free_at) >= HORIZON => self
                .covers(Slot::SmashForward, side, 0, close)
                .then(|| loose(held.x * side >= 0.2).then(ahead, ATTACK, 28)),
            _ => None,
        }
    }

    fn in_air(&self, i: u8) -> Option<Script> {
        let (me, side) = (self.me, self.side());
        let new = Script::new();
        match i {
            0..=4 => {
                let slot = AERIALS[usize::from(i)];
                let stick = self.aerial_stick(slot, me.facing);
                self.covers(slot, me.facing, 0, vec2(12.0, 16.0)).then(|| new.then(stick, ATTACK, 1).drifting(side))
            }
            5..=8 => self.special(usize::from(i) - 5, side),
            9..=11 if me.jumps_left > 0 => {
                let slot = [Slot::AirUp, Slot::AirNeutral, Slot::AirForward][usize::from(i) - 9];
                let stick = self.aerial_stick(slot, me.facing);
                self.covers(slot, me.facing, 6, vec2(14.0, 34.0)).then(|| {
                    new.then(vec2(side, 0.0), JUMP, 1).then(vec2(side, 0.0), 0, 5).then(stick, ATTACK, 1).drifting(side)
                })
            }
            // Waits for the body to fall onto the target.
            12..=13 => {
                let slot = [Slot::AirNeutral, Slot::AirDown][usize::from(i) - 12];
                let stick = self.aerial_stick(slot, me.facing);
                self.covers(slot, me.facing, 8, vec2(16.0, 22.0))
                    .then(|| new.then(vec2(side, 0.0), 0, 6).then(stick, ATTACK, 1).drifting(side))
            }
            _ => None,
        }
    }

    fn special(&self, i: usize, side: f32) -> Option<Script> {
        let (slot, stick) = SPECIALS[i];
        let def = &self.world.data.fighters[usize::from(self.me.def)];
        let shoots = def.moves.get(slot as usize).is_some_and(crate::arsenal::shoots);
        // A neutral or down special keeps the facing, unless the stick was just pushed.
        let facing = if slot == Slot::SpecialSide { side } else { self.me.facing };
        let useful = shoots && self.shots && facing == side || self.covers(slot, facing, 0, vec2(8.0, 8.0));
        useful.then(|| Script::new().then(stick.faced(side), SPECIAL, 1).drifting(side * TILT))
    }
}

// ---------------------------------------------------------------- trial

#[derive(Clone, Copy, Debug)]
struct Landed {
    at: u16,
    hit: HitDef,
    kind: HitKind,
    mv: u8,
    /// Horizontal launch direction.
    direction: f32,
    blocked: bool,
    shot: bool,
}

#[derive(Clone, Copy, Debug)]
struct Trial {
    landed: Landed,
    /// Tick on which the fighter can act again.
    ends: u16,
    last: Fighter,
}

fn try_out(h: &Hunt, lab: &mut Lab, script: &Script) -> Option<Trial> {
    let mut f = *h.me;
    let def = &h.world.data.fighters[usize::from(f.def)];
    let before = f.action_serial;
    let mut landed: Option<Landed> = None;
    let mut started = false;
    let mut fired = false;
    lab.reset();
    for t in 1..=PATIENCE {
        lab.tick(h.world, &mut f, h.world.me, script.at(t - 1));
        if f.action == Action::Move && f.action_serial != before {
            started = true;
        } else if started && !is_busy(&f) {
            return landed.map(|landed| Trial { landed, ends: t, last: f });
        } else if !started && t > script.len() + 14 {
            return None;
        }
        if landed.is_some() {
            continue;
        }
        if started && f.action == Action::Move {
            landed = strike(h, &f, t);
            if h.shots
                && landed.is_none()
                && !fired
                && let Some(shot) = lab.fired()
            {
                fired = true;
                let at = f.pos + shot.offset.faced(f.facing);
                if let Some(shot_def) = def.projectiles.get(usize::from(shot.id)) {
                    landed = fly(h, shot_def, at, shot.angle, f.facing, t).map(|l| Landed { mv: f.mv, ..l });
                }
            }
            f.connected |= landed.is_some_and(|l| !l.shot);
        }
        if landed.is_none() && usize::from(t) >= HORIZON {
            return None;
        }
        if landed.is_none() && started {
            // Nothing left that could hit.
            let last = def.moves.get(usize::from(f.mv)).map_or(0, |m| {
                let hits =
                    m.hitboxes.iter().filter(|h| h.when.allows(f.grounded())).map(|h| h.frames.1).max().unwrap_or(0);
                let shots = if fired || !crate::arsenal::shoots(m) { 0 } else { m.total };
                let more = if m.follow_up.is_some() { m.total } else { 0 };
                hits.max(shots).max(more)
            });
            if f.action != Action::Move || f.frame > last {
                return None;
            }
        }
    }
    landed.map(|landed| Trial { landed, ends: PATIENCE, last: f })
}

fn strike(h: &Hunt, f: &Fighter, t: u16) -> Option<Landed> {
    let moment = h.foe.at(t);
    if !moment.open {
        return None;
    }
    let mut best: Option<(u8, Landed)> = None;
    for (hitbox, shape) in combat::visible_hitboxes(h.world.data, f) {
        if hitbox.kind == HitKind::Wind || best.as_ref().is_some_and(|(id, _)| *id <= hitbox.id) {
            continue;
        }
        let grab = hitbox.kind == HitKind::Grab;
        let blocked = !grab && moment.shield.is_some_and(|s| s.overlaps(shape));
        let right_target = match hitbox.hit.target {
            Target::Any => true,
            Target::Grounded => moment.grounded,
            Target::Airborne => !moment.grounded,
        };
        if !blocked && !(right_target && moment.body.overlaps(shape)) {
            continue;
        }
        let direction = match hitbox.hit.direction {
            Direction::Forward => f.facing,
            Direction::Backward => -f.facing,
            Direction::Away | Direction::Toward => {
                let away = sign(moment.body.center().x - f.pos.x);
                let away = if away == 0.0 { f.facing } else { away };
                if hitbox.hit.direction == Direction::Toward { -away } else { away }
            }
        };
        let landed = Landed { at: t, hit: hitbox.hit, kind: hitbox.kind, mv: f.mv, direction, blocked, shot: false };
        best = Some((hitbox.id, landed));
    }
    best.map(|(_, landed)| landed)
}

/// Follows a projectile until it meets the opponent.
fn fly(h: &Hunt, def: &ProjectileDef, at: Vec2, angle: f32, facing: f32, from: u16) -> Option<Landed> {
    let (mut pos, mut vel) = (at, sim::math::polar(angle, def.speed).faced(facing));
    for age in 1..=def.lifetime.min(HORIZON as u16) {
        let t = from + def.delay + age;
        if usize::from(t) > HORIZON {
            return None;
        }
        vel.y -= def.gravity;
        vel *= 1.0 - def.friction;
        let to = pos + vel;
        let floor = h.world.stage.floors.iter().find(|fl| {
            def.on_ground != OnGround::Pass && pos.y >= fl.y && to.y < fl.y && to.x >= fl.x0 && to.x <= fl.x1
        });
        pos = to;
        if let Some(floor) = floor {
            pos.y = floor.y;
            match def.on_ground {
                OnGround::Vanish => return None,
                OnGround::Stick => vel = Vec2::ZERO,
                OnGround::Slide => vel.y = 0.0,
                OnGround::Bounce => vel.y *= -0.8,
                OnGround::Pass => {}
            }
        }
        let moment = h.foe.at(t);
        let shape =
            Capsule { a: pos - vel.normalized() * def.length, b: pos, r: def.radius + def.growth * f32::from(age) };
        let blocked = moment.shield.is_some_and(|s| s.overlaps(shape));
        if moment.open && (blocked || moment.body.overlaps(shape)) {
            let direction = if vel.x == 0.0 { facing } else { sign(vel.x) };
            return Some(Landed { at: t, hit: def.hit, kind: HitKind::Strike, mv: 0, direction, blocked, shot: true });
        }
    }
    None
}

// ---------------------------------------------------------------- worth

/// What a hit does to its victim.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Launch {
    pub hitstun: u16,
    pub kills: bool,
    /// Where the victim is when it can act again.
    pub to: Vec2,
}

pub(crate) struct Blow<'a> {
    pub hit: &'a HitDef,
    pub mv: u8,
    pub direction: f32,
    /// Smash charge, short hop and the like.
    pub scale: f32,
}

/// Damage, then the flight of the victim without any influence on its side.
pub(crate) fn launch(world: &World, attacker: &Fighter, victim: &Fighter, at: Vec2, blow: &Blow) -> (f32, Launch) {
    let def = &world.data.fighters[usize::from(victim.def)];
    let a = &def.attributes;
    let hit = blow.hit;
    let stale = combat::stale_of(attacker, blow.mv);
    let damage = hit.damage * blow.scale * stale;
    let knockback = kb::knockback(KnockbackInput {
        percent: victim.percent + damage,
        base_damage: hit.damage * blow.scale,
        stale,
        weight: if hit.weight_independent { 100.0 } else { a.weight },
        growth: hit.growth,
        base: hit.base,
        set: hit.set,
        modifiers: kb::rage(attacker.percent) * world.state.rules.launch_rate,
    });
    let grounded = victim.grounded();
    let mut angle = kb::launch_angle(if hit.angle >= 362 { 60 } else { hit.angle }, knockback, grounded);
    if grounded && angle > 180.0 {
        angle = 360.0 - angle;
    }
    let velocity =
        kb::launch_velocity(knockback, angle, grounded, a.gravity, hit.weight_independent).faced(blow.direction);
    let hitstun = kb::hitstun(knockback, hit.hitstun, hit.set > 0.0);
    let mut landing = Launch { hitstun, kills: false, to: at };
    let (mut fly, decay, mut own) = (velocity, kb::launch_decay(velocity), 0.0f32);
    let tumble = kb::causes_tumble(knockback);
    let mut clock = kb::HitstunClock::tumble(knockback, hit.hitstun);
    let blast = world.stage.blast;
    for _ in 0..hitstun.min(90) {
        let steps = if tumble { clock.advance() } else { 1.0 };
        let from = landing.to;
        landing.to += (fly + vec2(0.0, own)) * steps;
        fly = kb::decay(fly, decay, steps);
        own = (own - a.gravity * steps).max(-a.fall_speed);
        let p = landing.to;
        if p.x < blast.left || p.x > blast.right || p.y < blast.bottom || (p.y > blast.top && tumble) {
            landing.kills = tumble;
            break;
        }
        let floor = world.stage.floors.iter().find(|f| from.y >= f.y && p.y < f.y && p.x > f.x0 && p.x < f.x1);
        if let Some(floor) = floor {
            landing.to.y = floor.y;
            break;
        }
    }
    (damage, landing)
}

fn worth(h: &Hunt, trial: &Trial) -> f32 {
    let Landed { at, hit, kind, mv, direction, blocked, shot } = trial.landed;
    let foe = &h.foe.now;
    let mv_def = &h.world.data.fighters[usize::from(h.me.def)].moves[usize::from(mv)];
    let lag = f32::from(trial.ends.saturating_sub(at));
    // Ticks the opponent has to react or move away.
    let warning = f32::from(at.saturating_sub(h.foe.free_at));
    let sure = at <= h.foe.free_at;
    let guarding = h.foe.is_shielding();
    let chance = if sure {
        1.0
    } else {
        let base = if shot { 0.55 } else { 0.85 };
        (base - warning * ESCAPE).clamp(0.12, 0.95)
    };

    if kind == HitKind::Grab {
        let kill = if foe.percent > 110.0 { 8.0 } else { 0.0 };
        let gain = 9.0 + kill + if guarding { 6.0 } else { 0.0 };
        // Nobody stays put in front of a grab for long.
        let chance = if guarding { chance.max(0.75) } else { chance * 0.8 };
        return chance * gain - (1.0 - chance) * lag * 0.25;
    }

    let charge = if at > 40 && mv_def.kind == MoveKind::Smash { 1.2 } else { 1.0 };
    if blocked {
        let class = match mv_def.kind {
            _ if shot => ShieldClass::Projectile,
            MoveKind::Smash => ShieldClass::Smash,
            MoveKind::Aerial => ShieldClass::Aerial,
            _ => ShieldClass::Normal,
        };
        let stun = f32::from(kb::shieldstun(hit.damage, class, hit.shieldstun));
        let breaks = (hit.damage * charge + hit.shield_damage) * 1.19 >= foe.shield;
        let exposed = if shot { 0.0 } else { (lag - stun - 5.0).max(0.0) };
        return hit.damage * 0.25 + if breaks { 45.0 } else { 0.0 } - exposed * 0.7;
    }

    let blow = Blow { hit: &hit, mv, direction, scale: charge };
    let target = h.foe.at(at).body.center() - vec2(0.0, 6.0);
    let (damage, flight) = launch(h.world, h.me, foe, target, &blow);
    let mut gain = damage;
    if flight.kills {
        gain += 45.0;
    } else {
        let edge =
            h.world.stage.floors.iter().filter(|f| !f.soft).map(|f| f.x1.abs().max(f.x0.abs())).fold(0.0, f32::max);
        if flight.to.x.abs() > edge {
            gain += 3.0 + foe.percent * 0.04;
        }
        // Acting first after the hit leads to another one.
        let advantage = f32::from(flight.hitstun) - lag;
        gain += (advantage * 0.35).clamp(-5.0, 6.0);
    }
    let distance = (h.foe.at(at).body.center().x - trial.last.pos.x).abs();
    let danger = if shot && distance > 45.0 { 0.05 } else { 0.3 };
    chance * gain - (1.0 - chance) * (lag - 8.0).max(0.0) * danger
}

/// Best attack available on this tick. Candidates that do not fit in the budget wait for the next call.
pub(crate) fn choose(h: &Hunt, lab: &mut Lab, rng: &mut Rng, cursor: &mut u8, budget: u32) -> Option<Plan> {
    let stance = stance(h.me);
    let count = if stance == Stance::Airborne { AIR } else { GROUND };
    let limit = lab.spent + budget;
    let mut best: Option<Plan> = None;
    for _ in 0..count {
        if lab.spent >= limit {
            break;
        }
        *cursor = (*cursor + 1) % count;
        let candidate = if stance == Stance::Airborne { h.in_air(*cursor) } else { h.on_ground(*cursor, stance) };
        let Some(script) = candidate else { continue };
        let Some(trial) = try_out(h, lab, &script) else { continue };
        let doubt = (rng.below(2001) as f32 / 1000.0 - 1.0) * h.doubt;
        let habit = h.missed.iter().filter(|mv| **mv == trial.landed.mv).count() as f32 * MISSED;
        let score = worth(h, &trial) + doubt - habit;
        if best.is_some_and(|b| b.score >= score) || is_suicide(h, lab, &trial) {
            continue;
        }
        best = Some(Plan {
            script,
            score,
            hit_at: trial.landed.at,
            sure: trial.landed.at <= h.foe.free_at,
            shot: trial.landed.shot,
        });
    }
    best
}

/// The attack would leave its user with no way back.
fn is_suicide(h: &Hunt, lab: &mut Lab, trial: &Trial) -> bool {
    let f = &trial.last;
    is_offstage(h.world.stage, f) && !recover::can_return(h.world, lab, f)
}
