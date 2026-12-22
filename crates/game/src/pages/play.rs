//! The match itself: a local one, a training session, a replay or an online one. And the card shown while it loads.

use super::{Outcome, Page, click, fighter_name, sheet, sideways};
use crate::app::{Canvas, Go, Shared, Time};
use crate::bout::{Bout, Driver, Plan};
use crate::clock::{FULL_SPEED, TickClock};
use crate::devices::{Devices, Pad, Source};
use crate::portrait::Portrait;
use crate::replay::Replay;
use crate::settings::PLAYERS;
use crate::training::{self, INFLUENCES, Partner, SPEEDS, STANCES, TECHS};
use crate::ui::{self, List, Rows, Tint, Ui, ease_out};
use audio::Sound;
use draw::{Align, DrawList, Mode};
use input::{Key, Menu, PadButton};
use net::Session;
use sim::data::Anim;
use sim::input::Controls;
use sim::{Action, Event, Input, MatchState, Phase};
use std::time::Instant;
use view::{Overlay, PlayerLook, View};

const TICK: f32 = 1.0 / sim::TICKS_PER_SECOND as f32;
/// Least time the loading card stays, so it can be read.
const CARD: f32 = 1.3;

/// Fighters face to face while the match is prepared.
#[derive(Debug)]
pub struct Versus {
    plan: Option<Plan>,
    portraits: Vec<Portrait>,
    play: Option<Play>,
    drawn: bool,
    /// The window lost the focus before there was a match to pause.
    unfocused: bool,
}

impl Versus {
    pub fn new(shared: &Shared, plan: Plan) -> Versus {
        let fighters = plan.setup.entrants.iter().flatten();
        let portraits = fighters.map(|e| Portrait::new(&shared.content, usize::from(e.fighter), Anim::Idle)).collect();
        Versus { plan: Some(plan), portraits, play: None, drawn: false, unfocused: false }
    }
}

impl Page for Versus {
    fn name(&self) -> &'static str {
        "versus"
    }

    fn reads_ticks(&self) -> bool {
        self.play.as_ref().is_some_and(Page::reads_ticks)
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        if let Some(play) = &mut self.play {
            return play.update(shared, time);
        }
        for p in &mut self.portraits {
            p.update(&shared.content, time.dt);
        }
        // The card has to be on screen before the work starts.
        if self.drawn
            && time.age > CARD
            && let Some(plan) = self.plan.take()
        {
            let mut play = Play::local(shared, plan);
            if play.training.is_some() {
                // No countdown: whatever chose the fighters would act at once.
                play.leave_menu(shared);
            }
            if self.unfocused {
                play.focus_lost();
            }
            self.play = Some(play);
        }
        Go::Stay
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        if let Some(play) = &mut self.play {
            return play.draw(shared, list, canvas);
        }
        self.drawn = true;
        let Some(plan) = &self.plan else { return };
        let mut ui = sheet(shared, list, canvas);
        ui.paper();
        let count = self.portraits.len();
        let step = 2300.0 / count.max(1) as f32;
        let scale = self.portraits.iter().map(|p| p.fit(step * 0.94, 900.0)).fold(f32::MAX, f32::min);
        for (i, (portrait, entrant)) in self.portraits.iter().zip(plan.setup.entrants.iter().flatten()).enumerate() {
            let look = &shared.content.fighters[usize::from(entrant.fighter)];
            ui.list.pigments[i] = look.palettes[usize::from(plan.palettes[i]) % look.palettes.len()].pigment;
            let x = (i as f32 - (count as f32 - 1.0) * 0.5) * step;
            let side = if x <= 0.0 { 1.0 } else { -1.0 };
            let p = ease_out((canvas.age - 0.05 * i as f32) / 0.35);
            let x = x - side * (1.0 - p) * 500.0;
            ui.brush(
                [x - step * 0.42, 352.0],
                [x + step * 0.42, 344.0],
                30.0,
                p,
                i as f32 + 3.0,
                Tint::Pigment(i as u8),
            );
            portrait.draw_centred(&shared.content, ui.list, [x, 340.0], scale, side, i as u8);
            ui.fitted(
                fighter_name(&shared.content, entrant.fighter),
                [x, 510.0],
                150.0,
                step * 0.86,
                Align::Center,
                Tint::Ink,
            );
            ui.fitted(&look.title, [x, 580.0], 60.0, step * 0.86, Align::Center, Tint::Wash);
            ui.text(&tag(plan, i), [x, 645.0], 50.0, Align::Center, Tint::Wash);
        }
        if let Some(stage) = shared.content.stages.get(usize::from(plan.setup.stage)) {
            ui.text(&stage.title, [-1160.0, -600.0], 80.0, Align::Left, Tint::Wash);
        }
        if count == 2 {
            ui.faded_text("VS", [-40.0, 20.0], 240.0, Align::Center, Tint::Ink, ease_out((canvas.age - 0.25) / 0.2));
        }
    }

    fn focus_lost(&mut self) {
        match &mut self.play {
            Some(play) => play.focus_lost(),
            None => self.unfocused = true,
        }
    }

    #[cfg(test)]
    fn play(&self) -> Option<&Play> {
        self.play.as_ref()
    }
}

