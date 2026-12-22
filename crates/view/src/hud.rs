//! Damage plates, timer and announcements, painted with the same brush as the rest.
//!
//! Laid out in pixels of a screen 1440 lines high, from the centre of the screen, so it looks the same at every
//! resolution and stays still when the camera shakes.

use crate::camera::line_zoom;
use crate::effects::Tint;
use crate::label::label;
use crate::math::*;
use crate::paint::{Brush, Load};
use crate::parts::Parts;
use content::Content;
use draw::{Align, Atlas, DrawList, Mode, Transform, View};
use sim::consts::{COUNTDOWN, FINAL_SMASH_METER, TICKS_PER_SECOND};
use sim::data::Mechanic;
use sim::{MAX_FIGHTERS, MatchState, NONE, Phase};

const HALF_HEIGHT: f32 = 720.0;
/// Width a plate was designed for.
const PLATE: f32 = 600.0;
/// Seconds after which nothing moves any more.
const SETTLED: f32 = 99.0;
/// Seconds an announcement stays.
const COUNT_TIME: f32 = 0.75;
const TITLE_TIME: f32 = 2.4;
/// Fighters already move: short, and high enough not to cover them.
const GO_TIME: f32 = 0.7;
/// Ticks of the fight during which "GO!" may show, a little over `GO_TIME`.
const GO_TICKS: u16 = 50;

/// Maps the layout to paint space for one frame.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    center: P2,
    unit: f32,
    /// Half the width of the screen, in 1440-line pixels.
    pub half_width: f32,
}

impl Screen {
    pub fn new(view: &View) -> Screen {
        Screen {
            center: view.center,
            unit: 1.0 / line_zoom(view),
            half_width: HALF_HEIGHT * view.size[0] / view.size[1],
        }
    }

    /// Paint units per layout pixel.
    pub fn unit(&self) -> f32 {
        self.unit
    }

    pub fn at(&self, p: P2) -> P2 {
        add(self.center, [p[0] * self.unit, p[1] * self.unit])
    }

    /// Paint space to layout pixels.
    pub fn layout_of(&self, p: P2) -> P2 {
        let d = sub(p, self.center);
        [d[0] / self.unit, d[1] / self.unit]
    }

    pub fn place(&self, list: &mut DrawList, at: P2, scale: f32) {
        list.transform = Transform::new(self.at(at), 0.0, [scale * self.unit; 2]);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Plate {
    pub percent: f32,
    pub stocks: u8,
    pub strokes: u8,
    /// 1 on a hit, then fades.
    pop: f32,
    /// Seconds since the last stock was lost.
    pub since_loss: f32,
    since_stroke: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Count(u8),
    Go,
    Game,
    Time,
    SuddenDeath,
}

impl Notice {
    /// What this moment of the match calls for. Read from the state: online, an event may tell of something that a late
    /// input takes back, or come without its twin once corrected.
    fn of(state: &MatchState) -> Option<Notice> {
        match state.phase {
            Phase::Countdown => {
                let left = COUNTDOWN.saturating_sub(state.phase_ticks).div_ceil(60) as u8;
                match (state.phase_ticks, left) {
                    // The title is read before the count goes on.
                    (_, 3) if state.sudden_death => Some(Notice::SuddenDeath),
                    (0, _) => None,
                    _ => Some(Notice::Count(left)),
                }
            }
            Phase::Fight => (state.phase_ticks < GO_TICKS).then_some(Notice::Go),
            Phase::Finish | Phase::Over => {
                let time_up = state.rules.time > 0 && state.time_left == 0 && !state.sudden_death;
                Some(if time_up { Notice::Time } else { Notice::Game })
            }
        }
    }
}

#[derive(Debug)]
pub struct Hud {
    pub plates: [Plate; MAX_FIGHTERS],
    titles: [String; MAX_FIGHTERS],
    /// What is announced, and for how many seconds.
    pub notice: Option<(Notice, f32)>,
    /// What the last tick called for, still there once the announcement has left.
    called: Option<Notice>,
    clock: f32,
}

/// What every part of the display reads.
struct Sheet<'a> {
    content: &'a Content,
    state: &'a MatchState,
    parts: &'a Parts,
    screen: Screen,
}

/// Where the plate of one player goes.
struct Seat {
    x: f32,
    scale: f32,
}

fn seat(index: usize, players: usize, half_width: f32) -> Seat {
    let spacing = ((half_width * 2.0 - 40.0) / players as f32).min(if players <= 2 { 880.0 } else { 660.0 });
    Seat { x: (index as f32 - (players as f32 - 1.0) * 0.5) * spacing, scale: (spacing / PLATE).min(1.08) }
}

impl Hud {
    pub fn new(content: &Content, state: &MatchState) -> Hud {
        let mut hud = Hud {
            plates: [Plate { since_loss: SETTLED, since_stroke: SETTLED, ..Plate::default() }; MAX_FIGHTERS],
            titles: std::array::from_fn(|i| {
                content
                    .game
                    .fighters
                    .get(usize::from(state.fighters[i].def))
                    .map_or(String::new(), |d| d.name.to_uppercase())
            }),
            notice: None,
            called: None,
            clock: 0.0,
        };
        hud.reset(state);
        hud
    }

