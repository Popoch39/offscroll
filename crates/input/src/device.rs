//! What the player physically holds, fed by window events and read once per tick.

use serde::{Deserialize, Serialize};

use crate::keyboard::Key;
use crate::stick::length;

/// On and off states read once per tick, without losing a press that starts and ends between two reads.
///
/// Each read moves a button by at most one change. A quick tap is held for one tick, and a quick release then press
/// shows one released tick, otherwise the simulation would see a button that never came up.
#[derive(Clone, Debug)]
struct Latch<const N: usize> {
    shown: [bool; N],
    before: [bool; N],
    /// Changes not shown yet.
    pending: [u8; N],
    /// When each button last went down, to rank two held buttons.
    order: [u32; N],
    presses: u32,
}

impl<const N: usize> Default for Latch<N> {
    fn default() -> Self {
        Latch { shown: [false; N], before: [false; N], pending: [0; N], order: [0; N], presses: 0 }
    }
}

impl<const N: usize> Latch<N> {
    fn is_down(&self, i: usize) -> bool {
        self.shown[i] != (self.pending[i] % 2 == 1)
    }

    fn set(&mut self, i: usize, down: bool) {
        // Also drops the repeats that keyboards send while a key is held.
        if down == self.is_down(i) {
            return;
        }
        // Nobody presses twice in one tick: a third change is a bouncing contact, and would only add lag.
        self.pending[i] = if self.pending[i] == 2 { 1 } else { self.pending[i] + 1 };
        if down {
            self.presses = self.presses.wrapping_add(1);
            self.order[i] = self.presses;
        }
    }

    fn tick(&mut self) {
        self.before = self.shown;
        for (shown, pending) in self.shown.iter_mut().zip(&mut self.pending) {
            if *pending > 0 {
                *shown = !*shown;
                *pending -= 1;
            }
        }
    }

    fn went_down(&self, i: usize) -> bool {
        self.shown[i] && !self.before[i]
    }

    fn release_all(&mut self) {
        self.shown = [false; N];
        self.pending = [0; N];
    }
}

/// Which names and default bindings a controller gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PadStyle {
    #[default]
    Xbox,
    PlayStation,
    Switch,
}

/// Buttons by position, not by the letter printed on them: `South` is A on Xbox, Cross on PlayStation, B on Switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PadButton {
    South,
    East,
    West,
    North,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    LeftStick,
    RightStick,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    Start,
    Back,
    LeftPaddle1,
    LeftPaddle2,
    RightPaddle1,
    RightPaddle2,
    Misc,
    Touchpad,
}

impl PadButton {
    pub const ALL: [PadButton; 22] = [
        PadButton::South,
        PadButton::East,
        PadButton::West,
        PadButton::North,
        PadButton::LeftShoulder,
        PadButton::RightShoulder,
        PadButton::LeftTrigger,
        PadButton::RightTrigger,
        PadButton::LeftStick,
        PadButton::RightStick,
        PadButton::DpadUp,
        PadButton::DpadDown,
        PadButton::DpadLeft,
        PadButton::DpadRight,
        PadButton::Start,
        PadButton::Back,
        PadButton::LeftPaddle1,
        PadButton::LeftPaddle2,
        PadButton::RightPaddle1,
        PadButton::RightPaddle2,
        PadButton::Misc,
        PadButton::Touchpad,
    ];