fn tag(plan: &Plan, player: usize) -> String {
    match plan.drivers[player] {
        Some(Driver::Cpu(level)) => format!("CPU {level}"),
        Some(Driver::Dummy) => "Dummy".to_string(),
        Some(Driver::Human { profile, .. }) => format!("P{}", profile + 1),
        None => format!("P{}", player + 1),
    }
}

#[derive(Debug)]
enum Game {
    Local(Box<Bout>),
    Online(Box<Online>),
}

#[derive(Debug)]
struct Online {
    session: Session,
    /// The match as everyone agrees on it, a few ticks behind the one on screen. It makes the replay and the results.
    agreed: Bout,
    source: Source,
    /// The first controller was unplugged: whatever the player touches takes over.
    adrift: bool,
    waiting_for: Option<u8>,
    pace: f32,
    notice: Option<(String, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Resume,
    Restart,
    Boxes,
    FrameData,
    Combos,
    Speed,
    Partner,
    Stance,
    Influence,
    Tech,
    AirDodge,
    Percent,
    Hold,
    Fighters,
    Leave,
}

const VERSUS: [Item; 4] = [Item::Resume, Item::Restart, Item::Fighters, Item::Leave];
const WATCHING: [Item; 3] = [Item::Resume, Item::Restart, Item::Leave];
const ONLINE: [Item; 2] = [Item::Resume, Item::Leave];
const TRAINING: [Item; 15] = [
    Item::Resume,
    Item::Restart,
    Item::Boxes,
    Item::FrameData,
    Item::Combos,
    Item::Speed,
    Item::Partner,
    Item::Stance,
    Item::Influence,
    Item::Tech,
    Item::AirDodge,
    Item::Percent,
    Item::Hold,
    Item::Fighters,
    Item::Leave,
];

pub const SHORTCUTS: [(Key, &str); 6] = [
    (Key::F1, "boxes"),
    (Key::F2, "freeze"),
    (Key::F3, "next frame"),
    (Key::F4, "reset"),
    (Key::F5, "speed"),
    (Key::F6, "frame data"),
];

#[derive(Debug)]
struct Pause {
    items: &'static [Item],
    list: List,
    age: f32,
}

#[derive(Debug)]
pub struct Play {
    game: Game,
    view: View,
    clock: TickClock,
    pause: Option<Pause>,
    training: Option<training::Options>,
    /// Player whose controller was unplugged.
    missing: Option<usize>,
    /// Ticks since the training partner was last in trouble.
    calm: u16,
    /// One tick asked for while frozen.
    advance: bool,
    /// That tick was played, and is still to be drawn.
    advanced: bool,
    /// The last tick of the clock moved nothing: the picture stays on the latest state.
    resting: bool,
}

impl Play {
    fn new(shared: &Shared, game: Game) -> Play {
        let looks: [PlayerLook; PLAYERS] = std::array::from_fn(|i| match &game {
            Game::Local(bout) => PlayerLook { palette: bout.plan.palettes[i], tag: tag(&bout.plan, i) },
            Game::Online(online) => {
                PlayerLook { palette: online.agreed.plan.palettes[i], tag: tag(&online.agreed.plan, i) }
            }
        });
        let state = match &game {
            Game::Local(bout) => &bout.state,
            Game::Online(online) => online.session.state(),
        };
        let training = state.rules.training.then(training::Options::default);
        let mut play = Play {
            view: View::new(&shared.content, state, &looks),
            game,
            clock: TickClock::default(),
            pause: None,
            training,
            missing: None,
            calm: 0,
            advance: false,
            advanced: false,
            resting: false,
        };
        play.apply_video(shared);
        play
    }

    pub fn local(shared: &Shared, plan: Plan) -> Play {
        let bout = Bout::new(&shared.content.game, plan, Some(shared.fingerprint));
        Play::new(shared, Game::Local(Box::new(bout)))
    }

    pub fn watch(shared: &Shared, replay: Replay) -> Play {
        let bout = Bout::playback(&shared.content.game, replay);
        Play::new(shared, Game::Local(Box::new(bout)))
    }

