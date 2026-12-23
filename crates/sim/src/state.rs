//! The whole mutable state of a match: plain data, no pointers, copied with one `memcpy`.

use crate::consts::*;
use crate::data::{Anim, Armor, Effect, Grip};
use crate::digest::{Digest, Digester, digest_enum, state};
use crate::input::{Controls, InputBuffer};
use crate::knockback::HitstunClock;
use crate::math::{Vec2, vec2};
use crate::rng::Rng;

/// "No fighter", "no surface", "no projectile".
pub const NONE: u8 = u8::MAX;

/// What a fighter is doing. Durations live in `Fighter::length`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Action {
    /// Slot unused, or out of stocks.
    #[default]
    Out,
    // Ground
    Idle,
    Walk,
    Dash,
    Run,
    RunStop,
    RunTurn,
    Turn,
    Crouch,
    JumpSquat,
    Land,
    // Air
    Air,
    AirJump,
    PlatformDrop,
    WallJump,
    Helpless,
    // Moves: `Fighter::mv` says which one
    Move,
    /// Holding a grabbed fighter.
    GrabHold,
    Rebound,
    // Defence
    Shield,
    ShieldStun,
    ShieldDrop,
    SpotDodge,
    RollForward,
    RollBack,
    AirDodge,
    // Being hit
    Hitstun,
    /// Past hitstun but still spinning: can act, falls into a knockdown.
    Tumble,
    Bounce,
    Lying,
    JabLock,
    GetupStand,
    GetupRoll,
    TechPlace,
    TechRoll,
    TechWall,
    TechCeiling,
    Trip,
    Grabbed,
    GrabRelease,
    BreakLaunch,
    BreakStand,
    Dizzy,
    // Ledge
    LedgeSnap,
    LedgeHang,
    LedgeGetup,
    LedgeRoll,
    LedgeJump,
    LedgeTrumped,
    // Between stocks
    Dead,
    StarKo,
    ScreenKo,
    RespawnDescent,
    RespawnWait,
    Taunt,
}
digest_enum!(Action, Effect, Grip);

impl Action {
    /// Out of play: cannot be hit, does not collide.
    pub fn is_absent(self) -> bool {
        matches!(self, Action::Out | Action::Dead | Action::StarKo | Action::ScreenKo)
    }

    pub fn is_on_ledge(self) -> bool {
        matches!(
            self,
            Action::LedgeSnap | Action::LedgeHang | Action::LedgeGetup | Action::LedgeRoll | Action::LedgeJump
        )
    }

    pub fn is_respawning(self) -> bool {
        matches!(self, Action::RespawnDescent | Action::RespawnWait)
    }
}

impl Digest for Armor {
    fn digest(&self, h: &mut Digester) {
        let (tag, value) = match *self {
            Armor::None => (0u8, 0.0),
            Armor::Super => (1, 0.0),
            Armor::Damage(v) => (2, v),
            Armor::Knockback(v) => (3, v),
        };
        tag.digest(h);
        value.digest(h);
    }
}

impl Digest for HitstunClock {
    fn digest(&self, h: &mut Digester) {
        self.total.digest(h);
        self.left.digest(h);
    }
}

state! {
    /// One entry of the stale-move queue. `mv` is `NONE` when empty.
    pub struct StaleMove {
        pub mv: u8 = NONE,
        pub on_shield: bool = false,
    }
}

state! {
    /// Numbers for the results screen.
    pub struct Stats {
        pub kos: u8 = 0,
        pub falls: u8 = 0,
        pub self_destructs: u8 = 0,
        pub dealt: f32 = 0.0,
        pub taken: f32 = 0.0,
        /// Tick of the last fall, once out of stocks.
        pub out_at: u32 = 0,
        /// Stocks left when sudden death began. It starts again from one stock, or none for those left out of it.
        pub stocks_before_sudden_death: u8 = 0,
    }
}

