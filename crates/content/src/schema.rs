//! The shape of the files in `data/`. Enums and plain structs of the simulation are described with serde's
//! `remote`, so a field added there cannot be forgotten here.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};
use sim::data::{
    Armor, Attributes, Bounds, Clank, Direction, DodgeDef, DodgeFrames, Effect, Floor, Grip, HitDef, HitKind, Landing,
    Ledge, MoveKind, OnGround, Target, Trigger, When,
};
use sim::math::{Vec2, vec2};

/// Vectors are written `(x, y)`.
fn pair<'de, D: Deserializer<'de>>(d: D) -> Result<Vec2, D::Error> {
    let (x, y) = Deserialize::deserialize(d)?;
    Ok(vec2(x, y))
}

fn pairs<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec2>, D::Error> {
    let list: Vec<(f32, f32)> = Deserialize::deserialize(d)?;
    Ok(list.into_iter().map(|(x, y)| vec2(x, y)).collect())
}

fn polygons<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<Vec2>>, D::Error> {
    let list: Vec<Vec<(f32, f32)>> = Deserialize::deserialize(d)?;
    Ok(list.into_iter().map(|p| p.into_iter().map(|(x, y)| vec2(x, y)).collect()).collect())
}

// ---------------------------------------------------------------- fighters

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FighterFile {
    pub name: String,
    pub title: String,
    /// Painted in this order.
    pub portrait: Vec<PortraitFile>,
    /// Files in `data/clips`, without the extension. The first one holds the base pose.
    pub clips: Vec<String>,
    #[serde(with = "AttributesFile")]
    pub attributes: Attributes,
    pub mechanic: MechanicFile,
    /// Clip of a shared animation, when it is not the animation's own name in snake case.
    #[serde(default)]
    pub animations: BTreeMap<String, String>,
    pub palettes: Vec<PaletteFile>,
    #[serde(default)]
    pub projectiles: Vec<ProjectileFile>,
    pub moves: Vec<MoveFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortraitFile {
    pub part: String,
    pub at: (f32, f32),
    pub angle: f32,
    pub scale: (f32, f32),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaletteFile {
    pub name: String,
    /// A name from `draw::pigment`.
    pub pigment: String,
}

#[derive(Debug, Deserialize)]
#[serde(remote = "Attributes", deny_unknown_fields)]
pub struct AttributesFile {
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
    pub launch_gravity: f32,
    pub half_width: f32,
    pub height: f32,
    #[serde(deserialize_with = "pair")]
    pub ledge_reach: Vec2,
    #[serde(deserialize_with = "pair")]
    pub ledge_hang: Vec2,
    #[serde(deserialize_with = "pair")]
    pub hold: Vec2,
    pub wall_jump: bool,
    #[serde(with = "DodgeFile")]
    pub dodge: DodgeDef,
}

#[derive(Debug, Deserialize)]
#[serde(remote = "DodgeFrames", deny_unknown_fields)]
pub struct DodgeFramesFile {
    pub intangible: (u16, u16),
    pub total: u16,
}

#[derive(Debug, Deserialize)]
#[serde(remote = "DodgeDef", deny_unknown_fields)]
pub struct DodgeFile {
    #[serde(with = "DodgeFramesFile")]
    pub spot: DodgeFrames,
    #[serde(with = "DodgeFramesFile")]
    pub roll_forward: DodgeFrames,
    #[serde(with = "DodgeFramesFile")]
    pub roll_back: DodgeFrames,
    pub roll_distance: f32,
    #[serde(with = "DodgeFramesFile")]
    pub air: DodgeFrames,
    pub air_directional: (u16, u16),
    pub air_directional_total: [u16; 5],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MechanicFile {
    None,
    Signature {
        strokes: u8,
        damage: f32,
        knockback: f32,
    },
    /// Name of the projectile left by each bell hit.
    Echo {
        projectile: String,
    },
}

// ---------------------------------------------------------------- moves

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveFile {
    /// A `Slot` name, or any other name for a move reached from another one.
    pub id: String,
    pub name: String,
    pub clip: String,
    /// Extra moves only: a slot implies its kind.
    #[serde(default)]
    pub kind: Option<MoveKindFile>,
    pub total: u16,
    /// Extra (move frame, clip tick) pairs, for a clip whose active frames alone do not set the rhythm.
    #[serde(default)]
    pub sync: Vec<(u16, f32)>,
    #[serde(default)]
    pub hits: Vec<HitboxFile>,
    #[serde(default)]
    pub events: Vec<(u16, EventFile)>,
    #[serde(default)]
    pub landing_lag: u16,
    #[serde(default)]
    pub autocancel: Option<(u16, u16)>,
    #[serde(default)]
    pub charge: Option<u16>,
    #[serde(default)]
    pub follow_up: Option<FollowUpFile>,
    #[serde(default, with = "LandingFile")]
    pub landing: Landing,
    #[serde(default)]
    pub helpless: bool,
    #[serde(default)]
    pub ledge_from: u16,
    #[serde(default)]
    pub once_per_air: bool,
    /// The move played instead when it starts on the ground.
    #[serde(default)]
    pub on_ground: Option<String>,
    /// The move that this one becomes while the stick is held diagonally down in the air, and the last frame to do so.
    #[serde(default)]
    pub aim_down: Option<(String, u16)>,
    /// Throws only: what the released fighter takes.
    #[serde(default)]
    pub throw: Option<ThrowFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThrowFile {
    pub release: u16,
    /// How the victim is held, from frame 1 on. It goes from each hold to the next one, and arrives there on its frame.
    pub holds: Vec<(u16, HoldFile)>,
    /// Hits before the release, which hurt and freeze but do not let go.
    #[serde(default)]
    pub blows: Vec<(u16, BlowFile)>,
    /// Other throws that the stick can turn this one into.
    #[serde(default)]
    pub choice: Option<ThrowChoiceFile>,
    #[serde(with = "HitFile")]
    pub hit: HitDef,
}

/// Each throw comes with the frame on which it is joined.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThrowChoiceFile {
    pub window: (u16, u16),
    pub back: (String, u16),
    pub up: (String, u16),
    pub down: (String, u16),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoldFile {
    /// Rig point that the victim follows. The user's feet without one, for a body that is out of its hands.
    #[serde(default)]
    pub by: Option<String>,
    /// From that point to the feet of an upright or crushed victim, or to the middle of a carried one.
    #[serde(default, deserialize_with = "pair")]
    pub offset: Vec2,
    #[serde(default, with = "GripFile")]
    pub grip: Grip,
    /// Degrees that the victim leans back, see `Carry`. It can go past a full turn.
    #[serde(default)]
    pub turn: f32,
    /// The way from the hold before.
    #[serde(default = "linear")]
    pub ease: rig::Ease,
}

fn linear() -> rig::Ease {
    rig::Ease::Lin
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlowFile {
    pub damage: f32,
    #[serde(default = "full")]
    pub hitlag: f32,
    #[serde(default, with = "EffectFile")]
    pub effect: Effect,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitboxFile {
    pub frames: (u16, u16),
    #[serde(default, with = "WhenFile")]
    pub when: When,
    /// Rig point the hitbox follows.
    pub point: String,
    /// Second rig point: the hitbox covers everything between both.
    #[serde(default)]
    pub to: Option<String>,
    /// Shift in game units, X along the facing.
    #[serde(default, deserialize_with = "pair")]
    pub offset: Vec2,
    /// Stretches the hitbox this far from its last point, for a stroke that reaches beyond the limb.
    #[serde(default, deserialize_with = "pair")]
    pub reach: Vec2,
    pub radius: f32,
    #[serde(default)]
    pub id: Option<u8>,
    #[serde(default)]
    pub group: u8,
    #[serde(default)]
    pub rehit: u16,
    #[serde(default, with = "HitKindFile")]
    pub kind: HitKind,
    #[serde(default, with = "HitFile")]
    pub hit: HitDef,
}

#[derive(Debug, Deserialize)]
#[serde(remote = "HitDef", default, deny_unknown_fields)]
pub struct HitFile {
    pub damage: f32,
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
    #[serde(with = "EffectFile")]
    pub effect: Effect,
    #[serde(with = "ClankFile")]
    pub clank: Clank,
    #[serde(with = "DirectionFile")]
    pub direction: Direction,
    #[serde(with = "TargetFile")]
    pub target: Target,
    pub weight_independent: bool,
    pub indirect: bool,
}

impl Default for HitFile {
    fn default() -> Self {
        let d = HitDef::default();
        HitFile {
            damage: d.damage,
            angle: d.angle,
            growth: d.growth,
            base: d.base,
            set: d.set,
            hitlag: d.hitlag,
            sdi: d.sdi,
            shield_damage: d.shield_damage,
            shieldstun: d.shieldstun,
            hitstun: d.hitstun,
            trip: d.trip,
            effect: d.effect,
            clank: d.clank,
            direction: d.direction,
            target: d.target,
            weight_independent: d.weight_independent,
            indirect: d.indirect,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FollowUpFile {
    pub next: String,
    pub window: (u16, u16),
    #[serde(with = "TriggerFile")]
    pub trigger: Trigger,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EventFile {
    Velocity {
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        y: Option<f32>,
    },
    Aim {
        speed: f32,
        angle: f32,
        spread: f32,
    },
    Air {
        gravity: f32,
        drift: f32,
    },
    Traction(f32),
    Intangible(u16),
    Armor {
        frames: u16,
        #[serde(with = "ArmorFile")]
        armor: Armor,
    },
    Reflect {
        frames: u16,
        damage: f32,
        speed: f32,
        /// Share of its full lifetime that a reflected projectile starts again with.
        #[serde(default = "full")]
        lifetime: f32,
    },
    Counter {
        frames: u16,
        multiplier: f32,
        min: f32,
        max: f32,
        next: String,
    },
    Projectile {
        name: String,
        point: String,
        #[serde(default, deserialize_with = "pair")]
        offset: Vec2,
        angle: f32,
    },
    Flip,
    Cue(String),
    /// Only happens if the user stands on the ground on this frame.
    OnGround(Box<EventFile>),
    /// Only happens if the user is airborne on this frame.
    InAir(Box<EventFile>),
}

impl EventFile {
    /// The condition, and what happens under it.
    pub fn split(&self) -> (When, &EventFile) {
        match self {
            EventFile::OnGround(e) => (When::Ground, e),
            EventFile::InAir(e) => (When::Air, e),
            _ => (When::Any, self),
        }
    }
}

fn full() -> f32 {
    1.0
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(remote = "MoveKind")]
pub enum MoveKindRemote {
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

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(transparent)]
pub struct MoveKindFile(#[serde(with = "MoveKindRemote")] pub MoveKind);

macro_rules! remote_enum {
    ($file:ident, $remote:literal, { $($variant:ident $(($inner:ty))?),* $(,)? }) => {
        #[derive(Debug, Deserialize)]
        #[serde(remote = $remote)]
        pub enum $file { $($variant $(($inner))?),* }
    };
}
remote_enum!(LandingFile, "Landing", { Lag, Continue });
remote_enum!(WhenFile, "When", { Any, Ground, Air });
remote_enum!(GripFile, "Grip", { Upright, Carried, Crushed });
remote_enum!(HitKindFile, "HitKind", { Strike, Grab, Wind });
remote_enum!(EffectFile, "Effect", { Normal, Slash, Electric, Toll });
remote_enum!(ClankFile, "Clank", { Normal, Transcendent, Trample });
remote_enum!(DirectionFile, "Direction", { Away, Forward, Backward, Toward });
remote_enum!(TargetFile, "Target", { Any, Grounded, Airborne });
remote_enum!(TriggerFile, "Trigger", { Attack, Special, Hit, Always, Land });
remote_enum!(ArmorFile, "Armor", { None, Super, Damage(f32), Knockback(f32) });
remote_enum!(OnGroundFile, "OnGround", { Vanish, Stick, Slide, Bounce, Pass });

// ---------------------------------------------------------------- projectiles

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectileFile {
    pub name: String,
    pub look: crate::ProjectileLook,
    #[serde(with = "HitFile")]
    pub hit: HitDef,
    pub radius: f32,
    #[serde(default)]
    pub length: f32,
    pub speed: f32,
    #[serde(default)]
    pub gravity: f32,
    #[serde(default)]
    pub friction: f32,
    pub lifetime: u16,
    #[serde(default)]
    pub delay: u16,
    #[serde(default)]
    pub growth: f32,
    #[serde(with = "OnGroundFile")]
    pub on_ground: OnGround,
    #[serde(default)]
    pub pierces: bool,
    #[serde(default)]
    pub rehit: u16,
    pub reflectable: bool,
    #[serde(default)]
    pub max_active: u8,
}

// ---------------------------------------------------------------- stages

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageFile {
    pub name: String,
    pub floors: Vec<FloorEntry>,
    #[serde(deserialize_with = "polygons")]
    pub solids: Vec<Vec<Vec2>>,
    pub ledges: Vec<LedgeEntry>,
    #[serde(with = "BoundsFile")]
    pub blast: Bounds,
    #[serde(with = "BoundsFile")]
    pub camera: Bounds,
    #[serde(deserialize_with = "pairs")]
    pub spawns: Vec<Vec2>,
    #[serde(deserialize_with = "pairs")]
    pub respawns: Vec<Vec2>,
    pub sprites: Vec<SpriteFile>,
}

#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct FloorEntry(#[serde(with = "FloorFile")] pub Floor);

#[derive(Debug, Deserialize)]
#[serde(remote = "Floor", deny_unknown_fields)]
pub struct FloorFile {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub soft: bool,
}

#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct LedgeEntry(#[serde(with = "LedgeFile")] pub Ledge);

#[derive(Debug, Deserialize)]
#[serde(remote = "Ledge", deny_unknown_fields)]
pub struct LedgeFile {
    #[serde(deserialize_with = "pair")]
    pub corner: Vec2,
    pub inward: f32,
    pub floor: u8,
}

#[derive(Debug, Deserialize)]
#[serde(remote = "Bounds", deny_unknown_fields)]
pub struct BoundsFile {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpriteFile {
    pub part: String,
    pub at: (f32, f32),
    #[serde(default)]
    pub angle: f32,
    pub scale: (f32, f32),
    /// (follow, zoom), see `Depth`.
    #[serde(default)]
    pub depth: Option<(f32, f32)>,
    /// (alpha, shape), see `Mist`.
    #[serde(default)]
    pub mist: Option<(f32, (f32, f32, f32, f32))>,
}