    pub fn online(shared: &Shared, session: Session) -> Play {
        let palettes = session.players().map(|p| p.map_or(0, |p| p.palette));
        let plan = Plan { setup: session.setup(), palettes, drivers: [None; PLAYERS] };
        let online = Online {
            agreed: Bout::new(&shared.content.game, plan, Some(shared.fingerprint)),
            session,
            source: shared.leader(),
            adrift: false,
            waiting_for: None,
            pace: 1.0,
            notice: None,
        };
        Play::new(shared, Game::Online(Box::new(online)))
    }

    fn apply_video(&mut self, shared: &Shared) {
        let video = &shared.store.settings.video;
        self.view.options = view::Options { shake: f32::from(u8::from(video.screen_shake)), flash: video.ko_flash };
    }

    /// Everything training mode can show.
    pub fn show_boxes(&mut self) {
        if let Some(options) = &mut self.training {
            options.boxes = true;
        }
    }

    pub fn state(&self) -> &MatchState {
        match &self.game {
            Game::Local(bout) => &bout.state,
            Game::Online(online) => online.session.state(),
        }
    }

    fn is_playback(&self) -> bool {
        matches!(&self.game, Game::Local(bout) if bout.is_playback())
    }

    pub fn open_pause(&mut self) {
        let items: &'static [Item] = match &self.game {
            Game::Online(_) => &ONLINE,
            Game::Local(_) if self.training.is_some() => &TRAINING,
            Game::Local(_) if self.is_playback() => &WATCHING,
            Game::Local(_) => &VERSUS,
        };
        self.pause = Some(Pause { items, list: List::new(items.len()), age: 0.0 });
    }

    /// Plays one tick, with everything that hangs on it. Allocates nothing.
    fn tick(&mut self, shared: &mut Shared) -> Result<bool, net::Error> {
        let Shared { content, devices, sound, store, timings, .. } = shared;
        let profiles = &store.settings.profiles;
        let rumble = store.settings.video.rumble;
        let running;
        match &mut self.game {
            Game::Local(bout) => {
                running = bout.tick(&content.game, |source, profile| devices.read(source, &profiles[profile]));
                self.resting = !running;
                if running {
                    let start = Instant::now();
                    self.view.tick(content, &bout.state, bout.events.as_slice());
                    sound.events(&content.game, &bout.state, bout.events.as_slice());
                    if let Some(timings) = timings {
                        timings.ai.push(bout.spent[0]);
                        timings.simulation.push(bout.spent[1]);
                        timings.view.push(start.elapsed());
                    }
                    if rumble {
                        for (i, driver) in bout.plan.drivers.iter().enumerate() {
                            if let Some(Driver::Human { source, .. }) = driver {
                                feel(devices, *source, i as u8, bout.events.as_slice());
                            }
                        }
                    }
                }
            }
            Game::Online(online) => {
                let Online { session, agreed, source, waiting_for, pace, notice, .. } = &mut **online;
                // The others go on playing behind our menu.
                let input = if self.pause.is_some() { Input::default() } else { devices.read(*source, &profiles[0]) };
                let me = session.me();
                let view = &mut self.view;
                let status = session.advance(&content.game, input, |state, events| {
                    view.tick(content, state, events.as_slice());
                    sound.events(&content.game, state, events.as_slice());
                    if rumble {
                        feel(devices, *source, me, events.as_slice());
                    }
                })?;
                session.settled(|tick, inputs| agreed.follow(&content.game, tick, inputs));
                self.resting = !status.ticked;
                *waiting_for = status.waiting_for;
                *pace = status.pace;
                for event in session.notices() {
                    *notice = Some((notice_text(&event), 4.0));
                }
                running = !session.finished();
            }
        }
        Ok(running)
    }

    /// Training: gives the chosen percent back once the partner is out of trouble.
    fn refill(&mut self) {
        let (Some(options), Game::Local(bout)) = (&self.training, &mut self.game) else { return };
        let partner = &mut bout.state.fighters[1];
        // What a dummy does between two combos.
        let calm = matches!(
            partner.action,
            Action::Idle | Action::Crouch | Action::Shield | Action::JumpSquat | Action::Air | Action::Land
        );
        self.calm = if calm { self.calm.saturating_add(1) } else { 0 };
        if options.hold && self.calm >= 40 {
            partner.percent = f32::from(options.percent);
        }
    }

    fn restart(&mut self, shared: &mut Shared) {
        let Game::Local(bout) = &mut self.game else { return };
        shared.sound.silence();
        bout.restart(&shared.content.game);
        if let Some(options) = &self.training {
            bout.state.fighters[1].percent = f32::from(options.percent);
        }
        self.view.reset(&bout.state);
        self.clock.restart();
        self.leave_menu(shared);
    }

