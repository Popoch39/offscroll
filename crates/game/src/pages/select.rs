//! Fighter select: one column per slot, one hand per device.

use super::{Page, fighter_name, sheet};
use crate::app::{Canvas, Go, Shared, Time};
use crate::devices::Source;
use crate::lobby::{Lobby, Reply, Row, Seat};
use crate::portrait::Portrait;
use crate::settings::PLAYERS;
use crate::ui::{Tint, Ui};
use audio::Sound;
use draw::{Align, DrawList};
use input::{KeyboardSeat, Menu, MenuSet};
use sim::data::Anim;

const COLUMN: f32 = 590.0;
const FEET: f32 = 250.0;

#[derive(Debug)]
pub struct Select {
    portraits: [Option<Portrait>; PLAYERS],
    ready: [bool; PLAYERS],
    /// Presses of this frame. Kept to avoid allocating.
    presses: Vec<(Source, MenuSet)>,
}

impl Select {
    pub fn new(shared: &Shared) -> Select {
        let mut page = Select { portraits: Default::default(), ready: [false; PLAYERS], presses: Vec::new() };
        if let Some(lobby) = &shared.lobby {
            page.follow(shared, lobby);
        }
        page
    }

    /// Shows the fighter of each slot, and salutes when a player is ready.
    fn follow(&mut self, shared: &Shared, lobby: &Lobby) {
        for (i, slot) in lobby.slots.iter().enumerate() {
            let shown = &mut self.portraits[i];
            let fighter = usize::from(slot.fighter);
            if !slot.is_open() {
                *shown = None;
            } else if shown.as_ref().is_none_or(|p| p.fighter != fighter) {
                *shown = Some(Portrait::new(&shared.content, fighter, Anim::Idle));
            }
            if slot.ready
                && !self.ready[i]
                && let Some(p) = shown
            {
                p.play(Anim::Taunt);
            }
            self.ready[i] = slot.ready;
        }
    }
}

impl Page for Select {
    fn name(&self) -> &'static str {
        "select"
    }

    fn update(&mut self, shared: &mut Shared, time: &mut Time) -> Go {
        let Some(mut lobby) = shared.lobby.take() else { return Go::Menu };
        lobby.drop_missing(&shared.devices);
        self.presses.clear();
        self.presses.extend(shared.devices.sources());
        let mut go = Go::Stay;
        for &(source, menu) in &self.presses {
            let sound = match lobby.press(source, menu) {
                Reply::Nothing => continue,
                Reply::Moved => Sound::MenuMove,
                Reply::Confirmed => Sound::MenuConfirm,
                Reply::Picked(fighter) => {
                    shared.sound.pick(super::fighter_name(&shared.content, fighter));
                    continue;
                }
                Reply::Undone => Sound::MenuBack,
                Reply::Start => {
                    go = Go::Stages;
                    Sound::MenuStart
                }
                Reply::Leave => {
                    go = Go::Menu;
                    Sound::MenuBack
                }
            };
            shared.sound.play(sound);
            if !matches!(go, Go::Stay) {
                break;
            }
        }
        self.follow(shared, &lobby);
        for p in self.portraits.iter_mut().flatten() {
            p.update(&shared.content, time.dt);
        }
        shared.lobby = Some(lobby);
        go
    }

    fn draw(&mut self, shared: &mut Shared, list: &mut DrawList, canvas: &Canvas) {
        let mut ui = sheet(shared, list, canvas);
        ui.backdrop(0.45);
        let Some(lobby) = &shared.lobby else { return };
        let guide = lobby.guide(shared.devices.last_pressed());
        ui.title(if lobby.training { "Training" } else { "Fighters" });
        for i in 0..PLAYERS {
            self.column(&mut ui, shared, lobby, i);
        }
        if lobby.everyone_ready() {
            let p = 0.85 + 0.15 * (canvas.clock * 5.0).sin();
            ui.brush([-520.0, -10.0], [560.0, -30.0], 105.0, 1.0, 9.0, Tint::Ink);
            let button = crate::devices::prompt(&shared.devices, guide, Menu::Start);
            ui.faded_text(&format!("Ready! Press {button}"), [0.0, 18.0], 120.0, Align::Center, Tint::Paper, p);
        }
        let hints = [
            (Menu::Right, "Fighter · palette · level"),
            (Menu::Confirm, "Ready"),
            (Menu::Next, "Next slot"),
            (Menu::Cancel, "Back"),
        ];
        ui.prompts_for(&shared.devices, guide, &hints);
    }
}

