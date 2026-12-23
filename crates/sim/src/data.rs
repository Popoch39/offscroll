//! Read-only match data: fighters, moves and stages. Built by the `content` crate, never changed during a match.

use crate::math::{Capsule, Vec2};

#[derive(Clone, Debug, Default)]
pub struct GameData {
    pub fighters: Vec<FighterDef>,
    pub stages: Vec<StageDef>,
}

// ---------------------------------------------------------------- fighters

#[derive(Clone, Debug, Default)]
pub struct FighterDef {
    pub name: String,
    pub attributes: Attributes,
    /// Indexed by `Slot`, then extra moves reached by name from another move.
    pub moves: Vec<MoveDef>,
    pub projectiles: Vec<ProjectileDef>,
    /// Indexed by `Anim`, then one per entry in `moves`.
    pub animations: Vec<Animation>,
    pub mechanic: Mechanic,
}

impl FighterDef {
    pub fn move_animation(&self, id: u8) -> usize {
        Anim::COUNT + usize::from(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attributes {
    pub weight: f32,
    pub walk_speed: f32,
    pub walk_accel: f32,
    pub dash_speed: f32,
    pub dash_frames: u16,
    pub run_speed: f32,
    pub run_accel: f32,
    pub traction: f32,
    pub air_speed: f32,
    pub air_accel_base: f32,
    pub air_accel_add: f32,
    pub air_friction: f32,
    pub gravity: f32,
    pub fall_speed: f32,
    pub fast_fall_speed: f32,
    pub full_hop: f32,
    pub short_hop: f32,
    pub air_jump: f32,
    pub air_jumps: u8,
    pub hard_landing: u16,
    pub shield_radius: f32,
    /// Gravity while launched vertically, so vertical KO percents depend mostly on weight.
    pub launch_gravity: f32,
    /// Half width of the body used against walls and other fighters.
    pub half_width: f32,
    pub height: f32,
    /// Reach of the automatic ledge grab in front of the fighter, and how far above the feet it extends.
    pub ledge_reach: Vec2,
    /// Feet position relative to the ledge corner while hanging, X counted away from the stage.
    pub ledge_hang: Vec2,
    /// Where a grabbed fighter is held, relative to the grabber's feet.
    pub hold: Vec2,
    pub wall_jump: bool,
    pub dodge: DodgeDef,
}

impl Default for Attributes {
    /// The middleweight column of `docs/mechanics.md`.
    fn default() -> Self {
        Attributes {
            weight: 98.0,
            walk_speed: 1.155,
            walk_accel: 0.12,
            dash_speed: 1.936,
            dash_frames: 10,
            run_speed: 1.76,
            run_accel: 0.12,
            traction: 0.102,
            air_speed: 1.208,
            air_accel_base: 0.01,
            air_accel_add: 0.07,
            air_friction: 0.015,
            gravity: 0.087,
            fall_speed: 1.5,
            fast_fall_speed: 2.4,
            full_hop: 36.33,
            short_hop: 17.54,
            air_jump: 36.33,
            air_jumps: 1,
            hard_landing: 3,
            shield_radius: 9.7,
            launch_gravity: 0.074928,
            half_width: 3.5,
            height: 15.0,
            ledge_reach: Vec2 { x: 9.0, y: 17.0 },
            ledge_hang: Vec2 { x: 3.0, y: -15.0 },
            hold: Vec2 { x: 9.0, y: 0.0 },
            wall_jump: true,
            dodge: DodgeDef::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DodgeFrames {
    pub intangible: (u16, u16),
    pub total: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DodgeDef {
    pub spot: DodgeFrames,
    pub roll_forward: DodgeFrames,
    pub roll_back: DodgeFrames,
    pub roll_distance: f32,
    pub air: DodgeFrames,
    pub air_directional: (u16, u16),
    /// Totals of a directional air dodge: up, up-diagonal, side, down-diagonal, down.
    pub air_directional_total: [u16; 5],
}

impl Default for DodgeDef {
    fn default() -> Self {
        DodgeDef {
            spot: DodgeFrames { intangible: (3, 17), total: 25 },
            roll_forward: DodgeFrames { intangible: (4, 15), total: 29 },
            roll_back: DodgeFrames { intangible: (5, 16), total: 34 },
            roll_distance: 32.0,
            air: DodgeFrames { intangible: (3, 29), total: 52 },
            air_directional: (3, 21),
            air_directional_total: [116, 102, 87, 77, 71],
        }
    }
}

/// Shared animations. A move has its own.
macro_rules! anims {
    ($($name:ident),* $(,)?) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Anim { #[default] $($name),* }

        impl Anim {
            pub const ALL: &'static [Anim] = &[$(Anim::$name),*];
            pub const COUNT: usize = Self::ALL.len();
            pub fn name(self) -> &'static str {
                match self { $(Anim::$name => stringify!($name)),* }
            }
        }
    };
}
anims! {
    Idle, Walk, Dash, Run, RunStop, RunTurn, Turn, Crouch, JumpSquat, Rise, Fall, AirJump, Land,
    Helpless, Shield, SpotDodge, RollForward, RollBack, AirDodge, HurtLight, HurtHeavy, Tumble, Bounce,
    Lying, GetupStand, GetupRoll, Tech, TechRoll, TechWall, Dizzy, GrabHold, Grabbed, GrabRelease,
    LedgeHang, LedgeGetup, LedgeRoll, LedgeJump, WallJump, Respawn, Taunt, Victory, Defeat, Trip,
    Launched, Spin, Carried, LedgeSnap, GetupRollBack, TechRollBack,
    AirJumpBack,
}

/// Hurtboxes of one animation, sampled once per tick in the fighter's local space (facing right).
#[derive(Clone, Debug, Default)]
pub struct Animation {
    pub frames: u16,
    pub looping: bool,
    /// Capsules per frame.
    pub parts: usize,
    pub hurtboxes: Vec<Capsule>,
}

impl Animation {
    /// `frame` counts from 1 and is clamped (or wrapped) to the animation.
    pub fn hurtboxes_at(&self, frame: f32) -> &[Capsule] {
        if self.parts == 0 || self.hurtboxes.is_empty() {
            return &[];
        }
        let count = self.hurtboxes.len() / self.parts;
        let index = (frame.max(1.0) - 1.0).floor() as usize;
        let index = if self.looping { index % count } else { index.min(count - 1) };
        &self.hurtboxes[index * self.parts..(index + 1) * self.parts]
    }
}

// ---------------------------------------------------------------- moves

macro_rules! slots {
    ($($name:ident),* $(,)?) => {
        /// The moves every fighter has.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Slot { $($name),* }

        impl Slot {
            pub const ALL: &'static [Slot] = &[$(Slot::$name),*];
            pub const COUNT: usize = Self::ALL.len();
            pub fn name(self) -> &'static str {
                match self { $(Slot::$name => stringify!($name)),* }
            }
        }
    };
}
slots! {
    Jab, DashAttack, TiltForward, TiltUp, TiltDown, SmashForward, SmashUp, SmashDown,
    AirNeutral, AirForward, AirBack, AirUp, AirDown,
    SpecialNeutral, SpecialSide, SpecialUp, SpecialDown,
    Grab, DashGrab, PivotGrab, Pummel, ThrowForward, ThrowBack, ThrowUp, ThrowDown,
    GetupAttack, LedgeAttack, FinalSmash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MoveKind {
    #[default]
    Ground,
    Smash,
    Aerial,
    Special,
    Grab,
    Pummel,
    Throw,
    Getup,
    LedgeAttack,
}

#[derive(Clone, Debug, Default)]
pub struct MoveDef {
    pub name: String,
    pub kind: MoveKind,
    /// The fighter can act on frame `total + 1`.
    pub total: u16,
    pub hitboxes: Vec<HitboxDef>,
    /// Sorted by frame.
    pub events: Vec<MoveEvent>,
    pub landing_lag: u16,
    /// Landing before the first frame or from the second one on costs no attack lag.
    pub autocancel: (u16, u16),
    /// Frame on which a smash attack holds while it charges.
    pub charge: Option<u16>,
    /// Move started by pressing attack again (or touching, for a rapid chain) within these frames.
    pub follow_up: Option<FollowUp>,
    pub landing: Landing,
    /// The fighter is helpless after the move, until it lands.
    pub helpless: bool,
    /// First frame on which the move can grab a ledge, 0 for never.
    pub ledge_from: u16,
    /// Where and how a throw holds its victim, on each frame until the release.
    pub carry: Vec<Carry>,
    /// Other throws that the stick can turn this one into.
    pub choice: Option<ThrowChoice>,
    /// Works once until the user lands, is hit or grabs a ledge.
    pub once_per_air: bool,
    /// Move that takes the place of this one when its user stands on the ground. Both count as the same attack.
    pub on_ground: Option<u8>,
    /// Other version of the move, for a stick held diagonally down in the air.
    pub aim_down: Option<AimDown>,
}

/// Both versions count as the same attack, and share their frames until the choice is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AimDown {
    pub next: u8,
    /// Last frame on which the stick is read, and on which landing straightens the move again.
    pub until: u16,
}

/// How the body of a held fighter hangs from its holder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grip {
    /// On its feet, or hanging just above them.
    #[default]
    Upright,
    /// Held by the middle, and turned any way.
    Carried,
    /// Flat on the floor.
    Crushed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carry {
    /// From the holder's feet, X along its facing.
    pub at: Vec2,
    /// What stays at that point: 0 for the feet of the victim, 1 for the middle of its body.
    pub middle: f32,
    pub grip: Grip,
    /// Degrees that a carried body leans back from upright, 0 to 360: 90 on its back with the head away from the holder.
    pub turn: f32,
}

/// Throws that take over from another one while the stick is held their way. Forward and neutral change nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThrowChoice {
    pub window: (u16, u16),
    pub back: ThrowEntry,
    pub up: ThrowEntry,
    pub down: ThrowEntry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThrowEntry {
    pub next: u8,
    /// Frame on which the throw is joined: its victim is already in hand.
    pub from: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FollowUp {
    pub next: u8,
    pub window: (u16, u16),
    pub trigger: Trigger,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trigger {
    /// Attack pressed or held.
    #[default]
    Attack,
    /// Special pressed.
    Special,
    /// The move connected with a fighter.
    Hit,
    /// Always, at the end of the window.
    Always,
    /// The user landed.
    Land,
}

/// What happens when a special touches the ground, or reaches an edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Landing {
    /// Ends in landing lag. Stops at edges.
    #[default]
    Lag,
    /// Goes on along the ground, and past edges into the air.
    Continue,
}

#[derive(Clone, Copy, Debug)]
pub struct MoveEvent {
    pub frame: u16,
    /// Events of one frame all see the state the fighter was in before the first of them.
    pub when: When,
    pub kind: EventKind,
}

/// State of the user for which an event or a hitbox exists. Read again on every frame, so a move that leaves the ground
/// or lands changes branch on the spot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    #[default]
    Any,
    Ground,
    Air,
}

impl When {
    pub fn allows(self, grounded: bool) -> bool {
        match self {
            When::Any => true,
            When::Ground => grounded,
            When::Air => !grounded,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum EventKind {
    /// Sets velocity, X along the facing. `None` keeps the axis.
    Velocity {
        x: Option<f32>,
        y: Option<f32>,
    },
    /// Sets velocity toward the stick, within `spread` degrees of `angle`.
    Aim {
        speed: f32,
        angle: f32,
        spread: f32,
    },
    /// Multiplies gravity and air drift until the move ends.
    Air {
        gravity: f32,
        drift: f32,
    },
    /// Multiplies ground traction until the move ends. 0 keeps the speed.
    Traction(f32),
    /// Passes through hitboxes for this many frames.
    Intangible(u16),
    Armor {
        frames: u16,
        armor: Armor,
    },
    Reflect {
        frames: u16,
        damage: f32,
        speed: f32,
        /// Share of its full lifetime that the shot starts again with.
        lifetime: f32,
    },
    Counter {
        frames: u16,
        multiplier: f32,
        min: f32,
        max: f32,
        next: u8,
    },
    Projectile {
        id: u8,
        offset: Vec2,
        angle: f32,
    },
    /// Turns around.
    Flip,
    /// Launches the fighter held by this throw with the first hitbox of the move.
    Release,
    /// Hits the fighter held by this throw with one hitbox of the move, and keeps hold of it.
    Blow(u8),
    /// Starts a named sound or effect.
    Cue(u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Armor {
    #[default]
    None,
    Super,
    /// Ignores knockback of hits up to this damage.
    Damage(f32),
    /// Ignores knockback up to this value.
    Knockback(f32),
}

#[derive(Clone, Debug, Default)]
pub struct HitboxDef {
    /// Lower wins when several hitboxes touch the same target.
    pub id: u8,
    /// Each group hits a given target once.
    pub group: u8,
    pub frames: (u16, u16),
    /// Two hitboxes of one group for the ground and the air still hit a target once between them.
    pub when: When,
    /// A group can hit again every this many frames. 0 for never.
    pub rehit: u16,
    /// Shape for each active frame, in the fighter's local space.
    pub shapes: Vec<Capsule>,
    pub hit: HitDef,
    pub kind: HitKind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HitKind {
    #[default]
    Strike,
    Grab,
    /// Pushes without damage.
    Wind,
}

/// What a hit does, shared by hitboxes and projectiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitDef {
    pub damage: f32,
    /// Degrees. 361 is the Sakurai angle, 362 goes from the hitbox to the victim, 363 to 368 follow the attacker.
    pub angle: u16,
    pub growth: f32,
    pub base: f32,
    pub set: f32,
    pub hitlag: f32,
    pub sdi: f32,
    pub shield_damage: f32,
    pub shieldstun: f32,
    pub hitstun: f32,
    pub trip: u8,
    pub effect: Effect,
    pub clank: Clank,
    pub direction: Direction,
    pub target: Target,
    pub weight_independent: bool,
    /// The strike is not part of the body: a blast, a summoned limb. It only changes a parry. Projectiles all are.
    pub indirect: bool,
}

impl Default for HitDef {
    fn default() -> Self {
        HitDef {
            damage: 0.0,
            angle: 361,
            growth: 100.0,
            base: 0.0,
            set: 0.0,
            hitlag: 1.0,
            sdi: 1.0,
            shield_damage: 0.0,
            shieldstun: 1.0,
            hitstun: 0.0,
            trip: 0,
            effect: Effect::Normal,
            clank: Clank::Normal,
            direction: Direction::Away,
            target: Target::Any,
            weight_independent: false,
            indirect: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Effect {
    #[default]
    Normal,
    Slash,
    Electric,
    /// Rings like a bell.
    Toll,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Clank {
    #[default]
    Normal,
    /// Never clanks.
    Transcendent,
    /// Clanks, but the user never rebounds.
    Trample,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    /// Away from the attacker's position.
    #[default]
    Away,
    Forward,
    Backward,
    /// Toward the attacker's current position, for a projectile too.
    Toward,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    #[default]
    Any,
    Grounded,
    Airborne,
}

// ---------------------------------------------------------------- projectiles

#[derive(Clone, Copy, Debug, Default)]
pub struct ProjectileDef {
    pub hit: HitDef,
    pub radius: f32,
    /// Extends the hitbox backward along the flight path.
    pub length: f32,
    pub speed: f32,
    pub gravity: f32,
    pub friction: f32,
    pub lifetime: u16,
    /// Frames before the hitbox comes out.
    pub delay: u16,
    /// Radius gained per frame.
    pub growth: f32,
    pub on_ground: OnGround,
    /// Survives its own hits.
    pub pierces: bool,
    pub rehit: u16,
    pub reflectable: bool,
    /// Older ones vanish past this count. 0 for no limit.
    pub max_active: u8,
    /// Which drawing the renderer uses.
    pub look: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnGround {
    #[default]
    Vanish,
    /// Rests where it lands.
    Stick,
    Slide,
    Bounce,
    /// Ignores the stage.
    Pass,
}

// ---------------------------------------------------------------- fighter mechanics

/// Rules that move data cannot express.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mechanic {
    #[default]
    None,
    /// Each different attack that lands paints a stroke on the victim, however many moves it chains, and up to
    /// `MAX_STROKES`. At `strokes`, the next smash or special
    /// spends them for extra damage and knockback.
    Signature { strokes: u8, damage: f32, knockback: f32 },
    /// Listed moves ring again: this projectile appears at the point of impact.
    Echo { projectile: u8 },
}

// ---------------------------------------------------------------- stages

#[derive(Clone, Debug, Default)]
pub struct StageDef {
    pub name: String,
    pub floors: Vec<Floor>,
    /// Solid ground, as convex polygons listed counter-clockwise.
    pub solids: Vec<Vec<Vec2>>,
    pub ledges: Vec<Ledge>,
    pub blast: Bounds,
    pub camera: Bounds,
    pub spawns: Vec<Vec2>,
    pub respawns: Vec<Vec2>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Floor {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    /// Can be jumped and dropped through.
    pub soft: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ledge {
    pub corner: Vec2,
    /// Direction from the ledge toward the stage: 1 on the left edge, -1 on the right edge.
    pub inward: f32,
    pub floor: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Bounds {
    pub fn contains(self, p: Vec2) -> bool {
        p.x >= self.left && p.x <= self.right && p.y >= self.bottom && p.y <= self.top
    }
}