    /// The buttons that closed a menu must not act in the match.
    fn leave_menu(&self, shared: &mut Shared) {
        let Shared { devices, store, .. } = shared;
        let profiles = &store.settings.profiles;
        match &self.game {
            Game::Local(bout) => {
                for (driver, fighter) in bout.plan.drivers.iter().zip(&bout.state.fighters) {
                    if let Some(Driver::Human { source, profile }) = *driver {
                        devices.leave_menu(source, &profiles[profile], fighter.input.raw());
                    }
                }
            }
            Game::Online(online) => {
                let me = usize::from(online.session.me());
                let before = online.session.state().fighters[me].input.raw();
                devices.leave_menu(online.source, &profiles[0], before);
            }
        }
    }

    /// Where the picture is between the last two ticks.
    fn alpha(&self) -> f32 {
        let frozen = self.training.as_ref().is_some_and(|o| o.frozen);
        if frozen || self.resting { 1.0 } else { self.clock.alpha() }
    }

    #[cfg(test)]
    pub fn plan(&self) -> &Plan {
        match &self.game {
            Game::Local(bout) => &bout.plan,
            Game::Online(online) => &online.agreed.plan,
        }
    }

    /// The moment on screen, in ticks.
    #[cfg(test)]
    pub fn moment(&self) -> f32 {
        self.state().tick as f32 - 1.0 + self.alpha()
    }

    /// Whether nobody plays with this key: a training shortcut gives way to the player's own binding.
    fn is_free_key(&self, shared: &Shared, key: Key) -> bool {
        !self.humans().any(|(source, profile)| match source {
            Source::Keys(seat) => shared.store.settings.profiles[profile].keys(seat).uses_key(key),
            Source::Pad(_) => false,
        })
    }

    /// The same for the Back button of this controller.
    fn is_free_button(&self, shared: &Shared, pad: &Pad) -> bool {
        !self.humans().any(|(source, profile)| {
            source == Source::Pad(pad.id)
                && shared.store.settings.profiles[profile].pad(pad.style).uses_button(PadButton::Back)
        })
    }

