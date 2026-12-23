//! What a player knows of its opponents: how they were a moment ago, carried on by the rules of motion.

use crate::lab::{Lab, World, is_busy, is_offstage};
use sim::combat;
use sim::consts::{PARRY_HITLAG_ATTACKER, PARRY_HITLAG_DIRECT};
use sim::data::HitKind;
use sim::input::{InputBuffer, button};
use sim::math::{Capsule, sign};
use sim::projectile;
use sim::{Action, Fighter, Input, MAX_FIGHTERS, MatchState, Vec2, vec2};

/// How far ahead opponents are followed, in ticks.
pub(crate) const HORIZON: usize = 48;
/// How far ahead attacks are seen coming.
const ALERT: usize = 30;
/// Longest time a run or a walk is assumed to go on.
const STEADY: usize = 24;

/// Ticks an attacker stays frozen after the fighter that parried it.
const PARRY_BONUS: u16 = PARRY_HITLAG_ATTACKER.saturating_add_signed(-PARRY_HITLAG_DIRECT);

/// The last states of everyone, as long as the reaction delay.
#[derive(Clone, Debug)]
pub(crate) struct Memory {
    ring: Vec<[Fighter; MAX_FIGHTERS]>,
    head: usize,
    tick: Option<u32>,
}

impl Memory {
    pub fn new(delay: u8) -> Memory {
        Memory { ring: vec![[Fighter::default(); MAX_FIGHTERS]; usize::from(delay) + 1], head: 0, tick: None }
    }

    /// Returns false when the match jumped: new match, reset or rewind. Nothing older is remembered then.
    pub fn observe(&mut self, state: &MatchState) -> bool {
        let mut seen = state.fighters;
        for f in &mut seen {
            // Fingers are invisible.
            f.input = InputBuffer::default();
        }
        let follows = self.tick.is_some_and(|t| t + 1 == state.tick);
        self.tick = Some(state.tick);
        if follows {
            self.head = (self.head + 1) % self.ring.len();
            self.ring[self.head] = seen;
        } else {
            self.ring.fill(seen);
        }
        follows
    }

    pub fn delay(&self) -> usize {
        self.ring.len() - 1
    }

    /// Everyone as they were one reaction delay ago.
    pub fn recall(&self) -> &[Fighter; MAX_FIGHTERS] {
        &self.ring[(self.head + 1) % self.ring.len()]
    }
}

/// Where an opponent will be on one tick.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moment {
    pub body: Capsule,
    pub shield: Option<Capsule>,
    pub open: bool,
    pub grounded: bool,
}

/// An attack on its way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Threat {
    /// Ticks from now to the hit.
    pub at: u16,
    /// Last tick on which it can still hit.
    pub until: u16,
    pub grab: bool,
    /// Tells two attacks apart.
    pub serial: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Foe {
    pub id: usize,
    /// Best guess of its present state.
    pub now: Fighter,
    /// `path[t]` is `t` ticks from now.
    pub path: [Moment; HORIZON + 1],
    /// First tick on which it can act.
    pub free_at: u16,
    pub threat: Option<Threat>,
}

impl Foe {
    pub fn at(&self, tick: u16) -> &Moment {
        &self.path[usize::from(tick).min(HORIZON)]
    }

    pub fn is_shielding(&self) -> bool {
        matches!(self.now.action, Action::Shield | Action::ShieldStun)
    }
}

/// My own body over the next ticks if I do nothing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shadow {
    bodies: [Capsule; ALERT + 1],
}

impl Shadow {
    pub fn cast(world: &World, lab: &mut Lab) -> Shadow {
        let mut f = world.state.fighters[world.me];
        let mut bodies = [body_of(world, &f); ALERT + 1];
        for body in &mut bodies[1..] {
            lab.tick(world, &mut f, world.me, Input::default());
            *body = body_of(world, &f);
        }
        Shadow { bodies }
    }
}

/// One capsule around all the hurtboxes.
fn body_of(world: &World, f: &Fighter) -> Capsule {
    let (mut low, mut high) = (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN));
    for c in combat::hurtboxes(world.data, f) {
        low = vec2(low.x.min(c.a.x.min(c.b.x) - c.r), low.y.min(c.a.y.min(c.b.y) - c.r));
        high = vec2(high.x.max(c.a.x.max(c.b.x) + c.r), high.y.max(c.a.y.max(c.b.y) + c.r));
    }
    if low.x > high.x {
        let a = &world.data.fighters[usize::from(f.def)].attributes;
        low = f.pos - vec2(a.half_width, 0.0);
        high = f.pos + vec2(a.half_width, a.height);
    }
    let half = (high - low) * 0.5;
    let middle = low + half;
    // Slightly thinner than the box, since limbs do not fill it.
    let r = half.x.min(half.y) * 0.9;
    let along = vec2(half.x * 0.9 - r, half.y - r);
    Capsule { a: middle - along, b: middle + along, r }
}