state! {
    pub struct Fighter {
        // Identity, fixed for the match
        pub def: u8 = 0,
        pub controls: Controls = Controls::default(),
        pub input: InputBuffer = InputBuffer::default(),

        // Match standing
        pub stocks: u8 = 0,
        pub percent: f32 = 0.0,
        pub stats: Stats = Stats::default(),
        pub last_hit_by: u8 = NONE,
        pub last_hit_tick: u32 = 0,
        pub stale: [StaleMove; 9] = [StaleMove::default(); 9],
        pub meter: u16 = 0,
        pub meter_ready: u16 = 0,

        // Motion
        pub pos: Vec2 = Vec2::ZERO,
        /// Position at the start of the tick, so hitboxes sweep instead of jumping over thin targets.
        pub last_pos: Vec2 = Vec2::ZERO,
        /// Velocity the fighter controls.
        pub vel: Vec2 = Vec2::ZERO,
        /// Velocity from being hit, fading along the launch direction.
        pub launch: Vec2 = Vec2::ZERO,
        pub launch_decay: Vec2 = Vec2::ZERO,
        /// Shield pushback and other ground slides.
        pub push: f32 = 0.0,
        pub facing: f32 = 1.0,
        /// Floor under the feet, `NONE` in the air.
        pub floor: u8 = NONE,

        // Action
        pub action: Action = Action::Out,
        /// Counts from 1 on the tick the action starts.
        pub frame: u16 = 0,
        /// Last frame of the action, 0 when it has no fixed end.
        pub length: u16 = 0,
        pub mv: u8 = NONE,
        /// Move that started the chain `mv` belongs to: the attack the player chose.
        pub attack: u8 = NONE,
        /// Speed the move gave itself on each axis. It raises `MAX_AIR_SPEED` up to that speed until the move ends.
        pub move_speed: Vec2 = Vec2::ZERO,
        /// Grows with every action started, so the renderer can tell two identical actions apart.
        pub action_serial: u16 = 0,
        /// Animation time of a walk, which follows the walking speed.
        pub stride: f32 = 1.0,
        pub hitlag: u16 = 0,
        pub hitlag_total: u16 = 0,
        /// Hitlag held this fighter on this tick, its last one included, so `frame` did not advance.
        pub frozen: bool = false,

        // Move in progress
        /// Per hit group: bit per fighter already hit.
        pub hit_mask: [u8; 8] = [0; 8],
        pub connected: bool = false,
        /// This use of the move is in the stale queue.
        pub counted: bool = false,
        pub charge: u16 = 0,
        pub charging: bool = false,
        pub move_gravity: f32 = 1.0,
        pub move_drift: f32 = 1.0,
        pub move_traction: f32 = 1.0,
        pub reversed: bool = false,
        pub armor: Armor = Armor::None,
        pub armor_left: u16 = 0,
        pub reflect_left: u16 = 0,
        pub counter_left: u16 = 0,
        pub counter_damage: f32 = 0.0,
        /// Damage bonus of the move in progress: counters and spent signatures.
        pub power: f32 = 1.0,
        pub power_knockback: f32 = 1.0,
        /// Stale multiplier of the move in progress, fixed when it starts so a multi-hit does not stale itself.
        pub staleness: f32 = 1.0,
        pub short_hop_attack: bool = false,
        /// Landing lag of the current helpless fall.
        pub landing_lag: u16 = 0,

        // Air
        pub jumps_left: u8 = 0,
        /// The midair jump in progress was made with the stick held backward, so it is a backflip.
        pub jumps_back: bool = false,
        pub jump_rise: u8 = 0,
        pub rise_speed: f32 = 0.0,
        pub rise_after: f32 = 0.0,
        pub fast_fall: bool = false,
        pub short_hop: bool = false,
        pub fall_frames: u8 = 0,
        pub airtime: u16 = 0,
        pub air_dodged: bool = false,
        pub dodge_direction: Vec2 = Vec2::ZERO,
        /// Bit per special already spent since the last landing.
        pub specials_spent: u8 = 0,
        pub wall_jumps: u8 = 0,
        pub no_drift: u8 = 0,
        /// Ticks left in which a jump makes this dash, which came out of a turnaround, a reverse aerial rush.
        pub late_rush: u8 = 0,
        /// This dash is a dash dance reversal, whose first frames give a pivot smash.
        pub pivots: bool = false,
        pub drop_floor: u8 = NONE,
        pub drop_ticks: u8 = 0,
        pub footstools: u8 = 0,
        pub footstool_lock: u8 = 0,

        // Defence
        pub shield: f32 = SHIELD_MAX,
        pub shield_tilt: Vec2 = Vec2::ZERO,
        pub shield_regen_delay: u8 = 0,
        pub parry_lock: u8 = 0,
        pub blocked_hits: u8 = 0,
        pub grab_delay: u8 = 0,
        pub dodge_stale: u8 = 0,
        /// Stale level of the dodge in progress.
        pub dodge_level: u8 = 0,
        pub dodge_clock: u16 = 0,
        pub dodge_end: u16 = 0,
        pub intangible: u16 = 0,
        pub invincible: u16 = 0,

        // Being hit
        pub clock: HitstunClock = HitstunClock { total: 0.0, left: 0.0 },
        pub tumble: bool = false,
        pub vertical: bool = false,
        pub meteor: bool = false,
        pub untechable: bool = false,
        pub launch_speed: f32 = 0.0,
        /// Where a launched body is heading, in degrees from its facing: 0 forward, 90 up, 180 backward, 270 down. It
        /// turns at a limited pace, so a bounce rolls the body over instead of flipping it.
        pub heading: f32 = 180.0,
        pub pending_di: bool = false,
        pub hit_effect: Effect = Effect::Normal,
        pub sdi_scale: f32 = 1.0,
        pub sdi_clock: u8 = 0,
        pub sdi_count: u8 = 0,
        pub sdi_queued: Vec2 = Vec2::ZERO,
        /// Was standing when hit, so SDI stays horizontal.
        pub sdi_ground: bool = false,
        pub consecutive_hits: u8 = 0,
        pub tech_window: u8 = 0,
        pub tech_lock: u8 = 0,
        pub jab_locks: u8 = 0,
        pub trip_lock: u8 = 0,
        /// Getting up from a trip, which has its own animation and protects less.
        pub tripped: bool = false,
        pub roll_direction: f32 = 0.0,

        // Grab
        pub partner: u8 = NONE,
        pub hold: f32 = 0.0,
        pub hold_ticks: u16 = 0,
        /// How the holder carries this fighter, see `Carry`.
        pub grip: Grip = Grip::Upright,
        pub turn: f32 = 0.0,
        pub hold_damage: f32 = 0.0,
        pub mash_lock: u8 = 0,
        /// Buttons of the last mash input, 0 for the stick.
        pub mash_last: u16 = 0,
        pub mash_jumps: u8 = 0,
        pub grab_immunity: u8 = 0,

        // Ledge
        pub ledge: u8 = NONE,
        pub ledge_grabs: u8 = 0,
        pub ledge_lock: u8 = 0,
        pub trumped: bool = false,
        /// Someone else took the ledge while an option was buffered. Without one when the snap ends, it is a trump.
        pub trump_pending: bool = false,

        // Offscreen damage
        pub offscreen: u16 = 0,

        /// Used by `Mechanic`: the attacks that have painted a stroke on this fighter, and who painted them. One byte
        /// per stroke, the move id plus one, so no two ids can be confused.
        pub strokes: u128 = 0,
        pub strokes_by: u8 = NONE,
    }
}

