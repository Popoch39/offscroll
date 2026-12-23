//! Animation clips, poses, spring chains and fighter puppets.
//!
//! A [`Rig`] turns a clip and a time into a [`Pose`], and a pose into hurtboxes and named points. A [`Puppet`] adds
//! what trails behind (tail, cloth, bell) and paints the fighter. Positions are in paint space: Y down, X along the
//! facing, feet at (0, 0).

mod brame;
mod brush;
mod chain;
mod check;
mod clip;
mod ghanta;
mod limp;
mod math;
mod pose;
mod puppet;
mod rig;
mod skeleton;
mod zibel;

pub use clip::{ClipInfo, Cue, Ease, Trail};
pub use limp::Limp;
pub use pose::{Face, Hand, Pose};
pub use puppet::{Motion, Puppet};
pub use rig::{ClipId, Rig};

/// Paint units in one simulation unit. It sets how large every fighter is in the world: the stages, the speeds and the
/// jumps are Ultimate's, and at 48 the painted bodies are the size of its fighters.
pub const PAINT_PER_UNIT: f32 = 48.0;

/// Seconds between two steps of the springs.
const SUBSTEP: f32 = 1.0 / 240.0;

/// Height of the ground over the void.
const FAR_BELOW: f32 = 1e9;
