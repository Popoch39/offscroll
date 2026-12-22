//! Keyboard and controllers: hot plug, who holds what, and menu presses. The states and bindings come from `input`.

use crate::settings::Profile;
use input::{
    Bindings, Key, KeyState, KeyboardSeat, Layout, Menu, MenuSet, Navigator, PadAxis, PadButton, PadState, PadStyle,
};
use sdl3::event::Event;
use sdl3::gamepad::{Axis, Button, Gamepad, GamepadType};
use std::fmt;

/// What a player holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Keys(KeyboardSeat),
    /// Number given by the system when the controller was plugged in. Never reused.
    Pad(u32),
}

impl Source {
    /// Whether both cannot be used by two different players: the whole keyboard contains its halves.
    pub fn overlaps(self, other: Source) -> bool {
        let whole = Source::Keys(KeyboardSeat::Alone);
        match (self, other) {
            (Source::Keys(_), Source::Keys(_)) => self == other || self == whole || other == whole,
            _ => self == other,
        }
    }
}

pub struct Pad {
    pub id: u32,
    pub name: String,
    pub style: PadStyle,
    pub state: PadState,
    /// `None` for the scripted pads of tests and captures.
    handle: Option<Gamepad>,
}

impl fmt::Debug for Pad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pad({}, {:?})", self.id, self.name)
    }
}

/// Room for every cursor: whole keyboard, its two halves, and more controllers than players.
const CURSORS: usize = 16;

#[derive(Debug, Default)]
pub struct Devices {
    pub keys: KeyState,
    pub pads: Vec<Pad>,
    pub layout: Layout,
    cursors: Vec<Cursor>,
    /// Menu presses of every device together.
    all: MenuSet,
    /// A half keyboard is in use, so the letter keys belong to two players.
    split_keyboard: bool,
    last_used: Option<Source>,
    /// Text typed since the last time someone took it. Only grows while the window accepts text.
    pub typed: String,
}

#[derive(Debug)]
struct Cursor {
    source: Source,
    navigator: Navigator,
    fired: MenuSet,
    leftover: Leftover,
}

/// Longer than any flick the simulation knows.
const SETTLE: u8 = sim::consts::SMASH_FLICK_X + 1;
/// A tilt that walks, and flicks nothing.
const GENTLE: i8 = 36;

/// What a menu was closed with and is still held. The match must not take it for a press.
#[derive(Clone, Copy, Debug, Default)]
struct Leftover {
    buttons: u16,
    cstick: [i8; 2],
    stick: [i8; 2],
    ticks: u8,
}

/// Whether the stick still points where it did.
fn same_side(a: [i8; 2], b: [i8; 2]) -> bool {
    i32::from(a[0]) * i32::from(b[0]) + i32::from(a[1]) * i32::from(b[1]) > 0
}

impl Leftover {
    /// `before` is the last input of the match: what was already held then goes on.
    fn new(now: sim::Input, before: sim::Input) -> Leftover {
        let turned = |now, before| if same_side(now, before) { [0, 0] } else { now };
        Leftover {
            buttons: now.buttons & !before.buttons,
            cstick: turned(now.cstick, before.cstick),
            stick: turned(now.stick, before.stick),
            ticks: SETTLE,
        }
    }

    /// Hides buttons and the C-stick until they are let go. The stick works at once, without a dash or a jump.
    fn hide(&mut self, mut input: sim::Input) -> sim::Input {
        self.buttons &= input.buttons;
        input.buttons &= !self.buttons;
        if same_side(self.cstick, input.cstick) {
            input.cstick = [0, 0];
        } else {
            self.cstick = [0, 0];
        }
        if self.ticks > 0 && same_side(self.stick, input.stick) {
            self.ticks -= 1;
            input.stick = input.stick.map(|v| v.clamp(-GENTLE, GENTLE));
        } else {
            self.ticks = 0;
        }
        input
    }
}

impl Devices {
    pub fn new(layout: Layout) -> Devices {
        let mut devices = Devices { layout, cursors: Vec::with_capacity(CURSORS), ..Devices::default() };
        for seat in [KeyboardSeat::Alone, KeyboardSeat::Left, KeyboardSeat::Right] {
            devices.add_cursor(Source::Keys(seat));
        }
        devices
    }

    fn add_cursor(&mut self, source: Source) {
        self.cursors.push(Cursor {
            source,
            navigator: Navigator::default(),
            fired: MenuSet::default(),
            leftover: Leftover::default(),
        });
    }

