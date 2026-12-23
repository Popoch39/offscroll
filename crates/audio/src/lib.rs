//! Sound synthesis, music and mixing, without any device code.
//!
//! Every sound is synthesised when the mixer is created. After that, `Control` lives on the main thread and
//! `Mixer` on the audio thread, and only atomics connect them.

mod bank;
mod bus;
mod cast;
mod control;
mod effects;
mod ferry;
mod instruments;
mod king;
mod link;
mod mixer;
mod score;
mod scribe;
mod sound;
mod synth;
mod throat;

pub use control::Control;
pub use mixer::Mixer;
pub use sound::Sound;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Menu,
    Battle,
}

/// Slider positions from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volumes {
    pub master: f32,
    pub effects: f32,
    pub music: f32,
    pub interface: f32,
}

impl Default for Volumes {
    fn default() -> Self {
        Volumes { master: 1.0, effects: 1.0, music: 1.0, interface: 1.0 }
    }
}

/// Renders every sound on all cores, so call it once, during a loading screen. The two ends can then go to
/// different threads.
pub fn mixer(sample_rate: u32) -> (Control, Mixer) {
    let (sender, receiver) = link::link();
    (Control::new(sender), Mixer::new(receiver, sample_rate))
}
