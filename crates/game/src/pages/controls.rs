//! Remapping, one profile per player number and one set of bindings per kind of device.

use super::{Page, click, sheet, sideways};
use crate::app::{Canvas, Go, Shared, Time};
use crate::devices::Source;
use crate::settings::{PLAYERS, Profile};
use crate::ui::{List, Rows, Tint};
use audio::Sound;
use draw::{Align, DrawList};
use input::{Action, Bindings, Key, KeyboardSeat, Layout, Menu, PadButton, PadStyle};
use sim::input::CStick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Pad,
    Keys(KeyboardSeat),
}

const KINDS: [(Kind, &str); 4] = [
    (Kind::Pad, "Controller"),
    (Kind::Keys(KeyboardSeat::Alone), "Keyboard"),
    (Kind::Keys(KeyboardSeat::Left), "Left keys"),
    (Kind::Keys(KeyboardSeat::Right), "Right keys"),
];

const ACTIONS: [(Action, &str); 16] = [
    (Action::Attack, "Attack"),
    (Action::Special, "Special"),
    (Action::Jump, "Jump"),
    (Action::JumpAlt, "Second jump"),
    (Action::Shield, "Shield"),
    (Action::Grab, "Grab"),
    (Action::Taunt, "Taunt"),
    (Action::Modifier, "Walk"),
    (Action::Up, "Up"),
    (Action::Down, "Down"),
    (Action::Left, "Left"),
    (Action::Right, "Right"),
    (Action::CUp, "C-stick up"),
    (Action::CDown, "C-stick down"),
    (Action::CLeft, "C-stick left"),
    (Action::CRight, "C-stick right"),
];

/// Player and device, then the actions, then the options.
const FIRST_ACTION: usize = 2;
const TAP_JUMP: usize = FIRST_ACTION + ACTIONS.len();
const CSTICK: usize = TAP_JUMP + 1;
const SHORTCUT: usize = TAP_JUMP + 2;
const DEFAULTS: usize = TAP_JUMP + 3;
const COUNT: usize = DEFAULTS + 1;
const PER_COLUMN: usize = COUNT.div_ceil(2);
/// Size of a row.
const WIDTH: f32 = 1060.0;
const SIZE: f32 = 62.0;
/// Seconds to press the new button before the page gives up.
const PATIENCE: f32 = 5.0;

#[derive(Debug)]
pub struct ControlsPage {
    list: List,
    player: usize,
    kind: usize,
    /// Action waiting for its new button, and the time left.
    listening: Option<(Action, f32)>,
    /// Why the last change was refused.
    message: Option<String>,
}

impl ControlsPage {
    /// Opens on the device in the player's hands.
    pub fn new(shared: &Shared) -> ControlsPage {
        let kind = usize::from(matches!(shared.leader(), Source::Keys(_)));
        ControlsPage { list: List::new(COUNT), player: 0, kind, listening: None, message: None }
    }

    fn style(shared: &Shared) -> PadStyle {
        let pad = match shared.leader() {
            Source::Pad(id) => shared.devices.pad(id),
            Source::Keys(_) => shared.devices.pads.first(),
        };
        pad.map_or_else(PadStyle::default, |p| p.style)
    }

    fn bindings(&self, profile: &Profile, style: PadStyle) -> Bindings {
        match KINDS[self.kind].0 {
            Kind::Pad => profile.pad(style).into_owned(),
            Kind::Keys(seat) => profile.keys(seat).into_owned(),
        }
    }

    /// Refuses a set of bindings that could not play a match, such as one without any attack. Returns whether it was
    /// kept.
    fn try_store(&mut self, shared: &mut Shared, bindings: Bindings) -> bool {
        self.message = match bindings.validate() {
            Ok(()) => None,
            Err(input::Error::Unbound { action, .. }) => {
                let name = ACTIONS.iter().find(|(a, _)| *a == action).map_or("an action", |(_, name)| *name);
                Some(format!("Not changed: nothing would be left for {name}"))
            }
            Err(e) => Some(format!("Not changed: {e}")),
        };
        if self.message.is_none() {
            self.store(shared, Some(bindings));
        }
        self.message.is_none()
    }

    fn store(&self, shared: &mut Shared, bindings: Option<Bindings>) {
        let profile = &mut shared.store.settings.profiles[self.player];
        match KINDS[self.kind].0 {
            Kind::Pad => profile.pad = bindings,
            Kind::Keys(seat) => *profile.keys_slot(seat) = bindings,
        }
    }

