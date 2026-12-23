//! One fighter's tick: action state machine, then movement.
//!
//! Frame convention: an action's first tick is frame 1. An action of length N ends when its frame would become
//! N + 1, and on that same tick the fighter acts again. Results of combat start at frame 0, so the next tick is
//! their frame 1.

use crate::collision::{self, Body, Contact};
use crate::combat::odd;
use crate::consts::*;
use crate::data::*;
use crate::events::{Event, Events};
use crate::flow::trump;
use crate::input::{Command, button};
use crate::knockback as kb;
use crate::math::{Vec2, angle_of, approach, polar, sign, vec2, wrap_degrees};
use crate::rng::Rng;
use crate::state::*;

/// Effects of one fighter on another, applied once everyone has moved.
#[derive(Clone, Copy, Debug)]
pub enum Interaction {
    Footstool { by: u8, victim: u8 },
    Trump { victim: u8 },
    Fire { by: u8, id: u8, offset: Vec2, angle: f32 },
    Release { by: u8 },
    Blow { by: u8, hitbox: u8 },
}

#[derive(Debug)]
pub struct Ctx<'a> {
    pub data: &'a GameData,
    pub stage: &'a StageDef,
    pub rules: Rules,
    /// Everyone as they were at the start of the tick.
    pub others: &'a [Fighter; MAX_FIGHTERS],
    pub me: usize,
    /// Inputs are read but nobody can act: countdown and results.
    pub locked: bool,
    pub events: &'a mut Events,
    pub rng: &'a mut Rng,
    pub tick: u32,
    pub interactions: &'a mut Interactions,
}

#[derive(Debug, Default)]
pub struct Interactions {
    list: [Option<Interaction>; 24],
    len: usize,
}

impl Interactions {
    pub fn push(&mut self, i: Interaction) {
        if self.len < self.list.len() {
            self.list[self.len] = Some(i);
            self.len += 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = Interaction> + '_ {
        self.list[..self.len].iter().flatten().copied()
    }
}

impl Ctx<'_> {
    fn id(&self) -> u8 {
        self.me as u8
    }
}

pub fn body(f: &Fighter, def: &FighterDef) -> Body {
    let a = &def.attributes;
    let height = match f.action {
        Action::Crouch => a.height * CROUCH_HEIGHT,
        Action::Lying | Action::Bounce | Action::JabLock => a.height * LYING_HEIGHT,
        _ => a.height,
    };
    Body { half_width: a.half_width, height }
}

// ---------------------------------------------------------------- action changes

impl Fighter {
    /// Starts an action during the fighter's own update: this tick is its frame 1.
    pub fn start(&mut self, action: Action, length: u16) {
        self.action = action;
        self.frame = 1;
        self.length = length;
        self.action_serial = self.action_serial.wrapping_add(1);
        self.mv = NONE;
        self.attack = NONE;
        self.move_speed = Vec2::ZERO;
        self.hit_mask = [0; 8];
        self.connected = false;
        self.counted = false;
        self.charge = 0;
        self.charging = false;
        self.move_gravity = 1.0;
        self.move_drift = 1.0;
        self.move_traction = 1.0;
        self.reversed = false;
        self.armor = Armor::None;
        self.armor_left = 0;
        self.reflect_left = 0;
        self.counter_left = 0;
        self.power = 1.0;
        self.power_knockback = 1.0;
        self.counter_damage = 0.0;
        self.stride = 1.0;
        self.tripped = false;
        self.grip = Grip::Upright;
        self.turn = 0.0;
        // Still true during an air dodge bought out of a tumble, which can turn into a tech.
        self.tumble &= matches!(action, Action::Hitstun | Action::Tumble | Action::AirDodge);
    }

    /// Starts an action after the update phase: the next tick is its frame 1.
    pub fn start_late(&mut self, action: Action, length: u16) {
        self.start(action, length);
        self.frame = 0;
    }

    pub fn start_move(&mut self, id: u8, def: &FighterDef, me: usize, events: &mut Events) {
        let on_ground = def.moves.get(usize::from(id)).and_then(|m| m.on_ground).filter(|_| self.grounded());
        let attack = id;
        let id = on_ground.unwrap_or(id);
        let Some(mv) = def.moves.get(usize::from(id)) else { return };
        self.start(Action::Move, mv.total.max(1));
        self.mv = id;
        self.attack = attack;
        self.staleness = crate::combat::stale_of(self, attack);
        self.short_hop_attack = self.short_hop && !self.grounded() && mv.kind == MoveKind::Aerial;
        events.push(Event::MoveStarted { fighter: me as u8, mv: id });
    }

    /// Goes on to another move of the same attack, at the same speed.
    pub(crate) fn chain_move(&mut self, id: u8, def: &FighterDef, me: usize, events: &mut Events) {
        let (attack, move_speed) = (self.attack, self.move_speed);
        self.start_move(id, def, me, events);
        (self.attack, self.move_speed) = (attack, move_speed);
    }

    /// Standing, or falling when there is no ground.
    pub fn go_neutral(&mut self) {
        if self.grounded() {
            self.start(Action::Idle, 0);
        } else {
            self.start(Action::Air, 0);
        }
    }

    pub fn leave_ground(&mut self) {
        self.floor = NONE;
        self.airtime = 0;
        self.fall_frames = 0;
        self.fast_fall = false;
        self.short_hop = false;
        self.push = 0.0;
    }

    /// Gives back everything that is limited per airtime.
    pub fn restore_air_options(&mut self, def: &FighterDef) {
        self.jumps_left = def.attributes.air_jumps;
        self.air_dodged = false;
        self.specials_spent = 0;
        self.fast_fall = false;
        self.short_hop = false;
        self.short_hop_attack = false;
        self.jump_rise = 0;
    }

    pub fn touch_ground(&mut self, floor: u8, def: &FighterDef) {
        self.floor = floor;
        self.restore_air_options(def);
        self.wall_jumps = 0;
        self.footstools = 0;
        self.ledge_grabs = 0;
        self.trumped = false;
        self.airtime = 0;
        self.drop_ticks = 0;
        self.drop_floor = NONE;
        self.consecutive_hits = 0;
    }

    fn set_intangible(&mut self, frames: u16) {
        self.intangible = self.intangible.max(frames);
    }

    pub fn clear_launch(&mut self) {
        self.launch = Vec2::ZERO;
        self.launch_decay = Vec2::ZERO;
        self.launch_speed = 0.0;
        self.heading = Fighter::default().heading;
        self.tumble = false;
        self.vertical = false;
        self.meteor = false;
        self.untechable = false;
        self.pending_di = false;
    }

    fn back(&self) -> f32 {
        self.input.stick.x * -self.facing
    }

    /// Fully pushed back within the buffer window, even if the stick has moved since.
    fn pushed_back(&self) -> bool {
        self.input.push_age(-self.facing) <= BUFFER
    }

    /// The stick was fully pushed back during this dash or turnaround, and not forward since. However long ago: their
    /// start forgets older pushes, and the last flick asked must never be lost.
    fn turn_waits(&self) -> bool {
        self.input.push_age(-self.facing) < self.input.push_age(self.facing)
    }

    /// A dash flicked now and let go waits for the end of this action. Never in the air: drift would turn into dashes.
    fn keeps_flicked_dash(&self) -> bool {
        let recovers = matches!(
            self.action,
            Action::Move | Action::Land | Action::SpotDodge | Action::RollForward | Action::RollBack
        );
        recovers && self.grounded()
    }

    /// Faces the other way and keeps its speed.
    fn turn_around(&mut self) {
        self.facing = -self.facing;
        self.input.spend_pushes();
    }
}

// ---------------------------------------------------------------- update

pub fn update(f: &mut Fighter, ctx: &mut Ctx) {
    let def = &ctx.data.fighters[usize::from(f.def)];
    f.last_pos = f.pos;
    f.frozen = f.hitlag > 0;
    if !f.keeps_flicked_dash() {
        f.input.dash_age = u8::MAX;
    }
    if f.action.is_absent() || f.action.is_respawning() {
        return;
    }
    if f.frozen {
        in_hitlag(f, ctx, def);
        return;
    }
    tick_timers(f);

    let mut new_frame = true;
    if f.charging {
        let limit = CHARGE_FRAMES + CHARGE_HOLD;
        if f.input.holds_attack() && f.charge < limit {
            f.charge += 1;
            new_frame = false;
        } else {
            f.charging = false;
        }
    }
    if new_frame {
        f.frame = f.frame.saturating_add(1);
    }

    act(f, ctx, def);
    if f.action == Action::Move && new_frame {
        run_move(f, ctx, def);
    }
    if f.action.is_on_ledge() {
        return;
    }
    if f.grounded() {
        move_on_ground(f, ctx, def);
    } else {
        move_in_air(f, ctx, def);
    }
}

fn tick_timers(f: &mut Fighter) {
    for t in [&mut f.intangible, &mut f.invincible, &mut f.reflect_left, &mut f.counter_left, &mut f.armor_left] {
        *t = t.saturating_sub(1);
    }
    if f.armor_left == 0 {
        f.armor = Armor::None;
    }
    for t in [
        &mut f.no_drift,
        &mut f.late_rush,
        &mut f.drop_ticks,
        &mut f.footstool_lock,
        &mut f.shield_regen_delay,
        &mut f.parry_lock,
        &mut f.grab_delay,
        &mut f.tech_window,
        &mut f.tech_lock,
        &mut f.trip_lock,
        &mut f.mash_lock,
        &mut f.grab_immunity,
        &mut f.ledge_lock,
    ] {
        *t = t.saturating_sub(1);
    }
    if f.drop_ticks == 0 {
        f.drop_floor = NONE;
    }

    let no_regen = matches!(
        f.action,
        Action::Shield | Action::ShieldStun | Action::BreakLaunch | Action::BreakStand | Action::Dizzy
    );
    if !no_regen && f.shield_regen_delay == 0 && f.shield < SHIELD_MAX {
        f.shield = (f.shield + SHIELD_REGEN).min(SHIELD_MAX);
    }

    if f.dodge_stale > 0 {
        // One level per 120 frames since the last dodge began, and one more once it has been over for 60.
        let rested = f.dodge_end == 1;
        f.dodge_end = f.dodge_end.saturating_sub(1);
        f.dodge_clock += 1;
        let recovered = f.dodge_clock == DODGE_RECOVERY;
        if recovered {
            f.dodge_clock = 0;
        }
        f.dodge_stale = f.dodge_stale.saturating_sub(u8::from(rested) + u8::from(recovered));
    }

    if f.input.pressed & button::SHIELD != 0 {
        press_tech(f);
    }
}

fn press_tech(f: &mut Fighter) {
    if f.tech_lock == 0 {
        // One more, because timers run down before contacts are checked.
        f.tech_window = TECH_WINDOW + 1;
        f.tech_lock = TECH_LOCKOUT;
    }
}

// ---------------------------------------------------------------- hitlag

fn in_hitlag(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    if f.input.pressed & button::SHIELD != 0 {
        press_tech(f);
    }
    // A body frozen against a wall is also in hitstun and hitlag, but has no launch pending and cannot SDI.
    let can_sdi = (f.action == Action::Hitstun && f.pending_di) || f.action == Action::ShieldStun;
    if can_sdi && f.hitlag < f.hitlag_total {
        smash_di(f, ctx, def);
    }
    f.hitlag -= 1;
    if f.hitlag == 0 && f.pending_di {
        release_launch(f, ctx, def);
    }
}