    /// Feeds one window event. Returns false for events about something else.
    pub fn event(&mut self, event: &Event, open: impl FnOnce(u32) -> Option<Gamepad>) -> bool {
        match event {
            Event::KeyDown { scancode: Some(code), repeat: false, .. } => self.key(code.to_i32(), true),
            Event::KeyUp { scancode: Some(code), .. } => self.key(code.to_i32(), false),
            Event::TextInput { text, .. } => self.typed.push_str(text),
            Event::GamepadAdded { which, .. } => {
                let id = u32::from(*which);
                if self.pad(id).is_none()
                    && let Some(handle) = open(id)
                {
                    let style = style(handle.r#type());
                    let name = handle.name().unwrap_or_else(|| "Controller".to_string());
                    self.plug(id, name, style, Some(handle));
                }
            }
            Event::GamepadRemoved { which, .. } => self.unplug(u32::from(*which)),
            Event::GamepadButtonDown { which, button, .. } => self.button(u32::from(*which), *button, true),
            Event::GamepadButtonUp { which, button, .. } => self.button(u32::from(*which), *button, false),
            Event::GamepadAxisMotion { which, axis, value, .. } => {
                if let Some(pad) = self.pad_mut(u32::from(*which)) {
                    pad.state.set_axis(pad_axis(*axis), *value);
                }
            }
            _ => return false,
        }
        true
    }

    fn key(&mut self, code: i32, down: bool) {
        if let Some(key) = u32::try_from(code).ok().and_then(Key::from_scancode) {
            self.keys.set(key, down);
        }
    }

    fn button(&mut self, id: u32, button: Button, down: bool) {
        if let (Some(pad), Some(button)) = (self.pad_mut(id), pad_button(button)) {
            pad.state.set_button(button, down);
        }
    }

    pub fn plug(&mut self, id: u32, name: String, style: PadStyle, handle: Option<Gamepad>) {
        self.pads.push(Pad { id, name, style, state: PadState::default(), handle });
        self.add_cursor(Source::Pad(id));
    }

    pub fn unplug(&mut self, id: u32) {
        self.pads.retain(|p| p.id != id);
        self.cursors.retain(|c| c.source != Source::Pad(id));
        if self.last_used == Some(Source::Pad(id)) {
            self.last_used = None;
        }
    }

    pub fn pad(&self, id: u32) -> Option<&Pad> {
        self.pads.iter().find(|p| p.id == id)
    }

    pub fn pad_mut(&mut self, id: u32) -> Option<&mut Pad> {
        self.pads.iter_mut().find(|p| p.id == id)
    }

    pub fn is_connected(&self, source: Source) -> bool {
        match source {
            Source::Keys(_) => true,
            Source::Pad(id) => self.pad(id).is_some(),
        }
    }

    /// When the window loses focus: the releases go to another window.
    pub fn release_all(&mut self) {
        self.keys.release_all();
        for pad in &mut self.pads {
            pad.state.release_all();
        }
    }

    /// Call once per simulation tick during a match, once per frame in menus, after the events.
    pub fn tick(&mut self, dt: f32) {
        self.keys.tick();
        for pad in &mut self.pads {
            pad.state.tick();
        }
        self.all = MenuSet::default();
        for i in 0..self.cursors.len() {
            let source = self.cursors[i].source;
            let held = self.held(source);
            let cursor = &mut self.cursors[i];
            cursor.fired = cursor.navigator.update(held, dt);
            if !cursor.fired.is_empty() {
                self.last_used = Some(source);
            }
            // The halves repeat what the whole keyboard already says.
            if !matches!(source, Source::Keys(KeyboardSeat::Left | KeyboardSeat::Right)) {
                self.all = self.all.union(cursor.fired);
            }
        }
    }

    fn held(&self, source: Source) -> MenuSet {
        match source {
            Source::Keys(KeyboardSeat::Alone) => MenuSet::from_keys(&self.keys),
            Source::Keys(_) if !self.split_keyboard => MenuSet::default(),
            Source::Keys(seat) => {
                let bindings = Bindings::keyboard(seat);
                MenuSet::from_player(&bindings, &PadState::default(), &self.keys)
            }
            Source::Pad(id) => self.pad(id).map_or_else(MenuSet::default, |p| MenuSet::from_pad(&p.state, p.style)),
        }
    }

    /// Gives the keyboard to one or two players.
    pub fn split_keyboard(&mut self, split: bool) {
        if self.split_keyboard == split {
            return;
        }
        self.split_keyboard = split;
        // The key that did it is still down, and now belongs to another cursor: it must not act twice.
        for i in 0..self.cursors.len() {
            if matches!(self.cursors[i].source, Source::Keys(KeyboardSeat::Left | KeyboardSeat::Right)) {
                self.cursors[i].navigator = Navigator::holding(self.held(self.cursors[i].source));
            }
        }
    }

    /// Menu presses of any device.
    pub fn menu(&self) -> MenuSet {
        self.all
    }

    /// Every device that can hold a cursor, with what it just pressed.
    pub fn sources(&self) -> impl Iterator<Item = (Source, MenuSet)> + '_ {
        self.cursors.iter().map(|c| (c.source, c.fired))
    }