impl Select {
    fn column(&self, ui: &mut Ui, shared: &Shared, lobby: &Lobby, i: usize) {
        let slot = &lobby.slots[i];
        let x = (i as f32 - 1.5) * COLUMN;
        let player = i as u8;
        let look = &shared.content.fighters[usize::from(slot.fighter)];
        let palette = &look.palettes[usize::from(slot.palette) % look.palettes.len()];
        ui.list.pigments[i] = palette.pigment;
        let on = |row: Row| lobby.hands.iter().any(|h| h.slot == i && h.row == row);

        let label = match slot.seat {
            Seat::Closed if lobby.training => return,
            Seat::Closed => "Empty".to_string(),
            Seat::Cpu(_) if lobby.training => "Dummy".to_string(),
            Seat::Cpu(level) => format!("CPU {level}"),
            Seat::Human(Source::Pad(_)) => format!("P{} · Controller", i + 1),
            Seat::Human(Source::Keys(KeyboardSeat::Alone)) => format!("P{} · Keyboard", i + 1),
            Seat::Human(Source::Keys(KeyboardSeat::Left)) => format!("P{} · Left keys", i + 1),
            Seat::Human(Source::Keys(KeyboardSeat::Right)) => format!("P{} · Right keys", i + 1),
        };
        let open = slot.is_open();
        if let Some(portrait) = &self.portraits[i] {
            ui.brush(
                [x - 220.0, FEET + 8.0],
                [x + 230.0, FEET],
                26.0,
                ui.enter(i),
                i as f32 + 2.0,
                Tint::Pigment(player),
            );
            let facing = if i < 2 { 1.0 } else { -1.0 };
            let scale = portrait.fit(COLUMN - 20.0, 590.0).min(0.6);
            portrait.draw_centred(&shared.content, ui.list, [x, FEET], scale, facing, player);
        }
        let name = fighter_name(&shared.content, slot.fighter);
        let lines = [
            (Row::Fighter, name, 96.0, 372.0),
            (Row::Colour, &palette.name, 50.0, 452.0),
            (Row::Seat, &label, 50.0, 536.0),
        ];
        for (row, text, size, y) in lines {
            if !open && row != Row::Seat {
                continue;
            }
            let focused = on(row) && !slot.ready;
            let half = (ui.width(text, size) * 0.5 + 90.0).min(280.0);
            if focused {
                let middle = y - size * 0.33;
                ui.brush(
                    [x - half, middle],
                    [x + half, middle],
                    size * 0.62,
                    1.0,
                    i as f32 + y * 0.01,
                    Tint::Pigment(player),
                );
            }
            let tint = if focused {
                Tint::Paper
            } else if open {
                Tint::Ink
            } else {
                Tint::Wash
            };
            let width = if focused { 420.0 } else { 520.0 };
            ui.fitted(text, [x, y], size, width, Align::Center, tint);
            if focused {
                ui.text("<", [x - half + 34.0, y], size.min(70.0), Align::Center, Tint::Paper);
                ui.text(">", [x + half - 34.0, y], size.min(70.0), Align::Center, Tint::Paper);
            }
        }
        if !open {
            // An unpainted silhouette: the slot waits for its fighter.
            ui.stroke(
                [x - 215.0, FEET + 6.0],
                [x + 215.0, FEET],
                20.0,
                ui.enter(i),
                i as f32 + 2.0,
                Tint::Wash,
                [0.35, 0.75],
            );
            ui.faded_text("?", [x, FEET - 110.0], 420.0, Align::Center, Tint::Wash, 0.3 * ui.enter(i));
            ui.text("Confirm on another", [x, 372.0], 44.0, Align::Center, Tint::Wash);
            ui.text("controller to join", [x, 424.0], 44.0, Align::Center, Tint::Wash);
        }
        let mine = lobby.hands.iter().any(|h| h.slot == i);
        if !mine && !matches!(slot.seat, Seat::Human(_)) {
            let guide = lobby.guide(shared.devices.last_pressed());
            let button = crate::devices::prompt(&shared.devices, guide, Menu::Next);
            let what = if open { "to change it" } else { "to add a CPU" };
            ui.text(&format!("{button} {what}"), [x, 598.0], 38.0, Align::Center, Tint::Wash);
        }
        if slot.ready {
            let width = ui.width("Ready", 76.0) + 76.0 * 0.7;
            ui.seal([x - width * 0.5, -365.0], "Ready", 76.0, Tint::Pigment(player));
        }
    }
}