/// The launch begins: the stick bends it one last time.
pub fn release_launch(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    f.pending_di = false;
    if f.tumble {
        f.launch = kb::influence(f.launch, f.input.stick);
        f.launch_speed = f.launch.length();
    }
    if f.hit_effect == Effect::Electric && f.input.stick.length() >= SDI_THRESHOLD {
        shift(f, ctx, def, f.input.stick.normalized() * ASDI_DISTANCE);
    }
    f.launch_decay = kb::launch_decay(f.launch);
}

fn smash_di(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let shielded = f.action == Action::ShieldStun;
    f.sdi_clock = f.sdi_clock.saturating_add(1);
    let flicked = f.input.stick_moved && f.input.tilt_age.iter().any(|&age| age <= SDI_FLICK);
    if flicked {
        f.sdi_queued = crate::input::sdi_direction(f.input.stick);
    }
    if f.sdi_queued == Vec2::ZERO || (!shielded && f.sdi_clock < SDI_INTERVAL) || f.sdi_count >= SDI_MAX {
        return;
    }
    let mut step = f.sdi_queued * SDI_DISTANCE;
    if shielded {
        step *= SHIELD_SDI;
    } else {
        let (every, more) = SDI_LONG_COMBO;
        step *= (0..f.consecutive_hits / every).fold(f.sdi_scale, |scale, _| scale * more);
    }
    let first_chance = f.sdi_count == 0 && f.hitlag_total - f.hitlag == 1;
    let lifts =
        step.y > 0.0 && (first_chance || f.hit_effect == Effect::Electric || f.consecutive_hits >= SDI_LIFT_HITS);
    if f.grounded() || (f.sdi_ground && !lifts) {
        step.y = 0.0;
    } else {
        f.sdi_ground = false;
    }
    f.sdi_queued = Vec2::ZERO;
    f.sdi_clock = 0;
    f.sdi_count += 1;
    shift(f, ctx, def, step);
}

/// Moves a fighter outside its own physics, still blocked by the stage and by platform edges.
fn shift(f: &mut Fighter, ctx: &Ctx, def: &FighterDef, step: Vec2) {
    if let Some(floor) = ctx.stage.floors.get(usize::from(f.floor)) {
        f.pos.x = (f.pos.x + step.x).clamp(floor.x0, floor.x1);
    } else {
        // Stay airborne: the fighter lands through its normal movement, where techs are checked.
        let mut to = f.pos;
        collision::move_airborne(ctx.stage, &mut to, step, body(f, def), |_| false);
        f.pos = to;
    }
}

// ---------------------------------------------------------------- decisions

/// What the current action lets the player do on the ground.
#[derive(Clone, Copy, Debug)]
struct Allowed {
    specials: bool,
    up_special: bool,
    attacks: bool,
    up_smash: bool,
    /// Every smash attack, but no tilt: the first frames of a dash.
    smashes: bool,
    dash_attack: bool,
    grab: Option<Slot>,
    shield: bool,
    jump: bool,
    stick: bool,
}

const NOTHING: Allowed = Allowed {
    specials: false,
    up_special: false,
    attacks: false,
    up_smash: false,
    smashes: false,
    dash_attack: false,
    grab: None,
    shield: false,
    jump: false,
    stick: false,
};
const EVERYTHING: Allowed = Allowed {
    specials: true,
    up_special: true,
    attacks: true,
    up_smash: true,
    smashes: true,
    dash_attack: false,
    grab: Some(Slot::Grab),
    shield: true,
    jump: true,
    stick: true,
};
const FROM_DASH: Allowed = Allowed {
    specials: true,
    up_special: true,
    up_smash: true,
    dash_attack: true,
    grab: Some(Slot::DashGrab),
    jump: true,
    ..NOTHING
};
const FROM_RUN: Allowed = Allowed { shield: true, ..FROM_DASH };
/// The stick was let go: the fighter attacks as if standing.
const FROM_SKID: Allowed = Allowed { attacks: true, dash_attack: false, ..FROM_DASH };
const OUT_OF_SHIELD: Allowed = Allowed { up_special: true, up_smash: true, jump: true, ..NOTHING };

fn act(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let a = &def.attributes;
    let ended = f.length > 0 && f.frame > f.length;
    match f.action {
        Action::Idle | Action::Walk | Action::Crouch | Action::Turn => {
            if ended {
                f.go_neutral();
            }
            on_ground(f, ctx, def, EVERYTHING);
        }
        Action::Dash => dash(f, ctx, def),
        Action::Run => run(f, ctx, def),
        Action::RunStop => {
            if ended {
                f.go_neutral();
                on_ground(f, ctx, def, EVERYTHING);
            } else if f.back() >= DODGE_STICK && !ctx.locked {
                // The stick crossed the center on its way back. A stick let go springs back less far than this.
                f.turn_around();
                f.start(Action::RunTurn, RUN_TURN);
                run_turn(f, ctx, def, false);
            } else if !on_ground(f, ctx, def, FROM_SKID)
                && !ctx.locked
                && f.frame >= RUN_STOP_DASH
                && f.input.wants(Command::Dash)
                && f.input.stick.x * f.facing >= DASH_STICK
            {
                begin_dash(f, ctx, def, f.facing);
            }
        }
        Action::RunTurn => run_turn(f, ctx, def, ended),
        Action::JumpSquat => jump_squat(f, ctx, def),
        Action::Land | Action::GrabRelease | Action::Rebound | Action::BreakStand => {
            if ended {
                if f.action == Action::BreakStand {
                    f.start(Action::Dizzy, 0);
                    f.hold = (SHIELD_BREAK_STUN - f.percent).max(0.0);
                } else {
                    become_free(f, ctx, def);
                }
            }
        }
        Action::Air | Action::AirJump | Action::Tumble => {
            in_air(f, ctx, def);
        }
        Action::PlatformDrop => {
            if ended {
                f.go_neutral();
                in_air(f, ctx, def);
            }
        }
        Action::WallJump => {
            if f.frame == WALL_JUMP_STARTUP + 1 {
                let scale = (0..f.wall_jumps.saturating_sub(1)).fold(1.0, |s, _| s * WALL_JUMP_DECAY);
                f.vel = vec2(WALL_JUMP_SPEED.x * f.facing, WALL_JUMP_SPEED.y) * scale;
                f.no_drift = WALL_JUMP_NO_CONTROL;
                ctx.events.push(Event::WallJumped { fighter: ctx.id(), at: f.pos });
            }
            if ended {
                f.go_neutral();
            }
            if f.frame > WALL_JUMP_STARTUP || ended {
                in_air(f, ctx, def);
            }
        }
        Action::Helpless => {}
        Action::Move => {
            if ended {
                end_move(f, ctx, def);
            }
        }
        Action::GrabHold => holding(f, ctx, def),
        Action::Shield => shielding(f, ctx, def),
        Action::ShieldStun => {
            if ended {
                f.start(Action::Shield, 0);
                f.frame = SHIELD_MIN_HOLD + 1;
                f.parry_lock = PARRY_LOCK_AFTER_STUN;
                f.grab_delay = GRAB_AFTER_SHIELDSTUN as u8;
                f.blocked_hits = 0;
                shielding(f, ctx, def);
            } else if f.blocked_hits >= SHIELD_ESCAPE_HITS {
                shield_dodge(f, ctx, def);
            }
        }
        Action::ShieldDrop => {
            if ended {
                become_free(f, ctx, def);
            } else {
                on_ground(f, ctx, def, OUT_OF_SHIELD);
            }
        }
        Action::SpotDodge | Action::RollForward | Action::RollBack => dodging(f, ctx, def, ended),
        Action::AirDodge => air_dodging(f, ctx, def, ended),
        Action::Hitstun => in_hitstun(f, ctx, def, ended),
        Action::Bounce => {
            if ended {
                f.start(Action::Lying, LYING_MAX);
                lying(f, ctx, def, false);
            }
        }
        Action::Lying => lying(f, ctx, def, ended),
        Action::JabLock => {
            if ended {
                f.start(Action::Lying, LYING_MAX);
                lying(f, ctx, def, false);
            }
        }
        Action::Trip => {
            if f.frame > TRIP_FRAMES {
                lying(f, ctx, def, ended);
            }
        }
        Action::GetupStand | Action::TechPlace => {
            if ended {
                become_free(f, ctx, def);
            }
        }
        Action::GetupRoll | Action::TechRoll => {
            if ended {
                become_free(f, ctx, def);
            } else {
                f.vel.x = roll_speed(f.frame, f.length, a.dodge.roll_distance * TECH_ROLL_DISTANCE) * f.roll_direction;
            }
        }
        Action::TechWall | Action::TechCeiling => {
            if f.action == Action::TechWall && f.frame <= TECH_WALL_JUMP && f.input.take(Command::Jump).is_some() {
                f.go_neutral();
                f.intangible = 0;
                f.vel = vec2(WALL_JUMP_SPEED.x * f.facing, WALL_JUMP_SPEED.y);
                f.no_drift = WALL_JUMP_NO_CONTROL;
                ctx.events.push(Event::WallJumped { fighter: ctx.id(), at: f.pos });
            } else if ended {
                f.go_neutral();
                in_air(f, ctx, def);
            }
        }
        // Moved and released by the grabber.
        Action::Grabbed => mash(f, GRAB_MASH_STICK, GRAB_MASH_BUTTON),
        Action::BreakLaunch => {}
        Action::Dizzy => {
            mash(f, MASH_STUN_STICK, MASH_STUN_BUTTON);
            f.hold -= 1.0;
            if f.hold <= 0.0 {
                f.start(Action::Land, SHIELD_BREAK_RECOVER);
                f.shield_regen_delay = SHIELD_BREAK_RECOVER as u8;
            }
        }
        Action::LedgeSnap | Action::LedgeHang | Action::LedgeGetup | Action::LedgeRoll | Action::LedgeJump => {
            on_ledge(f, ctx, def, ended);
        }
        Action::LedgeTrumped => {
            if ended {
                f.go_neutral();
                in_air(f, ctx, def);
            }
        }
        Action::Taunt => {
            if ended {
                f.go_neutral();
            }
            on_ground(f, ctx, def, EVERYTHING);
        }
        Action::Out
        | Action::Dead
        | Action::StarKo
        | Action::ScreenKo
        | Action::RespawnDescent
        | Action::RespawnWait => {}
    }
}

/// The recovery is over: act on this very tick if something is buffered.
fn become_free(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    f.go_neutral();
    if f.grounded() {
        on_ground(f, ctx, def, EVERYTHING);
    } else {
        in_air(f, ctx, def);
    }
}

