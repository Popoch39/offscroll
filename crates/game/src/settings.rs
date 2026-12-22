//! What the player chose, kept in one RON file. A missing or broken file never stops the game.

use crate::paths;
use input::{Bindings, KeyboardSeat, PadStyle};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const PLAYERS: usize = sim::MAX_FIGHTERS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VSync {
    /// Newest picture at each refresh, never blocks: low latency without tearing.
    #[default]
    Mailbox,
    /// One picture per refresh, saves power.
    Fifo,
    /// No wait at all. Can tear.
    Off,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Video {
    pub fullscreen: bool,
    pub vsync: VSync,
    /// Frames per second, 0 for no limit.
    pub frame_limit: u32,
    pub show_fps: bool,
    pub screen_shake: bool,
    /// The picture turns negative for an instant on a hit that will KO.
    pub ko_flash: bool,
    pub rumble: bool,
}

impl Default for Video {
    fn default() -> Self {
        Video {
            fullscreen: true,
            vsync: VSync::Mailbox,
            frame_limit: 0,
            show_fps: false,
            screen_shake: true,
            ko_flash: true,
            rumble: true,
        }
    }
}

/// Percent, so the file and the sliders agree exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    pub master: u8,
    pub effects: u8,
    pub music: u8,
    pub interface: u8,
}

impl Default for Sound {
    fn default() -> Self {
        Sound { master: 80, effects: 100, music: 70, interface: 80 }
    }
}

impl From<Sound> for audio::Volumes {
    fn from(s: Sound) -> Self {
        let part = |percent: u8| f32::from(percent.min(100)) / 100.0;
        audio::Volumes {
            master: part(s.master),
            effects: part(s.effects),
            music: part(s.music),
            interface: part(s.interface),
        }
    }
}

/// How one player's devices are bound. `None` means the default for the device, which depends on its brand.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub pad: Option<Bindings>,
    pub keys_alone: Option<Bindings>,
    pub keys_left: Option<Bindings>,
    pub keys_right: Option<Bindings>,
}