impl Fighter {
    pub fn grounded(&self) -> bool {
        self.floor != NONE
    }

    pub fn is_present(&self) -> bool {
        !self.action.is_absent()
    }

    pub fn is_untouchable(&self) -> bool {
        self.intangible > 0
    }

    pub fn stroke_count(&self) -> u8 {
        self.strokes.to_le_bytes().iter().filter(|b| **b != 0).count() as u8
    }

    /// Sorts fighters at the end of a match behind the winner, the best one highest: stocks at the end of the regular
    /// time, then the tick they went out.
    pub fn ranking(&self) -> (u8, u32) {
        (self.stocks.max(self.stats.stocks_before_sudden_death), self.stats.out_at)
    }

    /// Adds a stroke, unless this attack has already painted one or there is no room left.
    pub(crate) fn paint_stroke(&mut self, attack: u8) {
        let mut strokes = self.strokes.to_le_bytes();
        let stroke = attack.saturating_add(1);
        if let Some(place) = strokes.iter_mut().find(|b| **b == stroke || **b == 0) {
            *place = stroke;
        }
        self.strokes = u128::from_le_bytes(strokes);
    }
}

state! {
    pub struct Projectile {
        pub active: bool = false,
        /// Tells two shots in the same slot apart.
        pub serial: u16 = 0,
        pub owner: u8 = NONE,
        /// Fighter whose data describes it. Stays the same when reflected.
        pub source: u8 = 0,
        pub def: u8 = 0,
        pub mv: u8 = NONE,
        /// Attack it comes from, see `Fighter::attack`.
        pub attack: u8 = NONE,
        pub pos: Vec2 = Vec2::ZERO,
        pub last_pos: Vec2 = Vec2::ZERO,
        pub vel: Vec2 = Vec2::ZERO,
        pub facing: f32 = 1.0,
        /// Ticks before its age starts to count: the hitlag of the victim it follows.
        pub wait: u16 = 0,
        pub age: u16 = 0,
        pub life: u16 = 0,
        pub hit_mask: u8 = 0,
        /// Already in the owner's stale queue.
        pub counted: bool = false,
        pub power: f32 = 1.0,
        pub reflections: u8 = 0,
        pub resting: bool = false,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    #[default]
    Countdown,
    Fight,
    /// The last hit has landed. Fighters keep moving but the outcome is fixed.
    Finish,
    Over,
}
digest_enum!(Phase);

state! {
    /// Everything that changes during a match.
    pub struct MatchState {
        pub tick: u32 = 0,
        pub phase: Phase = Phase::Countdown,
        pub phase_ticks: u16 = 0,
        /// Ticks left on the match timer. 0 with no time limit.
        pub time_left: u32 = 0,
        pub sudden_death: bool = false,
        /// `NONE` until decided, and for a draw.
        pub winner: u8 = NONE,
        pub stage: u8 = 0,
        pub rules: Rules = Rules::default(),
        pub rng: Rng = Rng::default(),
        pub fighters: [Fighter; MAX_FIGHTERS] = [Fighter::default(); MAX_FIGHTERS],
        pub projectiles: [Projectile; MAX_PROJECTILES] = [Projectile::default(); MAX_PROJECTILES],
        pub projectile_serial: u16 = 0,
    }
}

impl MatchState {
    /// 64-bit fingerprint of the full state.
    pub fn hash(&self) -> u64 {
        let mut h = Digester::default();
        self.digest(&mut h);
        h.finish()
    }

    /// Fighters that started the match.
    pub fn players(&self) -> usize {
        self.rules.players as usize
    }
}

state! {
    pub struct Rules {
        pub players: u8 = 2,
        pub stocks: u8 = 3,
        /// In seconds. 0 for no limit.
        pub time: u16 = 420,
        pub launch_rate: f32 = 1.0,
        pub final_smash: bool = false,
        /// No countdown, no KO limit, endless time.
        pub training: bool = false,
    }
}

/// Which animation to show, and how far into it, from 1 to its length.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// Index into `FighterDef::animations`.
    pub anim: usize,
    pub frame: f32,
}

impl Pose {
    pub fn new(anim: Anim, frame: f32) -> Pose {
        Pose { anim: anim as usize, frame }
    }
}

pub(crate) fn unit_x(facing: f32) -> Vec2 {
    vec2(facing, 0.0)
}
