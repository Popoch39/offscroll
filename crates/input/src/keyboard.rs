//! Physical keys.

use serde::{Deserialize, Serialize};

/// Letters printed on the keys. Bindings use positions, so the layout only changes the names on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    #[default]
    Qwerty,
    Azerty,
}

macro_rules! keys {
    ($($name:ident = $code:literal, $label:literal;)*) => {
        /// A key by position, named after a US keyboard: `W` is the key right of Tab's neighbour, printed Z on AZERTY.
        /// The value is the USB usage code, which is also the scancode SDL reports.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Key { $($name = $code,)* }

        impl Key {
            pub const ALL: &'static [Key] = &[$(Key::$name,)*];

            pub fn from_scancode(code: u32) -> Option<Key> {
                match code {
                    $($code => Some(Key::$name),)*
                    _ => None,
                }
            }

            fn qwerty(self) -> &'static str {
                match self { $(Key::$name => $label,)* }
            }
        }
    };
}

keys! {
    A = 4, "A";
    B = 5, "B";
    C = 6, "C";
    D = 7, "D";
    E = 8, "E";
    F = 9, "F";
    G = 10, "G";
    H = 11, "H";
    I = 12, "I";
    J = 13, "J";
    K = 14, "K";
    L = 15, "L";
    M = 16, "M";
    N = 17, "N";
    O = 18, "O";
    P = 19, "P";
    Q = 20, "Q";
    R = 21, "R";
    S = 22, "S";
    T = 23, "T";
    U = 24, "U";
    V = 25, "V";
    W = 26, "W";
    X = 27, "X";
    Y = 28, "Y";
    Z = 29, "Z";
    Digit1 = 30, "1";
    Digit2 = 31, "2";
    Digit3 = 32, "3";
    Digit4 = 33, "4";
    Digit5 = 34, "5";
    Digit6 = 35, "6";
    Digit7 = 36, "7";
    Digit8 = 37, "8";
    Digit9 = 38, "9";
    Digit0 = 39, "0";
    Enter = 40, "Enter";
    Escape = 41, "Escape";
    Backspace = 42, "Backspace";
    Tab = 43, "Tab";
    Space = 44, "Space";
    Minus = 45, "-";
    Equals = 46, "=";
    LeftBracket = 47, "[";
    RightBracket = 48, "]";
    Backslash = 49, "\\";
    Semicolon = 51, ";";
    Apostrophe = 52, "'";
    Grave = 53, "`";
    Comma = 54, ",";
    Period = 55, ".";
    Slash = 56, "/";
    CapsLock = 57, "Caps lock";
    F1 = 58, "F1";
    F2 = 59, "F2";
    F3 = 60, "F3";
    F4 = 61, "F4";
    F5 = 62, "F5";
    F6 = 63, "F6";
    F7 = 64, "F7";
    F8 = 65, "F8";
    F9 = 66, "F9";
    F10 = 67, "F10";
    F11 = 68, "F11";
    F12 = 69, "F12";
    Insert = 73, "Insert";
    Home = 74, "Home";
    PageUp = 75, "Page up";
    Delete = 76, "Delete";
    End = 77, "End";
    PageDown = 78, "Page down";
    Right = 79, "Right";
    Left = 80, "Left";
    Down = 81, "Down";
    Up = 82, "Up";
    NumpadDivide = 84, "Num /";
    NumpadMultiply = 85, "Num *";
    NumpadMinus = 86, "Num -";
    NumpadPlus = 87, "Num +";
    NumpadEnter = 88, "Num enter";
    Numpad1 = 89, "Num 1";
    Numpad2 = 90, "Num 2";
    Numpad3 = 91, "Num 3";
    Numpad4 = 92, "Num 4";
    Numpad5 = 93, "Num 5";
    Numpad6 = 94, "Num 6";
    Numpad7 = 95, "Num 7";
    Numpad8 = 96, "Num 8";
    Numpad9 = 97, "Num 9";
    Numpad0 = 98, "Num 0";
    NumpadPeriod = 99, "Num .";
    IsoBackslash = 100, "<";
    LeftCtrl = 224, "Left ctrl";
    LeftShift = 225, "Left shift";
    LeftAlt = 226, "Left alt";
    RightCtrl = 228, "Right ctrl";
    RightShift = 229, "Right shift";
    RightAlt = 230, "Right alt";
}

impl Key {
    /// One more than the largest usage code.
    pub(crate) const CODES: usize = Key::RightAlt as usize + 1;

    /// The name printed on the key.
    pub fn label(self, layout: Layout) -> &'static str {
        if layout == Layout::Qwerty {
            return self.qwerty();
        }
        match self {
            Key::Q => "A",
            Key::W => "Z",
            Key::A => "Q",
            Key::Z => "W",
            Key::Semicolon => "M",
            Key::M => ",",
            Key::Comma => ";",
            Key::Period => ":",
            Key::Slash => "!",
            Key::Minus => ")",
            Key::LeftBracket => "^",
            Key::RightBracket => "$",
            Key::Apostrophe => "Ù",
            Key::Backslash => "*",
            Key::Grave => "²",
            _ => self.qwerty(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scancodes_match_the_keys() {
        for key in Key::ALL {
            assert_eq!(Key::from_scancode(*key as u32), Some(*key));
            assert!((*key as usize) < Key::CODES);
        }
        assert_eq!(Key::from_scancode(0), None);
        assert_eq!(Key::from_scancode(260), None);
    }

    #[test]
    fn labels_are_unique_on_each_layout() {
        for layout in [Layout::Qwerty, Layout::Azerty] {
            let mut labels: Vec<_> = Key::ALL.iter().map(|k| k.label(layout)).collect();
            labels.sort_unstable();
            labels.dedup();
            assert_eq!(labels.len(), Key::ALL.len());
        }
    }
}
