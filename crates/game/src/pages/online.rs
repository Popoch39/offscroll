//! Online play by address: host or join, choose, then start together.

use super::{Page, click, fighter_name, sheet, sideways};
use crate::app::{Canvas, Go, Shared, Time};
use crate::lobby::PALETTES;
use crate::settings::PLAYERS;
use crate::setup;
use crate::ui::{List, Rows, Tint};
use audio::Sound;
use draw::{Align, DrawList};
use input::{Key, Menu, MenuSet};
use net::{Identity, Lobby, Player, Stage};
use sim::input::Controls;
use std::cmp::Ordering;

/// Painted keyboard, so an address can be typed with a controller. The last key erases.
const KEYS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl.", "zxcvbnm-:<"];
const LONGEST: usize = 64;

#[derive(Debug)]
enum Step {
    Choose(List),
    Address { row: usize, column: usize },
    Lobby { lobby: Box<Lobby>, me: Player, list: List, stage: u8 },
}

/// Whether two seats would be painted alike.
fn clash(pigments: &[[u8; PALETTES as usize]], seats: &[Option<Player>; PLAYERS]) -> bool {
    let colour = |p: &Player| pigments[usize::from(p.fighter)][usize::from(p.palette % PALETTES)];
    let mut seats = seats.iter().flatten();
    std::iter::from_fn(|| seats.next().map(|p| seats.clone().any(|q| colour(p) == colour(q)))).any(|same| same)
}

/// Nearest palette from `start` whose pigment no other seat has.
fn free_palette(
    pigments: &[[u8; PALETTES as usize]],
    seats: &[Option<Player>; PLAYERS],
    mine: Option<u8>,
    me: Player,
    start: u8,
    by: i32,
) -> u8 {
    let others = |palette: u8| {
        let colour = pigments[usize::from(me.fighter)][usize::from(palette)];
        seats.iter().enumerate().filter(|(i, _)| Some(*i as u8) != mine).any(|(_, p)| {
            p.is_some_and(|p| pigments[usize::from(p.fighter)][usize::from(p.palette % PALETTES)] == colour)
        })
    };
    let count = i32::from(PALETTES);
    let step = |n: i32| (i32::from(start) + n * by).rem_euclid(count) as u8;
    (0..count).map(step).find(|p| !others(*p)).unwrap_or(start % PALETTES)
}

#[derive(Debug)]
pub struct Online {
    step: Step,
    pigments: Vec<[u8; PALETTES as usize]>,
    message: Option<String>,
}

impl Online {
    pub fn new(shared: &mut Shared) -> Online {
        Online {
            step: Step::Choose(List::new(3)),
            pigments: setup::pigments(&shared.content),
            message: shared.notice.take(),
        }
    }

    /// Opens or joins the last lobby once more. The host may take a moment to be back: a failed try can be repeated.
    pub fn again(shared: &mut Shared) -> Online {
        let mut page = Online::new(shared);
        let Some((hosted, player)) = shared.last_lobby else { return page };
        let me = Player { ready: false, ..Player { controls: Self::controls(shared), ..player } };
        let identity = Self::identity(shared);
        let lobby = if hosted {
            Lobby::host(shared.port, identity, me)
        } else {
            Lobby::join(&shared.store.settings.address, identity, me)
        };
        page.enter(shared, lobby, me);
        page
    }

    fn identity(shared: &Shared) -> Identity {
        Identity::new(env!("BUILD_ID"), shared.content.hash, &shared.content.game)
    }

    /// Of the device that would play if the match started now.
    fn controls(shared: &Shared) -> Controls {
        shared.controls(shared.leader(), 0)
    }

    fn me(shared: &Shared) -> Player {
        Player { controls: Self::controls(shared), ..Player::default() }
    }

    fn enter(&mut self, shared: &Shared, lobby: Result<Lobby, net::Error>, me: Player) {
        match lobby {
            Ok(lobby) => {
                self.message = None;
                self.step = Step::Lobby { lobby: Box::new(lobby), me, list: List::new(4), stage: shared.stage };
            }
            Err(e) => self.message = Some(e.to_string()),
        }
    }