    fn humans(&self) -> impl Iterator<Item = (Source, usize)> + '_ {
        let drivers = match &self.game {
            Game::Local(bout) => bout.plan.drivers,
            Game::Online(_) => [None; PLAYERS],
        };
        drivers.into_iter().flatten().filter_map(|driver| match driver {
            Driver::Human { source, profile } => Some((source, profile)),
            _ => None,
        })
    }

    /// The shortcuts that work now, such as "F1 boxes · F2 freeze".
    pub fn shortcut_help(&self, shared: &Shared, wanted: &[(Key, &str)]) -> String {
        let back = shared.devices.pads.iter().find(|p| self.is_free_button(shared, p));
        let back = back.map(|p| PadButton::Back.label(p.style));
        // What Back does: the next frame of a frozen match, otherwise a reset.
        let on_pad = if self.training.is_some_and(|o| o.frozen) { Key::F3 } else { Key::F4 };
        let freezes = self.is_free_key(shared, Key::F2);
        let mut help: Vec<String> = Vec::new();
        for (key, what) in wanted {
            let free = self.is_free_key(shared, *key) && (*key != Key::F3 || freezes);
            let names = [free.then(|| key.label(shared.devices.layout)), back.filter(|_| *key == on_pad)];
            let names: Vec<&str> = names.into_iter().flatten().collect();
            if !names.is_empty() {
                help.push(format!("{} {what}", names.join(" or ")));
            }
        }
        help.join(" · ")
    }

    /// Keys and buttons that only exist in training mode.
    fn shortcuts(&mut self, shared: &mut Shared) {
        let mut pads = shared.devices.pads.iter().filter(|p| p.state.just_pressed() == Some(PadButton::Back));
        let back = pads.any(|p| self.is_free_button(shared, p));
        let key = shared.devices.keys.just_pressed().filter(|k| self.is_free_key(shared, *k));
        // Only F2 ends a freeze: without it, there is none.
        let stuck =
            self.training.is_some_and(|o| o.frozen || key == Some(Key::F3)) && !self.is_free_key(shared, Key::F2);
        let Some(options) = &mut self.training else { return };
        let mut reset = back && !options.frozen;
        self.advance |= back && options.frozen;
        match key {
            Some(Key::F1) => options.boxes = !options.boxes,
            Some(Key::F2) => options.frozen = !options.frozen,
            Some(Key::F3) => {
                options.frozen = true;
                self.advance = true;
            }
            Some(Key::F4) => reset = true,
            Some(Key::F5) => {
                let at = SPEEDS.iter().position(|s| *s == options.speed).unwrap_or(0);
                options.speed = SPEEDS[(at + 1) % SPEEDS.len()];
            }
            Some(Key::F6) => options.frame_data = !options.frame_data,
            _ => {}
        }
        options.frozen &= !stuck;
        if reset {
            self.restart(shared);
        }
    }

    fn overlay(&self) -> Overlay {
        match &self.training {
            Some(o) => Overlay {
                hitboxes: o.boxes,
                hurtboxes: o.boxes,
                ledges: o.boxes,
                trajectory: o.boxes,
                frames: o.frame_data,
                inputs: o.frame_data,
                combos: o.combos,
                no_hud: false,
            },
            None => Overlay::default(),
        }
    }

    /// Pauses when a player's controller disappears, and gives their place to the next free device that confirms.
    /// Returns true when a device took a place: its press must do nothing else.
    fn watch_controllers(&mut self, shared: &mut Shared) -> bool {
        let mut lost = None;
        let mut taken_over = false;
        match &mut self.game {
            Game::Online(online) => {
                online.adrift |= !shared.devices.is_connected(online.source);
                if online.adrift && online.source != shared.leader() {
                    online.source = shared.leader();
                    taken_over = true;
                }
            }
            Game::Local(bout) => {
                let used = bout.plan.drivers;
                let is_used = |s: Source| {
                    used.iter().any(|d| matches!(d, Some(Driver::Human { source, .. }) if s.overlaps(*source)))
                };
                for (i, driver) in used.into_iter().enumerate() {
                    let Some(Driver::Human { source, profile }) = driver else { continue };
                    if shared.devices.is_connected(source) {
                        continue;
                    }
                    let newcomer = shared
                        .devices
                        .sources()
                        .find(|(s, m)| (m.has(Menu::Confirm) || m.has(Menu::Start)) && !is_used(*s))
                        .map(|(s, _)| s);
                    match newcomer {
                        Some(source) => {
                            let controls = shared.controls(source, profile);
                            bout.set_driver(i, Driver::Human { source, profile }, controls);
                            taken_over = true;
                        }
                        None => lost = Some(i),
                    }
                    break;
                }
                let waits = self.training.is_some_and(|o| o.partner == Partner::Human)
                    && bout.plan.drivers[1] == Some(Driver::Dummy);
                if waits
                    && lost.is_none()
                    && let Some(driver) = second_player(&shared.devices, bout.plan.drivers[0])
                {
                    set_partner(bout, shared, driver);
                }
            }
        }
        if taken_over {
            self.leave_menu(shared);
        }
        if lost.is_some() && self.pause.is_none() {
            self.open_pause();
        }
        self.missing = lost;
        taken_over
    }

    fn pause_menu(&mut self, shared: &mut Shared, dt: f32) -> Go {
        let menu = shared.devices.menu();
        let Some(pause) = &mut self.pause else { return Go::Stay };
        pause.age += dt;
        let mut moved = pause.list.update(menu, dt);
        let item = pause.items[pause.list.cursor];
        let by = sideways(menu);
        let confirm = menu.has(Menu::Confirm);
        let mut go = Go::Stay;
        if by != 0 || confirm {
            moved |= self.adjust(shared, item, if by == 0 { 1 } else { by });
        }
        click(shared, menu, moved);
        if self.missing.is_some() {
            // Only leaving makes sense without the player.
            if !(confirm && item == Item::Leave) {
                return Go::Stay;
            }
        }
        let close = menu.has(Menu::Cancel) || menu.has(Menu::Pause);
        if close || (confirm && item == Item::Resume) {
            self.pause = None;
            self.leave_menu(shared);
        } else if confirm {
            match item {
                Item::Restart => {
                    if self.training.is_none()
                        && let Game::Local(bout) = &self.game
                        && !bout.is_playback()
                    {
                        let seed = shared.next_seed();
                        return Go::Fight(Box::new(bout.plan.clone().with_seed(seed)));
                    }
                    if self.is_playback() {
                        go = self.replay_again(shared);
                    } else {
                        self.restart(shared);
                    }
                    self.pause = None;
                }
                Item::Fighters => go = Go::Reselect,
                Item::Leave => go = self.exit(),
                _ => {}
            }
        }
        go
    }

    fn replay_again(&mut self, shared: &mut Shared) -> Go {
        shared.sound.silence();
        if let Game::Local(bout) = &mut self.game
            && let Some(replay) = bout.take_playback()
        {
            **bout = Bout::playback(&shared.content.game, replay);
            self.view.reset(&bout.state);
            self.clock.restart();
        }
        Go::Stay
    }

    fn exit(&self) -> Go {
        match &self.game {
            Game::Online(_) => Go::Online,
            Game::Local(bout) if bout.is_playback() => Go::Replays,
            Game::Local(_) => Go::Menu,
        }
    }

    /// Changes a training option. Returns whether something changed.
    fn adjust(&mut self, shared: &mut Shared, item: Item, by: i32) -> bool {
        let Some(o) = &mut self.training else { return false };
        let forward = by > 0;
        match item {
            Item::Boxes => o.boxes = !o.boxes,
            Item::FrameData => o.frame_data = !o.frame_data,
            Item::Combos => o.combos = !o.combos,
            Item::Speed => {
                let at = SPEEDS.iter().position(|s| *s == o.speed).unwrap_or(0) as i32;
                o.speed = SPEEDS[(at + by).rem_euclid(SPEEDS.len() as i32) as usize];
            }
            Item::Partner => {
                // Dummy, CPU 1 to 9, then a second player.
                let now = match o.partner {
                    Partner::Dummy => 0,
                    Partner::Cpu(level) => i32::from(level),
                    Partner::Human => 10,
                };
                o.partner = match (now + by).rem_euclid(11) {
                    0 => Partner::Dummy,
                    10 => Partner::Human,
                    level => Partner::Cpu(level as u8),
                };
            }
            Item::Stance => o.drill.stance = training::cycle(&STANCES, o.drill.stance, forward),
            Item::Influence => o.drill.influence = training::cycle(&INFLUENCES, o.drill.influence, forward),
            Item::Tech => o.drill.tech = training::cycle(&TECHS, o.drill.tech, forward),
            Item::AirDodge => o.drill.air_dodge = !o.drill.air_dodge,
            Item::Percent => o.percent = (i32::from(o.percent) + by * 10).rem_euclid(310) as u16,
            Item::Hold => o.hold = !o.hold,
            _ => return false,
        }
        let options = *o;
        if let Game::Local(bout) = &mut self.game {
            bout.dummy.drill = options.drill;
            if item == Item::Partner {
                let driver = match options.partner {
                    Partner::Dummy => Driver::Dummy,
                    Partner::Cpu(level) => Driver::Cpu(level),
                    // The dummy stands in until there is something to play with.
                    Partner::Human => second_player(&shared.devices, bout.plan.drivers[0]).unwrap_or(Driver::Dummy),
                };
                set_partner(bout, shared, driver);
            }
            if item == Item::Percent {
                bout.state.fighters[1].percent = f32::from(options.percent);
            }
        }
        true
    }

    /// Why an online match stops before its end: nobody is left to play against. Once it is decided, it plays out.
    fn abandoned(&self) -> Option<String> {
        let Game::Online(online) = &self.game else { return None };
        let undecided = matches!(self.state().phase, Phase::Countdown | Phase::Fight);
        let alone = online.session.opponents() == 0;
        (undecided && alone).then(|| {
            online.notice.as_ref().map_or_else(|| "everyone left the match".to_string(), |(text, _)| text.clone())
        })
    }

    fn finish(&mut self) -> Go {
        match &mut self.game {
            Game::Local(bout) if bout.is_playback() => Go::Replays,
            Game::Local(bout) => {
                let replay = bout.finished_replay();
                Go::Results(Box::new(Outcome { plan: bout.plan.clone(), state: bout.state, replay, online: false }))
            }
            Game::Online(online) => {
                let bout = &mut online.agreed;
                let replay = bout.finished_replay().filter(|_| bout.is_over());
                let state = if bout.is_over() { bout.state } else { *online.session.state() };
                Go::Results(Box::new(Outcome { plan: bout.plan.clone(), state, replay, online: true }))
            }
        }
    }
}