/// Tries every allowed command in priority order: special, shield, attack, jump, stick.
fn on_ground(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, allowed: Allowed) -> bool {
    if ctx.locked {
        return false;
    }
    if allowed.specials && final_smash(f, ctx, def) {
        return true;
    }
    if (allowed.specials || allowed.up_special) && f.input.wants(Command::Special) {
        let slot = special_slot(f.input.peek(Command::Special).stick);
        if allowed.specials || slot == Slot::SpecialUp {
            f.input.consume(Command::Special);
            special(f, ctx, def, slot);
            return true;
        }
    }
    if let Some(slot) = allowed.grab {
        let shield_grab = f.input.holds(button::SHIELD) && f.input.wants(Command::Attack) && !f.input.press_smash;
        if f.grab_delay == 0 && (f.input.wants(Command::Grab) || shield_grab) {
            f.input.consume(Command::Grab);
            f.input.consume(Command::Attack);
            let turns = slot != Slot::PivotGrab && f.back() >= DODGE_STICK;
            if turns {
                f.facing = -f.facing;
            }
            let slot = if turns && slot == Slot::DashGrab { Slot::PivotGrab } else { slot };
            f.start_move(slot as u8, def, ctx.me, ctx.events);
            return true;
        }
    }
    if allowed.shield && (f.input.holds(button::SHIELD) || f.input.wants(Command::Shield)) && f.shield > 0.0 {
        f.input.raise_shield();
        f.start(Action::Shield, 0);
        f.shield_tilt = Vec2::ZERO;
        f.blocked_hits = 0;
        return true;
    }

    // Jump then attack, or both together, mean a short-hop aerial, unless up was flicked for an up smash.
    let attack = f.input.wants(Command::Attack);
    let jump = allowed.jump && f.input.wants(Command::Jump);
    let together = jump && f.input.jumps_into_attack();
    let press = f.input.peek(Command::Attack);
    let up_smash = press.smash && press.stick.y >= SMASH_STICK && press.stick.y >= press.stick.x.abs();
    if attack && (!together || (up_smash && !f.input.attack_missed_jumpsquat())) {
        if up_smash && allowed.up_smash {
            f.input.consume(Command::Attack);
            f.input.consume(Command::Jump);
            f.start_move(Slot::SmashUp as u8, def, ctx.me, ctx.events);
            return true;
        }
        let aimed = press.stick.x.abs().max(press.stick.y.abs()) >= TILT_STICK;
        if allowed.dash_attack && allowed.smashes && press.smash && aimed {
            // The flick of the smash started this dash: stand still, as if it had not. Right after a reversal, the
            // dash before it carries on instead.
            f.input.consume(Command::Attack);
            let pivots = f.action == Action::Dash && f.pivots && f.frame <= PIVOT_FRAMES;
            f.vel.x = if pivots { f.vel.x * -PIVOT_SLIDE } else { 0.0 };
            ground_attack(f, ctx, def, press.stick, true);
            return true;
        }
        if allowed.dash_attack {
            f.input.consume(Command::Attack);
            f.start_move(Slot::DashAttack as u8, def, ctx.me, ctx.events);
            return true;
        }
        if allowed.attacks {
            f.input.consume(Command::Attack);
            ground_attack(f, ctx, def, press.stick, press.smash);
            return true;
        }
    }
    if jump {
        if together {
            f.input.hold_attack_for_jump();
        }
        f.input.consume(Command::Jump);
        f.start(Action::JumpSquat, JUMPSQUAT);
        return true;
    }
    if !allowed.stick {
        return false;
    }
    if f.input.wants(Command::Taunt) {
        f.input.consume(Command::Taunt);
        f.start(Action::Taunt, 0);
        f.length = def.animations.get(Anim::Taunt as usize).map_or(60, |a| a.frames.max(1));
        return true;
    }
    steer(f, ctx, def)
}

fn ground_attack(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, stick: Vec2, smash: bool) {
    let sideways = stick.x.abs() >= stick.y.abs();
    let slot = if stick.x.abs().max(stick.y.abs()) < TILT_STICK {
        Slot::Jab
    } else if sideways {
        f.facing = stick.x.signum();
        if smash { Slot::SmashForward } else { Slot::TiltForward }
    } else if stick.y > 0.0 {
        if smash { Slot::SmashUp } else { Slot::TiltUp }
    } else if smash {
        Slot::SmashDown
    } else {
        Slot::TiltDown
    };
    f.start_move(slot as u8, def, ctx.me, ctx.events);
}

fn special_slot(stick: Vec2) -> Slot {
    if stick.x.abs().max(stick.y.abs()) < SPECIAL_STICK {
        Slot::SpecialNeutral
    } else if stick.x.abs() >= stick.y.abs() {
        Slot::SpecialSide
    } else if stick.y > 0.0 {
        Slot::SpecialUp
    } else {
        Slot::SpecialDown
    }
}

fn special(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, slot: Slot) {
    let stick = f.input.peek(Command::Special).stick;
    match slot {
        Slot::SpecialSide => f.facing = stick.x.signum(),
        Slot::SpecialNeutral if f.input.last_side_age <= TURNAROUND_SPECIAL => f.facing = f.input.last_side,
        _ => {}
    }
    let bit = 1 << (slot as u8 - Slot::SpecialNeutral as u8);
    if !f.grounded() && def.moves.get(slot as usize).is_some_and(|m| m.once_per_air) {
        f.specials_spent |= bit;
    }
    f.start_move(slot as u8, def, ctx.me, ctx.events);
}

fn special_available(f: &Fighter, def: &FighterDef, slot: Slot) -> bool {
    let bit = 1 << (slot as u8 - Slot::SpecialNeutral as u8);
    f.grounded() || f.specials_spent & bit == 0 || !def.moves.get(slot as usize).is_some_and(|m| m.once_per_air)
}

fn final_smash(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    if f.meter_ready == 0 || !f.input.wants(Command::Special) {
        return false;
    }
    if special_slot(f.input.peek(Command::Special).stick) != Slot::SpecialNeutral {
        return false;
    }
    f.input.consume(Command::Special);
    f.meter_ready = 0;
    f.meter = 0;
    f.start_move(Slot::FinalSmash as u8, def, ctx.me, ctx.events);
    true
}

// ---------------------------------------------------------------- ground movement

/// Dash, turn, walk, crouch and platform drop.
fn steer(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    let a = &def.attributes;
    let stick = f.input.stick;
    let soft = ctx.stage.floors.get(usize::from(f.floor)).is_some_and(|floor| floor.soft);
    // One tap may be seen on its way down, and begin a crouch.
    let tapped = if f.action == Action::Crouch {
        f.input.drop_tap
    } else {
        f.input.tapped_down(PLATFORM_DROP_STICK, PLATFORM_DROP_FLICK)
    };
    if soft && tapped {
        let floor = f.floor;
        f.leave_ground();
        f.start(Action::PlatformDrop, PLATFORM_DROP_FRAMES);
        f.drop_floor = floor;
        f.drop_ticks = PLATFORM_DROP_OPEN;
        f.vel = vec2(f.vel.x, -PLATFORM_DROP_SPEED);
        f.input.spend_down_flick();
        return true;
    }
    if f.input.wants(Command::Dash) && stick.x.abs() >= DASH_STICK {
        begin_dash(f, ctx, def, stick.x.signum());
        return true;
    }
    if stick.y <= CROUCH_STICK && stick.y.abs() > stick.x.abs() {
        if f.action != Action::Crouch {
            f.start(Action::Crouch, 0);
        }
        return true;
    }
    if let Some(side) = f.input.flicked_dash() {
        begin_dash(f, ctx, def, side);
        return true;
    }
    if stick.x.abs() >= TILT_STICK && !f.input.springs_back() {
        if sign(stick.x) != f.facing {
            f.facing = sign(stick.x);
            f.start(Action::Turn, TURN);
        } else if f.action != Action::Walk && f.action != Action::Turn {
            f.start(Action::Walk, 0);
        }
        f.vel.x = approach(f.vel.x, stick.x * a.walk_speed, a.walk_accel);
        return true;
    }
    if matches!(f.action, Action::Walk | Action::Crouch) {
        f.start(Action::Idle, 0);
    }
    false
}

fn begin_dash(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, direction: f32) {
    let reversing = direction != f.facing;
    f.pivots = reversing && f.action == Action::Dash;
    f.facing = direction;
    f.input.consume(Command::Dash);
    f.input.flick_age[0] = u8::MAX;
    f.input.spend_pushes();
    f.late_rush = 0;
    f.start(Action::Dash, def.attributes.dash_frames + if reversing { DASH_REVERSE } else { 0 });
    f.vel.x = direction * def.attributes.dash_speed.min(DASH_SPEED_CAP);
    ctx.events.push(Event::Dashed { fighter: ctx.id(), at: f.pos });
}

fn dash(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let back = f.back() >= DASH_STICK;
    let at_once = back && f.frame <= DASH_DANCE + 1 && f.input.wants(Command::Dash) && !ctx.locked;
    if at_once && f.input.wants(Command::Jump) {
        begin_dash(f, ctx, def, -f.facing);
    } else {
        turn_before_jump(f, ctx);
    }
    let smashes = f.frame <= u16::from(SMASH_FLICK_X);
    if on_ground(f, ctx, def, Allowed { smashes, ..FROM_DASH }) || ctx.locked {
        return;
    }
    if at_once || (f.frame > f.length && f.turn_waits()) {
        begin_dash(f, ctx, def, -f.facing);
        return;
    }
    // Back then forward is the start of a reverse aerial rush: a new dash would forget the way back.
    if f.frame >= DASH_REPEAT && f.input.wants(Command::Dash) && !f.pushed_back() {
        begin_dash(f, ctx, def, f.facing);
        return;
    }
    if f.frame > f.length {
        if f.input.stick.x * f.facing >= TILT_STICK {
            f.start(Action::Run, 0);
            run(f, ctx, def);
        } else {
            become_free(f, ctx, def);
        }
    } else if f.frame >= DASH_SLIDE
        && !f.turn_waits()
        && f.input.stick.y <= CROUCH_STICK
        && f.input.stick.y.abs() > f.input.stick.x.abs()
    {
        // Keeps its speed, which traction then stops.
        f.start(Action::Crouch, 0);
        ctx.events.push(Event::Skidded { fighter: ctx.id(), at: f.pos });
    }
}

/// Back and jump on the same frame, or back during the part of a dash that cannot turn: the jump would win, and the
/// fighter would leave the ground facing the wrong way. The speed is kept, for a reverse aerial rush.
fn turn_before_jump(f: &mut Fighter, ctx: &Ctx) {
    let late_rush = f.action == Action::Dash && f.late_rush > 0;
    if !ctx.locked && (f.pushed_back() || late_rush) && f.input.wants(Command::Jump) {
        f.turn_around();
    }
}

fn run(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    turn_before_jump(f, ctx);
    // Let go and attack on the same tick: the skid has not started yet, but the run is over.
    let let_go = f.input.stick.x.abs() < TILT_STICK;
    let allowed = if let_go { Allowed { shield: true, ..FROM_SKID } } else { FROM_RUN };
    if on_ground(f, ctx, def, allowed) || ctx.locked {
        return;
    }
    let forward = f.input.stick.x * f.facing;
    if forward <= -TILT_STICK && !f.input.springs_back() {
        f.turn_around();
        f.start(Action::RunTurn, RUN_TURN);
        ctx.events.push(Event::Skidded { fighter: ctx.id(), at: f.pos });
    } else if f.input.stick.y <= CROUCH_STICK && f.input.stick.y.abs() > forward {
        f.start(Action::Crouch, 0);
    } else if forward < TILT_STICK {
        f.start(Action::RunStop, RUN_STOP);
        ctx.events.push(Event::Skidded { fighter: ctx.id(), at: f.pos });
    }
}

fn run_turn(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ended: bool) {
    if !ended {
        let allowed = Allowed { grab: Some(Slot::PivotGrab), stick: false, shield: false, ..EVERYTHING };
        if on_ground(f, ctx, def, allowed) || ctx.locked {
            return;
        }
        if f.frame >= RUN_TURN_DASH && f.turn_waits() {
            begin_dash(f, ctx, def, -f.facing);
            f.late_rush = LATE_RUSH;
        }
    } else if f.input.stick.x * f.facing >= TILT_STICK {
        f.start(Action::Run, 0);
        run(f, ctx, def);
    } else {
        become_free(f, ctx, def);
    }
}