    fn choose(&mut self, shared: &mut Shared, menu: MenuSet, dt: f32) -> Go {
        let Step::Choose(list) = &mut self.step else { return Go::Stay };
        let moved = list.update(menu, dt);
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            return Go::Menu;
        }
        if menu.has(Menu::Confirm) || menu.has(Menu::Start) {
            match list.cursor {
                0 => {
                    let lobby = Lobby::host(shared.port, Self::identity(shared), Self::me(shared));
                    self.enter(shared, lobby, Self::me(shared));
                }
                1 => self.step = Step::Address { row: 0, column: 0 },
                _ => return Go::Menu,
            }
        }
        Go::Stay
    }

    fn address(&mut self, shared: &mut Shared, menu: MenuSet) {
        let Step::Address { row, column } = &mut self.step else { return };
        let typed = std::mem::take(&mut shared.devices.typed);
        let address = &mut shared.store.settings.address;
        let before = address.len();
        address.extend(typed.chars().filter(|c| !c.is_whitespace() && !c.is_control()));
        let erased = shared.devices.keys.just_pressed() == Some(Key::Backspace);
        if erased {
            address.pop();
        }
        if menu.has(Menu::Start) {
            shared.sound.play(Sound::MenuConfirm);
            let address = shared.store.settings.address.clone();
            let lobby = Lobby::join(&address, Self::identity(shared), Self::me(shared));
            self.enter(shared, lobby, Self::me(shared));
            return;
        }
        // Backspace is also the way back in other menus.
        if menu.has(Menu::Cancel) && !erased {
            shared.sound.play(Sound::MenuBack);
            self.step = Step::Choose(List::new(3));
            self.message = None;
            return;
        }
        // Letters typed on a real keyboard are also menu directions.
        if typed.is_empty() {
            let width = KEYS[0].len();
            let down = usize::from(menu.has(Menu::Down)) + (KEYS.len() - 1) * usize::from(menu.has(Menu::Up));
            let right = usize::from(menu.has(Menu::Right)) + (width - 1) * usize::from(menu.has(Menu::Left));
            (*row, *column) = ((*row + down) % KEYS.len(), (*column + right) % width);
            if menu.has(Menu::Confirm) {
                match KEYS[*row].as_bytes()[*column] {
                    b'<' => {
                        address.pop();
                    }
                    key => address.push(char::from(key)),
                }
            }
        }
        while address.len() > LONGEST {
            address.pop();
        }
        if address.len() != before || !menu.is_empty() {
            shared.sound.play(Sound::MenuMove);
        }
    }

    fn lobby(&mut self, shared: &mut Shared, menu: MenuSet, dt: f32) -> Go {
        let Step::Lobby { lobby, me, list, stage } = &mut self.step else { return Go::Stay };
        let mut moved = list.update(menu, dt);
        let host = lobby.seat() == Some(0);
        let by = sideways(menu);
        let confirm = menu.has(Menu::Confirm) || menu.has(Menu::Start);
        if lobby.stage() == Stage::Open {
            let turn = |now: u8, count: usize| (i32::from(now) + by).rem_euclid(count.max(1) as i32) as u8;
            match list.cursor {
                0 if by != 0 && !me.ready => {
                    me.fighter = turn(me.fighter, shared.content.fighters.len());
                    moved = true;
                }
                1 if by != 0 && !me.ready => {
                    let start = turn(me.palette, PALETTES.into());
                    me.palette = free_palette(&self.pigments, lobby.players(), lobby.seat(), *me, start, by);
                    moved = true;
                }
                2 if by != 0 && host => {
                    // One more than there are stages, for a random one.
                    *stage = turn(*stage, shared.content.stages.len() + 1);
                    moved = true;
                }
                _ if confirm => {
                    let players = lobby.players().iter().flatten().count();
                    let everyone = players >= 2 && lobby.players().iter().flatten().all(|p| p.ready);
                    if host && me.ready && everyone && !clash(&self.pigments, lobby.players()) {
                        let mut rules = shared.store.settings.rules.rules();
                        rules.players = players as u8;
                        // The lobby stays open after a refusal.
                        if let Err(e) = lobby.start(shared.stage_for(*stage), rules) {
                            self.message = Some(e.to_string());
                        }
                    } else {
                        me.ready = !me.ready;
                    }
                }
                _ => {}
            }
            // Whoever sits later gives way when two players picked the same pigment, so the host never has to.
            let earlier = lobby.seat().map_or(0, usize::from);
            let mut before = [None; PLAYERS];
            before[..earlier].copy_from_slice(&lobby.players()[..earlier]);
            me.palette = free_palette(&self.pigments, &before, None, *me, me.palette, 1);
            me.controls = Self::controls(shared);
            lobby.choose(*me);
        }
        let before = lobby.players().iter().flatten().count();
        let ready = lobby.poll(&shared.content.game);
        match lobby.players().iter().flatten().count().cmp(&before) {
            Ordering::Less => {
                shared.sound.play(Sound::MenuBack);
                self.message = Some("A player left the lobby".to_string());
            }
            Ordering::Greater => self.message = None,
            Ordering::Equal => {}
        }
        // Before Cancel: once the match exists the others are in it, and an error has to be explained.
        match ready {
            Ok(Some(session)) => {
                shared.last_lobby = Some((host, *me));
                return Go::Connect(Box::new(session));
            }
            Ok(None) => {}
            Err(e) => {
                shared.sound.play(Sound::MenuBack);
                self.message = Some(e.to_string());
                self.step = Step::Choose(List::new(3));
                return Go::Stay;
            }
        }
        click(shared, menu, moved);
        if menu.has(Menu::Cancel) {
            if me.ready {
                me.ready = false;
            } else {
                // Dropping the lobby tells the others.
                self.step = Step::Choose(List::new(3));
            }
        }
        Go::Stay
    }
}