/// Training: the partner on the first device that is not the player's.
fn second_player(devices: &Devices, player: Option<Driver>) -> Option<Driver> {
    let taken = |s: &Source| matches!(player, Some(Driver::Human { source, .. }) if s.overlaps(source));
    let free = devices.sources().map(|(s, _)| s).filter(|s| !taken(s));
    // Two players rarely share a keyboard when there is a controller.
    let source = free.min_by_key(|s| matches!(s, Source::Keys(_)))?;
    Some(Driver::Human { source, profile: 1 })
}

fn set_partner(bout: &mut Bout, shared: &Shared, driver: Driver) {
    let controls = match driver {
        Driver::Human { source, profile } => shared.controls(source, profile),
        Driver::Cpu(_) | Driver::Dummy => Controls::default(),
    };
    bout.set_driver(1, driver, controls);
}

/// Rumble for the hits a player gives and takes.
fn feel(devices: &mut Devices, source: Source, me: u8, events: &[Event]) {
    for event in events {
        match *event {
            Event::Hit { victim, damage, hitlag, .. } if victim == me => {
                devices.rumble(source, 0.25 + damage / 25.0, 60 + 12 * u32::from(hitlag));
            }
            Event::Hit { attacker, damage, .. } if attacker == me => devices.rumble(source, 0.1 + damage / 50.0, 70),
            Event::Knockout { fighter, .. } if fighter == me => devices.rumble(source, 1.0, 400),
            Event::ShieldBroken { fighter, .. } if fighter == me => devices.rumble(source, 0.9, 350),
            _ => {}
        }
    }
}

