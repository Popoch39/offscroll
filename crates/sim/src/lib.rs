//! Deterministic platform-fighter simulation.
//!
//! `step` turns one state and one set of inputs into the next state. It never reads a clock, a renderer or an
//! unseeded random generator, and never allocates. Rollback, replays, training mode and tests rely on that.

pub mod collision;
pub mod combat;
pub mod consts;
pub mod data;
pub mod digest;
pub mod events;
pub mod fighter;
pub mod input;
pub mod knockback;
pub mod math;
pub mod pose;
pub mod projectile;
pub mod rng;
pub mod state;

mod flow;

pub use consts::{MAX_FIGHTERS, MAX_PROJECTILES, TICKS_PER_SECOND};
pub use data::GameData;
pub use events::{Event, Events};
pub use flow::{Entrant, MatchSetup, new_match, step};
pub use input::Input;
pub use math::{Vec2, vec2};
pub use state::{Action, Fighter, MatchState, NONE, Phase, Rules};
