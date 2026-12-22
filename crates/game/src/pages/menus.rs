//! Title, main menu, rules and stage select.

use super::{Page, click, overlay_sheet, sheet, sideways};
use crate::app::{Canvas, Go, Shared, Time};
use crate::bout::Plan;
use crate::portrait::Portrait;
use crate::settings::{LAUNCH_RATES, MAX_MINUTES, MAX_STOCKS};
use crate::ui::{List, Rows, Tint, ease_out};
use audio::Sound;
use draw::{Align, DrawList};
use input::Menu;
use sim::data::Anim;
use view::{Overlay, PlayerLook, View};

#[derive(Debug)]
pub struct Title {
    fighters: Vec<Portrait>,
}

impl Title {
    pub fn new(shared: &Shared) -> Title {
        let count = shared.content.fighters.len().min(2);
        Title { fighters: (0..count).map(|f| Portrait::new(&shared.content, f, Anim::Idle)).collect() }
    }
}

impl Page for Title {
    fn name(&self) -> &'static str {
        "title"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        for fighter in &mut self.fighters {
            fighter.update(&shared.content, time.dt);
        }
        let menu = shared.devices.menu();
        if menu.has(Menu::Confirm) || menu.has(Menu::Start) {
            shared.sound.play(Sound::MenuStart);
            return Go::Menu;
        }
        if menu.has(Menu::Cancel) { Go::Quit } else { Go::Stay }
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(1.0);
        // The same scale for both, under the logo.
        let scale = self.fighters.iter().map(|f| f.fit(1050.0, 860.0)).fold(f32::MAX, f32::min);
        for (i, fighter) in self.fighters.iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            ui.list.pigments[i] = shared.content.fighters[i].palettes[0].pigment;
            fighter.draw_centred(&shared.content, ui.list, [side * 700.0, 500.0], scale, -side, i as u8);
        }
        let p = ease_out(canvas.age / 0.5);
        ui.banner([0.0, -545.0], [1560.0, 260.0], p);
        ui.faded_text("LIVING INK", [-55.0, -473.0], 205.0, Align::Center, Tint::Paper, p);
        // Breathes slowly, never disappears.
        let glow = 0.75 + 0.25 * (canvas.clock * 2.4).sin();
        let button = crate::devices::prompt(&shared.devices, shared.devices.last_used(), Menu::Confirm);
        ui.faded_text(&format!("Press {button}"), [0.0, 610.0], 76.0, Align::Center, Tint::Ink, glow * p);
    }
}

const ENTRIES: [(&str, &str); 7] = [
    ("Versus", "Two to four fighters, players or CPU"),
    ("Training", "Boxes, frame data, slow motion"),
    ("Online", "Host a match or join by address"),
    ("Replays", "Watch saved matches"),
    ("Rules", "Stocks, time, Final Smash"),
    ("Options", "Video, sound, controls"),
    ("Quit", "Back to the desktop"),
];

#[derive(Debug)]
pub struct MainMenu {
    list: List,
    fighter: Portrait,
}

impl MainMenu {
    pub fn new(shared: &Shared) -> MainMenu {
        let fighter = (shared.seed % shared.content.fighters.len().max(1) as u64) as usize;
        MainMenu { list: List::new(ENTRIES.len()), fighter: Portrait::new(&shared.content, fighter, Anim::Idle) }
    }
}

impl Page for MainMenu {
    fn name(&self) -> &'static str {
        "menu"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        self.fighter.update(&shared.content, time.dt);
        let menu = shared.devices.menu();
        let moved = self.list.update(menu, time.dt);
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            return Go::Title;
        }
        if !(menu.has(Menu::Confirm) || menu.has(Menu::Start)) {
            return Go::Stay;
        }
        match self.list.cursor {
            0 => Go::Select { training: false },
            1 => Go::Select { training: true },
            2 => Go::Online,
            3 => Go::Replays,
            4 => Go::Rules,
            5 => Go::Options,
            _ => Go::Quit,
        }
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(1.0);
        let look = &shared.content.fighters[self.fighter.fighter];
        ui.list.pigments[0] = look.palettes[0].pigment;
        let scale = self.fighter.fit(1400.0, 1120.0);
        self.fighter.draw_centred(&shared.content, ui.list, [560.0, 520.0], scale, -1.0, 0);
        let rows = Rows { left: -1100.0, right: -260.0, top: -400.0, step: 142.0, size: 116.0, list: &self.list };
        for (i, (label, _)) in ENTRIES.iter().enumerate() {
            ui.row(&rows, i, label, None, true);
        }
        ui.text(ENTRIES[self.list.cursor].1, [-1150.0, 590.0], 48.0, Align::Left, Tint::Wash);
        ui.prompts(&shared.devices, &[(Menu::Confirm, "Choose"), (Menu::Cancel, "Back")]);
    }
}

#[derive(Debug)]
pub struct RulesPage {
    list: List,
}

impl RulesPage {
    pub fn new() -> RulesPage {
        RulesPage { list: List::new(4) }
    }
}

