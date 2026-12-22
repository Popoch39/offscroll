//! Devices, bindings and remapping, turned into simulation inputs.
//!
//! Each simulation tick, once the window events have been fed to the device states:
//! ```
//! # use input::{Bindings, KeyState, PadState, PadStyle};
//! # let (mut pad, mut keys, bindings) = (PadState::default(), KeyState::default(), Bindings::pad(PadStyle::Xbox));
//! pad.tick();
//! keys.tick(); // once, however many players share the keyboard
//! let input = bindings.read(&pad, &keys);
//! ```
//! Menus do the same once per frame, then go through `menu::Navigator`.

pub mod bindings;
pub mod device;
pub mod keyboard;
pub mod menu;
mod stick;

pub use bindings::{Action, Bindings, Error, KeyboardSeat, Opposite};
pub use device::{KeyState, PadAxis, PadButton, PadState, PadStyle};
pub use keyboard::{Key, Layout};
pub use menu::{Menu, MenuSet, Navigator};
pub use stick::StickSettings;
