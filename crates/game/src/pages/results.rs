//! After a match: ranking, statistics, saving the replay. And the list of saved replays.

use super::{Page, click, fighter_name, sheet};
use crate::app::{Canvas, Go, Shared, Time};
use crate::bout::{Driver, Plan};
use crate::paths;
use crate::portrait::Portrait;
use crate::replay::Replay;
use crate::standings::{is_draw, standings};
use crate::ui::{List, Rows, Tint};
use audio::Sound;
use draw::{Align, DrawList};
use input::Menu;
use sim::MatchState;
use sim::data::Anim;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// What is left of a finished match.
#[derive(Debug)]
pub struct Outcome {
    pub plan: Plan,
    pub state: MatchState,
    pub replay: Option<Replay>,
    /// Played online: another match starts from a new lobby.
    pub online: bool,
}

#[derive(Debug)]
pub struct Results {
    outcome: Outcome,
    /// Player and rank, best first.
    ranking: Vec<(usize, usize)>,
    portraits: Vec<Portrait>,
    list: List,
    message: Option<String>,
    started: bool,
    saved: bool,
}

const CHOICES: [&str; 4] = ["Rematch", "Save replay", "Fighters", "Main menu"];

impl Results {
    pub fn new(shared: &Shared, outcome: Outcome) -> Results {
        let ranking = standings(&outcome.state);
        let portraits = ranking
            .iter()
            .map(|&(player, rank)| {
                let pose = match rank {
                    1 => Anim::Victory,
                    2 => Anim::Defeat,
                    3 => Anim::Dizzy,
                    _ => Anim::Crouch,
                };
                Portrait::new(&shared.content, usize::from(outcome.state.fighters[player].def), pose)
            })
            .collect();
        Results {
            outcome,
            ranking,
            portraits,
            list: List::across(CHOICES.len()),
            message: None,
            started: false,
            saved: false,
        }
    }

    /// The player to celebrate. Nobody after a draw.
    fn winner(&self) -> Option<usize> {
        let state = &self.outcome.state;
        let winner = usize::from(state.winner);
        (!is_draw(state) && winner < state.players()).then_some(winner)
    }

    #[cfg(test)]
    pub fn frame(&self) -> f32 {
        self.portraits[0].frame()
    }

    fn save(&mut self, shared: &Shared) {
        let Some(replay) = &self.outcome.replay else {
            let why = if self.saved { "Already saved" } else { "This match was not recorded" };
            self.message = Some(why.to_string());
            return;
        };
        let names: Vec<&str> =
            replay.setup.entrants.iter().flatten().map(|e| fighter_name(&shared.content, e.fighter)).collect();
        let name = format!("{} {}.inkreplay", stamp(SystemTime::now()), names.join(" - "));
        let written = shared
            .replay_dir
            .as_ref()
            .ok_or("no user folder on this system".to_string())
            .and_then(|dir| paths::write_atomic(&dir.join(name), &replay.to_bytes()).map_err(|e| e.to_string()));
        self.message = Some(match written {
            Ok(()) => {
                self.outcome.replay = None;
                self.saved = true;
                "Replay saved".to_string()
            }
            Err(e) => format!("Not saved: {e}"),
        });
    }
}

impl Page for Results {
    fn name(&self) -> &'static str {
        "results"
    }

    #[cfg(test)]
    fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        if self.started {
            // Real time, unlike `dt` after a slow frame: the cheer is timed to the animation.
            for p in &mut self.portraits {
                p.update(&shared.content, time.elapsed.as_secs_f32());
            }
        } else {
            // The time elapsed so far went into opening the page: the animation and its sound start now.
            self.started = true;
            if let Some(winner) = self.winner() {
                let fighter = self.outcome.state.fighters[winner].def;
                shared.sound.cheer(fighter_name(&shared.content, fighter));
            }
        }
        let menu = shared.devices.menu();
        let moved = self.list.update(menu, time.dt);
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            if self.outcome.online {
                return Go::Online;
            }
            return Go::Reselect;
        }
        if !(menu.has(Menu::Confirm) || menu.has(Menu::Start)) {
            return Go::Stay;
        }
        match self.list.cursor {
            0 if self.outcome.online => Go::OnlineAgain,
            2 if self.outcome.online => Go::Online,
            0 => {
                let seed = shared.next_seed();
                Go::Fight(Box::new(self.outcome.plan.clone().with_seed(seed)))
            }
            1 => {
                self.save(shared);
                Go::Stay
            }
            2 => Go::Reselect,
            _ => Go::Menu,
        }
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.4);
        let state = &self.outcome.state;
        for (i, palette) in self.outcome.plan.palettes.iter().enumerate().take(state.players()) {
            let look = &shared.content.fighters[usize::from(state.fighters[i].def)];
            ui.list.pigments[i] = look.palettes[usize::from(*palette) % look.palettes.len()].pigment;
        }
        let winner = self.winner();
        // The winner takes the whole height on the left, and the headline stands above the others.
        let first = if winner.is_some() { 1.9 } else { 1.0 };
        let columns = self.ranking.len() as f32 - 1.0 + first;
        let width = (2400.0 / columns).min(620.0);
        let mut right = -width * columns * 0.5;
        match winner {
            Some(winner) => {
                let name = fighter_name(&shared.content, state.fighters[winner].def);
                ui.title_at(right + width * first + 40.0, &format!("{name} wins!"));
            }
            None => ui.title("Draw"),
        }
        let mut largest = f32::MAX;
        for (place, (&(player, rank), portrait)) in self.ranking.iter().zip(&self.portraits).enumerate() {
            let width = if place == 0 { width * first } else { width };
            let x = right + width * 0.5;
            right += width;
            let p = ui.enter(place * 3);
            let feet = 130.0 + (1.0 - p) * 60.0;
            ui.brush([x - 190.0, feet + 6.0], [x + 200.0, feet], 24.0, p, place as f32, Tint::Pigment(player as u8));
            let celebrated = place == 0 && winner.is_some();
            let scale = portrait.fit(width - 20.0, if celebrated { 800.0 } else { 590.0 }).min(largest);
            if celebrated {
                largest = scale * 0.72;
            }
            portrait.draw_centred(&shared.content, ui.list, [x, feet], scale, 1.0, player as u8);
            let who = match self.outcome.plan.drivers[player] {
                Some(Driver::Cpu(level)) => format!("{rank}. CPU {level}"),
                _ => format!("{rank}. P{}", player + 1),
            };
            ui.faded_text(&who, [x, 226.0], 84.0, Align::Center, Tint::Ink, p);
            let stats = &state.fighters[player].stats;
            let lines = [
                ("KOs", stats.kos.to_string()),
                ("Falls", stats.falls.to_string()),
                ("Self-destructs", stats.self_destructs.to_string()),
                ("Damage dealt", format!("{:.1}%", stats.dealt)),
                ("Damage taken", format!("{:.1}%", stats.taken)),
            ];
            let half = (width * 0.5 - 36.0).min(250.0);
            for (i, (label, value)) in lines.iter().enumerate() {
                let y = 286.0 + i as f32 * 47.0;
                ui.faded_text(label, [x - half, y], 42.0, Align::Left, Tint::Wash, p);
                ui.faded_text(value, [x + half, y], 42.0, Align::Right, Tint::Ink, p);
            }
        }
        for (i, label) in CHOICES.iter().enumerate() {
            let left = -1130.0 + 580.0 * i as f32;
            let rows = Rows { left, right: left + 440.0, top: 565.0, step: 0.0, size: 74.0, list: &self.list };
            ui.row(&rows, i, label, None, i != 1 || self.outcome.replay.is_some());
        }
        ui.prompts(&shared.devices, &[(Menu::Confirm, "Choose")]);
        if let Some(message) = &self.message {
            ui.text(message, [1170.0, 668.0], 48.0, Align::Right, Tint::Ink);
        }
    }
}

