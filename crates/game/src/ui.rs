//! Menu drawing with the brush: paper, strokes, seals and painted letters.
//!
//! Every screen is laid out on a 2560x1440 sheet centred on (0, 0), Y down, and scaled to fit the window.

use crate::devices::{self, Devices, Source};
use draw::{Align, Atlas, DrawList, Mode, PartId, StrokeRow, Transform, View};
use input::{Menu, MenuSet};

/// Pigment slots 0 to 3 belong to the players. This one belongs to the interface.
pub const ACCENT: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    Ink,
    /// Diluted ink, for secondary text.
    Wash,
    Pigment(u8),
    /// Bare paper, on top of a stroke.
    Paper,
}

#[derive(Debug)]
pub struct Ui<'a> {
    pub list: &'a mut DrawList,
    pub atlas: &'a Atlas,
    /// Seconds since the screen opened.
    pub age: f32,
    scenery: &'a Scenery,
}

/// Painted parts of the menu backdrop. Any of them may be missing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scenery {
    far: Option<PartId>,
    near: Option<PartId>,
    sun: Option<PartId>,
    temple: Option<PartId>,
    water: Option<PartId>,
    logo: Option<PartId>,
}

impl Scenery {
    pub fn find(atlas: &Atlas) -> Scenery {
        let part = |name| atlas.part(name);
        Scenery {
            far: part("w.far"),
            near: part("w.near"),
            sun: part("w.sun"),
            temple: part("w.temple"),
            water: part("w.water"),
            logo: part("logo"),
        }
    }
}

/// The whole sheet, whatever the shape of the window.
pub fn view(size: [f32; 2], time: f32) -> View {
    View { center: [0.0, 0.0], zoom: 1.0, size, time }
}

/// Lays the sheet over a frame that was drawn through the camera of a match.
pub fn overlay(list: &mut DrawList) {
    let View { center, zoom, .. } = *list.view();
    list.transform = Transform::new(center, 0.0, [1.0 / zoom.max(1e-6); 2]);
    list.reset();
}

/// Fast start, soft end. `t` is clamped to 0..1.
pub fn ease_out(t: f32) -> f32 {
    let t = 1.0 - t.clamp(0.0, 1.0);
    1.0 - t * t * t
}