impl Profile {
    pub fn pad(&self, style: PadStyle) -> std::borrow::Cow<'_, Bindings> {
        match &self.pad {
            Some(b) => std::borrow::Cow::Borrowed(b),
            None => std::borrow::Cow::Owned(Bindings::pad(style)),
        }
    }

    pub fn keys_slot(&mut self, seat: KeyboardSeat) -> &mut Option<Bindings> {
        match seat {
            KeyboardSeat::Alone => &mut self.keys_alone,
            KeyboardSeat::Left => &mut self.keys_left,
            KeyboardSeat::Right => &mut self.keys_right,
        }
    }

    pub fn keys(&self, seat: KeyboardSeat) -> std::borrow::Cow<'_, Bindings> {
        let own = match seat {
            KeyboardSeat::Alone => &self.keys_alone,
            KeyboardSeat::Left => &self.keys_left,
            KeyboardSeat::Right => &self.keys_right,
        };
        match own {
            Some(b) => std::borrow::Cow::Borrowed(b),
            None => std::borrow::Cow::Owned(Bindings::keyboard(seat)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleChoice {
    pub stocks: u8,
    /// Minutes, 0 for no limit.
    pub minutes: u8,
    pub final_smash: bool,
    /// Percent.
    pub launch_rate: u16,
}

impl Default for RuleChoice {
    fn default() -> Self {
        RuleChoice { stocks: 3, minutes: 7, final_smash: false, launch_rate: 100 }
    }
}

impl RuleChoice {
    pub fn rules(&self) -> sim::Rules {
        sim::Rules {
            stocks: self.stocks,
            time: u16::from(self.minutes) * 60,
            launch_rate: f32::from(self.launch_rate) / 100.0,
            final_smash: self.final_smash,
            ..sim::Rules::default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub video: Video,
    pub sound: Sound,
    pub rules: RuleChoice,
    pub profiles: [Profile; PLAYERS],
    /// Last address joined online.
    pub address: String,
}

pub const FRAME_LIMITS: [u32; 9] = [0, 60, 90, 120, 144, 165, 180, 240, 360];
pub const LAUNCH_RATES: std::ops::RangeInclusive<u16> = 50..=200;
pub const MAX_STOCKS: u8 = 9;
pub const MAX_MINUTES: u8 = 20;

impl Settings {
    /// Brings values edited by hand back into range, and completes bindings a match could not be played with.
    fn repaired(mut self) -> Settings {
        let limit = &mut self.video.frame_limit;
        if *limit != 0 {
            *limit = (*limit).clamp(30, 1000);
        }
        let s = &mut self.sound;
        for volume in [&mut s.master, &mut s.effects, &mut s.music, &mut s.interface] {
            *volume = (*volume).min(100);
        }
        let r = &mut self.rules;
        r.stocks = r.stocks.clamp(1, MAX_STOCKS);
        r.minutes = r.minutes.min(MAX_MINUTES);
        r.launch_rate = r.launch_rate.clamp(*LAUNCH_RATES.start(), *LAUNCH_RATES.end());
        for p in &mut self.profiles {
            let keyboard = Bindings::keyboard;
            for (bindings, default) in [
                (&mut p.pad, Bindings::pad(PadStyle::default())),
                (&mut p.keys_alone, keyboard(KeyboardSeat::Alone)),
                (&mut p.keys_left, keyboard(KeyboardSeat::Left)),
                (&mut p.keys_right, keyboard(KeyboardSeat::Right)),
            ] {
                *bindings = bindings.take().map(|b| b.repaired(&default)).filter(|b| b.validate().is_ok());
            }
        }
        self
    }
}

/// The settings and where they are saved.
#[derive(Clone, Debug)]
pub struct Store {
    pub settings: Settings,
    saved: Settings,
    path: Option<PathBuf>,
}

impl Store {
    /// Reads the user's file.
    pub fn open() -> Store {
        match paths::config_dir() {
            Some(dir) => Store::load(dir.join("settings.ron")),
            None => Store::in_memory(),
        }
    }

    /// Never writes: for captures, benchmarks and tests.
    pub fn in_memory() -> Store {
        Store { settings: Settings::default(), saved: Settings::default(), path: None }
    }

    pub fn load(path: PathBuf) -> Store {
        let settings = match fs::read_to_string(&path) {
            Ok(text) => match ron::from_str::<Settings>(&text) {
                Ok(settings) => settings.repaired(),
                Err(e) => {
                    eprintln!("{}: {e}. Starting with the default settings.", path.display());
                    keep_broken(&path);
                    Settings::default()
                }
            },
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    eprintln!("{}: {e}. Starting with the default settings.", path.display());
                    keep_broken(&path);
                }
                Settings::default()
            }
        };
        Store { saved: settings.clone(), settings, path: Some(path) }
    }

    /// Writes the file if something changed.
    pub fn save(&mut self) -> io::Result<()> {
        let Some(path) = &self.path else { return Ok(()) };
        if self.settings == self.saved {
            return Ok(());
        }
        let style = ron::ser::PrettyConfig::new().compact_arrays(true);
        let text = ron::ser::to_string_pretty(&self.settings, style).map_err(io::Error::other)?;
        paths::write_atomic(path, text.as_bytes())?;
        self.saved = self.settings.clone();
        Ok(())
    }
}

/// Moves the unreadable file aside, so the next save does not destroy what the player had written.
fn keep_broken(path: &Path) {
    if let Err(e) = fs::rename(path, path.with_extension("ron.broken")) {
        eprintln!("{}: could not be set aside: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::{Action, PadButton};

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let dir = std::env::temp_dir().join(format!("platform-fighter-{name}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Folder(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.ron")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn saves_and_reads_back() {
        let folder = Folder::new("round-trip");
        let mut store = Store::load(folder.file());
        assert_eq!(store.settings, Settings::default());
        store.settings.video.vsync = VSync::Off;
        store.settings.sound.music = 5;
        let mut mine = Bindings::pad(PadStyle::Xbox);
        mine.bind_button(Action::Jump, PadButton::RightShoulder);
        store.settings.profiles[2].pad = Some(mine);
        store.save().unwrap();
        assert_eq!(Store::load(folder.file()).settings, store.settings);
    }

    #[test]
    fn a_broken_file_gives_defaults_and_is_kept() {
        let folder = Folder::new("broken");
        for text in ["", "(video: (fullscreen: maybe))", "\u{0}\u{1}garbage", "(sound: (music: 300))"] {
            fs::write(folder.file(), text).unwrap();
            let mut store = Store::load(folder.file());
            assert_eq!(store.settings, Settings::default(), "{text:?}");
            assert_eq!(fs::read_to_string(folder.0.join("settings.ron.broken")).unwrap(), text);
            store.settings.address = "x".to_string();
            store.save().unwrap();
        }
        fs::remove_file(folder.file()).unwrap();
        fs::write(folder.file(), [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(Store::load(folder.file()).settings, Settings::default());
    }

    #[test]
    fn missing_fields_and_wild_values_are_repaired() {
        let folder = Folder::new("partial");
        fs::write(folder.file(), "(video: (frame_limit: 3), rules: (stocks: 0, launch_rate: 9000), future: 4)")
            .unwrap();
        let s = Store::load(folder.file()).settings;
        assert_eq!((s.video.frame_limit, s.rules.stocks, s.rules.launch_rate), (30, 1, 200));
        assert_eq!(s.video.vsync, VSync::Mailbox);
    }

    #[test]
    fn unplayable_bindings_lose_nothing_else() {
        let mut settings = Settings::default();
        let mut mine = Bindings::pad(PadStyle::Xbox);
        mine.bind_button(Action::Grab, PadButton::North);
        mine.controls.tap_jump = false;
        let mut broken = mine.clone();
        broken.pad.remove(&Action::Attack);
        settings.profiles[0].pad = Some(broken);
        assert_eq!(settings.repaired().profiles[0].pad, Some(mine));
    }

    #[test]
    fn an_unwritable_folder_is_an_error_not_a_crash() {
        let folder = Folder::new("unwritable");
        let blocked = folder.0.join("file");
        fs::write(&blocked, "").unwrap();
        let mut store = Store::load(blocked.join("settings.ron"));
        store.settings.sound.master = 1;
        assert!(store.save().is_err());
    }
}