fn jump_squat(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    if ctx.locked {
        f.go_neutral();
        return;
    }
    // Up smash and up special come straight out of a jump squat.
    if on_ground(f, ctx, def, Allowed { jump: false, ..OUT_OF_SHIELD }) {
        return;
    }
    if f.frame <= f.length {
        return;
    }
    let a = &def.attributes;
    let wants_aerial = f.input.wants(Command::Attack);
    let held = f.input.holds_jump() || (f.input.tap_jumped && f.input.stick.y >= TILT_STICK);
    let short = !held || f.input.double_jump_press || wants_aerial;
    if f.input.double_jump_press {
        // Both buttons made this one jump, even when the second came a frame later.
        f.input.consume(Command::Jump);
    }
    f.input.recall_early_shield(JUMPSQUAT as u8);
    f.leave_ground();
    f.start(Action::Air, 0);
    f.jumps_left = a.air_jumps;
    if short {
        f.short_hop = true;
        f.vel.y = jump_speed(a.short_hop, a.gravity);
        f.jump_rise = 0;
    } else {
        // More than half of the height comes in the first four frames, then a normal arc.
        f.rise_speed = JUMP_RISE_PART * a.full_hop / f32::from(JUMP_RISE_FRAMES);
        f.rise_after = jump_speed(a.full_hop * (1.0 - JUMP_RISE_PART), a.gravity);
        f.jump_rise = JUMP_RISE_FRAMES;
        f.vel.y = f.rise_speed;
    }
    let limit = a.air_speed.max(a.run_speed * JUMP_KEEP);
    f.vel.x = (f.vel.x * JUMP_KEEP + f.input.stick.x * JUMP_STICK).clamp(-limit, limit);
    ctx.events.push(Event::Jumped { fighter: ctx.id(), at: f.pos, in_air: false });
    in_air(f, ctx, def);
}

/// Take-off speed that reaches `height` under gravity applied once per frame before moving.
pub fn jump_speed(height: f32, gravity: f32) -> f32 {
    (2.0 * gravity * height).sqrt() + gravity * 0.5
}

// ---------------------------------------------------------------- air

fn in_air(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    if ctx.locked {
        return false;
    }
    if final_smash(f, ctx, def) {
        return true;
    }
    if f.input.wants(Command::Special) {
        let slot = special_slot(f.input.peek(Command::Special).stick);
        if special_available(f, def, slot) {
            f.input.consume(Command::Special);
            special(f, ctx, def, slot);
            return true;
        }
    }
    if !f.air_dodged && f.input.wants(Command::Shield) {
        f.input.consume(Command::Shield);
        air_dodge(f, ctx, def);
        return true;
    }
    if f.input.jumps_into_attack() && jump_in_air(f, ctx, def) {
        return true;
    }
    if f.input.wants(Command::Attack) {
        let stick = f.input.peek(Command::Attack).stick;
        f.input.consume(Command::Attack);
        if f.input.tap_jumped {
            // The up of this attack is not a jump as well.
            f.input.consume(Command::Jump);
        }
        aerial(f, ctx, def, stick);
        return true;
    }
    if f.input.wants(Command::Jump) {
        if jump_in_air(f, ctx, def) {
            return true;
        }
    } else if flicked_off_wall(f) && wall_jump(f, ctx, def) {
        return true;
    }
    false
}

/// Uses the waiting jump on a wall, a head or the air. An attack that came with it waits for the next frame.
fn jump_in_air(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    if !(wall_jump(f, ctx, def) || footstool(f, ctx, def) || air_jump(f, ctx, def)) {
        return false;
    }
    if f.input.jumps_into_attack() {
        f.input.hold_attack_for_jump();
    }
    f.input.consume(Command::Jump);
    true
}

fn aerial(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, stick: Vec2) {
    let forward = stick.x * f.facing;
    let slot = if stick.x.abs().max(stick.y.abs()) < AERIAL_STICK {
        Slot::AirNeutral
    } else if stick.y.abs() > stick.x.abs() {
        if stick.y > 0.0 { Slot::AirUp } else { Slot::AirDown }
    } else if forward > 0.0 {
        Slot::AirForward
    } else {
        Slot::AirBack
    };
    f.start_move(slot as u8, def, ctx.me, ctx.events);
}

fn air_jump(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    let a = &def.attributes;
    if f.jumps_left == 0 {
        return false;
    }
    f.jumps_left -= 1;
    f.clear_launch();
    f.start(Action::AirJump, 0);
    f.short_hop = false;
    f.fast_fall = false;
    f.jump_rise = 0;
    f.jumps_back = f.input.stick.x * f.facing <= -TILT_STICK;
    f.vel.y = jump_speed(a.air_jump, a.gravity);
    f.vel.x = if f.input.stick.x.abs() >= TILT_STICK {
        f.input.stick.x * a.air_speed * AIR_JUMP_STICK
    } else {
        f.vel.x * AIR_JUMP_KEEP
    };
    ctx.events.push(Event::Jumped { fighter: ctx.id(), at: f.pos, in_air: true });
    true
}

fn flicked_off_wall(f: &Fighter) -> bool {
    f.input.stick.x.abs() >= WALL_JUMP_STICK && f.input.tilt_age[0] <= WALL_JUMP_FLICK
}

/// Jumps off a wall within reach, on the side opposite to the stick.
fn wall_jump(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    let a = &def.attributes;
    if !a.wall_jump || !flicked_off_wall(f) || f.action == Action::Tumble {
        return false;
    }
    let away = f.input.stick.x.signum();
    let mut probe = f.pos - unit_x(away) * WALL_JUMP_REACH;
    let before = probe;
    let mut contact = Contact::default();
    collision::push_out(ctx.stage, &mut probe, body(f, def), &mut contact);
    if probe == before || contact.wall != Some(away) {
        return false;
    }
    f.wall_jumps = f.wall_jumps.saturating_add(1);
    f.facing = away;
    f.vel = Vec2::ZERO;
    f.jump_rise = 0;
    f.fast_fall = false;
    f.start(Action::WallJump, WALL_JUMP_FRAMES);
    true
}

/// Jumps off the head of a fighter right below.
fn footstool(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    if f.footstool_lock > 0 {
        return false;
    }
    if f.vel.y > FOOTSTOOL_MAX_RISE {
        return false;
    }
    // The nearest head, not the first player slot.
    let mut target = None;
    let mut nearest = f32::INFINITY;
    for (i, other) in ctx.others.iter().enumerate() {
        if i == ctx.me || !other.is_present() || other.is_untouchable() || other.action.is_respawning() {
            continue;
        }
        if matches!(other.action, Action::Grabbed) || other.action.is_on_ledge() {
            continue;
        }
        let other_def = &ctx.data.fighters[usize::from(other.def)];
        let head = other.pos.y + body(other, other_def).height;
        let near = (other.pos.x - f.pos.x).abs() <= other_def.attributes.half_width + FOOTSTOOL_REACH_X;
        let (below, above) = FOOTSTOOL_REACH_Y;
        let distance = (vec2(other.pos.x, head) - f.pos).length_squared();
        let closer = distance < nearest || (distance == nearest && odd(ctx.tick));
        if near && f.pos.y >= head - below && f.pos.y <= head + above && closer {
            (target, nearest) = (Some(i as u8), distance);
        }
    }
    let Some(victim) = target else { return false };
    let scale = (0..f.footstools).fold(1.0, |s, _| s * FOOTSTOOL_DECAY);
    f.footstools = f.footstools.saturating_add(1);
    f.start(Action::Air, 0);
    f.clear_launch();
    f.jump_rise = 0;
    f.fast_fall = false;
    f.vel.y = jump_speed(FOOTSTOOL_HEIGHT * scale, def.attributes.gravity);
    ctx.interactions.push(Interaction::Footstool { by: ctx.id(), victim });
    true
}

/// Counts a dodge. It plays at the stale level reached before it.
fn begin_dodge(f: &mut Fighter) {
    f.dodge_level = f.dodge_stale;
    f.dodge_stale = (f.dodge_stale + 1).min(DODGE_STALE_MAX);
    f.dodge_clock = 0;
    f.dodge_end = 0;
}

/// The fighter can act again in `lag` frames: recovery starts from there.
fn end_dodge(f: &mut Fighter, lag: u16) {
    f.dodge_end = lag + DODGE_RECOVERY_AFTER_END;
}

/// Intangible frames of a dodge: later and fewer once dodges are fully stale.
fn stale_window((first, last): (u16, u16), level: u8, staling: DodgeStaling) -> (u16, u16) {
    if level < DODGE_STALE_MAX {
        return (first, last);
    }
    let frames = (f32::from(last - first + 1) * staling.lasts).round() as u16;
    (first + staling.delay, first + staling.delay + frames - 1)
}

fn air_dodge(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let d = &def.attributes.dodge;
    let stick = f.input.stick;
    f.air_dodged = true;
    f.fast_fall = false;
    if stick.length() >= DODGE_STICK {
        let direction = stick.normalized();
        let from_up = (angle_of(direction) - 90.0).abs();
        let steep = if from_up > 180.0 { 360.0 - from_up } else { from_up };
        let total = d.air_directional_total[((steep / 45.0).round() as usize).min(4)];
        f.start(Action::AirDodge, total);
        f.dodge_direction = direction;
        f.jump_rise = 0;
        let tumbling = f.tumble;
        f.clear_launch();
        f.tumble = tumbling;
    } else {
        // Keeps all its momentum, what is left of a launch included.
        f.start(Action::AirDodge, d.air.total);
        f.dodge_direction = Vec2::ZERO;
    }
    begin_dodge(f);
    ctx.events.push(Event::Dodged { fighter: ctx.id(), at: f.pos });
    air_dodging(f, ctx, def, false);
}

impl Fighter {
    /// Frames before a directional air dodge leaves. None when it is aimed at the ground.
    fn dodge_windup(&self) -> u16 {
        if self.dodge_direction.y <= -WAVEDASH_AIM { 0 } else { AIR_DODGE_WINDUP }
    }
}

fn air_dodging(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ended: bool) {
    let d = &def.attributes.dodge;
    let level = f.dodge_level;
    let directional = f.dodge_direction != Vec2::ZERO;
    let mut window = if directional { d.air_directional } else { d.air.intangible };
    if level == DODGE_STALE_MAX {
        window.0 = (window.0 + AIR_DODGE_STALE_DELAY).min(window.1);
    }
    if f.frame == window.0 {
        f.set_intangible(window.1 - window.0 + 1);
    }
    if directional {
        let windup = f.dodge_windup();
        let burst = windup + 1..=windup + AIR_DODGE_BURST;
        if f.frame <= windup {
            f.vel = f.dodge_direction * -AIR_DODGE_WINDUP_SPEED;
        } else if burst.contains(&f.frame) {
            // Decelerating: speeds n, n-1, ..., 1 that add up to the full distance.
            let n = f32::from(AIR_DODGE_BURST);
            let left = f32::from(windup + AIR_DODGE_BURST + 1 - f.frame);
            let distance = AIR_DODGE_DISTANCE * (1.0 - f32::from(level) * AIR_DODGE_STALE_DISTANCE);
            f.vel = f.dodge_direction * (distance * left * 2.0 / (n * (n + 1.0)));
        }
    }
    if ended {
        end_dodge(f, 0);
        f.go_neutral();
        in_air(f, ctx, def);
    }
}

// ---------------------------------------------------------------- moves

