//! Which button does what, for one player.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{fmt, fs, io};

use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};
use sim::input::{CStick, Controls, Input, button};
use sim::vec2;

use crate::device::{KeyState, PadButton, PadState, PadStyle};
use crate::keyboard::Key;
use crate::stick::StickSettings;

/// Everything a button or a key can be bound to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Action {
    Attack,
    Special,
    Jump,
    /// Pressed together with `Jump`, always a short hop.
    JumpAlt,
    Shield,
    Grab,
    Taunt,
    Up,
    Down,
    Left,
    Right,
    CUp,
    CDown,
    CLeft,
    CRight,
    /// Softens the directions: walk instead of dash, tilt instead of smash.
    Modifier,
}

impl Action {
    pub const ALL: [Action; 16] = [
        Action::Attack,
        Action::Special,
        Action::Jump,
        Action::JumpAlt,
        Action::Shield,
        Action::Grab,
        Action::Taunt,
        Action::Up,
        Action::Down,
        Action::Left,
        Action::Right,
        Action::CUp,
        Action::CDown,
        Action::CLeft,
        Action::CRight,
        Action::Modifier,
    ];
}

const BUTTONS: [(Action, u16); 7] = [
    (Action::Attack, button::ATTACK),
    (Action::Special, button::SPECIAL),
    (Action::Jump, button::JUMP),
    (Action::JumpAlt, button::JUMP_ALT),
    (Action::Shield, button::SHIELD),
    (Action::Grab, button::GRAB),
    (Action::Taunt, button::TAUNT),
];

/// Keys have no stick to fall back on.
const DIRECTIONS: [&[Action]; 4] = [&[Action::Up], &[Action::Down], &[Action::Left], &[Action::Right]];

/// What left and right held together do. The same rule applies to up and down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Opposite {
    /// The last one pressed wins. Releasing it gives the first one back.
    #[default]
    Last,
    Neutral,
}

/// Where a player sits at a shared keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyboardSeat {
    #[default]
    Alone,
    Left,
    Right,
}

/// Below, the simulation sees no tilt. Above, it sees a smash or a dash.
const MODIFIER_RANGE: std::ops::RangeInclusive<f32> = 0.3..=0.75;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bindings {
    #[serde(default)]
    pub pad: BTreeMap<Action, Vec<PadButton>>,
    #[serde(default)]
    pub keys: BTreeMap<Action, Vec<Key>>,
    #[serde(default)]
    pub stick: StickSettings,
    #[serde(default)]
    pub cstick: StickSettings,
    /// Move with the right stick, and use the left one as the C-stick.
    #[serde(default)]
    pub swap_sticks: bool,
    /// Tilt given by a direction held with `Action::Modifier`.
    #[serde(default = "default_modifier")]
    pub modifier: f32,
    #[serde(default)]
    pub opposite: Opposite,
    /// Options read by the simulation. They go into the match setup.
    #[serde(default, with = "ControlsDef")]
    pub controls: Controls,
}