fn notice_text(notice: &net::Notice) -> String {
    match notice {
        net::Notice::Interrupted { player, .. } => format!("P{} is not answering", player + 1),
        net::Notice::Resumed { player } => format!("P{} is back", player + 1),
        net::Notice::Left { player } => format!("P{} left the match", player + 1),
        net::Notice::Lost { player } => format!("P{} was disconnected", player + 1),
    }
}

impl Page for Play {
    fn name(&self) -> &'static str {
        "match"
    }

    fn reads_ticks(&self) -> bool {
        self.pause.is_none() || matches!(self.game, Game::Online(_))
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let taken_over = self.watch_controllers(shared);
        let online = matches!(self.game, Game::Online(_));
        if self.pause.is_some() && !online {
            return if taken_over { Go::Stay } else { self.pause_menu(shared, time.dt) };
        }
        let speed = match (&self.game, &self.training) {
            (Game::Online(online), _) => (FULL_SPEED as f32 / online.pace.max(0.5)).round() as u32,
            (_, Some(options)) if !options.frozen => options.speed * FULL_SPEED / 100,
            _ => FULL_SPEED,
        };
        let mut go = Go::Stay;
        for _ in 0..self.clock.advance(time.elapsed, speed) {
            (time.pump)(&mut shared.devices);
            shared.devices.tick(TICK);
            // Until the match has really moved.
            self.resting = true;
            let taken_over = online && self.watch_controllers(shared);
            if self.pause.is_some() {
                if !taken_over {
                    go = self.pause_menu(shared, TICK);
                }
            } else if shared.devices.menu().has(Menu::Pause) {
                shared.sound.play(Sound::MenuConfirm);
                self.open_pause();
                if !online {
                    break;
                }
            }
            if !matches!(go, Go::Stay) {
                return go;
            }
            self.shortcuts(shared);
            let frozen = self.training.as_ref().is_some_and(|o| o.frozen);
            if frozen && !std::mem::take(&mut self.advance) {
                continue;
            }
            self.advanced = frozen;
            match self.tick(shared) {
                Ok(true) => {
                    if let Some(reason) = self.abandoned() {
                        shared.notice = Some(reason);
                        return Go::Online;
                    }
                }
                Ok(false) => return self.finish(),
                // The others may leave first once the match is over: its result stands.
                Err(_) if self.state().phase == Phase::Over => return self.finish(),
                Err(e) => {
                    shared.notice = Some(e.to_string());
                    return Go::Online;
                }
            }
            self.refill();
        }
        if let Game::Online(online) = &mut self.game
            && let Some((_, left)) = &mut online.notice
        {
            *left -= time.dt;
            if *left <= 0.0 {
                online.notice = None;
            }
        }
        go
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let still = self.pause.is_some() && !matches!(self.game, Game::Online(_));
        let frozen = self.training.as_ref().is_some_and(|o| o.frozen);
        let alpha = self.alpha();
        let speed = self.training.as_ref().map_or(1.0, |o| o.speed as f32 / 100.0);
        let dt = match std::mem::take(&mut self.advanced) {
            _ if still => 0.0,
            true => TICK,
            false if frozen => 0.0,
            false => canvas.dt * speed,
        };
        let mut overlay = self.overlay();
        if still {
            // The plates and the frame data would show through the menu's own text.
            overlay = Overlay { no_hud: true, frames: false, inputs: false, combos: false, ..overlay };
        }
        self.view.frame(&shared.content, alpha, dt, canvas.size, &overlay, list);
        ui::overlay(list);
        let mut ui = Ui::new(list, &shared.content.atlas, &shared.scenery, canvas.age);
        self.banner(&mut ui, shared);
        if let Some(pause) = &self.pause {
            self.draw_pause(&mut ui, shared, pause);
        }
    }

    fn focus_lost(&mut self) {
        if self.pause.is_none() && !matches!(self.game, Game::Online(_)) && !self.is_playback() {
            self.open_pause();
        }
    }

    #[cfg(test)]
    fn play(&self) -> Option<&Play> {
        Some(self)
    }
}

