//! The game without its window: which page is open, what the pages share, and the wipe between two pages.

use crate::bout::Plan;
use crate::devices::{Devices, Source};
use crate::lobby::Lobby;
use crate::pages::{self, Outcome, Page};
use crate::replay::{self, Replay};
use crate::report::Ticks;
use crate::settings::Store;
use crate::setup;
use crate::ui::{self, Scenery, Tint, Ui};
use audio::{Control, Track};
use content::Content;
use draw::{Align, DrawList};
use sim::input::Controls;
use std::path::PathBuf;
use std::time::Duration;

/// Where a page wants to go next.
#[derive(Debug)]
pub enum Go {
    Stay,
    Title,
    Menu,
    /// Fighter select, for a match or for training.
    Select {
        training: bool,
    },
    /// Fighter select again, with the same players.
    Reselect,
    Stages,
    Rules,
    /// Loading card, then the match.
    Fight(Box<Plan>),
    Watch(Box<Replay>),
    /// An online match, agreed on by everyone.
    Connect(Box<net::Session>),
    Results(Box<Outcome>),
    Options,
    Controls,
    Online,
    /// A new lobby with the same people, after an online match.
    OnlineAgain,
    Replays,
    Quit,
}

/// What every page can read and change.
#[derive(Debug)]
pub struct Shared {
    pub content: Content,
    pub store: Store,
    pub devices: Devices,
    pub sound: Control,
    /// Identifies the frame data, for replays and online play.
    pub fingerprint: u64,
    pub lobby: Option<Lobby>,
    pub stage: u8,
    pub replay_dir: Option<PathBuf>,
    /// Where online matches are hosted.
    pub port: u16,
    pub scenery: Scenery,
    /// The last online lobby: whether this side hosted it, and what the player chose.
    pub last_lobby: Option<(bool, net::Player)>,
    /// Why the last online match stopped, for the online page.
    pub notice: Option<String>,
    /// Filled by benchmarks.
    pub timings: Option<Ticks>,
    /// Video settings changed: the window has to follow.
    pub video_changed: bool,
    /// Luck of the next match.
    pub seed: u64,
    /// Bad news to show on any page, and the seconds left.
    pub alert: Option<(String, f32)>,
}

impl Shared {
    pub fn next_seed(&mut self) -> u64 {
        // Any odd step visits every seed.
        self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.seed
    }

    /// The device that acts when a page is opened from a menu.
    pub fn leader(&self) -> Source {
        self.devices.last_used()
    }

    /// Simulation options of a player on this device.
    pub fn controls(&self, source: Source, profile: usize) -> Controls {
        self.devices.controls(source, &self.store.settings.profiles[profile])
    }

    /// The stage behind a choice. The one after the last means a random one.
    pub fn stage_for(&mut self, choice: u8) -> u8 {
        let count = self.content.stages.len();
        if usize::from(choice) < count {
            return choice;
        }
        // The low bits of the seed barely change from one match to the next.
        ((self.next_seed() >> 33) as usize % count.max(1)) as u8
    }

    /// A failure loses nothing: the settings stay in memory, and the next save tries again.
    pub fn save(&mut self) {
        if let Err(e) = self.store.save() {
            eprintln!("the settings could not be saved: {e}");
            self.alert = Some((format!("Settings not saved: {e}"), 6.0));
        }
        self.sound.volumes(self.store.settings.sound.into());
    }
}

/// Real time given to a page for one frame.
pub struct Time<'a> {
    pub elapsed: Duration,
    /// The same in seconds, capped so an animation never jumps after a stall.
    pub dt: f32,
    /// Seconds since the page opened.
    pub age: f32,
    /// Reads the window events that arrived since. Called right before each tick, so inputs are as fresh as possible.
    pub pump: &'a mut dyn FnMut(&mut Devices),
}

const WIPE: f32 = 0.42;

pub struct App {
    pub shared: Shared,
    page: Box<dyn Page>,
    /// Seconds since the page opened.
    age: f32,
    clock: f32,
    leaving: Option<(Go, f32)>,
    /// Wipe still uncovering the new page.
    arriving: f32,
    /// The window lost the focus during a wipe: the page to come has to know.
    unfocused: bool,
    pub quit: bool,
    /// Frames per second, shown when the player asks for it.
    pub frame_rate: f32,
}

impl std::fmt::Debug for App {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App").field("page", &self.page.name()).finish_non_exhaustive()
    }
}

impl App {
    pub fn new(content: Content, store: Store, devices: Devices, mut sound: Control, seed: u64) -> App {
        for (i, look) in content.fighters.iter().enumerate() {
            sound.cues(i, &look.cues);
        }
        sound.volumes(store.settings.sound.into());
        let shared = Shared {
            fingerprint: replay::fingerprint(&content.game),
            scenery: Scenery::find(&content.atlas),
            content,
            store,
            devices,
            sound,
            lobby: None,
            stage: 0,
            replay_dir: crate::paths::replay_dir(),
            port: net::DEFAULT_PORT,
            last_lobby: None,
            notice: None,
            timings: None,
            video_changed: false,
            seed,
            alert: None,
        };
        let page = Box::new(pages::Title::new(&shared));
        App {
            shared,
            page,
            age: 0.0,
            clock: 0.0,
            leaving: None,
            arriving: 1.0,
            unfocused: false,
            quit: false,
            frame_rate: 0.0,
        }
    }

    /// Opens a page at once, without a wipe.
    pub fn open(&mut self, go: Go) {
        let shared = &mut self.shared;
        let mut music = Some(Track::Menu);
        let page: Box<dyn Page> = match go {
            Go::Stay => return,
            Go::Quit => {
                self.quit = true;
                return;
            }
            Go::Title => Box::new(pages::Title::new(shared)),
            Go::Menu => Box::new(pages::MainMenu::new(shared)),
            Go::Select { training } => {
                shared.lobby = Some(Lobby::new(shared.leader(), setup::pigments(&shared.content), training));
                Box::new(pages::Select::new(shared))
            }
            Go::Reselect => {
                let (leader, pigments) = (shared.leader(), setup::pigments(&shared.content));
                shared.lobby.get_or_insert_with(|| Lobby::new(leader, pigments, false)).reopen();
                Box::new(pages::Select::new(shared))
            }
            Go::Stages => Box::new(pages::Stages::new(shared)),
            Go::Rules => Box::new(pages::RulesPage::new()),
            Go::Fight(plan) => {
                music = Some(Track::Battle);
                Box::new(pages::Versus::new(shared, *plan))
            }
            Go::Watch(replay) => {
                music = Some(Track::Battle);
                Box::new(pages::Play::watch(shared, *replay))
            }
            Go::Connect(session) => {
                music = Some(Track::Battle);
                Box::new(pages::Play::online(shared, *session))
            }
            Go::Results(outcome) => Box::new(pages::Results::new(shared, *outcome)),
            Go::Options => Box::new(pages::OptionsPage::new()),
            Go::Controls => Box::new(pages::ControlsPage::new(shared)),
            Go::Online => Box::new(pages::Online::new(shared)),
            Go::OnlineAgain => Box::new(pages::Online::again(shared)),
            Go::Replays => Box::new(pages::Replays::new(shared)),
        };
        self.show(page, music);
    }