impl Page for RulesPage {
    fn name(&self) -> &'static str {
        "rules"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let menu = shared.devices.menu();
        let mut moved = self.list.update(menu, time.dt);
        let by = sideways(menu);
        if by != 0 {
            let r = &mut shared.store.settings.rules;
            match self.list.cursor {
                0 => r.stocks = wrap(r.stocks.into(), by, 1, MAX_STOCKS.into()) as u8,
                1 => r.minutes = wrap(r.minutes.into(), by, 0, MAX_MINUTES.into()) as u8,
                2 => r.final_smash = !r.final_smash,
                _ => {
                    let (low, high) = (i32::from(*LAUNCH_RATES.start()), i32::from(*LAUNCH_RATES.end()));
                    r.launch_rate = (i32::from(r.launch_rate) + by * 10).clamp(low, high) as u16;
                }
            }
            moved = true;
        }
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) || menu.has(Menu::Confirm) || menu.has(Menu::Start) {
            shared.save();
            return Go::Menu;
        }
        Go::Stay
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.7);
        ui.title("Rules");
        let r = &shared.store.settings.rules;
        let time = if r.minutes == 0 { "No limit".to_string() } else { format!("{}:00", r.minutes) };
        let rows = Rows { left: -760.0, right: 760.0, top: -230.0, step: 170.0, size: 104.0, list: &self.list };
        ui.row(&rows, 0, "Stocks", Some(&r.stocks.to_string()), true);
        ui.row(&rows, 1, "Time", Some(&time), true);
        ui.row(&rows, 2, "Final Smash", Some(if r.final_smash { "On" } else { "Off" }), true);
        ui.row(&rows, 3, "Launch rate", Some(&format!("{}%", r.launch_rate)), true);
        ui.prompts(&shared.devices, &[(Menu::Confirm, "Done")]);
    }
}

fn wrap(value: i32, by: i32, low: i32, high: i32) -> i32 {
    low + (value - low + by).rem_euclid(high - low + 1)
}

#[derive(Debug)]
pub struct Stages {
    list: List,
    /// The start of a match on each stage, with the chosen fighters.
    views: Vec<View>,
}

impl Stages {
    pub fn new(shared: &Shared) -> Stages {
        // One more line than there are stages, for a random one.
        let mut list = List::across(shared.content.stages.len() + 1);
        list.cursor = usize::from(shared.stage).min(list.len() - 1);
        list.settle();
        let views = (0..shared.content.stages.len()).map(|stage| {
            let plan = plan(shared, stage as u8, 0).unwrap_or_else(Plan::empty);
            let state = sim::new_match(&shared.content.game, &plan.setup);
            let looks = plan.palettes.map(|palette| PlayerLook { palette, tag: String::new() });
            View::new(&shared.content, &state, &looks)
        });
        Stages { views: views.collect(), list }
    }
}

impl Page for Stages {
    fn name(&self) -> &'static str {
        "stages"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let menu = shared.devices.menu();
        let moved = self.list.update(menu, time.dt);
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            return Go::Reselect;
        }
        if !(menu.has(Menu::Confirm) || menu.has(Menu::Start)) {
            return Go::Stay;
        }
        shared.stage = self.list.cursor as u8;
        let stage = shared.stage_for(shared.stage);
        let seed = shared.next_seed();
        plan(shared, stage, seed).map_or(Go::Menu, |plan| Go::Fight(Box::new(plan)))
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = if let Some(view) = self.views.get_mut(self.list.cursor) {
            let overlay = Overlay { no_hud: true, ..Overlay::default() };
            view.frame(&shared.content, 1.0, canvas.dt, canvas.size, &overlay, list);
            overlay_sheet(shared, list, canvas)
        } else {
            let mut ui = sheet(shared, list, canvas);
            ui.backdrop(1.0);
            ui
        };
        ui.title("Stage");
        let titles = shared.content.stages.iter().map(|s| s.title.as_str()).chain(["Random"]);
        let step = 2280.0 / self.list.len() as f32;
        for (i, title) in titles.enumerate() {
            let left = -1090.0 + step * i as f32;
            let size = 92.0 * ((step - 150.0) / ui.width(title, 92.0).max(1.0)).min(1.0);
            let rows = Rows { left, right: left + step - 120.0, top: 550.0, step: 0.0, size, list: &self.list };
            ui.row(&rows, i, title, None, true);
        }
        let r = &shared.store.settings.rules;
        if !shared.lobby.as_ref().is_some_and(|l| l.training) {
            let time = if r.minutes == 0 { "no time limit".to_string() } else { format!("{}:00", r.minutes) };
            let stocks = if r.stocks == 1 { "1 stock".to_string() } else { format!("{} stocks", r.stocks) };
            ui.text(&format!("{stocks} · {time}"), [1170.0, 668.0], 48.0, Align::Right, Tint::Ink);
        }
        ui.prompts(&shared.devices, &[(Menu::Confirm, "Fight"), (Menu::Cancel, "Back")]);
    }
}

/// The match the lobby asks for.
fn plan(shared: &Shared, stage: u8, seed: u64) -> Option<Plan> {
    let lobby = shared.lobby.as_ref()?;
    let mut rules = shared.store.settings.rules.rules();
    rules.players = lobby.open_slots() as u8;
    rules.training = lobby.training;
    Some(Plan::new(lobby, stage, rules, seed, &shared.devices, &shared.store.settings.profiles))
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn values_wrap_inside_their_range() {
        assert_eq!((wrap(1, -1, 1, 9), wrap(9, 1, 1, 9), wrap(0, -1, 0, 20)), (9, 1, 20));
    }
}
