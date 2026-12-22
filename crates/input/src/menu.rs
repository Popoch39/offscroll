//! Menu navigation. The controls are fixed, so no remapping can lock a player out of the menus.

use crate::bindings::{Action, Bindings};
use crate::device::{KeyState, PadButton, PadState, PadStyle};
use crate::keyboard::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Menu {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
    Previous,
    Next,
    /// Start on a controller, Enter on a keyboard.
    Start,
    /// Start on a controller, Escape on a keyboard.
    Pause,
}

impl Menu {
    /// The action that does this for a player who moves a cursor with their own keys.
    pub fn action(self) -> Action {
        match self {
            Menu::Up => Action::Up,
            Menu::Down => Action::Down,
            Menu::Left => Action::Left,
            Menu::Right => Action::Right,
            Menu::Confirm | Menu::Start => Action::Attack,
            Menu::Cancel | Menu::Pause => Action::Special,
            Menu::Previous => Action::Grab,
            Menu::Next => Action::Shield,
        }
    }
}

const DIRECTIONS: [Menu; 4] = [Menu::Up, Menu::Down, Menu::Left, Menu::Right];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuSet(u16);

impl MenuSet {
    pub fn has(self, item: Menu) -> bool {
        self.0 & (1 << item as u8) != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn add(&mut self, item: Menu, on: bool) {
        self.0 |= u16::from(on) << item as u8;
    }

    pub fn union(self, other: MenuSet) -> MenuSet {
        MenuSet(self.0 | other.0)
    }

    pub fn from_pad(pad: &PadState, style: PadStyle) -> MenuSet {
        use PadButton::*;
        let (confirm, cancel) = if style == PadStyle::Switch { (East, South) } else { (South, East) };
        let mut set = MenuSet::from_stick(pad.left());
        for (item, button) in [
            (Menu::Up, DpadUp),
            (Menu::Down, DpadDown),
            (Menu::Left, DpadLeft),
            (Menu::Right, DpadRight),
            (Menu::Confirm, confirm),
            (Menu::Cancel, cancel),
            (Menu::Previous, LeftShoulder),
            (Menu::Next, RightShoulder),
            (Menu::Start, Start),
            (Menu::Pause, Start),
        ] {
            set.add(item, pad.holds(button));
        }
        set
    }

    pub fn from_keys(keys: &KeyState) -> MenuSet {
        let mut set = MenuSet::default();
        for (item, held) in [
            (Menu::Up, [Key::Up, Key::W]),
            (Menu::Down, [Key::Down, Key::S]),
            (Menu::Left, [Key::Left, Key::A]),
            (Menu::Right, [Key::Right, Key::D]),
            (Menu::Confirm, [Key::Enter, Key::Space]),
            (Menu::Cancel, [Key::Escape, Key::Backspace]),
            (Menu::Previous, [Key::Q, Key::PageUp]),
            (Menu::Next, [Key::E, Key::PageDown]),
            (Menu::Start, [Key::Enter, Key::NumpadEnter]),
            (Menu::Pause, [Key::Escape, Key::Escape]),
        ] {
            set.add(item, held.into_iter().any(|k| keys.holds(k)));
        }
        set
    }

    /// The player's own keys, for screens where two players on one keyboard each move a cursor: directions, then
    /// attack to confirm and special to cancel.
    pub fn from_player(bindings: &Bindings, pad: &PadState, keys: &KeyState) -> MenuSet {
        let input = bindings.read(pad, keys);
        let mut set = MenuSet::from_stick(input.stick.map(|v| f32::from(v) / sim::consts::STICK_SATURATION));
        for item in [Menu::Confirm, Menu::Cancel, Menu::Previous, Menu::Next] {
            set.add(item, bindings.holds(item.action(), pad, keys));
        }
        set
    }

    /// Only the main axis counts: a diagonal must not move two ways.
    fn from_stick([x, y]: [f32; 2]) -> MenuSet {
        let mut set = MenuSet::default();
        if x.abs().max(y.abs()) >= 0.55 {
            let item = match (x.abs() > y.abs(), x > 0.0, y > 0.0) {
                (true, true, _) => Menu::Right,
                (true, false, _) => Menu::Left,
                (false, _, true) => Menu::Up,
                (false, _, false) => Menu::Down,
            };
            set.add(item, true);
        }
        set
    }
}

/// Seconds a direction is held before it repeats, then between repeats.
const REPEAT_AFTER: f32 = 0.35;
const REPEAT_EVERY: f32 = 0.08;

/// Turns what is held into single moves: one on the press, then repeats for a held direction.
/// One per cursor.
#[derive(Clone, Debug, Default)]
pub struct Navigator {
    held: MenuSet,
    /// Seconds before the next repeat.
    wait: f32,
}

impl Navigator {
    /// A navigator that ignores what is already held, so the press that opened a screen does nothing in it.
    pub fn holding(held: MenuSet) -> Navigator {
        Navigator { held, wait: REPEAT_AFTER }
    }