fn run_move(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let id = f.mv;
    let Some(mv) = def.moves.get(usize::from(id)) else { return };
    f.footstool_lock = FOOTSTOOL_LOCKOUT;
    let grounded = f.grounded();
    // Here because the frame has just advanced: on a frame held by hitlag, the group would hit again forever.
    for h in &mv.hitboxes {
        let active = f.frame > h.frames.0 && f.frame <= h.frames.1;
        if h.rehit > 0 && active && h.when.allows(grounded) && (f.frame - h.frames.0).is_multiple_of(h.rehit) {
            f.hit_mask[usize::from(h.group & 7)] = 0;
        }
    }

    if mv.kind == MoveKind::Special && f.frame <= B_REVERSE_FRAMES && !f.reversed {
        let flicked_back = f.back() >= DODGE_STICK && f.input.tilt_age[0] <= B_REVERSE_FLICK;
        if flicked_back {
            f.reversed = true;
            f.facing = -f.facing;
            f.vel.x = -f.vel.x;
        }
    }
    let aim = mv.aim_down.filter(|a| f.frame <= a.until && !grounded && aims_down(f));
    let mv = match aim.and_then(|a| Some((a.next, def.moves.get(usize::from(a.next))?))) {
        Some((next, aimed)) => {
            // Everything else goes on: only what comes out of the wind-up changes.
            (f.mv, f.length) = (next, aimed.total);
            f.fast_fall = false;
            f.vel.y = f.vel.y.max(-def.attributes.fall_speed);
            f.input.spend_down_flick();
            aimed
        }
        None => mv,
    };
    if mv.charge == Some(f.frame) && f.input.holds_attack() {
        f.charging = true;
        ctx.events.push(Event::ChargeStarted { fighter: ctx.id() });
    }
    let frame = f.frame;
    for event in mv.events.iter().filter(|e| e.frame == frame && e.when.allows(grounded)) {
        run_event(f, ctx, event.kind);
    }
    if mv.kind == MoveKind::Throw && f.partner != NONE {
        f.set_intangible(1);
    }

    if let Some(next) = mv.follow_up {
        let (first, last) = next.window;
        if f.frame >= first && f.frame <= last {
            let go = match next.trigger {
                Trigger::Attack => f.input.take(Command::Attack).is_some() || f.input.holds(button::ATTACK),
                Trigger::Special => f.input.take(Command::Special).is_some(),
                Trigger::Hit => f.connected,
                Trigger::Always => f.frame == last,
                Trigger::Land => false,
            };
            if go {
                f.chain_move(next.next, def, ctx.me, ctx.events);
                run_move(f, ctx, def);
                return;
            }
        }
    }

    if let Some(choice) = mv.choice.filter(|c| f.partner != NONE && f.frame >= c.window.0 && f.frame <= c.window.1) {
        let entry = match throw_toward(f) {
            Some(Slot::ThrowBack) => choice.back,
            Some(Slot::ThrowUp) => choice.up,
            // Still held from the aim.
            Some(Slot::ThrowDown) if !grounded && aims_down(f) => return,
            Some(Slot::ThrowDown) => choice.down,
            _ => return,
        };
        f.chain_move(entry.next, def, ctx.me, ctx.events);
        f.frame = entry.from;
        run_move(f, ctx, def);
    }
}

/// The stick is held diagonally down, on the side the fighter faces.
fn aims_down(f: &Fighter) -> bool {
    let s = f.input.stick.faced(f.facing);
    let (along, down) = (s.x, -s.y);
    s.length() >= SPECIAL_STICK && along > 0.0 && down >= along * DIAGONAL_STICK && along >= down * DIAGONAL_STICK
}

fn run_event(f: &mut Fighter, ctx: &mut Ctx, event: EventKind) {
    match event {
        EventKind::Velocity { x, y } => {
            if let Some(x) = x {
                f.vel.x = x * f.facing;
                f.move_speed.x = x.abs();
            }
            if let Some(y) = y {
                f.vel.y = y;
                f.move_speed.y = y.abs();
                f.fast_fall = false;
                f.jump_rise = 0;
                if y > 0.0 && f.grounded() {
                    f.leave_ground();
                }
            }
        }
        EventKind::Aim { speed, angle, spread } => {
            let mut a = angle;
            if f.input.stick.length() >= SPECIAL_STICK {
                let wanted = angle_of(f.input.stick.faced(f.facing));
                let mut off = wanted - angle;
                if off > 180.0 {
                    off -= 360.0;
                } else if off < -180.0 {
                    off += 360.0;
                }
                a += off.clamp(-spread, spread);
            }
            f.vel = polar(a, speed).faced(f.facing);
            f.move_speed = vec2(f.vel.x.abs(), f.vel.y.abs());
            f.fast_fall = false;
            f.jump_rise = 0;
            if f.vel.y > 0.0 && f.grounded() {
                f.leave_ground();
            }
        }
        EventKind::Air { gravity, drift } => {
            f.move_gravity = gravity;
            f.move_drift = drift;
        }
        EventKind::Traction(k) => f.move_traction = k,
        // Getting up from a trip protects less than the same attack from the ground.
        EventKind::Intangible(n) => f.set_intangible(if f.tripped { n.min(TRIP_ATTACK.0) } else { n }),
        EventKind::Armor { frames, armor } => {
            f.armor = armor;
            f.armor_left = frames;
        }
        EventKind::Reflect { frames, .. } => f.reflect_left = frames,
        EventKind::Counter { frames, .. } => f.counter_left = frames,
        EventKind::Projectile { id, offset, angle } => {
            ctx.interactions.push(Interaction::Fire { by: ctx.id(), id, offset, angle });
        }
        EventKind::Flip => f.facing = -f.facing,
        EventKind::Release => ctx.interactions.push(Interaction::Release { by: ctx.id() }),
        EventKind::Blow(hitbox) => ctx.interactions.push(Interaction::Blow { by: ctx.id(), hitbox }),
        EventKind::Cue(cue) => ctx.events.push(Event::Cue { fighter: ctx.id(), cue }),
    }
}

fn end_move(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let Some(mv) = def.moves.get(usize::from(f.mv)) else {
        f.go_neutral();
        return;
    };
    match mv.kind {
        MoveKind::Pummel if f.partner != NONE => {
            f.start(Action::GrabHold, 0);
            holding(f, ctx, def);
            return;
        }
        MoveKind::Throw => f.partner = NONE,
        _ => {}
    }
    if mv.helpless && !f.grounded() {
        let lag = mv.landing_lag;
        f.start(Action::Helpless, 0);
        f.landing_lag = lag;
        return;
    }
    become_free(f, ctx, def);
}

// ---------------------------------------------------------------- grab

fn holding(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    if f.partner == NONE {
        become_free(f, ctx, def);
        return;
    }
    // Time ran out during a pummel: `combat::hold` lets go on this tick.
    if ctx.others.get(usize::from(f.partner)).is_some_and(crate::combat::hold_is_over) {
        return;
    }
    if f.input.wants(Command::Attack) || f.input.wants(Command::Grab) {
        f.input.consume(Command::Attack);
        f.input.consume(Command::Grab);
        f.start_move(Slot::Pummel as u8, def, ctx.me, ctx.events);
        return;
    }
    if let Some(slot) = throw_toward(f) {
        f.start_move(slot as u8, def, ctx.me, ctx.events);
    }
}

/// The throw that the stick asks for.
fn throw_toward(f: &Fighter) -> Option<Slot> {
    let s = f.input.stick;
    if s.x.abs().max(s.y.abs()) < DODGE_STICK {
        return None;
    }
    Some(if s.y.abs() > s.x.abs() {
        if s.y > 0.0 { Slot::ThrowUp } else { Slot::ThrowDown }
    } else if s.x * f.facing > 0.0 {
        Slot::ThrowForward
    } else {
        Slot::ThrowBack
    })
}

/// Lowers `hold` for each new stick direction or button. After a button, the same one counts again 2 frames later
/// and anything else 3 frames later. The stick never counts on two frames in a row.
fn mash(f: &mut Fighter, stick: f32, button: f32) {
    let pressed = f.input.mashed_buttons();
    let after_stick = f.mash_last == 0;
    let button_counts = match f.mash_lock {
        0 => true,
        1 => after_stick || pressed & f.mash_last != 0,
        _ => false,
    };
    if pressed != 0 && button_counts {
        f.hold -= button;
        f.mash_lock = 3;
        f.mash_last = pressed;
        if pressed & (button::JUMP | button::JUMP_ALT) != 0 {
            f.mash_jumps = f.mash_jumps.saturating_add(1);
        }
    } else if f.input.stick_moved && f.mash_lock == 0 {
        f.hold -= stick;
        f.mash_lock = 2;
        f.mash_last = 0;
    }
}

// ---------------------------------------------------------------- shield and dodges

fn shielding(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    f.shield -= SHIELD_DECAY;
    if f.shield <= 0.0 {
        break_shield(f, ctx.me, def, ctx.events);
        return;
    }
    let stick = f.input.stick;
    if ctx.locked {
        f.go_neutral();
        return;
    }
    // Holding special tilts the shield freely: no dodge, no jump. A press of up special still goes through.
    let tilting = f.input.holds(button::SPECIAL);
    if on_ground(f, ctx, def, Allowed { grab: Some(Slot::Grab), jump: !tilting, ..OUT_OF_SHIELD }) {
        return;
    }
    if tilting {
        f.input.consume(Command::Special);
        f.input.consume(Command::Jump);
        f.input.dodge_age = u8::MAX;
    } else if shield_dodge(f, ctx, def) {
        return;
    }
    f.shield_tilt = f.shield_tilt.lerp(stick, SHIELD_TILT_PACE);
    if !f.input.holds(button::SHIELD) && f.frame > SHIELD_MIN_HOLD {
        // A parry is refused when the shield drops too soon after blocking.
        let too_soon = f.parry_lock > 0;
        f.start(Action::ShieldDrop, SHIELD_DROP);
        f.shield_regen_delay = SHIELD_REGEN_DELAY;
        f.parry_lock = if too_soon { SHIELD_DROP as u8 + 1 } else { 0 };
        f.shield_tilt = Vec2::ZERO;
    }
}

/// Roll or spot dodge out of a shield.
fn shield_dodge(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    let Some(stick) = f.input.dodge_asked() else { return false };
    let action = if stick.x.abs() <= stick.y.abs() {
        Action::SpotDodge
    } else if stick.x * f.facing > 0.0 {
        Action::RollForward
    } else {
        Action::RollBack
    };
    dodge(f, ctx, def, action);
    true
}

pub fn break_shield(f: &mut Fighter, me: usize, def: &FighterDef, events: &mut Events) {
    f.shield = SHIELD_AFTER_BREAK;
    f.leave_ground();
    f.start(Action::BreakLaunch, 0);
    f.set_intangible(SHIELD_BREAK_LAUNCH_INTANGIBLE);
    f.push = 0.0;
    let up = jump_speed(SHIELD_BREAK_HEIGHT, def.attributes.gravity);
    f.vel = vec2(-f.facing * up * crate::math::cos(SHIELD_BREAK_ANGLE), up);
    events.push(Event::ShieldBroken { fighter: me as u8, at: f.pos });
}

fn dodge(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, action: Action) {
    let d = &def.attributes.dodge;
    let level = f32::from(f.dodge_stale);
    begin_dodge(f);
    let (frames, staling) = ground_dodge(d, action);
    let length = (f32::from(frames.total) * (1.0 + staling.longer * level) - 1e-3).ceil() as u16;
    f.shield_tilt = Vec2::ZERO;
    f.shield_regen_delay = SHIELD_REGEN_DELAY;
    f.input.consume(Command::Dash);
    f.input.dodge_age = u8::MAX;
    f.start(action, length);
    f.roll_direction = if action == Action::RollForward { f.facing } else { -f.facing };
    ctx.events.push(Event::Dodged { fighter: ctx.id(), at: f.pos });
    dodging(f, ctx, def, false);
}