impl Page for Online {
    fn name(&self) -> &'static str {
        "online"
    }

    fn wants_text(&self) -> bool {
        matches!(self.step, Step::Address { .. })
    }

    #[cfg(test)]
    fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    #[cfg(test)]
    fn seats(&self) -> (usize, usize) {
        let Step::Lobby { lobby, .. } = &self.step else { return (0, 0) };
        let players = lobby.players().iter().flatten();
        (players.clone().count(), players.filter(|p| p.ready).count())
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let menu = shared.devices.menu();
        match self.step {
            Step::Choose(_) => self.choose(shared, menu, time.dt),
            Step::Address { .. } => {
                self.address(shared, menu);
                Go::Stay
            }
            Step::Lobby { .. } => self.lobby(shared, menu, time.dt),
        }
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.6);
        ui.title("Online");
        match &self.step {
            Step::Choose(list) => {
                let rows = Rows { left: -760.0, right: 760.0, top: -200.0, step: 170.0, size: 110.0, list };
                for (i, label) in ["Host a match", "Join by address", "Back"].iter().enumerate() {
                    ui.row(&rows, i, label, None, true);
                }
                ui.prompts(&shared.devices, &[(Menu::Confirm, "Choose"), (Menu::Cancel, "Back")]);
            }
            Step::Address { row, column } => {
                ui.text("Address of the host", [0.0, -330.0], 64.0, Align::Center, Tint::Wash);
                let address = &shared.store.settings.address;
                let caret = if canvas.clock % 1.0 < 0.5 { "_" } else { " " };
                ui.fitted(&format!("{address}{caret}"), [0.0, -200.0], 120.0, 2100.0, Align::Center, Tint::Ink);
                for (y, keys) in KEYS.iter().enumerate() {
                    for (x, key) in keys.char_indices() {
                        let at = [(x as f32 - 4.5) * 150.0, 20.0 + y as f32 * 130.0];
                        let here = (y, x) == (*row, *column);
                        if here {
                            ui.stroke(
                                [at[0] - 55.0, at[1] - 30.0],
                                [at[0] + 55.0, at[1] - 30.0],
                                58.0,
                                1.0,
                                2.0,
                                Tint::Pigment(crate::ui::ACCENT),
                                [0.0, 0.1],
                            );
                        }
                        let mut text = [0; 4];
                        ui.text(
                            key.encode_utf8(&mut text),
                            at,
                            88.0,
                            Align::Center,
                            if here { Tint::Paper } else { Tint::Ink },
                        );
                    }
                }
                ui.prompts(&shared.devices, &[(Menu::Confirm, "Type"), (Menu::Start, "Join"), (Menu::Cancel, "Back")]);
            }
            Step::Lobby { lobby, me, list, stage } => {
                let host = lobby.seat() == Some(0);
                let status = match lobby.stage() {
                    Stage::Connecting => "Looking for the host…".to_string(),
                    Stage::Starting => "Starting…".to_string(),
                    Stage::Open if host => {
                        format!("Others can join your address, port {}", lobby.port().unwrap_or(shared.port))
                    }
                    Stage::Open => match lobby.ping() {
                        Some(ping) => format!("Connected · {} ms", ping.as_millis()),
                        None => "Connected".to_string(),
                    },
                };
                ui.text(&status, [0.0, -400.0], 60.0, Align::Center, Tint::Wash);
                let look = &shared.content.fighters[usize::from(me.fighter)];
                let palette = &look.palettes[usize::from(me.palette) % look.palettes.len()];
                let stages = &shared.content.stages;
                let stage = stages.get(usize::from(*stage)).map_or("Random", |s| s.title.as_str());
                let everyone =
                    lobby.players().iter().flatten().count() >= 2 && lobby.players().iter().flatten().all(|p| p.ready);
                let go = if host && everyone {
                    "Start"
                } else if me.ready {
                    "Not ready"
                } else {
                    "Ready"
                };
                let rows = Rows { left: -1100.0, right: 60.0, top: -200.0, step: 150.0, size: 88.0, list };
                ui.row(&rows, 0, "Fighter", Some(fighter_name(&shared.content, me.fighter)), !me.ready);
                ui.row(&rows, 1, "Colour", Some(&palette.name), !me.ready);
                ui.row(&rows, 2, "Stage", Some(if host { stage } else { "Host's choice" }), host);
                ui.row(&rows, 3, go, None, true);
                for (i, player) in lobby.players().iter().enumerate() {
                    let y = -200.0 + 150.0 * i as f32;
                    let (name, tint) = match player {
                        Some(p) => (fighter_name(&shared.content, p.fighter), Tint::Ink),
                        None => ("Free seat", Tint::Wash),
                    };
                    ui.text(&format!("P{}", i + 1), [260.0, y], 70.0, Align::Left, Tint::Wash);
                    ui.fitted(name, [390.0, y], 84.0, 480.0, Align::Left, tint);
                    if player.is_some_and(|p| p.ready) {
                        ui.text("✓", [980.0, y], 84.0, Align::Center, Tint::Pigment(crate::ui::ACCENT));
                    }
                    if lobby.seat() == Some(i as u8) {
                        ui.text("you", [1060.0, y], 50.0, Align::Left, Tint::Wash);
                    }
                }
                ui.prompts(&shared.devices, &[(Menu::Confirm, go), (Menu::Cancel, "Leave")]);
            }
        }
        if let Some(message) = &self.message {
            ui.fitted(message, [1170.0, 668.0], 48.0, 1300.0, Align::Right, Tint::Ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIGMENTS: [[u8; 8]; 2] = [[0, 1, 2, 3, 4, 5, 6, 7], [1, 0, 3, 2, 5, 4, 7, 6]];

    #[test]
    fn a_later_seat_gives_way_to_the_same_pigment() {
        let host = Player { fighter: 0, palette: 0, ..Player::default() };
        let guest = Player { fighter: 1, palette: 1, ..Player::default() };
        assert!(clash(&PIGMENTS, &[Some(host), Some(guest), None, None]));
        let palette = free_palette(&PIGMENTS, &[Some(host), None, None, None], None, guest, guest.palette, 1);
        assert!(!clash(&PIGMENTS, &[Some(host), Some(Player { palette, ..guest }), None, None]));
    }

    #[test]
    fn a_free_choice_is_kept() {
        let me = Player { fighter: 0, palette: 3, ..Player::default() };
        let other = Player { fighter: 0, palette: 1, ..Player::default() };
        assert_eq!(free_palette(&PIGMENTS, &[Some(other), Some(me), None, None], Some(1), me, 3, 1), 3);
    }
}