    /// `dt` in seconds since the last call.
    pub fn update(&mut self, held: MenuSet, dt: f32) -> MenuSet {
        let mut fired = MenuSet(held.0 & !self.held.0);
        let direction = |set: MenuSet| DIRECTIONS.into_iter().fold(0, |bits, d| bits | (set.0 & (1 << d as u8)));
        if direction(held) != direction(self.held) {
            self.wait = REPEAT_AFTER;
        } else if direction(held) != 0 {
            self.wait -= dt;
            if self.wait <= 0.0 {
                fired.0 |= direction(held);
                // Keeps the rate exact at any frame rate, but a long freeze must not send the cursor running.
                self.wait = if self.wait > -REPEAT_EVERY { self.wait + REPEAT_EVERY } else { REPEAT_EVERY };
            }
        }
        self.held = held;
        fired
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::KeyboardSeat;
    use crate::device::PadAxis;

    const FRAME: f32 = 1.0 / 144.0;

    fn set(items: &[Menu]) -> MenuSet {
        let mut set = MenuSet::default();
        for item in items {
            set.add(*item, true);
        }
        set
    }

    #[test]
    fn a_press_moves_once_then_repeats_after_a_pause() {
        let mut nav = Navigator::default();
        let down = set(&[Menu::Down]);
        let moves: Vec<usize> = (0..144).filter(|_| nav.update(down, FRAME).has(Menu::Down)).collect();
        assert_eq!(moves[0], 0);
        assert!((moves[1] as f32 * FRAME - REPEAT_AFTER).abs() < 0.02);
        assert_eq!(moves.len(), 2 + ((1.0 - REPEAT_AFTER) / REPEAT_EVERY) as usize);
    }

    #[test]
    fn a_frozen_frame_gives_one_move_only() {
        let mut nav = Navigator::default();
        let down = set(&[Menu::Down]);
        nav.update(down, FRAME);
        let moves = [5.0, FRAME, FRAME].map(|dt| nav.update(down, dt).has(Menu::Down));
        assert_eq!(moves, [true, false, false]);
    }

    #[test]
    fn confirm_never_repeats() {
        let mut nav = Navigator::default();
        let confirm = set(&[Menu::Confirm]);
        assert_eq!((0..500).filter(|_| !nav.update(confirm, FRAME).is_empty()).count(), 1);
    }

    #[test]
    fn a_new_screen_ignores_the_press_that_opened_it() {
        let confirm = set(&[Menu::Confirm]);
        let mut nav = Navigator::holding(confirm);
        assert!(nav.update(confirm, FRAME).is_empty());
        nav.update(MenuSet::default(), FRAME);
        assert!(nav.update(confirm, FRAME).has(Menu::Confirm));
    }

    #[test]
    fn a_diagonal_moves_one_way() {
        let mut pad = PadState::default();
        pad.set_axis(PadAxis::LeftX, 30000);
        pad.set_axis(PadAxis::LeftY, 28000);
        pad.tick();
        assert_eq!(MenuSet::from_pad(&pad, PadStyle::Xbox), set(&[Menu::Right]));
    }

    #[test]
    fn each_keyboard_player_moves_their_own_cursor() {
        let mut keys = KeyState::default();
        keys.set(Key::S, true);
        keys.set(Key::K, true);
        keys.tick();
        let player = |seat| MenuSet::from_player(&Bindings::keyboard(seat), &PadState::default(), &keys);
        assert_eq!(player(KeyboardSeat::Left), set(&[Menu::Down]));
        assert_eq!(player(KeyboardSeat::Right), set(&[Menu::Confirm]));
    }
}