    /// Shows this state as if it had always been so.
    pub fn reset(&mut self, state: &MatchState) {
        self.read(state);
        for plate in &mut self.plates {
            plate.pop = 0.0;
            plate.since_loss = SETTLED;
            plate.since_stroke = SETTLED;
        }
        self.called = Notice::of(state);
        self.notice = self.called.map(|notice| (notice, SETTLED));
    }

    pub fn tick(&mut self, state: &MatchState) {
        self.read(state);
        let called = Notice::of(state);
        if called != self.called {
            self.called = called;
            self.notice = called.map(|notice| (notice, 0.0));
        }
    }

    fn read(&mut self, state: &MatchState) {
        for (plate, f) in self.plates.iter_mut().zip(&state.fighters) {
            // What goes back was a mistake that a late input corrected, or starts again from zero.
            let gained = f.percent - plate.percent;
            if gained > 0.0 {
                plate.pop = plate.pop.max((gained / 14.0).clamp(0.3, 1.0));
            } else if gained < 0.0 {
                plate.pop = 0.0;
            }
            if f.stocks != plate.stocks {
                plate.since_loss = if f.stocks < plate.stocks { 0.0 } else { SETTLED };
            }
            if f.stroke_count() != plate.strokes {
                plate.since_stroke = if f.stroke_count() > plate.strokes { 0.0 } else { SETTLED };
            }
            (plate.percent, plate.stocks, plate.strokes) = (f.percent, f.stocks, f.stroke_count());
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        for plate in &mut self.plates {
            plate.pop *= (-9.0 * dt).exp();
            plate.since_loss += dt;
            plate.since_stroke += dt;
        }
        if let Some((notice, age)) = &mut self.notice {
            *age += dt;
            let life = match notice {
                Notice::Count(_) => COUNT_TIME,
                Notice::Go => GO_TIME,
                Notice::SuddenDeath => TITLE_TIME,
                // The last word stays until the results.
                Notice::Game | Notice::Time => f32::MAX,
            };
            if *age > life {
                self.notice = None;
            }
        }
    }

    pub fn draw(&self, list: &mut DrawList, content: &Content, state: &MatchState, parts: &Parts, brush: &mut Brush) {
        let sheet = Sheet { content, state, parts, screen: Screen::new(list.view()) };
        for i in 0..state.players() {
            self.draw_plate(list, &sheet, brush, i);
        }
        self.draw_timer(list, &sheet);
        if let Some((notice, age)) = self.notice {
            draw_notice(list, &sheet, brush, notice, age);
        }
        list.transform = Transform::IDENTITY;
        list.reset();
    }

    fn draw_plate(&self, list: &mut DrawList, sheet: &Sheet, brush: &mut Brush, i: usize) {
        let Sheet { content, state, parts, screen } = sheet;
        let seat = seat(i, state.players(), screen.half_width);
        let (atlas, f, plate) = (&content.atlas, &state.fighters[i], &self.plates[i]);
        let slot = i as u8;
        let out = f.stocks == 0;
        let faded = if out { 0.35 } else { 1.0 };
        let jolt = polar(self.clock * 5200.0, plate.pop * plate.pop * 9.0);
        screen.place(list, [seat.x + jolt[0], HALF_HEIGHT - 118.0 * seat.scale + jolt[1]], seat.scale);
        list.pigment = slot;

        if let Some(part) = parts.plate {
            list.to_pigment = -1.0;
            list.alpha = 0.92;
            list.sprite(atlas, part, [0.0, 4.0], 0.0, [1.03, 1.42]);
            list.to_pigment = 0.0;
            list.alpha = 0.2 * faded;
            list.sprite(atlas, part, [0.0, 2.0], 0.0, [1.0, 1.2]);
        }
        list.reset();
        if f.meter_ready > 0 {
            let pulse = 0.5 + 0.5 * (self.clock * 7.0).sin();
            list.to_pigment = 1.0;
            list.shape(Mode::Bloom, [0.0, 0.0], [330.0, 130.0], 0.0, [0.72 + 0.06 * pulse, 0.2 + 0.14 * pulse, 2.0]);
            list.reset();
        }

        list.alpha = faded;
        let portrait = &content.fighters[usize::from(f.def)].portrait;
        let lean = plate.pop * 10.0 * (self.clock * 60.0).sin();
        list.sprite(atlas, portrait.part, portrait.at, portrait.angle + lean, portrait.scale);
        if !out {
            self.draw_percent(list, atlas, plate, slot);
        }

        // The line under the number is the Final Smash meter when the rule is on.
        list.pigment = slot;
        list.to_pigment = 1.0;
        list.alpha = if state.rules.final_smash { 0.3 } else { 1.0 } * faded;
        brush.line(
            list,
            [-250.0, 52.0],
            [268.0, 48.0],
            Load { half_width: 5.5, dryness: 0.12, done: 1.0, seed: 3.0 + i as f32 },
        );
        if state.rules.final_smash {
            let full = if f.meter_ready > 0 { 1.0 } else { f32::from(f.meter) / f32::from(FINAL_SMASH_METER) };
            list.alpha = faded;
            if full > 0.02 {
                brush.line(
                    list,
                    [-250.0, 52.0],
                    [268.0, 48.0],
                    Load { half_width: 8.0, dryness: 0.05, done: full, seed: 3.0 + i as f32 },
                );
            }
        }
        list.reset();

        list.alpha = faded;
        list.text(atlas, &self.titles[i], [-112.0, 92.0], 40.0, Align::Left);
        self.draw_stocks(list, plate, state.rules.stocks, slot, atlas);
        if f.strokes_by != NONE && f.strokes != 0 {
            let owner = usize::from(f.strokes_by);
            let needed = state.fighters.get(owner).map(|o| content.game.fighters[usize::from(o.def)].mechanic);
            if let Some(Mechanic::Signature { strokes, .. }) = needed {
                let seal = Seal {
                    at: [236.0, -30.0],
                    size: 36.0,
                    done: plate.strokes,
                    needed: strokes,
                    slot: f.strokes_by,
                    since: plate.since_stroke,
                };
                draw_seal(list, brush, &seal);
            }
        }
        list.reset();
    }

    fn draw_percent(&self, list: &mut DrawList, atlas: &Atlas, plate: &Plate, slot: u8) {
        let (percent, pop) = (plate.percent, plate.pop);
        // The number starts as diluted ink and darkens. Past 70% its own colour bleeds out from under it.
        let ink = smoothstep(0.0, 60.0, percent);
        let danger = smoothstep(70.0, 170.0, percent);
        let size = 128.0 * (1.0 + danger * 0.1);
        if danger > 0.0 {
            list.pigment = slot;
            list.to_pigment = 1.0;
            list.shape(Mode::Bloom, [-10.0, -6.0], [190.0, 96.0], 0.0, [0.78, danger * 0.36, 5.0]);
            list.to_pigment = 0.0;
        }
        let whole = label!("{}", percent.floor() as u32);
        let mut x = -92.0;
        for (k, c) in whole.as_str().chars().enumerate() {
            let shake = pop * 10.0 + if percent >= 100.0 { danger * 0.7 } else { 0.0 };
            let k = k as f32;
            let at = [
                x + (self.clock * 91.0 + k * 2.1).sin() * shake,
                34.0 - pop * 16.0 + (self.clock * 73.0 + k * 3.7).cos() * shake * 0.6,
            ];
            let digit = label!("{c}");
            list.alpha = lerp(0.68, 1.0, ink.max(pop.min(1.0)));
            let size = size * (1.0 + pop * 0.28);
            if danger > 0.0 {
                list.to_pigment = 1.0;
                list.text(atlas, digit.as_str(), add(at, [9.0 * danger, 6.0 * danger]), size, Align::Left);
            }
            list.to_pigment = if pop > 0.12 { 1.0 } else { 0.0 };
            list.text(atlas, digit.as_str(), at, size, Align::Left);
            x += DrawList::text_width(atlas, digit.as_str(), size) + 3.0;
        }
        list.alpha = 1.0;
        list.to_pigment = 1.0;
        list.text(atlas, "%", [x + 6.0, 34.0], 62.0, Align::Left);
        list.to_pigment = 0.0;
    }

    fn draw_stocks(&self, list: &mut DrawList, plate: &Plate, most: u8, slot: u8, atlas: &Atlas) {
        let spot = |i: f32| [150.0 + i * 36.0, 78.0];
        let dot = |list: &mut DrawList, at: P2, r: f32| {
            list.pigment = slot;
            list.to_pigment = 1.0;
            list.shape(Mode::Drop, at, [r, r * 0.94], 0.0, [0.0; 3]);
            list.to_pigment = 0.0;
        };
        if most > 5 {
            dot(list, spot(0.0), 14.0);
            let count = label!("{}", plate.stocks);
            list.text(atlas, count.as_str(), [170.0, 92.0], 42.0, Align::Left);
            return;
        }
        for i in 0..plate.stocks {
            dot(list, spot(f32::from(i)), 14.0);
        }
        // The lost one swells and dries out.
        let u = plate.since_loss / 0.7;
        if u < 1.0 {
            let alpha = list.alpha;
            list.alpha = alpha * (1.0 - u) * (1.0 - u);
            dot(list, spot(f32::from(plate.stocks)), 14.0 + 34.0 * ease_out(u));
            list.alpha = alpha;
        }
    }

    fn draw_timer(&self, list: &mut DrawList, sheet: &Sheet) {
        let (atlas, state, screen) = (&sheet.content.atlas, sheet.state, &sheet.screen);
        // The countdown takes its place first.
        if state.rules.time == 0 || state.rules.training || state.sudden_death || state.phase == Phase::Countdown {
            return;
        }
        let seconds = state.time_left.div_ceil(TICKS_PER_SECOND);
        let last = state.phase == Phase::Fight && seconds <= 10;
        list.pigment = crate::world::SCENERY;
        let beat = if last { 1.0 - (state.time_left % TICKS_PER_SECOND) as f32 / TICKS_PER_SECOND as f32 } else { 1.0 };
        let grow = if last { 1.0 + 0.5 * (1.0 - ease_out(beat)) } else { 1.0 };
        let text = label!("{}:{:02}", seconds / 60, seconds % 60);
        screen.place(list, [0.0, -HALF_HEIGHT + 104.0], grow);
        if let Some(part) = sheet.parts.plate {
            // Bare paper behind it, so nothing painted there tangles with the numbers.
            list.to_pigment = -1.0;
            list.alpha = 0.85;
            list.sprite(atlas, part, [-6.0, -34.0], 0.0, [0.46, 0.95]);
            list.alpha = 1.0;
        }
        list.to_pigment = if last { 1.0 } else { 0.0 };
        list.text(atlas, text.as_str(), [0.0, 0.0], 96.0, Align::Center);
        list.reset();
    }
}

fn draw_notice(list: &mut DrawList, sheet: &Sheet, brush: &mut Brush, notice: Notice, age: f32) {
    list.pigment = crate::world::SCENERY;
    let (text, life, size, y) = match notice {
        Notice::Count(n) => return draw_count(list, sheet, brush, n, age),
        Notice::Go => ("GO!", GO_TIME, 150.0, -500.0),
        Notice::Game => ("GAME!", f32::MAX, 360.0, -160.0),
        Notice::Time => ("TIME!", f32::MAX, 360.0, -160.0),
        // The fighters are in place and about to start, so it stays above them.
        Notice::SuddenDeath => ("SUDDEN DEATH", TITLE_TIME, 130.0, -590.0),
    };
    draw_title(list, sheet, brush, Title { text, age, life, size, y });
}

fn draw_count(list: &mut DrawList, sheet: &Sheet, brush: &mut Brush, n: u8, age: f32) {
    let u = age / COUNT_TIME;
    // At the top, where no fighter stands.
    sheet.screen.place(list, [0.0, -566.0], 1.0);
    let alpha = 1.0 - smoothstep(0.72, 1.0, u);
    list.alpha = alpha * 0.85;
    list.to_pigment = -1.0;
    list.shape(Mode::Drop, [0.0, 0.0], [128.0; 2], 0.0, [0.0; 3]);
    list.alpha = alpha;
    list.to_pigment = 1.0;
    let dryness = 0.08 + 0.9 * smoothstep(0.6, 1.0, u);
    let done = ease_out((u / 0.45).min(1.0));
    brush.enso(list, [0.0, 0.0], 112.0, Load { half_width: 17.0, dryness, done, seed: f32::from(n) });
    list.to_pigment = 0.0;
    let size = 158.0 * lerp(1.4, 1.0, ease_back((age / 0.16).min(1.0)));
    let digit = label!("{n}");
    list.text(&sheet.content.atlas, digit.as_str(), [0.0, size * 0.34], size, Align::Center);
    list.reset();
}

struct Title {
    text: &'static str,
    age: f32,
    /// Seconds before it leaves.
    life: f32,
    size: f32,
    y: f32,
}

/// One loaded stroke across the screen, with the word left as bare paper in it.
fn draw_title(list: &mut DrawList, sheet: &Sheet, brush: &mut Brush, title: Title) {
    let Title { text, age, life, size, y } = title;
    let atlas = &sheet.content.atlas;
    let width = DrawList::text_width(atlas, text, size);
    let fit = ((sheet.screen.half_width * 2.0 - 160.0) / (width + 360.0)).min(1.0);
    let leaving = smoothstep(life - 0.25, life, age);
    sheet.screen.place(list, [0.0, y], fit);
    let half = width * 0.5 + size * 0.75;
    let done = ease_out((age / 0.16).min(1.0));
    list.alpha = 1.0 - smoothstep(0.6, 1.0, leaving);
    let load = Load { half_width: size * 0.52, dryness: 0.03 + 0.9 * leaving, done, seed: 1.7 };
    brush.banner(list, half, load);
    let count = text.chars().count() as f32;
    let mut x = -width * 0.5;
    for (k, c) in text.chars().enumerate() {
        let letter = label!("{c}");
        let advance = DrawList::text_width(atlas, letter.as_str(), size);
        let u = ((age - 0.07 - k as f32 / count * 0.14) / 0.14).clamp(0.0, 1.0);
        if u > 0.0 {
            let grow = lerp(1.8, 1.0, ease_back(u));
            list.alpha = u * (1.0 - leaving);
            list.to_pigment = -1.0;
            let middle = x + advance * 0.5;
            list.text(atlas, letter.as_str(), [middle, size * 0.34 * grow], size * grow, Align::Center);
        }
        x += advance;
    }
    list.reset();
}

/// Strokes of the signature seal, from -1 to 1.
pub const SEAL: [(P2, P2); 6] = [
    ([-0.62, 0.55], [0.5, -0.86]),
    ([-0.9, -0.42], [0.86, -0.5]),
    ([-0.1, -0.9], [0.02, 0.92]),
    ([-0.7, 0.86], [0.92, 0.66]),
    ([0.5, -0.1], [0.92, 0.42]),
    ([-0.95, 0.12], [-0.4, 0.1]),
];

struct Seal {
    at: P2,
    size: f32,
    done: u8,
    needed: u8,
    slot: u8,
    /// Seconds since the last stroke.
    since: f32,
}

/// The seal a signing fighter paints on its victim, one stroke per different move.
fn draw_seal(list: &mut DrawList, brush: &mut Brush, seal: &Seal) {
    let Seal { at, size, done, needed, slot, since } = *seal;
    let alpha = list.alpha;
    let ready = done >= needed;
    let load = |list: &mut DrawList, tint: Tint| {
        list.pigment = tint.slot;
        list.to_pigment = if tint.ink { 0.0 } else { 1.0 };
    };
    if ready {
        load(list, Tint::pigment(slot));
        list.shape(Mode::Bloom, at, [size * 1.7; 2], 0.0, [0.75, 0.4, 3.0]);
    }
    for (i, (from, to)) in SEAL.iter().take(usize::from(needed)).enumerate() {
        let place = |p: &P2| [at[0] + p[0] * size, at[1] + p[1] * size];
        let painted = i < usize::from(done);
        let newest = i + 1 == usize::from(done);
        let u = if newest { ease_out((since / 0.18).min(1.0)) } else { 1.0 };
        load(list, Tint { slot, ink: !painted });
        list.alpha = alpha * if painted { 1.0 } else { 0.16 };
        let fat = if newest { 1.0 + 1.4 * (-since * 8.0).exp() } else { 1.0 };
        brush.line(
            list,
            place(from),
            place(to),
            Load { half_width: size * 0.17 * fat, dryness: 0.06, done: u, seed: i as f32 * 1.3 },
        );
    }
    list.alpha = alpha;
    list.to_pigment = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plates_fit_side_by_side_on_every_screen() {
        for aspect in [4.0 / 3.0, 16.0 / 10.0, 16.0 / 9.0, 21.0 / 9.0, 32.0 / 9.0] {
            let half_width = HALF_HEIGHT * aspect;
            for players in 1..=4 {
                let seats: Vec<Seat> = (0..players).map(|i| seat(i, players, half_width)).collect();
                for s in &seats {
                    assert!(s.x - 290.0 * s.scale >= -half_width && s.x + 300.0 * s.scale <= half_width, "{aspect}");
                }
                for pair in seats.windows(2) {
                    assert!(pair[1].x - pair[0].x >= PLATE * pair[0].scale * 0.99, "{aspect} {players}");
                }
            }
        }
    }
}