    /// Leaves the page with a wipe.
    pub fn go(&mut self, go: Go) {
        self.leaving = Some((go, 0.0));
    }

    pub fn show(&mut self, page: Box<dyn Page>, music: Option<Track>) {
        // The loading card turns into the match it announces.
        if matches!(self.page.name(), "match" | "versus") {
            // The end of a match rings until here.
            self.shared.sound.silence();
        }
        self.shared.sound.music(music);
        self.shared.devices.typed.clear();
        self.page = page;
        self.age = 0.0;
    }

    pub fn wants_text(&self) -> bool {
        self.leaving.is_none() && self.page.wants_text()
    }

    pub fn update(&mut self, elapsed: Duration, pump: &mut dyn FnMut(&mut Devices)) {
        let dt = elapsed.as_secs_f32().min(0.1);
        self.age += dt;
        self.clock += dt;
        self.arriving = (self.arriving + dt / (WIPE * 0.5)).min(1.0);
        self.shared.alert =
            self.shared.alert.take().map(|(text, left)| (text, left - dt)).filter(|(_, left)| *left > 0.0);
        if let Some((_, progress)) = &mut self.leaving {
            *progress += dt / (WIPE * 0.5);
            if *progress >= 1.0
                && let Some((go, _)) = self.leaving.take()
            {
                self.open(go);
                self.arriving = 0.0;
                if std::mem::take(&mut self.unfocused) {
                    self.page.focus_lost();
                }
            }
            // Presses made during the wipe are forgotten, but not what is still held.
            self.shared.devices.tick(dt);
            return;
        }
        if !self.page.reads_ticks() {
            self.shared.devices.tick(dt);
        }
        match self.page.update(&mut self.shared, &mut Time { elapsed, dt, age: self.age, pump }) {
            Go::Stay => {}
            // A match starts from its loading card: a wipe on top would only hide it.
            go @ Go::Quit => self.open(go),
            go => self.leaving = Some((go, 0.0)),
        }
        self.shared.devices.split_keyboard(self.shared.lobby.as_ref().is_some_and(Lobby::splits_keyboard));
    }

    /// The window lost the focus: a match pauses, and nothing stays pressed.
    pub fn focus_lost(&mut self) {
        self.shared.devices.release_all();
        self.page.focus_lost();
        self.unfocused = self.leaving.is_some();
    }

    pub fn draw(&mut self, list: &mut DrawList, size: [f32; 2], dt: f32) {
        self.page.draw(&mut self.shared, list, &Canvas { size, age: self.age, clock: self.clock, dt });
        ui::overlay(list);
        let mut ui = Ui::new(list, &self.shared.content.atlas, &self.shared.scenery, self.age);
        match self.leaving {
            Some((_, p)) => wipe(&mut ui, p.min(1.0)),
            None if self.arriving < 1.0 => wipe(&mut ui, 1.0 + self.arriving),
            None => {}
        }
        if let Some((text, _)) = &self.shared.alert {
            ui.fitted(text, [1170.0, -600.0], 48.0, 1500.0, Align::Right, Tint::Ink);
        }
        if self.shared.store.settings.video.show_fps {
            let mut digits = [0; 4];
            let text = decimal(self.frame_rate, &mut digits);
            ui.text(text, [1250.0, -670.0], 44.0, Align::Right, Tint::Ink);
        }
    }
}

/// Digits without allocating: this runs during matches.
fn decimal(value: f32, digits: &mut [u8; 4]) -> &str {
    let mut left = value.clamp(0.0, 9999.0) as u16;
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + (left % 10) as u8;
        left /= 10;
        if left == 0 || start == 0 {
            break;
        }
    }
    std::str::from_utf8(&digits[start..]).unwrap_or("")
}

/// What a page needs to know to draw one frame.
#[derive(Clone, Copy, Debug)]
pub struct Canvas {
    pub size: [f32; 2],
    pub age: f32,
    pub clock: f32,
    pub dt: f32,
}