impl<'a> Ui<'a> {
    pub fn new(list: &'a mut DrawList, atlas: &'a Atlas, scenery: &'a Scenery, age: f32) -> Ui<'a> {
        Ui { list, atlas, age, scenery }
    }

    /// Progress of the `index`th element of a staggered entrance.
    pub fn enter(&self, index: usize) -> f32 {
        ease_out((self.age - index as f32 * 0.035) / 0.22)
    }

    pub fn paper(&mut self) {
        self.list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
    }

    /// Paper with a pale valley at the bottom, so menus live in the same world as the matches.
    pub fn backdrop(&mut self, strength: f32) {
        self.paper();
        let s = *self.scenery;
        let part = |ui: &mut Self, id: Option<PartId>, at: [f32; 2], scale: f32, alpha: f32| {
            if let Some(id) = id {
                ui.list.alpha = alpha * strength;
                ui.list.sprite(ui.atlas, id, at, 0.0, [scale, scale]);
            }
        };
        self.list.pigment = ACCENT;
        part(self, s.sun, [820.0, -260.0], 1.0, 0.75);
        part(self, s.far, [0.0, 240.0], 1.15, 0.8);
        self.mist(0.55 * strength, [-0.2, 0.9], 1.0);
        part(self, s.temple, [-900.0, 420.0], 1.0, 0.7);
        part(self, s.near, [0.0, 380.0], 1.15, 0.8);
        part(self, s.water, [0.0, 700.0], 1.1, 0.8);
        self.mist(0.6 * strength, [0.1, 1.1], 2.0);
        self.list.reset();
        self.list.pigment = 0;
    }

    fn mist(&mut self, alpha: f32, height: [f32; 2], seed: f32) {
        self.list.alpha = alpha;
        self.list.screen(Mode::Mist, height, 1.6, seed);
        self.list.alpha = 1.0;
    }

    fn tint(&mut self, tint: Tint) {
        self.list.reset();
        match tint {
            Tint::Ink => {}
            Tint::Wash => self.list.alpha = 0.62,
            Tint::Pigment(p) => {
                self.list.pigment = p;
                self.list.to_pigment = 1.0;
            }
            Tint::Paper => self.list.to_pigment = -1.0,
        }
    }

    /// One line, baseline at `at`. Returns its width.
    pub fn text(&mut self, text: &str, at: [f32; 2], size: f32, align: Align, tint: Tint) -> f32 {
        self.faded_text(text, at, size, align, tint, 1.0)
    }

    pub fn faded_text(&mut self, text: &str, at: [f32; 2], size: f32, align: Align, tint: Tint, alpha: f32) -> f32 {
        self.tint(tint);
        self.list.alpha *= alpha;
        let width = self.list.text(self.atlas, text, at, size, align);
        self.list.reset();
        width
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        DrawList::text_width(self.atlas, text, size)
    }

    /// Text shrunk to fit `width`.
    pub fn fitted(&mut self, text: &str, at: [f32; 2], size: f32, width: f32, align: Align, tint: Tint) {
        let full = self.width(text, size).max(1.0);
        self.text(text, at, size * (width / full).min(1.0), align, tint);
    }

    /// A brush stroke from `a` to `b`, painted up to `progress`. It starts loaded and ends dry.
    pub fn brush(&mut self, a: [f32; 2], b: [f32; 2], half_width: f32, progress: f32, seed: f32, tint: Tint) {
        self.stroke(a, b, half_width, progress, seed, tint, [0.02, 0.42]);
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "every caller sets all of them, and a struct would only repeat the names"
    )]
    pub fn stroke(
        &mut self,
        a: [f32; 2],
        b: [f32; 2],
        half_width: f32,
        progress: f32,
        seed: f32,
        tint: Tint,
        dryness: [f32; 2],
    ) {
        const ROWS: usize = 20;
        let progress = progress.clamp(0.0, 1.0);
        if progress <= 0.0 {
            return;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let normal = [-dy / length, dx / length];
        let rows: [StrokeRow; ROWS] = std::array::from_fn(|i| {
            // Rows are closer together near both ends, where the shape changes fastest.
            let u = i as f32 / (ROWS - 1) as f32;
            let along = u * u * (3.0 - 2.0 * u);
            let t = along * progress;
            // A hand is never quite straight.
            let wobble = ((t * 5.1 + seed * 2.3).sin() + (t * 11.7 + seed * 5.9).sin() * 0.5) * half_width * 0.05;
            let press = 0.86 + 0.14 * (t * 3.0 + seed).sin();
            let ends = (t / 0.03).min(1.0).sqrt() * ((1.0 - t) / 0.06).clamp(0.55, 1.0);
            StrokeRow {
                at: [a[0] + dx * t + normal[0] * wobble, a[1] + dy * t + normal[1] * wobble],
                half_width: half_width * press * (0.45 + 0.55 * ends),
                // Hairs leave the paper one by one: no stroke ends on a straight cut.
                dryness: (dryness[0] + (dryness[1] - dryness[0]) * t * t)
                    .max(0.85 * (1.0 - along / 0.012))
                    .max(0.95 * (1.0 - (1.0 - along) / 0.045)),
                length: length * t,
            }
        });
        self.tint(tint);
        self.list.stroke(&rows, seed, if tint == Tint::Wash { 0.45 } else { 1.0 });
        self.list.reset();
    }

    /// The game's logo, centred on `at`.
    pub fn logo(&mut self, at: [f32; 2], width: f32, alpha: f32) {
        let Some(id) = self.scenery.logo else { return };
        let [x0, y0, x1, y1] = self.atlas.get(id).bounds;
        let scale = width / (x1 - x0);
        let middle = [(x0 + x1) * 0.5 * scale, (y0 + y1) * 0.5 * scale];
        self.list.pigment = ACCENT;
        self.list.alpha = alpha;
        self.list.sprite(self.atlas, id, [at[0] - middle[0], at[1] - middle[1]], 0.0, [scale, scale]);
        self.list.pigment = 0;
        self.list.reset();
    }

    /// Screen title at the top left, underlined with one stroke.
    pub fn title(&mut self, text: &str) {
        self.title_at(-1160.0, text);
    }

    pub fn title_at(&mut self, left: f32, text: &str) {
        let p = self.enter(0);
        let width = self.width(text, 150.0);
        self.brush([left - 30.0, -520.0], [left + 30.0 + width, -526.0], 13.0, p, 3.0, Tint::Pigment(ACCENT));
        self.faded_text(text, [left - (1.0 - p) * 40.0, -550.0], 150.0, Align::Left, Tint::Ink, p);
    }

    /// A stamped seal with a short text on it.
    pub fn seal(&mut self, at: [f32; 2], text: &str, size: f32, tint: Tint) -> f32 {
        let width = (self.width(text, size) + size * 0.7).max(size * 1.35);
        let half = size * 0.68;
        let y = at[1] - size * 0.34;
        self.stroke([at[0], y], [at[0] + width, y], half, 1.0, at[0] * 0.013, tint, [0.0, 0.02]);
        self.text(text, [at[0] + width * 0.5, at[1]], size, Align::Center, Tint::Paper);
        width
    }

    /// What the buttons do, at the bottom of the screen.
    pub fn prompts(&mut self, devices: &Devices, prompts: &[(Menu, &str)]) {
        self.prompts_for(devices, devices.last_used(), prompts);
    }

    pub fn prompts_for(&mut self, devices: &Devices, source: Source, prompts: &[(Menu, &str)]) {
        let mut x = -1160.0;
        for (menu, action) in prompts {
            let button = devices::prompt(devices, source, *menu);
            x += self.seal([x, 668.0], button, 34.0, Tint::Ink) + 22.0;
            x += self.text(action, [x, 668.0], 40.0, Align::Left, Tint::Wash) + 64.0;
        }
    }

    /// How much a value shrinks to leave the label and the arrows of its row alone. 1 when there is room.
    fn squeeze(&self, rows: &Rows, label: &str, value: &str) -> f32 {
        let room = rows.right - rows.left - self.width(label, rows.size) - rows.size * 2.2;
        (room / self.width(value, rows.size).max(1.0)).min(1.0)
    }

    /// As many of these names as a row can show and still be read, then how many are left out.
    pub fn listed(&self, rows: &Rows, label: &str, names: &[&str]) -> String {
        const READABLE: f32 = 0.6;
        let text = |shown: usize| {
            let left_out = names.len() - shown;
            let more = if left_out > 0 { format!(" +{left_out}") } else { String::new() };
            names[..shown].join(", ") + &more
        };
        let fits = |shown: &usize| self.squeeze(rows, label, &text(*shown)) >= READABLE;
        text((1..=names.len()).rev().find(fits).unwrap_or(names.len().min(1)))
    }

    /// A row of a settings list: the label on the left, the value between arrows on the right.
    pub fn row(&mut self, rows: &Rows, index: usize, label: &str, value: Option<&str>, enabled: bool) {
        let Rows { left, right, top, step, size, .. } = *rows;
        let enter = self.enter(index + 1);
        let y = top + step * index as f32;
        let focus = rows.focus(self, index);
        if focus > 0.01 {
            let seed = 1.0 + index as f32 * 1.7;
            let middle = y - size * 0.33;
            // A value at the end of the row needs a stroke that is still loaded there.
            let dryness = if value.is_some() { [0.0, 0.1] } else { [0.02, 0.42] };
            let ends = ([left - 50.0, middle], [right + 50.0, middle]);
            self.stroke(ends.0, ends.1, size * 0.62, focus, seed, Tint::Pigment(ACCENT), dryness);
        }
        let ink = if focus > 0.5 {
            Tint::Paper
        } else if enabled {
            Tint::Ink
        } else {
            Tint::Wash
        };
        self.faded_text(label, [left + focus * 18.0, y], size, Align::Left, ink, enter);
        if let Some(value) = value {
            let small = size * self.squeeze(rows, label, value);
            self.faded_text(value, [right - size * 0.7, y], small, Align::Right, ink, enter);
            if focus > 0.5 && enabled {
                let width = self.width(value, small);
                self.text(">", [right - size * 0.3, y], size * 0.8, Align::Center, Tint::Paper);
                self.text("<", [right - size * 1.1 - width, y], size * 0.8, Align::Center, Tint::Paper);
            }
        }
    }
}

/// Layout of a list of rows, and how strongly each one is selected.
#[derive(Clone, Copy, Debug)]
pub struct Rows<'a> {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub step: f32,
    pub size: f32,
    pub list: &'a List,
}