    /// Waits for the new button of an action.
    fn listen(&mut self, shared: &mut Shared, action: Action, left: f32, dt: f32) {
        let escape = shared.devices.keys.just_pressed() == Some(Key::Escape);
        let mut bindings = self.bindings(&shared.store.settings.profiles[self.player], Self::style(shared));
        let bound = match KINDS[self.kind].0 {
            Kind::Pad => {
                // Start always opens the pause menu.
                let pressed = shared.devices.pads.iter().find_map(|p| p.state.just_pressed());
                pressed.filter(|b| *b != PadButton::Start).map(|b| bindings.bind_button(action, b))
            }
            Kind::Keys(_) => {
                let pressed = shared.devices.keys.just_pressed();
                pressed.filter(|k| *k != Key::Escape).map(|k| bindings.bind_key(action, k))
            }
        };
        if bound.is_some() {
            let kept = self.try_store(shared, bindings);
            shared.sound.play(if kept { Sound::MenuConfirm } else { Sound::MenuBack });
        }
        let over = bound.is_some() || escape || left <= dt;
        self.listening = if over { None } else { Some((action, left - dt)) };
    }
}

impl Page for ControlsPage {
    fn name(&self) -> &'static str {
        "controls"
    }

    #[cfg(test)]
    fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        if let Some((action, left)) = self.listening {
            self.listen(shared, action, left, time.dt);
            return Go::Stay;
        }
        let menu = shared.devices.menu();
        let mut moved = self.list.update(menu, time.dt);
        let confirm = menu.has(Menu::Confirm) || menu.has(Menu::Start);
        let by = if confirm { 1 } else { sideways(menu) };
        let row = self.list.cursor;
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            shared.save();
            return Go::Options;
        }
        if by == 0 {
            return Go::Stay;
        }
        self.message = None;
        let cycle = |now: usize, count: usize| (now as i32 + by).rem_euclid(count as i32) as usize;
        let mut bindings = self.bindings(&shared.store.settings.profiles[self.player], Self::style(shared));
        let controls = &mut bindings.controls;
        moved = !confirm;
        match row {
            0 => self.player = cycle(self.player, PLAYERS),
            1 => self.kind = cycle(self.kind, KINDS.len()),
            TAP_JUMP => controls.tap_jump = !controls.tap_jump,
            CSTICK => {
                controls.cstick = match (controls.cstick, by > 0) {
                    (CStick::Smash, true) | (CStick::Special, false) => CStick::Tilt,
                    (CStick::Tilt, true) | (CStick::Smash, false) => CStick::Special,
                    (CStick::Special, true) | (CStick::Tilt, false) => CStick::Smash,
                }
            }
            SHORTCUT => controls.smash_shortcut = !controls.smash_shortcut,
            DEFAULTS if confirm => self.store(shared, None),
            _ if confirm && row < TAP_JUMP => {
                self.listening = Some((ACTIONS[row - FIRST_ACTION].0, PATIENCE));
            }
            _ => moved = false,
        }
        if (TAP_JUMP..DEFAULTS).contains(&row) && !self.try_store(shared, bindings) {
            shared.sound.play(Sound::MenuBack);
        } else if moved {
            shared.sound.play(Sound::MenuMove);
        }
        Go::Stay
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let style = Self::style(shared);
        let bindings = self.bindings(&shared.store.settings.profiles[self.player], style);
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.3);
        ui.title("Controls");
        let on = |b: bool| if b { "On" } else { "Off" };
        for i in 0..COUNT {
            let column = i / PER_COLUMN;
            let left = -1130.0 + 1180.0 * column as f32;
            let step = 92.0;
            let top = -400.0 - step * (column * PER_COLUMN) as f32;
            let rows = Rows { left, right: left + WIDTH, top, step, size: SIZE, list: &self.list };
            let (label, value) = match i {
                0 => ("Player", Some(format!("{}", self.player + 1))),
                1 => ("Device", Some(KINDS[self.kind].1.to_string())),
                TAP_JUMP => ("Tap jump", Some(on(bindings.controls.tap_jump).to_string())),
                CSTICK => {
                    let name = match bindings.controls.cstick {
                        CStick::Smash => "Smashes",
                        CStick::Tilt => "Tilts",
                        CStick::Special => "Specials",
                    };
                    ("C-stick", Some(name.to_string()))
                }
                SHORTCUT => ("Attack + Special smash", Some(on(bindings.controls.smash_shortcut).to_string())),
                DEFAULTS => ("Back to defaults", None),
                _ => {
                    let (action, name) = ACTIONS[i - FIRST_ACTION];
                    let waiting = self.listening.is_some_and(|(a, _)| a == action);
                    let bound = names(&bindings, action, KINDS[self.kind].0, style, shared.devices.layout);
                    (name, Some(if waiting { "Press…".to_string() } else { ui.listed(&rows, name, &bound) }))
                }
            };
            ui.row(&rows, i, label, value.as_deref(), true);
        }
        if self.listening.is_some() {
            let hint = if KINDS[self.kind].0 == Kind::Pad {
                "Press the new button"
            } else {
                "Press the new key · Esc to cancel"
            };
            ui.text(hint, [1170.0, 668.0], 48.0, Align::Right, Tint::Ink);
        } else {
            if let Some(message) = &self.message {
                ui.fitted(message, [1170.0, 668.0], 48.0, 1300.0, Align::Right, Tint::Ink);
            }
            ui.prompts(&shared.devices, &[(Menu::Confirm, "Change"), (Menu::Cancel, "Save and leave")]);
        }
    }
}