/// Date and time in UTC, sortable by name: 2026-12-22 15-04-05.
fn stamp(now: SystemTime) -> String {
    let seconds = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, time) = (seconds / 86_400, seconds % 86_400);
    // Days since 0000-03-01, in eras of 400 years (Howard Hinnant's civil_from_days).
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}-{:02}-{:02}", time / 3600, time / 60 % 60, time % 60)
}

const SHOWN: usize = 9;

#[derive(Debug)]
pub struct Replays {
    files: Vec<PathBuf>,
    list: List,
    message: Option<String>,
}

impl Replays {
    pub fn new(shared: &Shared) -> Replays {
        let mut files: Vec<PathBuf> = shared
            .replay_dir
            .iter()
            .filter_map(|dir| std::fs::read_dir(dir).ok())
            .flatten()
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "inkreplay"))
            .collect();
        // The date starts the name: newest first.
        files.sort_unstable_by(|a, b| b.cmp(a));
        Replays { list: List::new(files.len()), files, message: None }
    }
}

/// Reads a replay for this version of the game.
pub fn load(path: &Path, shared: &Shared) -> Result<Replay, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Replay::from_bytes(&bytes, &shared.content.game, shared.fingerprint).map_err(|e| e.to_string())
}

impl Page for Replays {
    fn name(&self) -> &'static str {
        "replays"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let menu = shared.devices.menu();
        let moved = self.list.update(menu, time.dt);
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            return Go::Menu;
        }
        if (menu.has(Menu::Confirm) || menu.has(Menu::Start))
            && let Some(path) = self.files.get(self.list.cursor)
        {
            match load(path, shared) {
                Ok(replay) => return Go::Watch(Box::new(replay)),
                Err(e) => {
                    shared.sound.play(Sound::MenuBack);
                    self.message = Some(e);
                }
            }
        }
        Go::Stay
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.6);
        ui.title("Replays");
        if self.files.is_empty() {
            ui.text("No replay yet", [0.0, 0.0], 100.0, Align::Center, Tint::Ink);
            ui.text("Save one from the results of a match", [0.0, 90.0], 56.0, Align::Center, Tint::Wash);
        }
        // Keeps the cursor in the middle of a long list.
        let first = self.list.cursor.saturating_sub(SHOWN / 2).min(self.files.len().saturating_sub(SHOWN));
        let step = 108.0;
        let top = -370.0 - step * first as f32;
        let rows = Rows { left: -1000.0, right: 1000.0, top, step, size: 66.0, list: &self.list };
        for (i, path) in self.files.iter().enumerate().skip(first).take(SHOWN) {
            let name = path.file_stem().map(|n| n.to_string_lossy()).unwrap_or_default();
            ui.row(&rows, i, &name, None, true);
        }
        ui.prompts(&shared.devices, &[(Menu::Confirm, "Watch"), (Menu::Cancel, "Back")]);
        if let Some(message) = &self.message {
            ui.text(message, [1170.0, 668.0], 48.0, Align::Right, Tint::Ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn stamps_are_calendar_dates() {
        let at = |s| stamp(UNIX_EPOCH + Duration::from_secs(s));
        assert_eq!(at(0), "1970-01-01 00-00-00");
        assert_eq!(at(951_782_400), "2000-02-29 00-00-00");
        assert_eq!(at(1_798_761_599), "2026-12-31 23-59-59");
    }
}
