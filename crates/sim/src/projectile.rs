//! Projectiles: small entities with their own hitbox, speed and lifetime.

use crate::collision;
use crate::combat::{self, Clashes, Hit, stale_of};
use crate::consts::*;
use crate::data::*;
use crate::events::{Event, Events};
use crate::math::{Capsule, Vec2, polar};
use crate::state::*;

pub fn definition<'a>(data: &'a GameData, shot: &Projectile) -> Option<&'a ProjectileDef> {
    data.fighters.get(usize::from(shot.source))?.projectiles.get(usize::from(shot.def))
}

pub fn shape(def: &ProjectileDef, shot: &Projectile) -> Capsule {
    let grown = def.radius + def.growth * f32::from(shot.age.saturating_sub(def.delay));
    let tail = shot.vel.normalized() * -def.length;
    Capsule { a: shot.pos + tail, b: shot.pos, r: grown }
}

/// Starts a projectile of the owner's current move. An `echo_of` a hit prolongs it instead: the stale queue has already
/// counted that move, and nothing starts before the victim leaves hitlag.
pub fn spawn(data: &GameData, state: &mut MatchState, owner: u8, id: u8, at: Vec2, angle: f32, echo_of: Option<&Hit>) {
    let f = state.fighters[usize::from(owner)];
    let Some(def) = data.fighters[usize::from(f.def)].projectiles.get(usize::from(id)) else { return };
    let same = |p: &Projectile| p.active && p.owner == owner && p.def == id && p.source == f.def;
    if def.max_active > 0 {
        let alive = state.projectiles.iter().filter(|p| same(p)).count();
        if alive >= usize::from(def.max_active)
            && let Some(oldest) = state
                .projectiles
                .iter_mut()
                .filter(|p| same(p))
                .max_by_key(|p| state.projectile_serial.wrapping_sub(p.serial))
        {
            oldest.active = false;
        }
    }
    let free = state.projectiles.iter().position(|p| !p.active);
    let Some(slot) = free else { return };
    let wait = echo_of.map_or(0, |hit| state.fighters[usize::from(hit.victim)].hitlag);
    state.projectile_serial = state.projectile_serial.wrapping_add(1);
    state.projectiles[slot] = Projectile {
        active: true,
        serial: state.projectile_serial,
        owner,
        source: f.def,
        def: id,
        mv: echo_of.map_or(f.mv, |hit| hit.mv),
        attack: f.attack,
        counted: echo_of.is_some(),
        pos: at,
        last_pos: at,
        vel: polar(angle, def.speed).faced(f.facing),
        facing: f.facing,
        wait,
        life: def.lifetime.saturating_add(def.delay),
        ..Projectile::default()
    };
}

pub fn update(data: &GameData, stage: &StageDef, state: &mut MatchState, events: &mut Events) {
    for i in 0..MAX_PROJECTILES {
        let mut shot = state.projectiles[i];
        if !shot.active {
            continue;
        }
        let Some(def) = definition(data, &shot) else {
            state.projectiles[i].active = false;
            continue;
        };
        if shot.wait > 0 {
            state.projectiles[i].wait -= 1;
            continue;
        }
        shot.last_pos = shot.pos;
        shot.age = shot.age.saturating_add(1);
        if shot.age > shot.life {
            state.projectiles[i].active = false;
            events.push(Event::ProjectileEnded { owner: shot.owner, look: def.look, at: shot.pos });
            continue;
        }
        if def.rehit > 0 && shot.age > def.delay && (shot.age - def.delay).is_multiple_of(def.rehit) {
            shot.hit_mask = 0;
        }
        if shot.age > def.delay && !shot.resting {
            shot.vel.y -= def.gravity;
            shot.vel *= 1.0 - def.friction;
            let to = shot.pos + shot.vel;
            let crossed = stage.floors.iter().find(|fl| {
                def.on_ground != OnGround::Pass
                    && shot.vel.y <= 0.0
                    && shot.pos.y >= fl.y
                    && to.y < fl.y
                    && to.x >= fl.x0
                    && to.x <= fl.x1
            });
            match (crossed, def.on_ground) {
                (Some(floor), OnGround::Vanish) => {
                    state.projectiles[i].active = false;
                    let at = Vec2 { x: to.x, y: floor.y };
                    events.push(Event::ProjectileEnded { owner: shot.owner, look: def.look, at });
                    continue;
                }
                (Some(floor), OnGround::Stick) => {
                    shot.pos = Vec2 { x: to.x, y: floor.y };
                    shot.vel = Vec2::ZERO;
                    shot.resting = true;
                }
                (Some(floor), OnGround::Slide) => {
                    shot.pos = Vec2 { x: to.x, y: floor.y };
                    shot.vel.y = 0.0;
                }
                (Some(floor), OnGround::Bounce) => {
                    shot.pos = Vec2 { x: to.x, y: floor.y };
                    shot.vel.y = -shot.vel.y * PROJECTILE_BOUNCE;
                }
                _ => shot.pos = to,
            }
        }
        if def.on_ground != OnGround::Pass && collision::inside_solid(stage, shot.pos) {
            shot.active = false;
            events.push(Event::ProjectileEnded { owner: shot.owner, look: def.look, at: shot.last_pos });
        } else if !stage.blast.contains(shot.pos) {
            shot.active = false;
        }
        state.projectiles[i] = shot;
    }
}