impl Rows<'_> {
    fn focus(&self, _ui: &Ui, index: usize) -> f32 {
        self.list.focus(index)
    }
}

/// A cursor in a list, with the animation of the selection.
#[derive(Clone, Debug)]
pub struct List {
    pub cursor: usize,
    focus: Vec<f32>,
    /// Left and right move the cursor instead of up and down.
    across: bool,
}

impl List {
    pub fn new(count: usize) -> List {
        List { cursor: 0, focus: vec![0.0; count], across: false }
    }

    pub fn across(count: usize) -> List {
        List { across: true, ..List::new(count) }
    }

    pub fn len(&self) -> usize {
        self.focus.len()
    }

    /// Returns true when the cursor moved. It wraps at both ends.
    pub fn update(&mut self, menu: MenuSet, dt: f32) -> bool {
        let count = self.focus.len().max(1);
        let before = self.cursor;
        let (next, previous) = if self.across { (Menu::Right, Menu::Left) } else { (Menu::Down, Menu::Up) };
        if menu.has(next) {
            self.cursor = (self.cursor + 1) % count;
        }
        if menu.has(previous) {
            self.cursor = (self.cursor + count - 1) % count;
        }
        self.animate(dt);
        self.cursor != before
    }

    pub fn animate(&mut self, dt: f32) {
        // Same speed at any frame rate.
        let keep = (-22.0 * dt).exp();
        for (i, focus) in self.focus.iter_mut().enumerate() {
            let target = if i == self.cursor { 1.0 } else { 0.0 };
            *focus = target + (*focus - target) * keep;
        }
    }