fn ground_dodge(d: &DodgeDef, action: Action) -> (DodgeFrames, DodgeStaling) {
    match action {
        Action::SpotDodge => (d.spot, SPOT_DODGE_STALING),
        Action::RollForward => (d.roll_forward, ROLL_FORWARD_STALING),
        _ => (d.roll_back, ROLL_BACK_STALING),
    }
}

fn dodging(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ended: bool) {
    let d = &def.attributes.dodge;
    let spot = f.action == Action::SpotDodge;
    let (frames, staling) = ground_dodge(d, f.action);
    let window = stale_window(frames.intangible, f.dodge_level, staling);
    if f.frame == window.0 {
        f.set_intangible(window.1 - window.0 + 1);
    }
    if ended {
        if f.action == Action::RollForward {
            f.facing = -f.facing;
        }
        end_dodge(f, 0);
        become_free(f, ctx, def);
        return;
    }
    if spot {
        if f.frame + SPOT_DODGE_CANCEL > f.length {
            let cancel = Allowed { specials: true, up_special: true, attacks: true, up_smash: true, ..NOTHING };
            if on_ground(f, ctx, def, cancel) {
                end_dodge(f, 0);
            }
        }
    } else {
        f.vel.x = roll_speed(f.frame, f.length, d.roll_distance) * f.roll_direction;
    }
}

/// Speed on each frame of a roll: smooth start and stop, adding up to `distance`.
fn roll_speed(frame: u16, length: u16, distance: f32) -> f32 {
    let travel = |i: u16| {
        let t = (f32::from(i) / (f32::from(length) * ROLL_MOVES)).min(1.0);
        t * t * (3.0 - 2.0 * t)
    };
    (travel(frame) - travel(frame - 1)) * distance
}

// ---------------------------------------------------------------- being hit

fn in_hitstun(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ended: bool) {
    if ended {
        f.consecutive_hits = 0;
        if f.tumble && !f.grounded() {
            f.start(Action::Tumble, 0);
            in_air(f, ctx, def);
        } else {
            if f.grounded() {
                f.vel.x = f.launch.x;
                f.clear_launch();
            }
            become_free(f, ctx, def);
        }
        return;
    }
    if f.grounded() || !f.tumble {
        return;
    }
    let speed = f.launch.length();
    if f.frame > EARLY_AIR_DODGE.0 && speed < EARLY_AIR_DODGE.1 && !f.air_dodged && f.input.wants(Command::Shield) {
        f.input.consume(Command::Shield);
        air_dodge(f, ctx, def);
    } else if f.frame > EARLY_AERIAL.0 && speed < EARLY_AERIAL.1 && f.input.wants(Command::Attack) {
        let stick = f.input.peek(Command::Attack).stick;
        f.input.consume(Command::Attack);
        aerial(f, ctx, def, stick);
    }
}

/// Picks a getup option, after a knockdown or a trip.
fn lying(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ended: bool) {
    let stick = f.input.stick;
    let tripped = f.action == Action::Trip;
    if f.input.wants(Command::Attack) {
        f.input.consume(Command::Attack);
        f.jab_locks = 0;
        f.start_move(Slot::GetupAttack as u8, def, ctx.me, ctx.events);
        if tripped && f.action == Action::Move {
            f.length = TRIP_ATTACK.1;
            f.power = TRIP_ATTACK_POWER;
        }
    } else if stick.x.abs() >= DODGE_STICK {
        f.roll_direction = stick.x.signum();
        get_up(f, Action::GetupRoll, if tripped { TRIP_ROLL } else { GETUP_ROLL });
    } else if ended || stick.y >= DODGE_STICK || f.input.wants(Command::Shield) || f.input.wants(Command::Jump) {
        f.input.consume(Command::Shield);
        f.input.consume(Command::Jump);
        get_up(f, Action::GetupStand, if tripped { TRIP_STAND } else { GETUP_STAND });
    }
    // What follows a trip is not over until the fighter stands.
    f.tripped = tripped && f.action != Action::Trip;
}

fn get_up(f: &mut Fighter, action: Action, (intangible, length): (u16, u16)) {
    f.jab_locks = 0;
    f.start(action, length);
    f.set_intangible(intangible);
}

/// Touching the ground while launched or tumbling.
fn knocked_down(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, floor: u8, impact: f32) {
    let can_tech = !f.untechable
        && f.launch.length() <= TECH_MAX_SPEED_FLOOR
        && (f.tech_window > 0 || f.input.holds(button::SHIELD));
    if can_tech {
        tech_floor(f, ctx, def, floor);
        return;
    }
    let bounces = f.action == Action::Hitstun && f.launch.y <= -BOUNCE_SPEED_FLOOR;
    ctx.events.push(Event::Bounced { fighter: ctx.id(), at: f.pos, speed: impact });
    if bounces {
        f.launch = vec2(f.launch.x, -f.launch.y) * BOUNCE_KEEP_FLOOR;
        f.launch_decay = kb::launch_decay(f.launch);
        f.vel = Vec2::ZERO;
        shorten_hitstun(f);
        f.meteor = false;
        f.vertical = false;
        f.pos.y += 0.01;
        freeze(f, impact);
        return;
    }
    f.touch_ground(floor, def);
    let slide = (f.vel.x + f.launch.x) * KNOCKDOWN_SLIDE;
    f.clear_launch();
    f.vel = vec2(slide, 0.0);
    f.start_late(Action::Bounce, KNOCKDOWN_BOUNCE);
}

fn tech_floor(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, floor: u8) {
    let dodged = f.action == Action::AirDodge;
    f.touch_ground(floor, def);
    f.clear_launch();
    f.vel = Vec2::ZERO;
    f.tech_window = 0;
    f.input.consume(Command::Shield);
    f.input.consume(Command::Dash);
    let stick = f.input.stick;
    if stick.x.abs() >= DODGE_STICK {
        f.roll_direction = stick.x.signum();
        f.start_late(Action::TechRoll, TECH_ROLL);
    } else {
        f.start_late(Action::TechPlace, TECH_IN_PLACE);
    }
    if dodged {
        end_dodge(f, f.length);
        f.intangible = 0;
    }
    // One more than the reference: the window opens now and is counted down before the first frame.
    f.set_intangible(TECH_INTANGIBLE + 1);
    ctx.events.push(Event::Teched { fighter: ctx.id(), at: f.pos });
}

/// Direction a launched body wants to face the air with, see `Fighter::heading`.
fn wanted_heading(f: &Fighter) -> f32 {
    let speed = (f.vel + f.launch).faced(f.facing);
    angle_of(vec2(speed.x - BODY_LEAN, speed.y))
}

impl Fighter {
    /// Turns the body to its flight at once, when it is thrown.
    pub(crate) fn aim_body(&mut self) {
        self.heading = wanted_heading(self);
    }

    /// Rolls the body toward its flight, by the shortest way.
    fn turn_body(&mut self) {
        let mut gap = wanted_heading(self) - self.heading;
        if gap > 180.0 {
            gap -= 360.0;
        } else if gap < -180.0 {
            gap += 360.0;
        }
        self.heading = wrap_degrees(self.heading + gap.clamp(-BODY_TURN, BODY_TURN));
    }
}

fn shorten_hitstun(f: &mut Fighter) {
    let left = f.length.saturating_sub(f.frame);
    f.length = f.frame + (f32::from(left) * BOUNCE_HITSTUN).floor() as u16;
}

/// Short freeze when a launched body hits a surface.
fn freeze(f: &mut Fighter, speed: f32) {
    f.hitlag = (IMPACT_FREEZE + speed * IMPACT_FREEZE_PER_SPEED).min(IMPACT_FREEZE_MAX) as u16;
    f.hitlag_total = f.hitlag;
}

/// Hitting a wall or a ceiling while launched. Techs need hitstun, bounces only tumble.
fn slammed(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, contact: Contact) {
    let speed = f.launch.length();
    let techs = f.launched() && f.tumble && !f.untechable && f.tech_window > 0 && speed < TECH_MAX_SPEED_WALL;
    if let Some(away) = contact.wall
        && f.launch.x * away < 0.0
    {
        if techs {
            f.clear_launch();
            f.vel = Vec2::ZERO;
            f.facing = away;
            f.tech_window = 0;
            f.input.consume(Command::Shield);
            f.start_late(Action::TechWall, TECH_WALL_FRAMES);
            f.set_intangible(TECH_INTANGIBLE + 1);
            ctx.events.push(Event::Teched { fighter: ctx.id(), at: f.pos });
        } else if f.tumble && f.launch.x.abs() >= BOUNCE_SPEED_WALL {
            f.launch = vec2(-f.launch.x, f.launch.y) * BOUNCE_KEEP_WALL;
            bounced(f, ctx, speed);
        } else {
            f.launch.x = 0.0;
        }
    } else if contact.ceiling && f.launch.y > 0.0 {
        if techs {
            f.clear_launch();
            f.vel = Vec2::ZERO;
            f.tech_window = 0;
            f.input.consume(Command::Shield);
            f.start_late(Action::TechCeiling, TECH_CEILING.1);
            f.set_intangible(TECH_CEILING.0 + 1);
            ctx.events.push(Event::Teched { fighter: ctx.id(), at: f.pos });
        } else if f.tumble && f.launch.y >= BOUNCE_SPEED_WALL {
            f.launch = vec2(f.launch.x, -f.launch.y) * BOUNCE_KEEP_WALL;
            f.vel.y = 0.0;
            shift(f, ctx, def, vec2(f.input.stick.x * CEILING_SHIFT, 0.0));
            bounced(f, ctx, speed);
        } else {
            f.launch.y = 0.0;
        }
    }
}

fn bounced(f: &mut Fighter, ctx: &mut Ctx, speed: f32) {
    if f.launched() {
        shorten_hitstun(f);
    }
    freeze(f, speed);
    ctx.events.push(Event::Bounced { fighter: ctx.id(), at: f.pos, speed });
}

// ---------------------------------------------------------------- ledge

/// First frame of the current move that can grab a ledge, 0 for never.
fn ledge_from(f: &Fighter, def: &FighterDef) -> u16 {
    def.moves.get(usize::from(f.mv)).map_or(0, |m| m.ledge_from)
}

fn try_ledge(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) -> bool {
    let recovering = match f.action {
        Action::Air | Action::AirJump | Action::Helpless | Action::Tumble => f.total_y() <= 0.0,
        Action::WallJump => f.frame > WALL_JUMP_STARTUP && f.total_y() <= 0.0,
        Action::AirDodge => f.dodge_direction != Vec2::ZERO && f.frame >= AIR_DODGE_LEDGE,
        Action::Move => {
            let from = ledge_from(f, def);
            from > 0 && f.frame >= from
        }
        _ => false,
    };
    if !recovering || f.ledge_lock > 0 || f.ledge_grabs >= LEDGE_MAX_GRABS || f.input.stick.y <= -DODGE_STICK {
        return false;
    }
    let a = &def.attributes;
    for (i, ledge) in ctx.stage.ledges.iter().enumerate() {
        // Distance from the fighter to the ledge, toward the stage.
        let gap = (ledge.corner.x - f.pos.x) * ledge.inward;
        let reach = if f.facing == ledge.inward { a.ledge_reach.x } else { a.ledge_reach.x * LEDGE_REACH_BEHIND };
        let height = ledge.corner.y - f.pos.y;
        if gap < -0.5 || gap > reach || height < 1.0 || height > a.ledge_reach.y {
            continue;
        }
        grab_ledge(f, ctx, def, i, ledge);
        return true;
    }
    false
}