/// The stick and buttons that keep a fighter doing what it is visibly doing.
fn habit(world: &World, f: &Fighter, ticks: usize) -> Input {
    let sideways = |x: f32| Input::new(vec2(x, 0.0), 0);
    match f.action {
        Action::Dash | Action::Run if ticks < STEADY => sideways(f.facing),
        Action::Walk if ticks < STEADY => sideways(f.facing * 0.6),
        Action::Shield | Action::ShieldStun => Input::new(Vec2::ZERO, button::SHIELD),
        Action::Crouch => Input::new(vec2(0.0, -1.0), 0),
        Action::Move if f.charging => Input::new(Vec2::ZERO, button::ATTACK),
        Action::Air | Action::AirJump | Action::Helpless | Action::Tumble => {
            if is_offstage(world.stage, f) {
                sideways(-sign(f.pos.x))
            } else if f.vel.x.abs() > 0.4 {
                sideways(sign(f.vel.x))
            } else {
                Input::default()
            }
        }
        _ => Input::default(),
    }
}

/// Where the opponent `id` is now and where it is going, from what was seen one reaction delay ago.
pub(crate) fn imagine(world: &World, lab: &mut Lab, memory: &Memory, shadow: &Shadow, id: usize, blur: Vec2) -> Foe {
    let mut f = memory.recall()[id];
    let block = felt_block(&world.state.fighters[world.me]);
    for t in 0..memory.delay() {
        let input = habit(world, &f, t);
        lab.tick(world, &mut f, id, input);
        if let Some((ago, lag)) = block
            && usize::from(ago) + t + 1 == memory.delay()
            && f.hitlag == 0
            && f.action == Action::Move
            && combat::visible_hitboxes(world.data, &f).next().is_some()
        {
            f.hitlag = lag;
        }
    }
    let now = f;
    let mut path = [Moment::default(); HORIZON + 1];
    let mut free_at = None;
    let mut threat: Option<Threat> = None;
    for (t, moment) in path.iter_mut().enumerate() {
        if t > 0 {
            let input = habit(world, &f, t + memory.delay());
            lab.tick(world, &mut f, id, input);
        }
        *moment = look(world, &f, blur);
        if free_at.is_none() && !is_busy(&f) {
            free_at = Some(t as u16);
        }
        if t > 0 && t <= ALERT && f.action == Action::Move {
            watch(world, &f, shadow, t, &mut threat);
        }
    }
    Foe { id, now, path, free_at: free_at.unwrap_or(HORIZON as u16), threat }
}

/// A hit on my own shield needs no reaction time: how long ago it came, and how long it freezes the attacker.
fn felt_block(me: &Fighter) -> Option<(u16, u16)> {
    let since = me.hitlag_total.saturating_sub(me.hitlag);
    match me.action {
        Action::ShieldStun if me.hitlag > 0 => Some((since, me.hitlag_total)),
        Action::ShieldStun => Some((since + me.frame, me.hitlag_total)),
        // Parried: both are frozen, the attacker for longer.
        Action::Idle if me.hitlag > 0 => Some((since, me.hitlag_total + PARRY_BONUS)),
        _ => None,
    }
}

fn look(world: &World, f: &Fighter, blur: Vec2) -> Moment {
    let shift = |c: Capsule| Capsule { a: c.a + blur, b: c.b + blur, r: c.r };
    Moment {
        body: shift(body_of(world, f)),
        shield: combat::shield_shape(world.data, f).map(shift),
        open: f.is_present() && !f.is_untouchable() && f.invincible == 0 && !f.action.is_respawning(),
        grounded: f.grounded(),
    }
}

/// Notes the first and last tick on which an attack reaches me.
fn watch(world: &World, f: &Fighter, shadow: &Shadow, t: usize, threat: &mut Option<Threat>) {
    for (h, shape) in combat::visible_hitboxes(world.data, f) {
        if h.kind == HitKind::Wind {
            continue;
        }
        let wide = Capsule { r: shape.r + 2.5, ..shape };
        if wide.overlaps(shadow.bodies[t]) {
            let t = t as u16;
            let first = threat.map_or(t, |old| old.at);
            *threat =
                Some(Threat { at: first, until: t, grab: h.kind == HitKind::Grab, serial: u32::from(f.action_serial) });
            return;
        }
    }
}

/// The first projectile that will hit me. A shot is noticed once it has flown for a reaction delay.
pub(crate) fn incoming_shot(world: &World, shadow: &Shadow, delay: usize) -> Option<Threat> {
    let mut first: Option<Threat> = None;
    for shot in &world.state.projectiles {
        if !shot.active || usize::from(shot.owner) == world.me || usize::from(shot.age) < delay {
            continue;
        }
        let Some(def) = projectile::definition(world.data, shot) else { continue };
        if shot.hit_mask & 1 << world.me != 0 && def.rehit == 0 {
            continue;
        }
        let mut s = *shot;
        for (t, body) in shadow.bodies.iter().enumerate().skip(1) {
            if s.wait > 0 {
                s.wait -= 1;
                continue;
            }
            s.age += 1;
            if s.age > s.life {
                break;
            }
            if s.age > def.delay && !s.resting {
                s.vel.y -= def.gravity;
                s.vel *= 1.0 - def.friction;
                s.pos += s.vel;
            }
            let shape = projectile::shape(def, &s);
            if s.age > def.delay && (Capsule { r: shape.r + 1.5, ..shape }).overlaps(*body) {
                let t = t as u16;
                if first.is_none_or(|f| t < f.at) {
                    let serial = 1 << 16 | u32::from(shot.serial);
                    first = Some(Threat { at: t, until: t + 2, grab: false, serial });
                }
                break;
            }
        }
    }
    first
}