    /// The name printed on the controller.
    pub fn label(self, style: PadStyle) -> &'static str {
        let [xbox, playstation, switch] = match self {
            PadButton::South => ["A", "Cross", "B"],
            PadButton::East => ["B", "Circle", "A"],
            PadButton::West => ["X", "Square", "Y"],
            PadButton::North => ["Y", "Triangle", "X"],
            PadButton::LeftShoulder => ["LB", "L1", "L"],
            PadButton::RightShoulder => ["RB", "R1", "R"],
            PadButton::LeftTrigger => ["LT", "L2", "ZL"],
            PadButton::RightTrigger => ["RT", "R2", "ZR"],
            PadButton::LeftStick => ["LS", "L3", "Left stick"],
            PadButton::RightStick => ["RS", "R3", "Right stick"],
            PadButton::DpadUp => ["D-pad up"; 3],
            PadButton::DpadDown => ["D-pad down"; 3],
            PadButton::DpadLeft => ["D-pad left"; 3],
            PadButton::DpadRight => ["D-pad right"; 3],
            PadButton::Start => ["Menu", "Options", "+"],
            PadButton::Back => ["View", "Create", "-"],
            PadButton::LeftPaddle1 => ["P3", "Left paddle", "GL"],
            PadButton::LeftPaddle2 => ["P4", "Left paddle 2", "Left paddle 2"],
            PadButton::RightPaddle1 => ["P1", "Right paddle", "GR"],
            PadButton::RightPaddle2 => ["P2", "Right paddle 2", "Right paddle 2"],
            PadButton::Misc => ["Share", "Mute", "Capture"],
            PadButton::Touchpad => ["Touchpad"; 3],
        };
        match style {
            PadStyle::Xbox => xbox,
            PadStyle::PlayStation => playstation,
            PadStyle::Switch => switch,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadAxis {
    LeftX,
    LeftY,
    RightX,
    RightY,
    LeftTrigger,
    RightTrigger,
}

/// Analog triggers count as buttons. Two thresholds, so a finger resting on the edge does not flutter.
const TRIGGER_ON: f32 = 0.35;
const TRIGGER_OFF: f32 = 0.25;

/// Past this tilt a flicked stick counts as a press, like the C-stick in the simulation.
const FLICK: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default)]
struct Stick {
    now: [f32; 2],
    /// Farthest position since the last tick.
    peak: [f32; 2],
    shown: [f32; 2],
    /// Like `shown`, but a flick that came back between two ticks still shows.
    flicked: [f32; 2],
}

impl Stick {
    fn set(&mut self, axis: usize, value: f32) {
        self.now[axis] = value;
        if length(self.now) > length(self.peak) {
            self.peak = self.now;
        }
    }

    fn tick(&mut self) {
        let missed = length(self.peak) >= FLICK && length(self.now) < FLICK && length(self.flicked) < FLICK;
        self.flicked = if missed { self.peak } else { self.now };
        self.shown = self.now;
        self.peak = self.now;
    }
}

/// One controller.
#[derive(Clone, Debug, Default)]
pub struct PadState {
    buttons: Latch<{ PadButton::ALL.len() }>,
    left: Stick,
    right: Stick,
}

impl PadState {
    pub fn set_button(&mut self, button: PadButton, down: bool) {
        self.buttons.set(button as usize, down);
    }

    /// `raw` as drivers report it: Y grows downward, triggers go from 0 to 32767.
    pub fn set_axis(&mut self, axis: PadAxis, raw: i16) {
        let value = (f32::from(raw) / f32::from(i16::MAX)).max(-1.0);
        match axis {
            PadAxis::LeftX => self.left.set(0, value),
            PadAxis::LeftY => self.left.set(1, -value),
            PadAxis::RightX => self.right.set(0, value),
            PadAxis::RightY => self.right.set(1, -value),
            PadAxis::LeftTrigger => self.set_trigger(PadButton::LeftTrigger, value),
            PadAxis::RightTrigger => self.set_trigger(PadButton::RightTrigger, value),
        }
    }

    fn set_trigger(&mut self, button: PadButton, value: f32) {
        let threshold = if self.buttons.is_down(button as usize) { TRIGGER_OFF } else { TRIGGER_ON };
        self.set_button(button, value >= threshold);
    }

    /// Call once per tick, after the events and before any read.
    pub fn tick(&mut self) {
        self.buttons.tick();
        self.left.tick();
        self.right.tick();
    }

    /// When the controller is unplugged or the window loses focus.
    pub fn release_all(&mut self) {
        self.buttons.release_all();
        (self.left, self.right) = (Stick::default(), Stick::default());
    }

    pub fn holds(&self, button: PadButton) -> bool {
        self.buttons.shown[button as usize]
    }

    /// The button that went down on this tick, for the remapping screen.
    pub fn just_pressed(&self) -> Option<PadButton> {
        PadButton::ALL.into_iter().find(|b| self.buttons.went_down(*b as usize))
    }

    pub(crate) fn order(&self, button: PadButton) -> u32 {
        self.buttons.order[button as usize]
    }

    /// Left stick, unfiltered, Y up.
    pub fn left(&self) -> [f32; 2] {
        self.left.shown
    }

    /// Right stick, unfiltered, Y up.
    pub fn right(&self) -> [f32; 2] {
        self.right.shown
    }

    pub(crate) fn left_flick(&self) -> [f32; 2] {
        self.left.flicked
    }

    pub(crate) fn right_flick(&self) -> [f32; 2] {
        self.right.flicked
    }
}