    /// Which device the on-screen prompts should describe. The whole keyboard for both halves: most pages know only
    /// that one.
    pub fn last_used(&self) -> Source {
        match self.last_pressed() {
            Source::Pad(id) => Source::Pad(id),
            Source::Keys(_) => Source::Keys(KeyboardSeat::Alone),
        }
    }

    /// The same for a page where each half has its own cursor.
    pub fn last_pressed(&self) -> Source {
        self.last_used.unwrap_or(Source::Keys(KeyboardSeat::Alone))
    }

    /// What the player does on this tick of the match.
    pub fn read(&mut self, source: Source, profile: &Profile) -> sim::Input {
        let input = self.raw(source, profile);
        let cursor = self.cursors.iter_mut().find(|c| c.source == source);
        cursor.map_or(input, |c| c.leftover.hide(input))
    }

    /// Call when a match takes over from a menu, with the last input it got from this player.
    pub fn leave_menu(&mut self, source: Source, profile: &Profile, before: sim::Input) {
        let leftover = Leftover::new(self.raw(source, profile), before);
        if let Some(cursor) = self.cursors.iter_mut().find(|c| c.source == source) {
            cursor.leftover = leftover;
        }
    }

    fn raw(&self, source: Source, profile: &Profile) -> sim::Input {
        match source {
            Source::Keys(seat) => profile.keys(seat).read(&PadState::default(), &self.keys),
            Source::Pad(id) => match self.pad(id) {
                Some(pad) => profile.pad(pad.style).read(&pad.state, &KeyState::default()),
                None => sim::Input::default(),
            },
        }
    }

    /// Options of the simulation that come with the bindings: tap jump, C-stick.
    pub fn controls(&self, source: Source, profile: &Profile) -> sim::input::Controls {
        match source {
            Source::Keys(seat) => profile.keys(seat).controls,
            Source::Pad(id) => profile.pad(self.pad(id).map_or_else(PadStyle::default, |p| p.style)).controls,
        }
    }

    pub fn rumble(&mut self, source: Source, strength: f32, milliseconds: u32) {
        let Source::Pad(id) = source else { return };
        if let Some(handle) = self.pad_mut(id).and_then(|p| p.handle.as_mut()) {
            let motor = (strength.clamp(0.0, 1.0) * f32::from(u16::MAX)) as u16;
            // Many controllers have no motor: nothing to do about it.
            let _ = handle.set_rumble(motor, motor, milliseconds);
        }
    }
}

/// Name of the button of this device that does this in menus, for the prompts at the bottom of the screen.
pub fn prompt(devices: &Devices, source: Source, menu: Menu) -> &'static str {
    match source {
        Source::Pad(id) => {
            let style = devices.pad(id).map_or(PadStyle::Xbox, |p| p.style);
            let swapped = style == PadStyle::Switch;
            let button = match menu {
                Menu::Confirm => {
                    if swapped {
                        PadButton::East
                    } else {
                        PadButton::South
                    }
                }
                Menu::Cancel => {
                    if swapped {
                        PadButton::South
                    } else {
                        PadButton::East
                    }
                }
                Menu::Previous => PadButton::LeftShoulder,
                Menu::Next => PadButton::RightShoulder,
                Menu::Start | Menu::Pause => PadButton::Start,
                _ => return "Stick",
            };
            button.label(style)
        }
        Source::Keys(seat @ (KeyboardSeat::Left | KeyboardSeat::Right)) => match (menu, seat, devices.layout) {
            (Menu::Up | Menu::Down | Menu::Left | Menu::Right, KeyboardSeat::Left, Layout::Qwerty) => "WASD",
            (Menu::Up | Menu::Down | Menu::Left | Menu::Right, KeyboardSeat::Left, Layout::Azerty) => "ZQSD",
            (Menu::Up | Menu::Down | Menu::Left | Menu::Right, ..) => "Arrows",
            _ => {
                let bindings = Bindings::keyboard(seat);
                let key = bindings.keys.get(&menu.action()).and_then(|keys| keys.first());
                key.map_or("-", |key| key.label(devices.layout))
            }
        },
        Source::Keys(KeyboardSeat::Alone) => match menu {
            Menu::Confirm | Menu::Start => "Enter",
            Menu::Cancel | Menu::Pause => "Esc",
            Menu::Previous => Key::Q.label(devices.layout),
            Menu::Next => Key::E.label(devices.layout),
            _ => "Arrows",
        },
    }
}