fn grab_ledge(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, index: usize, ledge: &Ledge) {
    let a = &def.attributes;
    let hang = ledge_point(ledge, a.ledge_hang);
    let from_below = f.pos.y < hang.y;
    let grabs = f.ledge_grabs;
    let dodged = f.action == Action::AirDodge;
    f.ledge_grabs += 1;
    let speed = LEDGE_SNAP_SPEED[usize::from(f.ledge_grabs)];
    let intangible = if grabs == 0 && !f.trumped { kb::ledge_intangibility(f.airtime, f.percent) } else { 0 };
    f.start_late(Action::LedgeSnap, (f32::from(LEDGE_SNAP) / speed).round() as u16);
    if dodged {
        end_dodge(f, f.length);
    }
    if f.input.stick.y >= DODGE_STICK {
        // Up was for the recovery: the ledge waits for another push.
        f.input.tilt_age[1] = u8::MAX;
    }
    f.restore_air_options(def);
    f.clear_launch();
    f.vel = Vec2::ZERO;
    f.push = 0.0;
    f.pos = hang;
    f.facing = ledge.inward;
    f.ledge = index as u8;
    f.trump_pending = false;
    f.airtime = 0;
    f.wall_jumps = 0;
    // Two-frame: grabbing from below leaves the first two frames open. They are skipped in `on_ledge`.
    f.hold_ticks = intangible;
    if !from_below && intangible > 0 {
        f.intangible = intangible + 1;
        f.hold_ticks = 0;
    } else {
        f.intangible = 0;
    }
    ctx.events.push(Event::LedgeGrabbed { fighter: ctx.id(), at: ledge.corner });
    for (i, other) in ctx.others.iter().enumerate() {
        let holds = matches!(other.action, Action::LedgeSnap | Action::LedgeHang) && other.ledge == index as u8;
        if i != ctx.me && holds {
            ctx.interactions.push(Interaction::Trump { victim: i as u8 });
        }
    }
}

fn ledge_point(ledge: &Ledge, offset: Vec2) -> Vec2 {
    vec2(ledge.corner.x - offset.x * ledge.inward, ledge.corner.y + offset.y)
}

/// Climbs from the hanging position up and over the corner. `t` runs from 0 to 1.
fn climb(ledge: &Ledge, hang: Vec2, distance: f32, t: f32) -> Vec2 {
    let t = t.clamp(0.0, 1.0);
    let up = (t / 0.6).min(1.0);
    let over = ((t - 0.35) / 0.65).max(0.0);
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    vec2(
        ledge.corner.x + ledge.inward * (-hang.x + (hang.x + distance) * ease(over)),
        ledge.corner.y + hang.y * (1.0 - ease(up)),
    )
}

fn on_ledge(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ended: bool) {
    let a = &def.attributes;
    let Some(ledge) = ctx.stage.ledges.get(usize::from(f.ledge)).copied() else {
        f.go_neutral();
        return;
    };
    match f.action {
        Action::LedgeSnap => {
            if f.frame == 3 && f.hold_ticks > 2 {
                f.set_intangible(f.hold_ticks - 2);
                f.hold_ticks = 0;
            }
            if ended {
                f.start(Action::LedgeHang, 0);
                ledge_options(f, ctx, def, &ledge);
                let pending = std::mem::take(&mut f.trump_pending);
                let shared = |(i, o): (usize, &Fighter)| {
                    i != ctx.me && o.ledge == f.ledge && matches!(o.action, Action::LedgeSnap | Action::LedgeHang)
                };
                if pending && f.action == Action::LedgeHang && ctx.others.iter().enumerate().any(shared) {
                    trump(f);
                }
            }
        }
        Action::LedgeHang => {
            if f.frame > LEDGE_HANG_MAX {
                release_ledge(f);
                f.start(Action::Tumble, 0);
                f.tumble = true;
                f.aim_body();
            } else {
                ledge_options(f, ctx, def, &ledge);
            }
        }
        Action::LedgeJump => {
            f.pos = climb(&ledge, a.ledge_hang, LEDGE_JUMP_DISTANCE, f32::from(f.frame) / f32::from(f.length));
            if ended {
                release_ledge(f);
                f.pos = vec2(ledge.corner.x + ledge.inward * LEDGE_JUMP_DISTANCE, ledge.corner.y + 0.5);
                f.start(Action::Air, 0);
                f.vel = vec2(f.input.stick.x * a.air_speed * LEDGE_JUMP_DRIFT, jump_speed(a.full_hop, a.gravity));
                f.jumps_left = a.air_jumps;
                ctx.events.push(Event::Jumped { fighter: ctx.id(), at: f.pos, in_air: false });
                in_air(f, ctx, def);
            }
        }
        _ => {
            let distance = if f.action == Action::LedgeRoll { LEDGE_ROLL_DISTANCE } else { LEDGE_GETUP_DISTANCE };
            f.pos = climb(&ledge, a.ledge_hang, distance, f32::from(f.frame) / (f32::from(f.length) * LEDGE_CLIMB));
            if ended {
                f.pos = vec2(ledge.corner.x + ledge.inward * distance, ledge.corner.y);
                f.ledge = NONE;
                f.touch_ground(ledge.floor, def);
                become_free(f, ctx, def);
            }
        }
    }
}

fn release_ledge(f: &mut Fighter) {
    f.ledge = NONE;
    f.ledge_lock = LEDGE_LOCKOUT_DROP;
    f.intangible = 0;
    f.leave_ground();
}

fn ledge_options(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, ledge: &Ledge) {
    if ctx.locked {
        return;
    }
    let share = LEDGE_OPTION_INTANGIBILITY[usize::from(f.ledge_grabs.min(LEDGE_MAX_GRABS))];
    let protect = |f: &mut Fighter, frames: u16| f.intangible = (f32::from(frames) * share) as u16;
    let stick = f.input.stick;
    let inward = stick.x * ledge.inward;
    // Tilted for however long, a stick that is not fully pushed can begin a new push.
    for (age, tilt) in f.input.tilt_age.iter_mut().zip([stick.x, stick.y]) {
        if tilt.abs() < DODGE_STICK {
            *age = 1;
        }
    }
    // Getting up and dropping cannot be buffered: the stick has to move once the fighter hangs.
    let (frame, age) = (f.frame, f.input.tilt_age);
    let fresh = |axis: usize| age[axis] < u8::MAX && u16::from(age[axis]) <= frame;
    if f.input.wants(Command::Jump) || (stick.y >= DODGE_STICK && age[1] < u8::MAX) {
        f.input.consume(Command::Jump);
        f.start(Action::LedgeJump, LEDGE_JUMP.1);
        protect(f, LEDGE_JUMP.0);
    } else if f.input.wants(Command::Attack) || f.input.wants(Command::Special) {
        f.input.consume(Command::Attack);
        f.input.consume(Command::Special);
        // The attack climbs first: the fighter is on the stage from its first frame, protected by intangibility.
        f.ledge = NONE;
        f.pos = vec2(ledge.corner.x + ledge.inward * LEDGE_ATTACK_DISTANCE, ledge.corner.y);
        f.touch_ground(ledge.floor, def);
        f.start_move(Slot::LedgeAttack as u8, def, ctx.me, ctx.events);
        let last_hit =
            def.moves.get(Slot::LedgeAttack as usize).and_then(|m| m.hitboxes.iter().map(|h| h.frames.1).max());
        protect(f, last_hit.unwrap_or(20));
    } else if f.input.wants(Command::Shield) {
        f.input.consume(Command::Shield);
        f.start(Action::LedgeRoll, LEDGE_ROLL.1);
        protect(f, LEDGE_ROLL.0);
    } else if inward >= DODGE_STICK && fresh(0) {
        f.input.consume(Command::Dash);
        f.start(Action::LedgeGetup, LEDGE_GETUP.1);
        protect(f, LEDGE_GETUP.0);
    } else if (inward <= -DODGE_STICK && fresh(0)) || (stick.y <= -DODGE_STICK && fresh(1)) {
        release_ledge(f);
        f.start(Action::Air, 0);
        if stick.y <= -DODGE_STICK {
            f.vel.y = -def.attributes.fast_fall_speed;
            f.fast_fall = true;
            f.input.spend_down_flick();
        }
    }
}

// ---------------------------------------------------------------- movement

fn move_on_ground(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let a = &def.attributes;
    let Some(floor) = ctx.stage.floors.get(usize::from(f.floor)).copied() else {
        f.floor = NONE;
        return;
    };
    let mut falls_off = false;
    let mut slide = 0.0;
    match f.action {
        Action::Run => {
            let target = f.facing * a.run_speed * f.input.stick.x.abs().max(RUN_MIN);
            f.vel.x = approach(f.vel.x, target, a.run_accel + a.traction * 0.5);
            falls_off = true;
        }
        Action::Dash => {
            falls_off = true;
        }
        Action::Walk | Action::Turn if f.input.stick.x.abs() >= TILT_STICK && !f.input.springs_back() => {
            // Speed was set by `steer`. A walk stops at the edge unless the stick is fully pushed.
            falls_off = f.input.stick.x.abs() > WALK_OFF_STICK;
            f.stride += (f.vel.x.abs() / a.walk_speed.max(0.1)).clamp(0.4, 1.0);
        }
        Action::SpotDodge => f.vel.x = 0.0,
        Action::RollForward | Action::RollBack | Action::GetupRoll | Action::TechRoll => {}
        Action::Hitstun => {
            // Pushed along the ground: traction slows the launch. Tumble hits run faster here too.
            let mut steps = if f.tumble { f.clock.advance() } else { 1.0 };
            while steps > 0.0 {
                let dt = steps.min(1.0);
                steps -= dt;
                slide += f.launch.x * dt;
                f.launch.x = approach(f.launch.x, 0.0, a.traction * dt);
            }
            f.vel.x = 0.0;
            falls_off = true;
        }
        Action::Move => {
            f.vel.x = approach(f.vel.x, 0.0, a.traction * f.move_traction);
            falls_off = def.moves.get(usize::from(f.mv)).is_some_and(|m| m.landing == Landing::Continue);
        }
        Action::RunTurn => {
            f.vel.x = approach(f.vel.x, f.facing * a.run_speed * RUN_TURN_SPEED, a.traction * RUN_TURN_BRAKE)
        }
        Action::Grabbed => f.vel.x = 0.0,
        _ => {
            f.vel.x = approach(f.vel.x, 0.0, a.traction);
            falls_off = matches!(f.action, Action::Land | Action::RunStop) && f.vel.x.abs() > SLIDE_OFF_SPEED;
        }
    }
    f.vel.y = 0.0;
    let mut x = f.pos.x + f.vel.x + slide;
    if x < floor.x0 || x > floor.x1 {
        if falls_off {
            f.pos = vec2(x, floor.y);
            f.leave_ground();
            f.jumps_left = a.air_jumps;
            if !matches!(f.action, Action::Hitstun | Action::Move) {
                f.vel.x = f.vel.x.clamp(-a.air_speed, a.air_speed);
                f.start(Action::Air, 0);
            }
            return;
        }
        x = x.clamp(floor.x0, floor.x1);
        // A jump about to leave the ground takes its speed along.
        if f.action != Action::JumpSquat {
            f.vel.x = 0.0;
        }
        f.launch.x = 0.0;
    }
    // Shield pushback stops at the edge, whatever the fighter is doing.
    f.pos = vec2((x + f.push).clamp(floor.x0, floor.x1), floor.y);
    let brake = if f.action == Action::Move { a.traction * SHIELD_PUSH_ATTACKER_TRACTION } else { a.traction };
    f.push = approach(f.push, 0.0, brake);
}

