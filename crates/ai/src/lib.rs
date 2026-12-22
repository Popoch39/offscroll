//! Computer-controlled players, from level 1 to 9, and training dummies.
//!
//! A player sees the match with a delay, imagines where its opponents are now, and tries its options on copies of
//! its own fighter with the real rules. It knows moves only through their data, so it can play any fighter.

mod arsenal;
mod attack;
mod dummy;
mod footwork;
mod lab;
mod mind;
mod recover;
mod script;
mod sight;
mod skill;
mod suffer;

pub use dummy::{Drill, Dummy, Influence, Stance, Tech};
pub use mind::Cpu;