/// Everything bound to an action. A stick direction without a button is the stick itself.
fn names(bindings: &Bindings, action: Action, kind: Kind, style: PadStyle, layout: Layout) -> Vec<&'static str> {
    const DPAD: [PadButton; 4] = [PadButton::DpadUp, PadButton::DpadDown, PadButton::DpadLeft, PadButton::DpadRight];
    let mut names = Vec::new();
    match kind {
        Kind::Pad => {
            let bound = bindings.pad.get(&action).map_or(&[][..], Vec::as_slice);
            let whole = DPAD.iter().all(|b| bound.contains(b));
            if whole {
                names.push("D-pad");
            }
            names.extend(bound.iter().filter(|b| !(whole && DPAD.contains(b))).map(|b| b.label(style)));
        }
        Kind::Keys(_) => names.extend(bindings.keys.get(&action).into_iter().flatten().map(|k| k.label(layout))),
    }
    if names.is_empty() {
        names.push(match action {
            Action::Up | Action::Down | Action::Left | Action::Right if kind == Kind::Pad => "Stick",
            Action::CUp | Action::CDown | Action::CLeft | Action::CRight if kind == Kind::Pad => "C-stick",
            _ => "-",
        });
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{Scenery, Ui};

    #[test]
    fn any_number_of_buttons_fits_its_row_and_can_be_read() {
        let content = content::load(&crate::paths::content_root().unwrap()).unwrap();
        let (mut list, scenery) = (DrawList::new(), Scenery::find(&content.atlas));
        let ui = Ui::new(&mut list, &content.atlas, &scenery, 1.0);
        let rows = Rows { left: 0.0, right: WIDTH, top: 0.0, step: 0.0, size: SIZE, list: &List::new(1) };
        let styles = [PadStyle::Xbox, PadStyle::PlayStation, PadStyle::Switch];
        let pads = styles.iter().map(|s| PadButton::ALL.iter().map(|b| b.label(*s)).collect::<Vec<_>>());
        let keys = [Layout::Qwerty, Layout::Azerty].map(|l| Key::ALL.iter().map(|k| k.label(l)).collect::<Vec<_>>());
        for mut all in pads.chain(keys) {
            // The worst case: the longest names first.
            all.sort_by(|a, b| ui.width(b, 1.0).total_cmp(&ui.width(a, 1.0)));
            for (_, label) in ACTIONS {
                for count in 1..=all.len() {
                    let text = ui.listed(&rows, label, &all[..count]);
                    let room = WIDTH - ui.width(label, SIZE) - ui.width(&text, SIZE * 0.6);
                    assert!(room > SIZE, "{label}: {text}");
                    assert!(text.starts_with(all[0]));
                }
            }
        }
        let bound = names(&Bindings::pad(PadStyle::Xbox), Action::Taunt, Kind::Pad, PadStyle::Xbox, Layout::Qwerty);
        assert_eq!(ui.listed(&rows, "Taunt", &bound), "D-pad");
        assert_eq!(ui.listed(&rows, "Attack", &["A", "B", "X"]), "A, B, X");
    }
}
