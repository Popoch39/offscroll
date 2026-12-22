//! The screens of the game. Each one updates once per frame, then draws itself.

mod controls;
mod menus;
mod online;
mod options;
mod play;
mod results;
mod select;

pub use controls::ControlsPage;
pub use menus::{MainMenu, RulesPage, Stages, Title};
pub use online::Online;
pub use options::OptionsPage;
#[cfg(test)]
pub use play::SHORTCUTS;
pub use play::{Play, Versus};
pub use results::{Outcome, Replays, Results, load as load_replay};
pub use select::Select;

use crate::app::{Canvas, Go, Shared, Time};
use crate::ui::{self, ACCENT, Ui};
use audio::Sound;
use draw::DrawList;
use input::{Menu, MenuSet};

pub trait Page {
    /// Name of the capture scene.
    fn name(&self) -> &'static str;

    /// True when the page advances the devices itself, once per simulation tick.
    fn reads_ticks(&self) -> bool {
        false
    }

    /// True while the player types with a real keyboard.
    fn wants_text(&self) -> bool {
        false
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go;

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas);

    fn focus_lost(&mut self) {}

    /// What the page tells the player at the bottom.
    #[cfg(test)]
    fn message(&self) -> Option<&str> {
        None
    }

    /// The match on this page.
    #[cfg(test)]
    fn play(&self) -> Option<&Play> {
        None
    }

    /// Players in an online lobby, and how many of them are ready.
    #[cfg(test)]
    fn seats(&self) -> (usize, usize) {
        (0, 0)
    }
}

/// Starts a sheet in the colours of the interface.
fn sheet<'a>(shared: &'a Shared, list: &'a mut DrawList, canvas: &Canvas) -> Ui<'a> {
    list.begin(ui::view(canvas.size, canvas.clock));
    if let Some(palette) = shared.content.fighters.first().and_then(|f| f.palettes.first()) {
        list.pigments[usize::from(ACCENT)] = palette.pigment;
    }
    Ui::new(list, &shared.content.atlas, &shared.scenery, canvas.age)
}

/// The interface on top of a frame drawn by a match.
fn overlay_sheet<'a>(shared: &'a Shared, list: &'a mut DrawList, canvas: &Canvas) -> Ui<'a> {
    ui::overlay(list);
    Ui::new(list, &shared.content.atlas, &shared.scenery, canvas.age)
}

fn fighter_name(content: &content::Content, fighter: u8) -> &str {
    &content.game.fighters[usize::from(fighter)].name
}

/// The sound of a press in a list.
fn click(shared: &mut Shared, menu: MenuSet, moved: bool) {
    let sound = if menu.has(Menu::Confirm) || menu.has(Menu::Start) {
        Sound::MenuConfirm
    } else if menu.has(Menu::Cancel) {
        Sound::MenuBack
    } else if moved {
        Sound::MenuMove
    } else {
        return;
    };
    shared.sound.play(sound);
}

/// -1, 0 or 1.
fn sideways(menu: MenuSet) -> i32 {
    i32::from(menu.has(Menu::Right)) - i32::from(menu.has(Menu::Left))
}