fn damage(data: &GameData, state: &MatchState, shot: &Projectile) -> f32 {
    let Some(def) = definition(data, shot) else { return 0.0 };
    def.hit.damage * shot.power * stale_of(&state.fighters[usize::from(shot.owner)], shot.mv)
}

fn is_solid(data: &GameData, shot: &Projectile) -> bool {
    shot.active && definition(data, shot).is_some_and(|d| d.hit.clank != Clank::Transcendent && shot.age > d.delay)
}

/// Projectiles against each other, and against attacks.
pub(crate) fn clank(data: &GameData, state: &MatchState, events: &mut Events, clashes: &mut Clashes) {
    for i in 0..MAX_PROJECTILES {
        for j in i + 1..MAX_PROJECTILES {
            let (a, b) = (state.projectiles[i], state.projectiles[j]);
            if a.owner == b.owner || !is_solid(data, &a) || !is_solid(data, &b) {
                continue;
            }
            let (Some(da), Some(db)) = (definition(data, &a), definition(data, &b)) else { continue };
            let (sa, sb) = (shape(da, &a), shape(db, &b));
            if !sa.overlaps(sb) {
                continue;
            }
            let (pa, pb) = (damage(data, state, &a), damage(data, state, &b));
            // A pile of shots makes one sound per shot, not one per pair.
            let heard = clashes.destroyed[i] && clashes.destroyed[j];
            clashes.destroyed[i] |= pa - pb <= CLANK_DIFFERENCE;
            clashes.destroyed[j] |= pb - pa <= CLANK_DIFFERENCE;
            if !heard {
                events.push(Event::Clanked { at: sa.contact(sb), damage: pa.max(pb) });
            }
        }
    }
    for f in 0..MAX_FIGHTERS {
        for p in 0..MAX_PROJECTILES {
            let (fighter, shot) = (state.fighters[f], state.projectiles[p]);
            // A pummel or a throw goes on whatever its hitbox meets.
            let holding = fighter.partner != NONE;
            if holding || usize::from(shot.owner) == f || !is_solid(data, &shot) {
                continue;
            }
            let Some(def) = definition(data, &shot) else { continue };
            let body = shape(def, &shot);
            let touching = combat::visible_hitboxes(data, &fighter)
                .filter(|(h, _)| {
                    fighter.hitlag == 0
                        && !fighter.frozen
                        && h.kind == HitKind::Strike
                        && h.hit.clank != Clank::Transcendent
                })
                .find(|(_, s)| s.overlaps(body))
                .map(|(h, s)| (h.hit, s.contact(body)));
            let Some((hit, at)) = touching else { continue };
            let mine = combat::attack_damage(&fighter, &hit);
            let theirs = damage(data, state, &shot);
            let strongest = mine.max(theirs);
            if theirs - mine > CLANK_DIFFERENCE {
                // Goes on, and can hit from the next frame. An aerial does not even notice.
                if !fighter.grounded() {
                    continue;
                }
                clashes.projectiles[p] |= 1 << f;
            } else {
                clashes.destroyed[p] = true;
            }
            events.push(Event::Clanked { at, damage: strongest });
            // A grounded attack rebounds unless it was clearly stronger. An aerial goes on.
            if fighter.grounded() && mine - theirs <= CLANK_DIFFERENCE {
                clashes.stop(f, &hit, strongest, state.players());
            }
        }
    }
}

pub fn reflect(data: &GameData, state: &mut MatchState, p: usize, by: usize, events: &mut Events) {
    let f = state.fighters[by];
    let reflector = data.fighters[usize::from(f.def)].moves.get(usize::from(f.mv)).and_then(|m| {
        m.events.iter().find_map(|e| match e.kind {
            EventKind::Reflect { damage, speed, lifetime, .. } => Some((damage, speed, lifetime)),
            _ => None,
        })
    });
    let shot = state.projectiles[p];
    let (Some((damage, speed, lifetime)), Some(def)) = (reflector, definition(data, &shot)) else { return };
    let shot = &mut state.projectiles[p];
    shot.reflections += 1;
    if shot.reflections > MAX_REFLECTIONS {
        shot.active = false;
        events.push(Event::ProjectileEnded { owner: shot.owner, look: def.look, at: shot.pos });
        return;
    }
    shot.owner = by as u8;
    // It is now a hit of the reflecting move, in the stale queue too: move ids mean nothing outside their fighter.
    shot.mv = f.mv;
    shot.attack = f.attack;
    shot.counted = false;
    shot.life = shot.age.saturating_add((f32::from(def.lifetime) * lifetime).round() as u16);
    shot.vel = -shot.vel * speed;
    shot.facing = -shot.facing;
    shot.power *= damage;
    shot.hit_mask = 0;
    shot.resting = false;
    events.push(Event::Reflected { fighter: by as u8, at: shot.pos });
}

pub fn after_hit(data: &GameData, state: &mut MatchState, p: usize, events: &mut Events) {
    if definition(data, &state.projectiles[p]).is_some_and(|def| !def.pierces) {
        end(data, state, p, events);
    }
}

pub(crate) fn end(data: &GameData, state: &mut MatchState, p: usize, events: &mut Events) {
    let shot = state.projectiles[p];
    let Some(def) = definition(data, &shot).filter(|_| shot.active) else { return };
    state.projectiles[p].active = false;
    events.push(Event::ProjectileEnded { owner: shot.owner, look: def.look, at: shot.pos });
}