fn default_modifier() -> f32 {
    0.6
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Controls", deny_unknown_fields)]
struct ControlsDef {
    tap_jump: bool,
    #[serde(with = "CStickDef")]
    cstick: CStick,
    smash_shortcut: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CStick")]
enum CStickDef {
    Smash,
    Tilt,
    Special,
}

impl Default for Bindings {
    fn default() -> Self {
        Bindings::pad(PadStyle::default())
    }
}

impl Bindings {
    fn empty() -> Bindings {
        Bindings {
            pad: BTreeMap::new(),
            keys: BTreeMap::new(),
            stick: StickSettings::default(),
            cstick: StickSettings::default(),
            swap_sticks: false,
            modifier: default_modifier(),
            opposite: Opposite::default(),
            controls: Controls::default(),
        }
    }

    /// Attack is the button that confirms in menus: A on Xbox and Switch, Cross on PlayStation.
    pub fn pad(style: PadStyle) -> Bindings {
        use PadButton::*;
        let (attack, special) = if style == PadStyle::Switch { (East, South) } else { (South, East) };
        let pad = [
            (Action::Attack, vec![attack]),
            (Action::Special, vec![special]),
            (Action::Jump, vec![West]),
            (Action::JumpAlt, vec![North]),
            (Action::Shield, vec![LeftTrigger, RightTrigger]),
            (Action::Grab, vec![LeftShoulder, RightShoulder]),
            (Action::Taunt, vec![DpadUp, DpadDown, DpadLeft, DpadRight]),
        ];
        Bindings { pad: pad.into(), ..Bindings::empty() }
    }

    /// Positions, so the same hand shape works on QWERTY and AZERTY.
    pub fn keyboard(seat: KeyboardSeat) -> Bindings {
        let left_hand = [
            (Action::Up, vec![Key::W]),
            (Action::Down, vec![Key::S]),
            (Action::Left, vec![Key::A]),
            (Action::Right, vec![Key::D]),
            (Action::Modifier, vec![Key::LeftShift]),
        ];
        let arrows = [Key::Up, Key::Down, Key::Left, Key::Right];
        let mut keys = BTreeMap::new();
        match seat {
            KeyboardSeat::Alone => {
                keys.extend(left_hand);
                keys.extend([
                    (Action::Attack, vec![Key::J]),
                    (Action::Special, vec![Key::K]),
                    (Action::Shield, vec![Key::L]),
                    (Action::Grab, vec![Key::U]),
                    (Action::Jump, vec![Key::Space, Key::I]),
                    (Action::JumpAlt, vec![Key::O]),
                    (Action::Taunt, vec![Key::T]),
                ]);
                keys.extend(
                    [Action::CUp, Action::CDown, Action::CLeft, Action::CRight]
                        .into_iter()
                        .zip(arrows.map(|k| vec![k])),
                );
            }
            KeyboardSeat::Left => {
                keys.extend(left_hand);
                keys.extend([
                    (Action::Attack, vec![Key::F]),
                    (Action::Special, vec![Key::G]),
                    (Action::Shield, vec![Key::R]),
                    (Action::Grab, vec![Key::T]),
                    (Action::Jump, vec![Key::Space]),
                    (Action::JumpAlt, vec![Key::V]),
                    (Action::Taunt, vec![Key::Digit1]),
                ]);
            }
            KeyboardSeat::Right => {
                keys.extend(
                    [Action::Up, Action::Down, Action::Left, Action::Right].into_iter().zip(arrows.map(|k| vec![k])),
                );
                keys.extend([
                    (Action::Modifier, vec![Key::RightShift]),
                    (Action::Attack, vec![Key::K]),
                    (Action::Special, vec![Key::L]),
                    (Action::Shield, vec![Key::I]),
                    (Action::Grab, vec![Key::O]),
                    (Action::Jump, vec![Key::J]),
                    (Action::JumpAlt, vec![Key::U]),
                    (Action::Taunt, vec![Key::P]),
                ]);
            }
        }
        // Up is under a finger that aims up attacks, and there is a jump key: tapping it should not jump.
        let controls = Controls { tap_jump: false, ..Controls::default() };
        Bindings { keys, controls, ..Bindings::empty() }
    }

    /// What this player does on this tick. Call `tick` on both devices first.
    pub fn read(&self, pad: &PadState, keys: &KeyState) -> Input {
        let mut buttons = 0;
        for (action, bit) in BUTTONS {
            if self.holds(action, pad, keys) {
                buttons |= bit;
            }
        }
        let (stick, cstick) =
            if self.swap_sticks { (pad.right(), pad.left_flick()) } else { (pad.left(), pad.right_flick()) };
        let mut stick = self.stick.apply(stick);
        if stick == [0.0, 0.0] {
            let tilt = if self.holds(Action::Modifier, pad, keys) { self.modifier } else { 1.0 };
            let directions = [Action::Left, Action::Right, Action::Down, Action::Up];
            stick = self.digital(directions, pad, keys).map(|v| v * tilt);
        }
        let mut cstick = self.cstick.apply(cstick);
        if cstick == [0.0, 0.0] {
            cstick = self.digital([Action::CLeft, Action::CRight, Action::CDown, Action::CUp], pad, keys);
        }
        Input::new(vec2(stick[0], stick[1]), buttons).with_cstick(vec2(cstick[0], cstick[1]))
    }

    pub fn holds(&self, action: Action, pad: &PadState, keys: &KeyState) -> bool {
        self.held_since(action, pad, keys).is_some()
    }

    /// The most recent press among the buttons held for this action.
    fn held_since(&self, action: Action, pad: &PadState, keys: &KeyState) -> Option<Press> {
        let buttons = self.pad.get(&action).into_iter().flatten();
        let pressed = buttons.filter(|b| pad.holds(**b)).map(|b| Press(pad.order(*b))).max();
        let keyed = self.keys.get(&action).into_iter().flatten();
        pressed.max(keyed.filter(|k| keys.holds(**k)).map(|k| Press(keys.order(*k))).max())
    }

    fn digital(&self, [left, right, down, up]: [Action; 4], pad: &PadState, keys: &KeyState) -> [f32; 2] {
        let axis = |negative, positive| {
            let (n, p) = (self.held_since(negative, pad, keys), self.held_since(positive, pad, keys));
            match (n, p) {
                (Some(_), Some(_)) if self.opposite == Opposite::Neutral => 0.0,
                _ if p > n => 1.0,
                _ if n > p => -1.0,
                _ => 0.0,
            }
        };
        let (x, y): (f32, f32) = (axis(left, right), axis(down, up));
        // A diagonal stays on the circle, like a stick.
        let scale = if x != 0.0 && y != 0.0 { std::f32::consts::FRAC_1_SQRT_2 } else { 1.0 };
        [x * scale, y * scale]
    }

    /// Adds a button to an action, and takes it away from any other.
    pub fn bind_button(&mut self, action: Action, button: PadButton) {
        rebind(&mut self.pad, action, button);
    }

    /// Adds a key to an action, and takes it away from any other.
    pub fn bind_key(&mut self, action: Action, key: Key) {
        rebind(&mut self.keys, action, key);
    }

    pub fn uses_button(&self, button: PadButton) -> bool {
        self.pad.values().flatten().any(|b| *b == button)
    }

    pub fn uses_key(&self, key: Key) -> bool {
        self.keys.values().flatten().any(|k| *k == key)
    }

    /// True if two players on one keyboard would fight over a key.
    pub fn shares_keys_with(&self, other: &Bindings) -> bool {
        self.keys.values().flatten().any(|key| other.keys.values().flatten().any(|k| k == key))
    }

    /// Checks that these bindings can play a match. Run by `from_ron`, and worth running before leaving a remapping
    /// screen.
    pub fn validate(&self) -> Result<(), Error> {
        if self.pad.is_empty() && self.keys.is_empty() {
            return Err(Error::Invalid("nothing is bound".into()));
        }
        if !self.pad.is_empty() {
            check_device(&self.pad, "pad", &self.required(&[]))?;
        }
        if !self.keys.is_empty() {
            check_device(&self.keys, "keys", &self.required(&DIRECTIONS))?;
        }
        for (name, settings) in [("stick", &self.stick), ("cstick", &self.cstick)] {
            settings.check().map_err(|e| Error::Invalid(format!("{name}: {e}")))?;
        }
        if !MODIFIER_RANGE.contains(&self.modifier) {
            let (low, high) = MODIFIER_RANGE.into_inner();
            return Err(Error::Invalid(format!("modifier must be between {low} and {high}")));
        }
        Ok(())
    }

    /// What a match cannot be played without. One action of each group is enough.
    fn required(&self, more: &[&'static [Action]]) -> Vec<&'static [Action]> {
        let mut groups: Vec<&'static [Action]> = vec![&[Action::Attack], &[Action::Special], &[Action::Shield]];
        if !self.controls.tap_jump {
            groups.push(&[Action::Jump, Action::JumpAlt]);
        }
        groups.extend(more);
        groups
    }

    /// Changes only what `validate` refuses, for settings edited by hand or written by another version. What is
    /// missing comes from `default`, or from a free button when the player uses that one for something else.
    pub fn repaired(mut self, default: &Bindings) -> Bindings {
        for stick in [&mut self.stick, &mut self.cstick] {
            if stick.check().is_err() {
                *stick = StickSettings::default();
            }
        }
        if !MODIFIER_RANGE.contains(&self.modifier) {
            self.modifier = default_modifier();
        }
        let (pad, keys) = (self.required(&[]), self.required(&DIRECTIONS));
        repair_device(&mut self.pad, &default.pad, &PadButton::ALL, &pad);
        repair_device(&mut self.keys, &default.keys, Key::ALL, &keys);
        self
    }

    pub fn from_ron(text: &str) -> Result<Bindings, Error> {
        let bindings: Bindings = ron::from_str(text).map_err(|e| Error::Syntax(e.to_string()))?;
        bindings.validate()?;
        Ok(bindings)
    }

    pub fn to_ron(&self) -> Result<String, Error> {
        ron::ser::to_string_pretty(self, PrettyConfig::new().compact_arrays(true))
            .map_err(|e| Error::Syntax(e.to_string()))
    }

    pub fn load(path: &Path) -> Result<Bindings, Error> {
        Bindings::from_ron(&fs::read_to_string(path).map_err(Error::Io)?)
    }

    /// Writes beside the file and then renames, so a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        self.validate()?;
        let text = self.to_ron()?;
        let unfinished = path.with_extension("tmp");
        fs::write(&unfinished, text).and_then(|()| fs::rename(&unfinished, path)).map_err(Error::Io)
    }
}

/// When a button went down. Later is greater, even after the counter wraps.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Press(u32);

impl Ord for Press {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.0.wrapping_sub(other.0) as i32).cmp(&0)
    }
}

impl PartialOrd for Press {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn rebind<T: PartialEq>(map: &mut BTreeMap<Action, Vec<T>>, action: Action, source: T) {
    for bound in map.values_mut() {
        bound.retain(|s| *s != source);
    }
    map.entry(action).or_default().push(source);
    map.retain(|_, bound| !bound.is_empty());
}

fn check_device<T: Copy + Ord + fmt::Debug>(
    map: &BTreeMap<Action, Vec<T>>,
    device: &'static str,
    required: &[&[Action]],
) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for source in map.values().flatten() {
        if !seen.insert(*source) {
            return Err(Error::Invalid(format!("{device}: {source:?} is bound twice")));
        }
    }
    match required.iter().find(|group| !is_bound(map, group)) {
        Some(group) => Err(Error::Unbound { device, action: group[0] }),
        None => Ok(()),
    }
}

fn is_bound<T>(map: &BTreeMap<Action, Vec<T>>, group: &[Action]) -> bool {
    group.iter().any(|action| map.get(action).is_some_and(|sources| !sources.is_empty()))
}

fn repair_device<T: Copy + Ord>(
    map: &mut BTreeMap<Action, Vec<T>>,
    default: &BTreeMap<Action, Vec<T>>,
    all: &[T],
    required: &[&[Action]],
) {
    if map.is_empty() {
        map.clone_from(default);
        return;
    }
    let mut used = BTreeSet::new();
    for sources in map.values_mut() {
        sources.retain(|source| used.insert(*source));
    }
    for group in required {
        if is_bound(map, group) {
            continue;
        }
        let usual = default.get(&group[0]).into_iter().flatten();
        if let Some(free) = usual.chain(all).copied().find(|source| !used.contains(source)) {
            used.insert(free);
            map.entry(group[0]).or_default().push(free);
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Syntax(String),
    /// Readable, but a match could not be played with it.
    Invalid(String),
    /// Nothing does this action, and no match can be played without it.
    Unbound {
        device: &'static str,
        action: Action,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "bindings file: {e}"),
            Error::Syntax(e) => write!(f, "bindings syntax: {e}"),
            Error::Invalid(e) => write!(f, "bindings: {e}"),
            Error::Unbound { device, action } => write!(f, "bindings: {device}: {action:?} is not bound"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests;