impl Play {
    /// One line at the top for what the match itself cannot say.
    fn banner(&self, ui: &mut Ui, shared: &Shared) {
        let line = |ui: &mut Ui, text: &str| {
            let half = ui.width(text, 54.0) * 0.5 + 60.0;
            ui.stroke([-half, -598.0], [half, -602.0], 44.0, 1.0, 5.0, Tint::Ink, [0.0, 0.15]);
            ui.text(text, [0.0, -582.0], 54.0, Align::Center, Tint::Paper);
        };
        match &self.game {
            Game::Local(bout) if bout.diverged.is_some() => line(ui, "This replay no longer matches the original"),
            Game::Local(_) if self.training.as_ref().is_some_and(|o| o.frozen) => {
                let help = self.shortcut_help(shared, &[(Key::F3, "next frame"), (Key::F2, "resume")]);
                line(ui, &format!("Frozen · {help}"))
            }
            Game::Online(online) => match (online.waiting_for, &online.notice) {
                (Some(player), _) => {
                    let names = ["Waiting for P1", "Waiting for P2", "Waiting for P3", "Waiting for P4"];
                    line(ui, names.get(usize::from(player)).unwrap_or(&"Waiting"));
                }
                (None, Some((text, _))) => line(ui, text),
                (None, None) => {}
            },
            Game::Local(_) => {}
        }
    }

    pub fn second_player_name(&self) -> &'static str {
        match self.humans().nth(1) {
            Some((Source::Pad(_), _)) => "Player 2 · controller",
            Some((Source::Keys(_), _)) => "Player 2 · keyboard",
            None => "Player 2 · no controller",
        }
    }

    fn draw_pause(&self, ui: &mut Ui, shared: &Shared, pause: &Pause) {
        ui.age = pause.age;
        ui.list.alpha = 0.72 * ease_out(pause.age / 0.12);
        ui.list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
        ui.list.reset();
        ui.title(if self.training.is_some() { "Training" } else { "Pause" });
        let training = self.training.unwrap_or_default();
        let long = pause.items.len() > 6;
        let (step, size) = if long { (69.0, 54.0) } else { (150.0, 110.0) };
        let rows =
            Rows { left: -760.0, right: 760.0, top: if long { -390.0 } else { -230.0 }, step, size, list: &pause.list };
        let on = |b: bool| Some(if b { "On" } else { "Off" }.to_string());
        for (i, item) in pause.items.iter().enumerate() {
            let (label, value) = match item {
                Item::Resume => ("Resume", None),
                Item::Restart => (if self.training.is_some() { "Reset positions" } else { "Restart" }, None),
                Item::Boxes => ("Hitboxes", on(training.boxes)),
                Item::FrameData => ("Frame data", on(training.frame_data)),
                Item::Combos => ("True combo counter", on(training.combos)),
                Item::Speed => ("Speed", Some(format!("{}%", training.speed))),
                Item::Partner => (
                    "Partner",
                    Some(match training.partner {
                        Partner::Dummy => "Dummy".to_string(),
                        Partner::Cpu(level) => format!("CPU {level}"),
                        Partner::Human => self.second_player_name().to_string(),
                    }),
                ),
                Item::Stance => ("Dummy stance", Some(training::label(&STANCES, training.drill.stance).to_string())),
                Item::Influence => {
                    ("Dummy DI", Some(training::label(&INFLUENCES, training.drill.influence).to_string()))
                }
                Item::Tech => ("Dummy tech", Some(training::label(&TECHS, training.drill.tech).to_string())),
                Item::AirDodge => ("Dummy air dodge", on(training.drill.air_dodge)),
                Item::Percent => ("Partner damage", Some(format!("{}%", training.percent))),
                Item::Hold => ("Keep that damage", on(training.hold)),
                Item::Fighters => ("Fighters", None),
                Item::Leave => {
                    (if matches!(self.game, Game::Online { .. }) { "Leave the match" } else { "Leave" }, None)
                }
            };
            ui.row(&rows, i, label, value.as_deref(), true);
        }
        if let Some(player) = self.missing {
            let text = format!("P{} lost the controller · press confirm on another one", player + 1);
            ui.text(&text, [0.0, 668.0], 52.0, Align::Center, Tint::Ink);
        } else if self.training.is_some() {
            let hint = self.shortcut_help(shared, &SHORTCUTS);
            ui.text(&hint, [0.0, 668.0], 42.0, Align::Center, Tint::Wash);
        } else {
            ui.prompts(&shared.devices, &[(Menu::Confirm, "Choose"), (Menu::Cancel, "Resume")]);
        }
    }
}
