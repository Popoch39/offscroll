//! Video, sound, and the way to the controls.

use super::{Page, click, sheet, sideways};
use crate::app::{Canvas, Go, Shared, Time};
use crate::settings::{FRAME_LIMITS, VSync};
use crate::ui::{List, Rows};
use draw::DrawList;
use input::Menu;

const ROWS: usize = 12;
const CONTROLS: usize = 11;

#[derive(Debug)]
pub struct OptionsPage {
    list: List,
}

impl OptionsPage {
    pub fn new() -> OptionsPage {
        OptionsPage { list: List::new(ROWS) }
    }
}

fn next<T: PartialEq + Copy>(choices: &[T], now: T, by: i32) -> T {
    let at = choices.iter().position(|c| *c == now).unwrap_or(0) as i32;
    choices[(at + by).rem_euclid(choices.len() as i32) as usize]
}

fn volume(now: u8, by: i32) -> u8 {
    (i32::from(now) + by * 5).clamp(0, 100) as u8
}

impl Page for OptionsPage {
    fn name(&self) -> &'static str {
        "options"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let menu = shared.devices.menu();
        let mut moved = self.list.update(menu, time.dt);
        let mut by = sideways(menu);
        let row = self.list.cursor;
        let confirm = menu.has(Menu::Confirm) || menu.has(Menu::Start);
        if confirm && row < 7 {
            by = 1;
        }
        if by != 0 {
            let s = &mut shared.store.settings;
            match row {
                0 => s.video.fullscreen = !s.video.fullscreen,
                1 => s.video.vsync = next(&[VSync::Mailbox, VSync::Fifo, VSync::Off], s.video.vsync, by),
                2 => s.video.frame_limit = next(&FRAME_LIMITS, s.video.frame_limit, by),
                3 => s.video.show_fps = !s.video.show_fps,
                4 => s.video.screen_shake = !s.video.screen_shake,
                5 => s.video.ko_flash = !s.video.ko_flash,
                6 => s.video.rumble = !s.video.rumble,
                7 => s.sound.master = volume(s.sound.master, by),
                8 => s.sound.effects = volume(s.sound.effects, by),
                9 => s.sound.music = volume(s.sound.music, by),
                10 => s.sound.interface = volume(s.sound.interface, by),
                _ => {}
            }
            shared.video_changed |= row < 2;
            // Heard at once, saved on leaving.
            shared.sound.volumes(shared.store.settings.sound.into());
            moved = true;
        }
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            shared.save();
            return Go::Menu;
        }
        if confirm && row == CONTROLS {
            shared.save();
            return Go::Controls;
        }
        Go::Stay
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.45);
        ui.title("Options");
        let (video, sound) = (&shared.store.settings.video, &shared.store.settings.sound);
        let on = |b: bool| if b { "On" } else { "Off" }.to_string();
        let percent = |v: u8| format!("{v}%");
        let vsync = match video.vsync {
            VSync::Mailbox => "Fast (no tearing)",
            VSync::Fifo => "On",
            VSync::Off => "Off",
        };
        let limit = if video.frame_limit == 0 { "None".to_string() } else { format!("{} fps", video.frame_limit) };
        let values: [(&str, Option<String>); ROWS] = [
            ("Full screen", Some(on(video.fullscreen))),
            ("VSync", Some(vsync.to_string())),
            ("Frame limit", Some(limit)),
            ("Show frame rate", Some(on(video.show_fps))),
            ("Screen shake", Some(on(video.screen_shake))),
            ("KO flash", Some(on(video.ko_flash))),
            ("Rumble", Some(on(video.rumble))),
            ("Master volume", Some(percent(sound.master))),
            ("Effects", Some(percent(sound.effects))),
            ("Music", Some(percent(sound.music))),
            ("Interface", Some(percent(sound.interface))),
            ("Controls", None),
        ];
        let rows = Rows { left: -820.0, right: 820.0, top: -395.0, step: 84.0, size: 62.0, list: &self.list };
        for (i, (label, value)) in values.iter().enumerate() {
            ui.row(&rows, i, label, value.as_deref(), true);
        }
        ui.prompts(&shared.devices, &[(Menu::Confirm, "Change"), (Menu::Cancel, "Save and leave")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_wrap_and_volumes_stop() {
        assert_eq!(next(&FRAME_LIMITS, 0, -1), 360);
        // A limit written by hand is not in the list: the first press goes back to it.
        assert_eq!(next(&FRAME_LIMITS, 100, 1), 60);
        assert_eq!((volume(98, 1), volume(3, -1)), (100, 0));
    }
}