/// The keyboard. One is enough for every player on it.
#[derive(Clone, Debug, Default)]
pub struct KeyState {
    keys: Latch<{ Key::CODES }>,
}

impl KeyState {
    pub fn set(&mut self, key: Key, down: bool) {
        self.keys.set(key as usize, down);
    }

    /// Call once per tick, after the events and before any read.
    pub fn tick(&mut self) {
        self.keys.tick();
    }

    /// When the window loses focus: the releases go to another window.
    pub fn release_all(&mut self) {
        self.keys.release_all();
    }

    pub fn holds(&self, key: Key) -> bool {
        self.keys.shown[key as usize]
    }

    /// The key that went down on this tick, for the remapping screen.
    pub fn just_pressed(&self) -> Option<Key> {
        Key::ALL.iter().copied().find(|k| self.keys.went_down(*k as usize))
    }

    pub(crate) fn order(&self, key: Key) -> u32 {
        self.keys.order[key as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown_after_ticks(keys: &mut KeyState, ticks: usize) -> Vec<bool> {
        (0..ticks)
            .map(|_| {
                keys.tick();
                keys.holds(Key::J)
            })
            .collect()
    }

    #[test]
    fn a_tap_between_two_ticks_is_held_for_one_tick() {
        let mut keys = KeyState::default();
        keys.set(Key::J, true);
        keys.set(Key::J, false);
        assert_eq!(shown_after_ticks(&mut keys, 3), [true, false, false]);
    }

    #[test]
    fn a_release_and_press_between_two_ticks_shows_the_release() {
        let mut keys = KeyState::default();
        keys.set(Key::J, true);
        keys.tick();
        keys.set(Key::J, false);
        keys.set(Key::J, true);
        assert_eq!(shown_after_ticks(&mut keys, 3), [false, true, true]);
    }

    #[test]
    fn repeats_and_bounces_settle_on_the_real_state() {
        let mut keys = KeyState::default();
        for _ in 0..10 {
            keys.set(Key::J, true);
        }
        assert_eq!(shown_after_ticks(&mut keys, 2), [true, true]);
        for down in [false, true, false, true, false, true, false] {
            keys.set(Key::J, down);
        }
        assert_eq!(shown_after_ticks(&mut keys, 4).last(), Some(&false));
    }

    #[test]
    fn a_press_is_reported_once_for_remapping() {
        let mut keys = KeyState::default();
        keys.set(Key::Space, true);
        keys.tick();
        assert_eq!(keys.just_pressed(), Some(Key::Space));
        keys.tick();
        assert_eq!(keys.just_pressed(), None);
    }

    #[test]
    fn losing_focus_releases_everything() {
        let (mut keys, mut pad) = (KeyState::default(), PadState::default());
        keys.set(Key::J, true);
        pad.set_button(PadButton::South, true);
        pad.set_axis(PadAxis::LeftX, i16::MAX);
        keys.tick();
        pad.tick();
        keys.release_all();
        pad.release_all();
        keys.tick();
        pad.tick();
        assert!(!keys.holds(Key::J) && !pad.holds(PadButton::South) && pad.left() == [0.0, 0.0]);
    }

    #[test]
    fn triggers_do_not_flutter_on_the_threshold() {
        let mut pad = PadState::default();
        let mut feed = |v: f32| {
            pad.set_axis(PadAxis::RightTrigger, (v * 32767.0) as i16);
            pad.tick();
            pad.holds(PadButton::RightTrigger)
        };
        assert_eq!([0.3, 0.36, 0.3, 0.36, 0.2, 0.3].map(&mut feed), [false, true, true, true, false, false]);
    }

    #[test]
    fn axes_cover_the_full_range_with_y_up() {
        let mut pad = PadState::default();
        pad.set_axis(PadAxis::LeftX, i16::MIN);
        pad.set_axis(PadAxis::LeftY, i16::MIN);
        pad.tick();
        assert_eq!(pad.left(), [-1.0, 1.0]);
    }

    #[test]
    fn a_right_stick_flick_between_two_ticks_still_shows() {
        let mut pad = PadState::default();
        pad.set_axis(PadAxis::RightX, i16::MAX);
        pad.set_axis(PadAxis::RightX, 0);
        pad.tick();
        assert_eq!((pad.right(), pad.right_flick()), ([0.0, 0.0], [1.0, 0.0]));
        pad.tick();
        assert_eq!(pad.right_flick(), [0.0, 0.0]);
    }
}