/// Loaded strokes cover the page from the left (0 to 1), then dry away to the right (1 to 2).
fn wipe(ui: &mut Ui, progress: f32) {
    const STROKES: usize = 6;
    // Wide windows show more than the sheet.
    let reach = ui.list.view().half_extent()[0] * ui.list.view().zoom + 200.0;
    let height = ui.list.view().half_extent()[1] * ui.list.view().zoom;
    let step = 2.0 * height / STROKES as f32;
    for i in 0..STROKES {
        let delay = (i * 7 % STROKES) as f32 / STROKES as f32 * 0.35;
        let y = -height + step * (i as f32 + 0.5);
        let ease = |t: f32| ui::ease_out(((t - delay) / 0.65).clamp(0.0, 1.0));
        let seed = 11.0 + i as f32;
        if progress <= 1.0 {
            let end = -reach + 2.0 * reach * ease(progress);
            ui.stroke([-reach, y], [end, y], step * 0.78, 1.0, seed, Tint::Ink, [0.0, 0.05]);
        } else {
            let start = -reach + 2.0 * reach * ease(progress - 1.0);
            ui.stroke([start, y], [reach, y], step * 0.78, 1.0, seed, Tint::Ink, [0.0, 0.0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bout::Driver;
    use crate::lobby::Seat;
    use crate::speaker;
    use input::{Key, KeyboardSeat, Layout, PadButton, PadStyle};
    use std::time::Instant;

    const FRAME: Duration = Duration::from_nanos(16_666_667);

    /// The real game with one scripted controller, and no window.
    fn app() -> App {
        let root = crate::paths::content_root().expect("data and assets folders");
        let content = content::load(&root).expect("content");
        let mut devices = Devices::new(Layout::Qwerty);
        devices.plug(1, "Pad".to_string(), PadStyle::Xbox, None);
        let mut app = App::new(content, Store::in_memory(), devices, speaker::open(None).0, 1);
        app.shared.replay_dir = None;
        app
    }

    fn frames(app: &mut App, count: usize) {
        let mut list = DrawList::new();
        for _ in 0..count {
            app.update(FRAME, &mut |_| {});
            app.draw(&mut list, [1280.0, 720.0], FRAME.as_secs_f32());
        }
    }

    fn press(app: &mut App, button: PadButton) {
        press_on(app, 1, button);
    }

    fn press_on(app: &mut App, pad: u32, button: PadButton) {
        app.shared.devices.pad_mut(pad).unwrap().state.set_button(button, true);
        frames(app, 2);
        app.shared.devices.pad_mut(pad).unwrap().state.set_button(button, false);
        // Long enough for a wipe.
        frames(app, 40);
    }

    #[test]
    fn a_controller_alone_goes_through_every_screen() {
        let mut app = app();
        assert_eq!(app.page.name(), "title");
        press(&mut app, PadButton::South);
        assert_eq!(app.page.name(), "menu");
        for (downs, name) in [(2, "online"), (3, "replays"), (4, "rules"), (5, "options")] {
            for _ in 0..downs {
                press(&mut app, PadButton::DpadDown);
            }
            press(&mut app, PadButton::South);
            assert_eq!(app.page.name(), name);
            press(&mut app, PadButton::East);
            assert_eq!(app.page.name(), "menu");
        }
        press(&mut app, PadButton::South);
        assert_eq!(app.page.name(), "select");
        press(&mut app, PadButton::South);
        press(&mut app, PadButton::Start);
        assert_eq!(app.page.name(), "stages");
        press(&mut app, PadButton::South);
        assert_eq!(app.page.name(), "versus");
        frames(&mut app, 120);
        press(&mut app, PadButton::Start);
        // Paused: down to the last line, which leaves.
        press(&mut app, PadButton::DpadUp);
        press(&mut app, PadButton::South);
        assert_eq!(app.page.name(), "menu");
        press(&mut app, PadButton::East);
        press(&mut app, PadButton::East);
        assert!(app.quit);
    }

    #[test]
    fn a_match_ends_on_the_results_and_starts_again() {
        let mut app = app();
        let mut plan = Plan::empty();
        for i in 0..2 {
            plan.setup.entrants[i] = Some(sim::Entrant { fighter: i as u8, controls: Default::default() });
            plan.drivers[i] = Some(Driver::Cpu(9));
        }
        plan.setup.rules.time = 3;
        app.open(Go::Watch(Box::new(record(&app, plan.clone()))));
        frames(&mut app, 60 * 20);
        assert_eq!(app.page.name(), "replays");
        app.open(Go::Fight(Box::new(plan)));
        let mut left = 60 * 60;
        while app.page.name() == "versus" && left > 0 {
            frames(&mut app, 1);
            left -= 1;
        }
        assert_eq!(app.page.name(), "results");
        press(&mut app, PadButton::South);
        assert_eq!(app.page.name(), "versus");
    }

    fn record(app: &App, plan: Plan) -> Replay {
        let data = &app.shared.content.game;
        let mut bout = crate::bout::Bout::new(data, plan, Some(app.shared.fingerprint));
        while bout.tick(data, |_, _| sim::Input::default()) {}
        bout.finished_replay().unwrap()
    }

    #[test]
    fn the_winner_cheers_as_the_animation_starts() {
        let mut app = app();
        let plan = crate::setup::bench_plan(&app.shared.content);
        let mut state = sim::new_match(&app.shared.content.game, &plan.setup);
        for winner in [Some(1), None] {
            let (control, mut mixer) = audio::mixer(48_000);
            app.shared.sound = control;
            state.phase = sim::state::Phase::Over;
            state.winner = winner.unwrap_or(u8::MAX);
            let outcome = Outcome { plan: plan.clone(), state, replay: None, online: false };
            let mut page = pages::Results::new(&app.shared, outcome);
            let mut update = |elapsed: Duration| {
                let dt = elapsed.as_secs_f32().min(0.1);
                page.update(&mut app.shared, &mut Time { elapsed, dt, age: 0.0, pump: &mut |_| {} });
                page.frame()
            };
            assert_eq!(update(Duration::from_millis(900)), 1.0, "a slow start shifts nothing");
            assert!((update(FRAME * 49) - 50.0).abs() < 0.01, "neither does a slow frame");
            let mut heard = [0.0; 9600];
            mixer.fill(&mut heard);
            assert_eq!(heard.iter().any(|s| s.abs() > 1e-4), winner.is_some());
        }
    }

    #[test]
    fn a_saved_replay_can_be_watched() {
        let folder = std::env::temp_dir().join(format!("platform-fighter-replays-{}", std::process::id()));
        let mut app = app();
        app.shared.replay_dir = Some(folder.clone());
        let mut plan = crate::setup::bench_plan(&app.shared.content);
        plan.setup.rules.time = 5;
        let replay = record(&app, plan.clone());
        let state = sim::new_match(&app.shared.content.game, &plan.setup);
        let outcome = Outcome { plan, state, replay: Some(replay), online: false };
        app.open(Go::Results(Box::new(outcome)));
        press(&mut app, PadButton::DpadRight);
        press(&mut app, PadButton::South);
        app.open(Go::Replays);
        press(&mut app, PadButton::South);
        assert_eq!(app.page.name(), "match");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_unplugged_controller_pauses_and_another_one_takes_over() {
        let mut app = app();
        let mut plan = Plan::empty();
        let human = Driver::Human { source: Source::Pad(1), profile: 0 };
        for (i, driver) in [human, Driver::Cpu(1)].into_iter().enumerate() {
            plan.setup.entrants[i] = Some(sim::Entrant { fighter: i as u8, controls: Default::default() });
            plan.drivers[i] = Some(driver);
        }
        let play = pages::Play::local(&app.shared, plan);
        app.show(Box::new(play), None);
        frames(&mut app, 30);
        app.shared.devices.unplug(1);
        frames(&mut app, 2);
        assert!(!app.page.reads_ticks(), "the match waits");
        app.shared.devices.plug(1, "Pad".to_string(), PadStyle::Xbox, None);
        frames(&mut app, 2);
        press(&mut app, PadButton::South);
        press(&mut app, PadButton::South);
        assert!(app.page.reads_ticks(), "the match goes on");
    }

    fn hold(app: &mut App, button: PadButton, down: bool) {
        app.shared.devices.pad_mut(1).unwrap().state.set_button(button, down);
    }

    fn press_key(app: &mut App, key: Key) {
        app.shared.devices.keys.set(key, true);
        frames(app, 2);
        app.shared.devices.keys.set(key, false);
        frames(app, 40);
    }

    fn play(app: &App) -> &pages::Play {
        app.page.play().expect("a match")
    }

    /// The scripted controller against a dummy.
    fn duel(app: &App, training: bool) -> Plan {
        let source = Source::Pad(1);
        let mut plan = Plan::empty();
        for (i, driver) in [Driver::Human { source, profile: 0 }, Driver::Dummy].into_iter().enumerate() {
            plan.setup.entrants[i] = Some(sim::Entrant { fighter: i as u8, controls: app.shared.controls(source, 0) });
            plan.drivers[i] = Some(driver);
        }
        plan.setup.rules.training = training;
        plan
    }

    /// Runs the match until it accepts inputs.
    fn fight(app: &mut App, training: bool) {
        let plan = duel(app, training);
        app.show(Box::new(pages::Play::local(&app.shared, plan)), None);
        frames(app, 200);
    }

    /// The button is still down from a menu: it does nothing until it is pressed again.
    fn acts_only_once_pressed_again(app: &mut App, button: PadButton) {
        let attacks = |app: &App| play(app).state().fighters[0].action == sim::Action::Move;
        assert!(app.page.reads_ticks(), "the menu is closed");
        for _ in 0..30 {
            frames(app, 1);
            assert!(!attacks(app), "{button:?} went through");
        }
        hold(app, button, false);
        frames(app, 2);
        hold(app, button, true);
        frames(app, 4);
        assert!(attacks(app), "{button:?} no longer works");
        hold(app, button, false);
        frames(app, 150);
    }

    #[test]
    fn what_closes_a_menu_does_nothing_in_the_match() {
        let mut app = app();
        fight(&mut app, false);
        for button in [PadButton::South, PadButton::East] {
            app.focus_lost();
            frames(&mut app, 2);
            hold(&mut app, button, true);
            frames(&mut app, 1);
            acts_only_once_pressed_again(&mut app, button);
        }
        // "Reset positions".
        fight(&mut app, true);
        app.focus_lost();
        press(&mut app, PadButton::DpadDown);
        hold(&mut app, PadButton::South, true);
        frames(&mut app, 1);
        assert_eq!(play(&app).state().tick, 0);
        acts_only_once_pressed_again(&mut app, PadButton::South);
    }

    #[test]
    fn a_focus_lost_before_the_match_pauses_it() {
        for during_the_wipe in [false, true] {
            let mut app = app();
            let go = Go::Fight(Box::new(duel(&app, false)));
            if during_the_wipe {
                app.go(go)
            } else {
                app.open(go)
            }
            frames(&mut app, 3);
            app.focus_lost();
            frames(&mut app, 200);
            assert_eq!((app.page.name(), app.page.reads_ticks()), ("versus", false));
            assert_eq!(play(&app).state().tick, 0);
        }
    }

    #[test]
    fn a_frame_played_by_hand_moves_the_whole_picture() {
        let mut app = app();
        fight(&mut app, true);
        press_key(&mut app, Key::F2);
        // The clock of the camera, the puppets and the effects.
        let draw = |app: &mut App| {
            app.update(FRAME, &mut |_| {});
            let mut list = DrawList::new();
            app.draw(&mut list, [1280.0, 720.0], FRAME.as_secs_f32());
            (play(app).state().tick, list.view().time)
        };
        let still = draw(&mut app);
        assert_eq!(draw(&mut app), still);
        app.shared.devices.keys.set(Key::F3, true);
        let mut moved = still;
        for _ in 0..4 {
            moved = draw(&mut app);
        }
        assert_eq!(moved.0, still.0 + 1);
        assert!((moved.1 - still.1 - FRAME.as_secs_f32()).abs() < 1e-3, "{still:?} {moved:?}");
    }

    #[test]
    fn a_pause_does_not_move_the_picture() {
        let mut app = app();
        fight(&mut app, false);
        app.update(Duration::from_millis(9), &mut |_| {});
        let before = play(&app).moment();
        app.focus_lost();
        frames(&mut app, 5);
        assert_eq!(play(&app).moment(), before);
    }

    #[test]
    fn the_second_player_of_the_training_gets_the_free_controller() {
        let mut app = app();
        app.shared.devices.plug(2, "Other".to_string(), PadStyle::Xbox, None);
        fight(&mut app, true);
        app.focus_lost();
        for _ in 0..6 {
            press(&mut app, PadButton::DpadDown);
        }
        // The one before the dummy.
        press(&mut app, PadButton::DpadLeft);
        assert_eq!(play(&app).plan().drivers[1], Some(Driver::Human { source: Source::Pad(2), profile: 1 }));
    }

    #[test]
    fn a_free_controller_plugged_later_becomes_the_second_player() {
        let mut app = app();
        app.shared.devices.unplug(1);
        fight_with_the_keyboard(&mut app, true);
        app.focus_lost();
        for _ in 0..6 {
            press_key(&mut app, Key::Down);
        }
        press_key(&mut app, Key::Left);
        assert_eq!(play(&app).plan().drivers[1], Some(Driver::Dummy), "nothing left to play with");
        app.shared.devices.plug(2, "Other".to_string(), PadStyle::Xbox, None);
        assert_eq!(play(&app).second_player_name(), "Player 2 · no controller");
        frames(&mut app, 2);
        assert_eq!(play(&app).plan().drivers[1], Some(Driver::Human { source: Source::Pad(2), profile: 1 }));
        assert_eq!(play(&app).second_player_name(), "Player 2 · controller");
    }

    /// Like `fight`, for a player on the whole keyboard.
    fn fight_with_the_keyboard(app: &mut App, training: bool) {
        let mut plan = duel(app, training);
        plan.drivers[0] = Some(Driver::Human { source: Source::Keys(KeyboardSeat::Alone), profile: 0 });
        app.show(Box::new(pages::Play::local(&app.shared, plan)), None);
        frames(app, 200);
    }

    #[test]
    fn a_bound_button_is_not_a_training_shortcut() {
        let mut app = app();
        let mut pad = input::Bindings::pad(PadStyle::Xbox);
        pad.bind_button(input::Action::Attack, PadButton::Back);
        app.shared.store.settings.profiles[0].pad = Some(pad);
        fight(&mut app, true);
        let attacks = |app: &App| play(app).state().fighters[0].action == sim::Action::Move;
        let tick = play(&app).state().tick;
        hold(&mut app, PadButton::Back, true);
        frames(&mut app, 4);
        assert!(attacks(&app) && play(&app).state().tick > tick, "Back attacks, and resets nothing");
        assert!(help(&app).contains("F4 reset"), "{}", help(&app));
        // Another controller, that nobody plays with, still resets.
        app.shared.devices.plug(2, "Other".to_string(), PadStyle::Xbox, None);
        app.shared.devices.pad_mut(2).unwrap().state.set_button(PadButton::Back, true);
        frames(&mut app, 3);
        assert!(play(&app).state().tick < 5);
        assert!(help(&app).contains("F4 or View reset"), "{}", help(&app));
    }

    fn help(app: &App) -> String {
        play(app).shortcut_help(&app.shared, &pages::SHORTCUTS)
    }

    #[test]
    fn a_bound_key_is_not_a_training_shortcut() {
        let mut app = app();
        let mut keys = input::Bindings::keyboard(KeyboardSeat::Alone);
        keys.bind_key(input::Action::Attack, Key::F4);
        keys.bind_key(input::Action::Special, Key::F2);
        app.shared.store.settings.profiles[0].keys_alone = Some(keys);
        fight_with_the_keyboard(&mut app, true);
        // F3 only helps in a frozen match, and F2 no longer ends that.
        for key in [Key::F4, Key::F2, Key::F3] {
            let tick = play(&app).state().tick;
            press_key(&mut app, key);
            assert!(play(&app).state().tick >= tick + 40, "{key:?}");
        }
        assert_eq!(help(&app), "F1 boxes · View reset · F5 speed · F6 frame data");
        // The controller has no key bound.
        fight(&mut app, true);
        press_key(&mut app, Key::F4);
        assert!(play(&app).state().tick < 50);
    }

    #[test]
    fn one_press_on_the_seat_row_moves_one_seat() {
        let mut app = app();
        app.shared.devices.unplug(1);
        app.open(Go::Select { training: false });
        press_key(&mut app, Key::Up);
        // D moves the left hand, and the right hand has the arrows.
        for (key, seat) in [
            (Key::D, KeyboardSeat::Left),
            (Key::D, KeyboardSeat::Right),
            (Key::Right, KeyboardSeat::Alone),
            (Key::Left, KeyboardSeat::Right),
            (Key::Left, KeyboardSeat::Left),
            (Key::A, KeyboardSeat::Alone),
        ] {
            press_key(&mut app, key);
            let lobby = app.shared.lobby.as_ref().unwrap();
            assert_eq!(lobby.slots[0].seat, Seat::Human(Source::Keys(seat)), "{key:?}");
        }
    }

    #[test]
    fn escape_goes_back_from_a_split_keyboard() {
        let mut app = app();
        app.shared.devices.unplug(1);
        app.open(Go::Select { training: false });
        press_key(&mut app, Key::Up);
        press_key(&mut app, Key::D);
        // No hand holds Enter or Escape: the prompts name the keys of the half.
        let guide = |app: &App| app.shared.lobby.as_ref().unwrap().guide(app.shared.devices.last_pressed());
        assert_eq!(guide(&app), Source::Keys(KeyboardSeat::Left));
        press_key(&mut app, Key::Enter);
        assert_eq!(guide(&app), Source::Keys(KeyboardSeat::Left));
        // The second player joins, and the first one is ready.
        press_key(&mut app, Key::K);
        assert_eq!(guide(&app), Source::Keys(KeyboardSeat::Right));
        press_key(&mut app, Key::F);
        press_key(&mut app, Key::Escape);
        assert!(!app.shared.lobby.as_ref().unwrap().slots[0].ready);
        assert_eq!(app.page.name(), "select");
        press_key(&mut app, Key::Escape);
        assert_eq!(app.page.name(), "menu");
    }

    #[test]
    fn a_controller_that_takes_over_chooses_nothing() {
        for (ups, page) in [(1, "menu"), (2, "select"), (3, "versus")] {
            let mut app = app();
            fight(&mut app, false);
            app.focus_lost();
            for _ in 0..ups {
                press(&mut app, PadButton::DpadUp);
            }
            let tick = play(&app).state().tick;
            app.shared.devices.unplug(1);
            frames(&mut app, 2);
            // The system gives a new number to the same controller.
            app.shared.devices.plug(2, "Pad".to_string(), PadStyle::Xbox, None);
            frames(&mut app, 2);
            press_on(&mut app, 2, PadButton::South);
            assert_eq!((app.page.name(), app.page.reads_ticks()), ("match", false), "{page}");
            assert_eq!(play(&app).state().tick, tick);
            press_on(&mut app, 2, PadButton::South);
            assert_eq!(app.page.name(), page);
        }
    }

    #[test]
    fn a_new_device_brings_its_options() {
        let mut app = app();
        fight(&mut app, false);
        assert!(play(&app).state().fighters[0].controls.tap_jump);
        app.shared.devices.unplug(1);
        frames(&mut app, 2);
        press_key(&mut app, Key::Enter);
        press_key(&mut app, Key::Enter);
        assert!(app.page.reads_ticks(), "the match goes on");
        assert!(!play(&app).state().fighters[0].controls.tap_jump, "the keyboard has a key to jump");
    }

    #[test]
    fn players_of_the_command_line_have_their_own_options() {
        let mut app = app();
        app.shared.devices.unplug(1);
        let fighters = vec![crate::cli::FighterOptions { fighter: "0".to_string(), cpu: None, palette: None }];
        let options = crate::cli::MatchOptions { fighters, stage: None, stocks: None, time: None, seed: 1 };
        let plan = setup::plan(&options, &app.shared).unwrap();
        assert!(!plan.setup.entrants[0].unwrap().controls.tap_jump);
    }

    #[test]
    fn controls_without_a_jump_are_refused_with_a_reason() {
        let mut app = app();
        // The page opens on the device in hand.
        app.open(Go::Menu);
        press(&mut app, PadButton::DpadDown);
        app.open(Go::Controls);
        frames(&mut app, 2);
        // Attack and special take the two jump buttons: tap jump is what is left.
        for (downs, button) in [(2, PadButton::West), (1, PadButton::North)] {
            for _ in 0..downs {
                press(&mut app, PadButton::DpadDown);
            }
            press(&mut app, PadButton::South);
            press(&mut app, button);
            assert_eq!(app.page.message(), None);
        }
        let before = app.shared.store.settings.clone();
        assert!(before.profiles[0].pad.is_some());
        for _ in 0..15 {
            press(&mut app, PadButton::DpadDown);
        }
        press(&mut app, PadButton::South);
        assert_eq!(app.page.message(), Some("Not changed: nothing would be left for Jump"));
        assert_eq!(app.shared.store.settings, before);
    }

    #[test]
    fn a_failed_save_is_announced_and_loses_nothing() {
        let folder = std::env::temp_dir().join(format!("platform-fighter-full-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // A file where the folder should be.
        let blocked = folder.join("blocked");
        std::fs::write(&blocked, "").unwrap();
        let mut app = app();
        app.shared.store = Store::load(blocked.join("settings.ron"));
        app.shared.store.settings.sound.music = 3;
        app.open(Go::Options);
        press(&mut app, PadButton::East);
        assert_eq!(app.page.name(), "menu");
        assert!(app.shared.alert.is_some());
        frames(&mut app, 60 * 7);
        assert_eq!(app.shared.alert, None);
        assert_eq!(app.shared.store.settings.sound.music, 3);
        std::fs::remove_file(&blocked).unwrap();
        app.shared.save();
        assert_eq!(app.shared.alert, None);
        assert_eq!(Store::load(blocked.join("settings.ron")).settings.sound.music, 3);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Two games on this machine. The network runs in real time, whatever the speed of these frames.
    struct Pair {
        host: App,
        guest: App,
    }

    impl Pair {
        /// Both in the same lobby. Each test has its own port, as they run at the same time.
        fn meet(port: u16) -> Pair {
            let mut pair = Pair { host: app(), guest: app() };
            for app in [&mut pair.host, &mut pair.guest] {
                app.shared.port = port;
                app.shared.store.settings.address = format!("127.0.0.1:{port}");
                // Short matches: one fall ends them.
                app.shared.store.settings.rules.stocks = 1;
                app.open(Go::Online);
                frames(app, 2);
            }
            press(&mut pair.host, PadButton::South);
            press(&mut pair.guest, PadButton::DpadDown);
            press(&mut pair.guest, PadButton::South);
            press(&mut pair.guest, PadButton::Start);
            pair.seats(2, 0);
            pair
        }

        fn until(&mut self, what: &str, done: impl Fn(&App, &App) -> bool) {
            let start = Instant::now();
            while !done(&self.host, &self.guest) {
                let [host, guest] =
                    [&self.host, &self.guest].map(|a| (a.page.name(), a.page.seats(), a.page.message()));
                assert!(start.elapsed() < Duration::from_secs(40), "no {what}: {host:?} {guest:?}");
                frames(&mut self.host, 1);
                frames(&mut self.guest, 1);
                std::thread::sleep(Duration::from_millis(2));
            }
        }

        /// Both play for a while.
        fn run(&mut self, count: usize) {
            for _ in 0..count {
                frames(&mut self.host, 1);
                frames(&mut self.guest, 1);
                std::thread::sleep(Duration::from_millis(2));
            }
        }

        fn seats(&mut self, players: usize, ready: usize) {
            self.until("lobby", |a, b| [a, b].iter().all(|app| app.page.seats() == (players, ready)));
        }

        fn both_on(&mut self, page: &str) {
            self.until(page, |a, b| a.page.name() == page && b.page.name() == page);
        }

        fn start(&mut self) {
            press(&mut self.guest, PadButton::South);
            self.seats(2, 1);
            press(&mut self.host, PadButton::South);
            self.seats(2, 2);
            press(&mut self.host, PadButton::South);
            self.both_on("match");
        }

        /// The host walks off the stage.
        fn play_to_the_end(&mut self) {
            self.host.shared.devices.pad_mut(1).unwrap().state.set_button(PadButton::DpadLeft, true);
            self.host.shared.devices.pad_mut(1).unwrap().state.set_axis(input::PadAxis::LeftX, i16::MIN);
            self.both_on("results");
            self.host.shared.devices.pad_mut(1).unwrap().state.release_all();
        }
    }

    /// One player is alone again, knows why, and can open another match.
    fn stranded(app: &mut App, why: &str) {
        assert_eq!((app.page.name(), app.page.message()), ("online", Some(why)));
        press(app, PadButton::South);
        assert_eq!(app.page.seats(), (1, 0), "hosting works again");
        press(app, PadButton::East);
        press(app, PadButton::East);
        assert_eq!(app.page.name(), "menu");
    }

    #[test]
    fn an_online_match_ends_the_same_for_both_and_makes_a_replay() {
        let folder = std::env::temp_dir().join(format!("platform-fighter-online-{}", std::process::id()));
        let mut pair = Pair::meet(41_001);
        pair.start();
        pair.play_to_the_end();
        let mut saved = Vec::new();
        for (name, app) in [("host", &mut pair.host), ("guest", &mut pair.guest)] {
            let folder = folder.join(name);
            app.shared.replay_dir = Some(folder.clone());
            press(app, PadButton::DpadRight);
            press(app, PadButton::South);
            assert_eq!(app.page.message(), Some("Replay saved"));
            let file = std::fs::read_dir(folder).unwrap().next().unwrap().unwrap().path();
            let replay = pages::load_replay(&file, &app.shared).unwrap();
            assert!(replay.inputs.len() > 60);
            assert!(crate::run::verify(&replay, app).ends_with("every hash matches"));
            saved.push(std::fs::read(file).unwrap());
        }
        assert!(saved[0] == saved[1], "both recorded the same match");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_online_rematch_starts_from_a_new_lobby() {
        let mut pair = Pair::meet(41_002);
        pair.start();
        pair.play_to_the_end();
        // The guest is faster: it waits for the host to open the new lobby.
        press(&mut pair.guest, PadButton::South);
        press(&mut pair.host, PadButton::South);
        pair.seats(2, 0);
        pair.start();
        pair.play_to_the_end();
        // The host goes home instead of playing a third time.
        for _ in 0..3 {
            press(&mut pair.host, PadButton::DpadRight);
        }
        press(&mut pair.host, PadButton::South);
        assert_eq!(pair.host.page.name(), "menu");
        press(&mut pair.guest, PadButton::South);
        pair.until("answer", |_, guest| guest.page.message().is_some());
        stranded(&mut pair.guest, "the host does not answer");
    }

    #[test]
    fn a_player_leaves_the_lobby() {
        let mut pair = Pair::meet(41_003);
        press(&mut pair.guest, PadButton::East);
        pair.until("departure", |host, _| host.page.seats() == (1, 0));
        assert_eq!(pair.host.page.message(), Some("A player left the lobby"));
        // The lobby is still open: the guest comes back.
        press(&mut pair.guest, PadButton::DpadDown);
        press(&mut pair.guest, PadButton::South);
        press(&mut pair.guest, PadButton::Start);
        pair.seats(2, 0);
        assert_eq!(pair.host.page.message(), None);
        // Then the host closes it.
        press(&mut pair.host, PadButton::East);
        pair.until("departure", |_, guest| guest.page.message().is_some());
        stranded(&mut pair.guest, "the connection to the host was lost");
    }

    #[test]
    fn a_player_leaves_the_match() {
        let mut pair = Pair::meet(41_004);
        pair.start();
        press(&mut pair.guest, PadButton::Start);
        press(&mut pair.guest, PadButton::DpadUp);
        press(&mut pair.guest, PadButton::South);
        pair.both_on("online");
        stranded(&mut pair.host, "P2 left the match");
    }

    #[test]
    fn a_silent_player_is_given_up() {
        let mut pair = Pair::meet(41_005);
        pair.start();
        let start = Instant::now();
        while pair.host.page.name() == "match" {
            assert!(start.elapsed() < Duration::from_secs(20), "the host waits forever");
            frames(&mut pair.host, 1);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(start.elapsed() > Duration::from_secs(3), "a short silence is forgiven");
        stranded(&mut pair.host, "P2 was disconnected");
        // The one who froze finds out as soon as it is back.
        let start = Instant::now();
        while pair.guest.page.name() == "match" {
            assert!(start.elapsed() < Duration::from_secs(20), "the guest waits forever");
            frames(&mut pair.guest, 1);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(pair.guest.page.name(), "online");
        assert!(pair.guest.page.message().is_some());
    }

    #[test]
    fn nothing_shakes_while_an_online_match_waits() {
        let mut pair = Pair::meet(41_009);
        pair.start();
        pair.until("fight", |host, _| play(host).state().tick > 200);
        // Resuming with a button does not press it in the match.
        press(&mut pair.host, PadButton::Start);
        hold(&mut pair.host, PadButton::South, true);
        for _ in 0..30 {
            pair.run(1);
            assert_ne!(play(&pair.host).state().fighters[0].action, sim::Action::Move);
        }
        hold(&mut pair.host, PadButton::South, false);
        // The guest falls silent while the host moves.
        let pad = &mut pair.host.shared.devices.pad_mut(1).unwrap().state;
        pad.set_axis(input::PadAxis::LeftX, i16::MIN);
        pair.run(10);
        let mut shown = play(&pair.host).moment();
        let mut still = 0;
        for _ in 0..100 {
            pair.host.update(Duration::from_millis(5), &mut |_| {});
            let now = play(&pair.host).moment();
            assert!(now >= shown, "the picture went back from {shown} to {now}");
            still = if now == shown { still + 1 } else { 0 };
            shown = now;
        }
        assert!(still > 30, "the host never waited");
    }

    #[test]
    fn a_random_stage_works_online_and_a_refusal_keeps_the_lobby() {
        let mut pair = Pair::meet(41_010);
        // From the first stage back to the last choice.
        for button in [PadButton::DpadDown, PadButton::DpadDown, PadButton::DpadLeft] {
            press(&mut pair.host, button);
        }
        // Rules nobody can play.
        pair.host.shared.store.settings.rules.stocks = 0;
        press(&mut pair.guest, PadButton::South);
        pair.seats(2, 1);
        press(&mut pair.host, PadButton::South);
        pair.seats(2, 2);
        press(&mut pair.host, PadButton::South);
        assert_eq!(pair.host.page.message(), Some("the match cannot start with these players or rules"));
        pair.run(30);
        pair.seats(2, 2);
        pair.host.shared.store.settings.rules.stocks = 1;
        press(&mut pair.host, PadButton::South);
        pair.both_on("match");
        let stages = [&pair.host, &pair.guest].map(|app| play(app).state().stage);
        assert_eq!(stages[0], stages[1]);
    }

    #[test]
    fn an_online_player_has_the_options_of_the_device_in_hand() {
        let mut pair = Pair::meet(41_011);
        press(&mut pair.guest, PadButton::South);
        pair.seats(2, 1);
        press_key(&mut pair.host, Key::Enter);
        pair.seats(2, 2);
        press_key(&mut pair.host, Key::Enter);
        pair.both_on("match");
        for app in [&pair.host, &pair.guest] {
            assert_eq!([0, 1].map(|i| play(app).state().fighters[i].controls.tap_jump), [false, true]);
        }
    }

    #[test]
    fn cancel_comes_after_what_the_network_brought() {
        let mut pair = Pair::meet(41_012);
        press(&mut pair.guest, PadButton::South);
        pair.seats(2, 1);
        press(&mut pair.host, PadButton::South);
        pair.seats(2, 2);
        hold(&mut pair.host, PadButton::South, true);
        frames(&mut pair.host, 1);
        hold(&mut pair.host, PadButton::South, false);
        // The guest answers, and the host presses cancel on the frame that reads the answer.
        for _ in 0..100 {
            frames(&mut pair.guest, 1);
            std::thread::sleep(Duration::from_millis(2));
        }
        hold(&mut pair.host, PadButton::East, true);
        frames(&mut pair.host, 1);
        hold(&mut pair.host, PadButton::East, false);
        pair.both_on("match");

        let mut pair = Pair::meet(41_013);
        press(&mut pair.host, PadButton::East);
        std::thread::sleep(Duration::from_millis(50));
        hold(&mut pair.guest, PadButton::East, true);
        frames(&mut pair.guest, 1);
        assert_eq!(pair.guest.page.message(), Some("the connection to the host was lost"));
    }

    #[test]
    fn four_online_players_never_share_a_pigment() {
        let port = 41_008;
        let mut apps: Vec<App> = (0..4).map(|_| app()).collect();
        let wait = |apps: &mut [App], what: &str, done: &dyn Fn(&App) -> bool| {
            let start = Instant::now();
            while !apps.iter().all(done) {
                assert!(start.elapsed() < Duration::from_secs(40), "no {what}");
                apps.iter_mut().for_each(|app| frames(app, 1));
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        for i in 0..4 {
            let app = &mut apps[i];
            app.shared.port = port;
            app.shared.store.settings.address = format!("127.0.0.1:{port}");
            app.open(Go::Online);
            frames(app, 2);
            if i > 0 {
                press(app, PadButton::DpadDown);
            }
            press(app, PadButton::South);
            if i > 0 {
                press(app, PadButton::Start);
            }
            wait(&mut apps[..=i], "seat", &|app| app.page.seats() == (i + 1, 0));
        }
        // Everyone changes fighter and colour without waiting for the others.
        for round in 0..12 {
            for (i, app) in apps.iter_mut().enumerate() {
                let button = [PadButton::DpadRight, PadButton::DpadDown, PadButton::DpadRight, PadButton::DpadUp];
                press(app, button[(round + i) % 4]);
            }
        }
        for i in (0..4).rev() {
            press(&mut apps[i], PadButton::South);
            wait(&mut apps, "ready player", &|app| app.page.seats() == (4, 4 - i));
        }
        press(&mut apps[0], PadButton::South);
        wait(&mut apps, "match", &|app| app.page.name() == "match");
        let mut seen = Vec::new();
        for app in &mut apps {
            let mut list = DrawList::new();
            app.draw(&mut list, [1280.0, 720.0], FRAME.as_secs_f32());
            let colours = &list.pigments[..4];
            assert!((0..4).all(|i| !colours[..i].contains(&colours[i])), "{colours:?}");
            seen.push(colours.to_vec());
        }
        assert!(seen.iter().all(|s| *s == seen[0]), "everyone sees the same colours");
    }

    #[test]
    fn a_new_controller_takes_over_an_online_match() {
        let mut pair = Pair::meet(41_006);
        pair.start();
        pair.host.shared.devices.unplug(1);
        frames(&mut pair.host, 5);
        assert!(pair.host.page.reads_ticks(), "an online match never waits");
        pair.host.shared.devices.plug(1, "Pad".to_string(), PadStyle::Xbox, None);
        pair.play_to_the_end();
    }

    #[test]
    fn a_controller_that_takes_over_does_not_leave_the_online_match() {
        let mut pair = Pair::meet(41_014);
        pair.start();
        press(&mut pair.host, PadButton::Start);
        press(&mut pair.host, PadButton::DpadDown);
        pair.host.shared.devices.unplug(1);
        frames(&mut pair.host, 2);
        pair.host.shared.devices.plug(1, "Pad".to_string(), PadStyle::Xbox, None);
        press(&mut pair.host, PadButton::South);
        assert_eq!(pair.host.page.name(), "match");
        press(&mut pair.host, PadButton::South);
        assert_eq!(pair.host.page.name(), "online");
    }

    #[test]
    fn an_online_match_ignores_a_lost_focus() {
        let mut pair = Pair::meet(41_007);
        pair.start();
        let pad = &mut pair.host.shared.devices.pad_mut(1).unwrap().state;
        pad.set_axis(input::PadAxis::LeftX, i16::MIN);
        frames(&mut pair.host, 2);
        pair.host.focus_lost();
        assert!(pair.host.page.reads_ticks());
        let held = pair.host.shared.devices.read(Source::Pad(1), &pair.host.shared.store.settings.profiles[0]);
        assert_eq!(held, sim::Input::default(), "nothing stays pressed");
    }

    #[test]
    fn a_controller_can_go_and_come_back_on_every_screen() {
        fn open(app: &mut App, name: &str) {
            let plan = || {
                let mut plan = crate::setup::bench_plan(&app.shared.content);
                plan.setup.rules.time = 5;
                plan
            };
            let go = match name {
                "title" => Go::Title,
                "menu" => Go::Menu,
                "select" => Go::Select { training: false },
                "training select" => Go::Select { training: true },
                "stages" => Go::Stages,
                "rules" => Go::Rules,
                "options" => Go::Options,
                "controls" => Go::Controls,
                "online" => Go::Online,
                "replays" => Go::Replays,
                "versus" => Go::Fight(Box::new(plan())),
                "watch" => Go::Watch(Box::new(record(app, plan()))),
                "results" => {
                    let mut state = sim::new_match(&app.shared.content.game, &plan().setup);
                    state.winner = 0;
                    Go::Results(Box::new(Outcome { plan: plan(), state, replay: None, online: false }))
                }
                _ => unreachable!(),
            };
            app.open(go);
        }
        let screens = [
            "title",
            "menu",
            "select",
            "training select",
            "stages",
            "rules",
            "options",
            "controls",
            "online",
            "replays",
            "versus",
            "watch",
            "results",
        ];
        let mut app = app();
        for name in screens {
            // Without a press first, and in the middle of two.
            for presses in 0..3 {
                app.quit = false;
                app.open(Go::Select { training: false });
                open(&mut app, name);
                for _ in 0..presses {
                    press(&mut app, PadButton::South);
                }
                let pad = &mut app.shared.devices.pad_mut(1).unwrap().state;
                pad.set_button(PadButton::DpadDown, true);
                pad.set_button(PadButton::South, true);
                frames(&mut app, 1);
                app.shared.devices.unplug(1);
                frames(&mut app, 60);
                app.shared.devices.plug(1, "Pad".to_string(), PadStyle::Xbox, None);
                frames(&mut app, 60);
                // Nothing was left pressed, and the controller finds its way back to the first screens.
                let mut tries = 0;
                while !matches!(app.page.name(), "title" | "menu") && !app.quit {
                    tries += 1;
                    assert!(tries < 12, "stuck on {} from {name} after {presses} presses", app.page.name());
                    if matches!(app.page.name(), "versus" | "match") {
                        press(&mut app, PadButton::Start);
                        press(&mut app, PadButton::DpadUp);
                        press(&mut app, PadButton::South);
                    } else {
                        press(&mut app, PadButton::East);
                    }
                }
            }
        }
    }
}