    /// Selection at rest, for the first frame of a capture.
    pub fn settle(&mut self) {
        self.animate(10.0);
    }

    pub fn focus(&self, index: usize) -> f32 {
        self.focus.get(index).copied().unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use input::{Key, Layout, PadButton, PadStyle};
    use std::path::Path;

    /// Everything outside the comments of the sources, so a new text is checked the day it is written.
    fn sources(folder: &Path, all: &mut String) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, all);
            } else {
                let code = std::fs::read_to_string(&path).unwrap();
                all.extend(code.lines().map(|line| line.split("//").next().unwrap_or_default()));
            }
        }
    }

    #[test]
    fn every_text_of_the_game_can_be_painted() {
        let content = content::load(&crate::paths::content_root().unwrap()).unwrap();
        let mut all: String =
            Key::ALL
                .iter()
                .flat_map(|k| [k.label(Layout::Qwerty), k.label(Layout::Azerty)])
                .chain(PadButton::ALL.iter().flat_map(|b| {
                    [PadStyle::Xbox, PadStyle::PlayStation, PadStyle::Switch].map(|style| b.label(style))
                }))
                .chain(content.game.fighters.iter().map(|f| f.name.as_str()))
                .chain(content.game.stages.iter().map(|s| s.name.as_str()))
                .chain(content.fighters.iter().flat_map(|f| f.palettes.iter().map(|p| p.name.as_str())))
                .collect();
        // Addresses typed by the player.
        all.extend('!'..='~');
        for owner in ["game", "net", "view"] {
            sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(owner).join("src"), &mut all);
        }
        let missing: std::collections::BTreeSet<char> =
            all.chars().filter(|c| content.atlas.glyph(*c).is_none()).collect();
        assert_eq!(missing, Default::default());
    }
}