impl Fighter {
    fn total_y(&self) -> f32 {
        self.vel.y + self.launch.y
    }

    fn launched(&self) -> bool {
        matches!(self.action, Action::Hitstun)
    }
}

/// Vertical and horizontal speed the player controls, for one physics step.
fn steer_air(f: &mut Fighter, a: &Attributes) {
    let stick = f.input.stick.x;
    let drifts = f.no_drift == 0
        && !f.launched()
        && !matches!(
            f.action,
            Action::AirDodge
                | Action::BreakLaunch
                | Action::GrabRelease
                | Action::LedgeTrumped
                | Action::TechWall
                | Action::TechCeiling
                | Action::Rebound
        );
    if drifts && stick != 0.0 {
        let accel = (a.air_accel_base + a.air_accel_add * stick.abs()) * f.move_drift;
        let target = sign(stick) * a.air_speed;
        // Above the air speed limit the stick can only slow the fighter down.
        if f.vel.x * sign(stick) < a.air_speed {
            f.vel.x = approach(f.vel.x, target, accel);
        } else {
            f.vel.x = approach(f.vel.x, target, a.air_friction);
        }
    } else if !f.launched() {
        f.vel.x = approach(f.vel.x, 0.0, a.air_friction);
    }

    let can_fast_fall = !matches!(
        f.action,
        Action::Hitstun
            | Action::Tumble
            | Action::AirDodge
            | Action::BreakLaunch
            | Action::GrabRelease
            | Action::LedgeTrumped
            | Action::TechWall
            | Action::TechCeiling
    );
    if can_fast_fall
        && !f.fast_fall
        && f.jump_rise == 0
        && f.vel.y <= 0.0
        && f.move_gravity > 0.0
        && f.input.tapped_down(FAST_FALL_STICK, FAST_FALL_FLICK)
    {
        f.fast_fall = true;
        f.vel.y = -a.fast_fall_speed;
        f.input.spend_down_flick();
    }
}

/// Gravity for `dt` physics steps.
fn fall(f: &mut Fighter, a: &Attributes, dt: f32) {
    if f.jump_rise > 0 {
        f.jump_rise -= 1;
        f.vel.y = if f.jump_rise == 0 { f.rise_after } else { f.rise_speed };
        return;
    }
    let (gravity, limit) = if f.launched() && f.vertical {
        (a.launch_gravity, VERTICAL_LAUNCH_FALL_SPEED)
    } else if f.fast_fall {
        (a.gravity, a.fast_fall_speed)
    } else {
        (a.gravity, a.fall_speed)
    };
    let g = gravity * f.move_gravity * dt;
    if g > 0.0 {
        f.vel.y = if f.vel.y > -limit { (f.vel.y - g).max(-limit) } else { f.vel.y };
    }
}

fn move_in_air(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef) {
    let a = &def.attributes;
    if matches!(f.action, Action::Grabbed | Action::TechWall) {
        return;
    }
    f.airtime = f.airtime.saturating_add(1);
    if f.action == Action::GrabHold || f.partner != NONE {
        f.vel = Vec2::ZERO;
        return;
    }
    // Moves on rails: no gravity and no steering.
    let weightless = match f.action {
        Action::AirDodge => f.dodge_direction != Vec2::ZERO && f.frame <= f.dodge_windup() + AIR_DODGE_BURST,
        Action::WallJump => f.frame <= WALL_JUMP_STARTUP,
        Action::PlatformDrop => true,
        _ => false,
    };
    if !weightless {
        steer_air(f, a);
    }

    // Tumble hitstun runs several physics steps per tick: same path, travelled faster.
    let mut steps = if f.launched() && f.tumble { f.clock.advance() } else { 1.0 };
    while steps > 0.0 {
        let dt = steps.min(1.0);
        steps -= dt;
        let limit = vec2(MAX_AIR_SPEED.x.max(f.move_speed.x), MAX_AIR_SPEED.y.max(f.move_speed.y));
        f.vel = vec2(f.vel.x.clamp(-limit.x, limit.x), f.vel.y.clamp(-limit.y, limit.y));
        // A launch and the first frames of a jump move, then fall. Everything else falls first.
        let mut own = f.vel;
        if !weightless {
            let moves_first = f.launched() || f.jump_rise > 0;
            fall(f, a, dt);
            if !moves_first {
                own = f.vel;
            }
        }
        let total = own + f.launch + vec2(f.push, 0.0);
        if fly(f, ctx, def, total, dt) {
            return;
        }
        f.launch = kb::decay(f.launch, f.launch_decay, dt);
        f.push = approach(f.push, 0.0, SHIELD_PUSH_AIR_BRAKE * dt);
    }
    // Not on contact, which returns above: the body meets the surface the way it was flying.
    if f.tumble && matches!(f.action, Action::Hitstun | Action::Tumble) {
        f.turn_body();
    }

    if f.vel.y <= -a.fall_speed + 1e-4 {
        f.fall_frames = f.fall_frames.saturating_add(1);
    } else {
        f.fall_frames = 0;
    }
    try_ledge(f, ctx, def);
}

/// Moves for one step. Returns true when something ended the flight.
fn fly(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, velocity: Vec2, dt: f32) -> bool {
    // The stick of a wavedash points down, but aims at the platform.
    let wavedash = f.action == Action::AirDodge && f.dodge_direction != Vec2::ZERO;
    let floats = wavedash || matches!(f.action, Action::Hitstun | Action::Tumble | Action::BreakLaunch);
    let holds_down = f.input.stick.y <= CROUCH_STICK && !floats;
    let (floors, drop) = (&ctx.stage.floors, f.drop_floor);
    let passes = |i: u8| i == drop || (holds_down && floors.get(usize::from(i)).is_some_and(|fl| fl.soft));
    let mut pos = f.pos;
    let mut contact = collision::move_airborne(ctx.stage, &mut pos, velocity * dt, body(f, def), passes);
    // The underside of a stage carries a recovery up to the ledge instead of ending it.
    let rides = f.vel.y > 0.0 && f.action == Action::Move && ledge_from(f, def) > 0;
    let glides = rides && contact.slope.dot(velocity) > 0.0;
    if glides {
        let left = (velocity.length() * dt - (pos - f.pos).length()).max(0.0);
        let next = collision::move_airborne(ctx.stage, &mut pos, contact.slope * left, body(f, def), passes);
        contact.wall = next.wall.or(contact.wall);
    }
    f.pos = pos;
    if contact.wall.is_some() || contact.ceiling {
        if matches!(f.action, Action::Hitstun | Action::Tumble) {
            let action = f.action;
            slammed(f, ctx, def, contact);
            if f.action != action || f.hitlag > 0 {
                return true;
            }
        } else {
            if let Some(away) = contact.wall
                && f.vel.x * away < 0.0
            {
                f.vel.x = 0.0;
            }
            if contact.ceiling && f.vel.y > 0.0 && !glides {
                f.vel.y = 0.0;
                f.jump_rise = 0;
            }
        }
    }
    if let Some(floor) = contact.floor {
        land(f, ctx, def, floor, velocity);
        return true;
    }
    false
}

/// Everything that can happen when feet touch the ground.
fn land(f: &mut Fighter, ctx: &mut Ctx, def: &FighterDef, floor: u8, velocity: Vec2) {
    let a = &def.attributes;
    let hard = f.fall_frames >= HARD_LANDING_FALL;
    let normal = if hard { a.hard_landing } else { SOFT_LANDING };
    let impact = velocity.length();
    let at = f.pos;
    match f.action {
        Action::Tumble => {
            knocked_down(f, ctx, def, floor, impact);
            return;
        }
        Action::Hitstun if f.tumble => {
            knocked_down(f, ctx, def, floor, impact);
            return;
        }
        Action::BreakLaunch => {
            f.touch_ground(floor, def);
            f.vel = Vec2::ZERO;
            f.start_late(Action::BreakStand, SHIELD_BREAK_STAND);
            f.set_intangible(SHIELD_BREAK_INTANGIBLE + 1);
            return;
        }
        // A tech bought with an air dodge just before the ground.
        Action::AirDodge if f.tumble && f.frame <= AIR_DODGE_TECH => {
            tech_floor(f, ctx, def, floor);
            return;
        }
        _ => {}
    }

    // Down before the choice of a version was over: on the ground there is only the first one.
    let straight = def
        .moves
        .get(usize::from(f.attack))
        .filter(|m| f.action == Action::Move && m.aim_down.is_some_and(|a| a.next == f.mv && f.frame <= a.until));
    if let Some(mv) = straight {
        (f.mv, f.length) = (f.attack, mv.total);
    }

    let lag = match f.action {
        Action::Hitstun => (f.length.saturating_sub(f.frame) + 1).max(normal + 1),
        // Lag that has to run its course, in the air or on the ground.
        Action::GrabRelease | Action::LedgeTrumped | Action::TechCeiling => {
            f.length.saturating_sub(f.frame).max(normal)
        }
        Action::AirDodge if f.dodge_direction == Vec2::ZERO => {
            end_dodge(f, AIR_DODGE_LANDING);
            AIR_DODGE_LANDING
        }
        Action::AirDodge => {
            let (short, long) = AIR_DODGE_LANDING_DIRECTIONAL;
            let progress = (f32::from(f.frame) / AIR_DODGE_LANDING_BEST).min(1.0);
            let lag = if f.frame <= WAVEDASH_FRAMES {
                // Movement, not defence: it does not wear dodges out, so the tenth in a row slides like the first.
                f.dodge_stale = f.dodge_level;
                ctx.events.push(Event::Skidded { fighter: ctx.id(), at });
                WAVEDASH_LANDING
            } else {
                (f32::from(long) - f32::from(long - short) * progress).round() as u16
            };
            end_dodge(f, lag);
            lag
        }
        Action::Helpless => {
            if f.landing_lag > 0 {
                f.landing_lag
            } else {
                HELPLESS_LANDING
            }
        }
        Action::Move => match def.moves.get(usize::from(f.mv)) {
            Some(mv) => {
                if let Some(next) = mv.follow_up
                    && next.trigger == Trigger::Land
                    && f.frame >= next.window.0
                    && f.frame <= next.window.1
                {
                    f.touch_ground(floor, def);
                    f.clear_launch();
                    f.chain_move(next.next, def, ctx.me, ctx.events);
                    f.frame = 0;
                    ctx.events.push(Event::Landed { fighter: ctx.id(), at, hard: true });
                    return;
                }
                if mv.kind == MoveKind::Aerial {
                    let free = f.frame < mv.autocancel.0 || f.frame >= mv.autocancel.1;
                    if free { normal } else { mv.landing_lag }
                } else if mv.landing == Landing::Continue {
                    f.touch_ground(floor, def);
                    f.clear_launch();
                    ctx.events.push(Event::Landed { fighter: ctx.id(), at, hard });
                    return;
                } else {
                    mv.landing_lag.max(normal)
                }
            }
            None => normal,
        },
        _ => normal,
    };
    f.touch_ground(floor, def);
    if f.action == Action::Hitstun {
        f.vel.x = f.launch.x;
    }
    f.clear_launch();
    f.vel.y = 0.0;
    // The protection of a dodge or a move ends with it.
    if matches!(f.action, Action::AirDodge | Action::Move) {
        f.intangible = 0;
    }
    f.start_late(Action::Land, lag.max(1));
    ctx.events.push(Event::Landed { fighter: ctx.id(), at, hard });
}