fn style(kind: GamepadType) -> PadStyle {
    match kind {
        GamepadType::PS3 | GamepadType::PS4 | GamepadType::PS5 => PadStyle::PlayStation,
        GamepadType::NintendoSwitchPro
        | GamepadType::NintendoSwitchJoyconLeft
        | GamepadType::NintendoSwitchJoyconRight
        | GamepadType::NintendoSwitchJoyconPair => PadStyle::Switch,
        _ => PadStyle::Xbox,
    }
}

fn pad_axis(axis: Axis) -> PadAxis {
    match axis {
        Axis::LeftX => PadAxis::LeftX,
        Axis::LeftY => PadAxis::LeftY,
        Axis::RightX => PadAxis::RightX,
        Axis::RightY => PadAxis::RightY,
        Axis::TriggerLeft => PadAxis::LeftTrigger,
        Axis::TriggerRight => PadAxis::RightTrigger,
    }
}

fn pad_button(button: Button) -> Option<PadButton> {
    Some(match button {
        Button::South => PadButton::South,
        Button::East => PadButton::East,
        Button::West => PadButton::West,
        Button::North => PadButton::North,
        Button::Back => PadButton::Back,
        Button::Start => PadButton::Start,
        Button::LeftStick => PadButton::LeftStick,
        Button::RightStick => PadButton::RightStick,
        Button::LeftShoulder => PadButton::LeftShoulder,
        Button::RightShoulder => PadButton::RightShoulder,
        Button::DPadUp => PadButton::DpadUp,
        Button::DPadDown => PadButton::DpadDown,
        Button::DPadLeft => PadButton::DpadLeft,
        Button::DPadRight => PadButton::DpadRight,
        Button::Misc1 => PadButton::Misc,
        Button::LeftPaddle1 => PadButton::LeftPaddle1,
        Button::LeftPaddle2 => PadButton::LeftPaddle2,
        Button::RightPaddle1 => PadButton::RightPaddle1,
        Button::RightPaddle2 => PadButton::RightPaddle2,
        Button::Touchpad => PadButton::Touchpad,
        // Reserved by the system, or not found on known controllers.
        Button::Guide | Button::Misc2 | Button::Misc3 | Button::Misc4 | Button::Misc5 | Button::Misc6 => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn pressed(devices: &Devices, source: Source) -> MenuSet {
        devices.sources().find(|(s, _)| *s == source).map_or_else(MenuSet::default, |(_, menu)| menu)
    }

    fn devices() -> (Devices, [Profile; 4]) {
        let mut d = Devices::new(Layout::Qwerty);
        d.plug(7, "Pad".to_string(), PadStyle::Xbox, None);
        (d, Default::default())
    }

    #[test]
    fn a_pad_press_reaches_its_own_cursor_and_the_shared_one() {
        let (mut d, _) = devices();
        d.pad_mut(7).unwrap().state.set_button(PadButton::South, true);
        d.tick(DT);
        assert!(d.menu().has(Menu::Confirm));
        assert!(pressed(&d, Source::Pad(7)).has(Menu::Confirm));
        assert!(pressed(&d, Source::Keys(KeyboardSeat::Alone)).is_empty());
        assert_eq!(d.last_used(), Source::Pad(7));
        d.tick(DT);
        assert!(d.menu().is_empty());
    }

    #[test]
    fn half_keyboards_only_speak_once_the_keyboard_is_split() {
        let (mut d, _) = devices();
        d.keys.set(Key::K, true);
        d.tick(DT);
        assert!(pressed(&d, Source::Keys(KeyboardSeat::Right)).is_empty());
        d.keys.set(Key::K, false);
        d.split_keyboard(true);
        d.tick(DT);
        d.keys.set(Key::K, true);
        d.tick(DT);
        assert!(pressed(&d, Source::Keys(KeyboardSeat::Right)).has(Menu::Confirm));
    }

    /// Presses the key named by each prompt of a half, and checks that it does what the prompt says.
    #[test]
    fn the_prompts_of_a_half_keyboard_name_keys_that_work() {
        for layout in [Layout::Qwerty, Layout::Azerty] {
            let mut d = Devices::new(layout);
            d.split_keyboard(true);
            for seat in [KeyboardSeat::Left, KeyboardSeat::Right] {
                let source = Source::Keys(seat);
                for menu in [Menu::Confirm, Menu::Cancel, Menu::Next, Menu::Previous] {
                    let label = prompt(&d, source, menu);
                    let key = *Key::ALL.iter().find(|k| k.label(layout) == label).unwrap();
                    d.keys.set(key, true);
                    d.tick(DT);
                    assert!(pressed(&d, source).has(menu), "{label}");
                    assert_eq!(d.last_pressed(), source);
                    d.keys.set(key, false);
                    d.tick(DT);
                }
            }
        }
        assert_eq!(prompt(&Devices::new(Layout::Azerty), Source::Keys(KeyboardSeat::Left), Menu::Up), "ZQSD");
    }

    #[test]
    fn unplugging_forgets_the_pad_and_what_it_held() {
        let (mut d, profiles) = devices();
        d.pad_mut(7).unwrap().state.set_button(PadButton::South, true);
        d.tick(DT);
        d.unplug(7);
        d.tick(DT);
        assert!(!d.is_connected(Source::Pad(7)));
        assert_eq!(d.read(Source::Pad(7), &profiles[0]), sim::Input::default());
        assert_eq!(d.last_used(), Source::Keys(KeyboardSeat::Alone));
    }

    #[test]
    fn what_closed_a_menu_waits_for_a_new_press() {
        use sim::input::button;
        let (mut d, profiles) = devices();
        let profile = &profiles[0];
        let source = Source::Pad(7);
        let pad = |d: &mut Devices, button, down| d.pad_mut(7).unwrap().state.set_button(button, down);
        // Shield was held since before the menu. Attack, the C-stick and the stick were not.
        pad(&mut d, PadButton::LeftTrigger, true);
        d.tick(DT);
        let before = d.read(source, profile);
        assert_eq!(before.buttons, button::SHIELD);
        pad(&mut d, PadButton::South, true);
        d.pad_mut(7).unwrap().state.set_axis(PadAxis::RightX, i16::MAX);
        d.pad_mut(7).unwrap().state.set_axis(PadAxis::LeftX, i16::MAX);
        d.tick(DT);
        d.leave_menu(source, profile, before);
        for tick in 0..20 {
            d.tick(DT);
            let input = d.read(source, profile);
            assert_eq!((input.buttons, input.cstick), (button::SHIELD, [0, 0]));
            assert_eq!(input.stick[0] == 120, tick >= SETTLE, "{tick}");
            assert!(input.stick[0] > 0);
        }
        pad(&mut d, PadButton::South, false);
        d.pad_mut(7).unwrap().state.set_axis(PadAxis::RightX, 0);
        d.tick(DT);
        assert_eq!(d.read(source, profile).buttons, button::SHIELD);
        pad(&mut d, PadButton::South, true);
        d.pad_mut(7).unwrap().state.set_axis(PadAxis::RightX, i16::MAX);
        d.tick(DT);
        let input = d.read(source, profile);
        assert_eq!((input.buttons, input.cstick), (button::SHIELD | button::ATTACK, [120, 0]));
    }

    #[test]
    fn losing_focus_releases_everything() {
        let (mut d, profiles) = devices();
        d.keys.set(Key::D, true);
        d.pad_mut(7).unwrap().state.set_axis(PadAxis::LeftX, i16::MAX);
        d.tick(DT);
        assert_ne!(d.read(Source::Pad(7), &profiles[0]), sim::Input::default());
        d.release_all();
        d.tick(DT);
        for source in [Source::Pad(7), Source::Keys(KeyboardSeat::Alone)] {
            assert_eq!(d.read(source, &profiles[0]), sim::Input::default());
        }
    }
}
