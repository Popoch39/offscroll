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
use draw::{Align, Atlas, DrawList, Mode, Pigment, Transform, View};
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
        let jolt = polar(self.clock * 5200.0, plate.pop * plate.pop * 7.0);
        screen.place(list, [seat.x + jolt[0], HALF_HEIGHT - 122.0 * seat.scale + jolt[1]], seat.scale);

        let ready = f.meter_ready > 0;
        let pulse = 0.5 + 0.5 * (self.clock * 7.0).sin();
        if let Some(card) = parts.card {
            // A rim of bare paper cuts the plate out of whatever is painted behind it, as it does the fighters.
            list.to_pigment = -1.0;
            list.alpha = if out { 0.5 } else { 1.0 };
            list.sprite(atlas, card, [0.0, 14.0], 0.0, [1.03, 1.42]);
            if ready && !out {
                // The rim lights up while a Final Smash waits.
                (list.pigment, list.to_pigment, list.alpha) = (HEAT, 1.0, 0.55 + 0.45 * pulse);
                list.sprite(atlas, card, [0.0, 14.0], 0.0, [1.04, 1.45]);
            }
            // The player's colour, then ink over all of it but a band for the name and the stocks.
            (list.pigment, list.to_pigment, list.alpha) = (slot, 1.0, faded);
            let [x0, y0, x1, y1] = atlas.get(card).bounds;
            let part = |list: &mut DrawList, top: f32, bottom: f32| {
                let place = |u: f32, v: f32| [lerp(x0, x1, u), 14.0 + lerp(top, bottom, v) * 1.33];
                list.patch(atlas, card, [1, 1], [x0, top, x1, bottom], place);
            };
            const BAND: f32 = 32.0;
            part(list, BAND, y1);
            list.to_pigment = 0.0;
            part(list, y0, BAND);
            list.reset();
        }

        list.pigment = slot;
        list.alpha = faded;
        let portrait = &content.fighters[usize::from(f.def)].portrait;
        let lean = plate.pop * 10.0 * (self.clock * 60.0).sin();
        if let Some(neck) = portrait.first().map(|p| p.at) {
            // All the parts shake together, around the first one.
            let around = Transform::new(neck, lean, [1.0, 1.0]);
            let outside = list.transform;
            list.transform = outside.then_inner(&around);
            for p in portrait {
                list.sprite(atlas, p.part, sub(p.at, neck), p.angle, p.scale);
            }
            list.transform = outside;
        }
        if !out {
            self.draw_percent(list, sheet, plate);
        }

        if state.rules.final_smash && !out {
            let full = if ready { 1.0 } else { f32::from(f.meter) / f32::from(FINAL_SMASH_METER) };
            if full > 0.02 {
                list.pigment = HEAT;
                list.to_pigment = 1.0;
                let half_width = if ready { 6.0 + 2.0 * pulse } else { 5.0 };
                let load = Load { half_width, dryness: 0.0, done: full, seed: 3.0 + i as f32 };
                brush.line(list, [-104.0, 57.0], [262.0, 57.0], load);
                list.reset();
            }
        }

        list.pigment = slot;
        list.alpha = faded;
        list.to_pigment = -1.0;
        list.text(atlas, &self.titles[i], [-104.0, 91.0], 36.0, Align::Left);
        self.draw_stocks(list, plate, state.rules.stocks, atlas);
        list.to_pigment = 0.0;
        if f.strokes_by != NONE && f.strokes != 0 {
            let owner = usize::from(f.strokes_by);
            let needed = state.fighters.get(owner).map(|o| content.game.fighters[usize::from(o.def)].mechanic);
            if let Some(Mechanic::Signature { strokes, .. }) = needed {
                let seal = Seal {
                    at: [266.0, -92.0],
                    size: 23.0,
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

    fn draw_percent(&self, list: &mut DrawList, sheet: &Sheet, plate: &Plate) {
        /// Where the whole part ends. The sign and the decimal never move, whatever the number.
        const END: f32 = 178.0;
        const BASE: f32 = 38.0;
        const SIZE: f32 = 138.0;
        let (percent, pop) = (plate.percent, plate.pop);
        let tenths = (percent * 10.0 + 0.01) as u32;
        let whole = label!("{}", tenths / 10);
        // A hit turns the number back to bare paper for an instant, then its heat returns.
        let heat = heat(percent) * (1.0 - pop);
        let tremble = pop * 9.0 + smoothstep(100.0, 180.0, percent) * 0.9;
        let grown = SIZE * (1.0 + pop * 0.26);
        let mut x = END - numeral_width(sheet, whole.as_str(), SIZE);
        for (k, c) in whole.as_str().chars().enumerate() {
            let phase = k as f32;
            let advance = numeral_advance(sheet, c, SIZE);
            // Each digit grows around its own middle, so a hit does not push the others away.
            let at = [
                x - advance * pop * 0.13 + (self.clock * 91.0 + phase * 2.1).sin() * tremble,
                BASE + pop * 12.0 + (self.clock * 73.0 + phase * 3.7).cos() * tremble * 0.6,
            ];
            draw_numeral(list, sheet, c, at, grown, heat);
            x += advance;
        }
        draw_numeral(list, sheet, '%', [END + 14.0, -20.0], 56.0, heat);
        draw_numeral(list, sheet, '.', [END + 1.0, BASE], 62.0, heat);
        let tenth = char::from_digit(tenths % 10, 10).unwrap_or('0');
        draw_numeral(list, sheet, tenth, [END + 18.0, BASE], 62.0, heat);
    }

    /// Drops of bare paper on the player's band, from the right.
    fn draw_stocks(&self, list: &mut DrawList, plate: &Plate, most: u8, atlas: &Atlas) {
        const RADIUS: f32 = 11.5;
        let spot = |i: f32| [238.0 - i * 31.0, 78.0];
        let dot = |list: &mut DrawList, at: P2, r: f32| list.shape(Mode::Drop, at, [r, r], 0.0, [0.0; 3]);
        if most > 5 {
            let count = label!("{}", plate.stocks);
            let width = list.text(atlas, count.as_str(), [250.0, 91.0], 38.0, Align::Right);
            dot(list, [250.0 - width - 18.0, 78.0], RADIUS);
            return;
        }
        for i in 0..plate.stocks {
            dot(list, spot(f32::from(i)), RADIUS);
        }
        // The lost one swells and dries out.
        let u = plate.since_loss / 0.7;
        if u < 1.0 {
            let alpha = list.alpha;
            list.alpha = alpha * (1.0 - u) * (1.0 - u);
            dot(list, spot(f32::from(plate.stocks)), RADIUS + 34.0 * ease_out(u));
            list.alpha = alpha;
        }
    }

    fn draw_timer(&self, list: &mut DrawList, sheet: &Sheet) {
        let (atlas, state, screen) = (&sheet.content.atlas, sheet.state, &sheet.screen);
        // The countdown takes its place first.
        if state.rules.time == 0 || state.rules.training || state.sudden_death || state.phase == Phase::Countdown {
            return;
        }
        const SIZE: f32 = 84.0;
        let seconds = state.time_left.div_ceil(TICKS_PER_SECOND);
        let last = state.phase == Phase::Fight && seconds <= 10;
        let beat = if last { 1.0 - (state.time_left % TICKS_PER_SECOND) as f32 / TICKS_PER_SECOND as f32 } else { 1.0 };
        let grow = if last { 1.0 + 0.4 * (1.0 - ease_out(beat)) } else { 1.0 };
        let text = label!("{}:{:02}", seconds / 60, seconds % 60);
        // Every digit takes the same room, or the clock would shiver each second.
        let cell = |c: char| if c == ':' { 24.0 } else { 54.0 };
        let width: f32 = text.as_str().chars().map(cell).sum();
        screen.place(list, [0.0, -HALF_HEIGHT + 72.0], grow);
        if let Some(card) = sheet.parts.card {
            let across = (width + 84.0) / 532.0;
            list.to_pigment = -1.0;
            list.sprite(atlas, card, [-8.0 * across, 0.0], 0.0, [across + 0.028, 0.79]);
            list.to_pigment = 0.0;
            list.sprite(atlas, card, [-8.0 * across, 0.0], 0.0, [across, 0.68]);
        }
        let mut x = -width * 0.5;
        for c in text.as_str().chars() {
            let at = [x + (cell(c) - numeral_advance(sheet, c, SIZE)) * 0.5, SIZE * 0.36];
            draw_numeral(list, sheet, c, at, SIZE, if last { 3.0 } else { 0.0 });
            x += cell(c);
        }
        list.reset();
    }
}

/// Pigment slots of a number that heats up: gold, orange, then vermilion. The players and the scenery use those before.
pub const HEAT: u8 = 5;
pub const HEATED: [Pigment; 3] = [[0.0, 0.085, 0.5], [0.0, 0.27, 0.78], [0.02, 0.53, 0.66]];

/// How far a number has gone from bare paper (0) to vermilion (3).
fn heat(percent: f32) -> f32 {
    smoothstep(10.0, 45.0, percent) + smoothstep(45.0, 90.0, percent) + smoothstep(90.0, 140.0, percent)
}

fn numeral_advance(sheet: &Sheet, c: char, size: f32) -> f32 {
    let atlas = &sheet.content.atlas;
    sheet.parts.numeral(c).map_or(0.0, |id| atlas.get(id).advance * size / atlas.em())
}

fn numeral_width(sheet: &Sheet, text: &str, size: f32) -> f32 {
    text.chars().map(|c| numeral_advance(sheet, c, size)).sum()
}

/// One heavy character with its pen position at `at`, tinted by its heat.
fn draw_numeral(list: &mut DrawList, sheet: &Sheet, c: char, at: P2, size: f32, heat: f32) {
    let Some(part) = sheet.parts.numeral(c) else { return };
    let atlas = &sheet.content.atlas;
    let scale = [size / atlas.em(); 2];
    let step = heat.floor();
    let mut layer = |step: f32, alpha: f32| {
        list.to_pigment = if step < 1.0 { -1.0 } else { 1.0 };
        list.pigment = HEAT + (step.max(1.0) as u8 - 1);
        list.alpha = alpha;
        list.sprite(atlas, part, at, 0.0, scale);
    };
    layer(step, 1.0);
    // The next colour washes over the last one.
    if heat > step {
        layer(step + 1.0, heat - step);
    }
    list.reset();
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
    // Stamped on a disc of bare paper, where every player's colour reads.
    list.pigment = slot;
    list.to_pigment = if ready { 1.0 } else { 0.0 };
    list.shape(Mode::Drop, at, [size * 1.62; 2], 0.0, [0.0; 3]);
    list.to_pigment = -1.0;
    list.shape(Mode::Drop, at, [size * 1.45; 2], 0.0, [0.0; 3]);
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
