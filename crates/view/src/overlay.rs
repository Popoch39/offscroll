//! Training mode display: boxes, ledges, launch paths, frame data and inputs.

use crate::combo::Combos;
use crate::hud::Screen;
use crate::label::label;
use crate::math::*;
use crate::meter::{CELLS, Cell, Meter};
use draw::{Align, Atlas, DrawList, Transform};
use rig::PAINT_PER_UNIT;
use sim::combat::{hurtboxes, shield_shape, visible_hitboxes};
use sim::consts::VERTICAL_LAUNCH_FALL_SPEED;
use sim::data::{GameData, HitKind};
use sim::input::button;
use sim::knockback::decay;
use sim::math::{Capsule, Vec2, vec2};
use sim::{Action, Fighter, MAX_FIGHTERS, MatchState};

/// What to show on top of the match. Everything is off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Overlay {
    pub hitboxes: bool,
    pub hurtboxes: bool,
    /// Where each fighter can grab a ledge, and the ledges themselves.
    pub ledges: bool,
    pub trajectory: bool,
    /// Frame strip, frame counts and advantage.
    pub frames: bool,
    pub inputs: bool,
    /// Hits and damage of the last true combo.
    pub combos: bool,
    /// Leaves the plates, the timer and the announcements out.
    pub no_hud: bool,
}

type Color = [f32; 4];
const HIT: Color = [0.86, 0.08, 0.08, 0.95];
const GRAB: Color = [0.55, 0.16, 0.75, 0.95];
const WIND: Color = [0.1, 0.55, 0.75, 0.95];
const HURT: Color = [0.92, 0.72, 0.1, 0.85];
const SAFE: Color = [0.16, 0.5, 0.95, 0.85];
const GUARD: Color = [0.1, 0.6, 0.35, 0.9];
const LEDGE: Color = [0.1, 0.35, 0.85, 0.9];
const INK: Color = [0.07, 0.06, 0.08, 1.0];
const PAPER: Color = [0.95, 0.92, 0.85, 1.0];

/// Longest predicted launch, in ticks.
const LOOK_AHEAD: usize = 150;

/// Boxes of the last tick, moved to where the fighter is on screen.
pub fn draw_boxes(list: &mut DrawList, data: &GameData, f: &Fighter, shown: P2, overlay: &Overlay) {
    let shift = sub(shown, paint(f.pos));
    let place = |p: Vec2| add(paint(p), shift);
    let capsule = |list: &mut DrawList, c: Capsule, color| {
        list.capsule(place(c.a), place(c.b), c.r * PAINT_PER_UNIT, color);
    };
    if overlay.hurtboxes {
        let color = if f.intangible > 0 || f.invincible > 0 { SAFE } else { HURT };
        for c in hurtboxes(data, f) {
            capsule(list, c, color);
        }
    }
    if overlay.hitboxes {
        if let Some(c) = shield_shape(data, f) {
            capsule(list, c, GUARD);
        }
        for (hitbox, c) in visible_hitboxes(data, f) {
            capsule(list, c, hit_color(hitbox.kind));
        }
    }
    if overlay.ledges && !f.grounded() && !f.action.is_on_ledge() {
        let reach = data.fighters[usize::from(f.def)].attributes.ledge_reach;
        let toward = f.pos.x + f.facing * reach.x;
        frame(list, place(vec2(f.pos.x, f.pos.y)), place(vec2(toward, f.pos.y + reach.y)), LEDGE);
    }
}

/// Most hitboxes are out for two to four ticks, too short to be seen at full speed. Their outlines stay behind and fade.
#[derive(Clone, Copy, Debug)]
pub struct Traces {
    marks: [Mark; Traces::MOST],
    next: usize,
    /// Action and frame of each fighter whose hitboxes were last kept, so a freeze does not repeat them.
    kept: [(u16, u16); MAX_FIGHTERS],
}

#[derive(Clone, Copy, Debug)]
struct Mark {
    shape: Capsule,
    color: Color,
    /// In ticks.
    age: u32,
}

impl Default for Traces {
    fn default() -> Traces {
        let faded = Mark { shape: Capsule::circle(Vec2::ZERO, 0.0), color: HIT, age: Traces::LIFE };
        Traces { marks: [faded; Traces::MOST], next: 0, kept: Default::default() }
    }
}

impl Traces {
    const MOST: usize = 64;
    /// Ticks a mark takes to fade.
    const LIFE: u32 = 30;
    /// Opacity of a new mark, next to 1 for a hitbox that can still hit.
    const FAINT: f32 = 0.5;

    /// Call after each tick, whether the marks are shown or not.
    pub fn tick(&mut self, data: &GameData, state: &MatchState) {
        for mark in &mut self.marks {
            mark.age = mark.age.saturating_add(1);
        }
        for (f, kept) in state.fighters.iter().zip(&mut self.kept) {
            if std::mem::replace(kept, (f.action_serial, f.frame)) == (f.action_serial, f.frame) {
                continue;
            }
            for (hitbox, shape) in visible_hitboxes(data, f) {
                self.marks[self.next] = Mark { shape, color: hit_color(hitbox.kind), age: 0 };
                self.next = (self.next + 1) % Traces::MOST;
            }
        }
    }

    pub fn draw(&self, list: &mut DrawList) {
        // A new mark lies under the hitbox itself, which already shows.
        for m in self.marks.iter().filter(|m| (1..Traces::LIFE).contains(&m.age)) {
            list.alpha = Traces::FAINT * (1.0 - m.age as f32 / Traces::LIFE as f32);
            list.capsule(paint(m.shape.a), paint(m.shape.b), m.shape.r * PAINT_PER_UNIT, m.color);
        }
        list.alpha = 1.0;
    }
}

fn hit_color(kind: HitKind) -> Color {
    match kind {
        HitKind::Strike => HIT,
        HitKind::Grab => GRAB,
        HitKind::Wind => WIND,
    }
}

pub fn draw_projectile_boxes(list: &mut DrawList, data: &GameData, state: &MatchState) {
    for shot in state.projectiles.iter().filter(|p| p.active) {
        let Some(def) = sim::projectile::definition(data, shot) else {
            continue;
        };
        if shot.age <= def.delay {
            continue;
        }
        let c = sim::projectile::shape(def, shot);
        list.capsule(paint(c.a), paint(c.b), c.r * PAINT_PER_UNIT, HIT);
    }
}

pub fn draw_ledges(list: &mut DrawList, data: &GameData, stage: usize) {
    for ledge in &data.stages[stage].ledges {
        list.circle(paint(ledge.corner), 26.0, LEDGE);
    }
}

fn frame(list: &mut DrawList, a: P2, b: P2, color: Color) {
    for (p, q) in [(a, [b[0], a[1]]), ([b[0], a[1]], b), (b, [a[0], b[1]]), ([a[0], b[1]], a)] {
        list.line(p, q, 5.0, color);
    }
}

/// Where a launched fighter is heading if it does nothing: solid while in hitstun, dotted after.
pub fn draw_trajectory(list: &mut DrawList, data: &GameData, stage: usize, f: &Fighter) {
    let mut path = [vec2(0.0, 0.0); LOOK_AHEAD];
    let (count, stunned) = predict(data, stage, f, &mut path);
    for (i, pair) in path[..count].windows(2).enumerate() {
        if i < stunned || i % 6 < 3 {
            let color = if i < stunned { HIT } else { INK };
            list.line(paint(pair[0]), paint(pair[1]), 9.0, color);
        }
    }
    if count > 0 && stunned < count {
        list.circle(paint(path[stunned]), 24.0, HIT);
    }
}

/// Fills `path` with future positions. Returns how many, and at which one hitstun ends.
fn predict(data: &GameData, stage: usize, f: &Fighter, path: &mut [Vec2]) -> (usize, usize) {
    if f.action != Action::Hitstun || f.launch == Vec2::ZERO {
        return (0, 0);
    }
    let a = &data.fighters[usize::from(f.def)].attributes;
    let stage = &data.stages[stage];
    let (gravity, fall) =
        if f.vertical { (a.launch_gravity, VERTICAL_LAUNCH_FALL_SPEED) } else { (a.gravity, a.fall_speed) };
    let (mut at, mut launch, mut own) = (f.pos, f.launch, f.vel);
    let stunned = if f.tumble { f.clock.left.max(0.0) as usize } else { usize::from(f.length.saturating_sub(f.frame)) };
    for (i, slot) in path.iter_mut().enumerate() {
        *slot = at;
        let next = at + launch + own;
        let lands = stage.floors.iter().any(|fl| at.y >= fl.y && next.y < fl.y && next.x >= fl.x0 && next.x <= fl.x1);
        if lands || !stage.blast.contains(next) {
            return (i + 1, stunned.min(i));
        }
        at = next;
        launch = decay(launch, f.launch_decay, 1.0);
        own.y = (own.y - gravity).max(-fall);
    }
    (path.len(), stunned.min(path.len() - 1))
}

// ---------------------------------------------------------------- frame data

const LEGEND: [(&str, Color); 8] = [
    ("STARTUP", cell_color(Cell::Startup)),
    ("ACTIVE", cell_color(Cell::Active)),
    ("RECOVERY", cell_color(Cell::Recovery)),
    ("HITSTUN", cell_color(Cell::Hitstun)),
    ("SHIELDSTUN", cell_color(Cell::Shieldstun)),
    ("HELD", cell_color(Cell::Held)),
    ("OTHER", cell_color(Cell::Busy)),
    ("INTANGIBLE", SAFE),
];

const fn cell_color(cell: Cell) -> Color {
    match cell {
        Cell::Free => [0.78, 0.75, 0.68, 1.0],
        Cell::Startup => [0.2, 0.55, 0.4, 1.0],
        Cell::Active => [0.84, 0.12, 0.1, 1.0],
        Cell::Recovery => [0.16, 0.32, 0.62, 1.0],
        Cell::Hitstun => [0.93, 0.72, 0.16, 1.0],
        Cell::Shieldstun => [0.45, 0.7, 0.3, 1.0],
        Cell::Held => [0.52, 0.28, 0.6, 1.0],
        Cell::Busy => [0.45, 0.42, 0.42, 1.0],
    }
}

pub fn draw_meter(list: &mut DrawList, atlas: &Atlas, meter: &Meter, players: usize) {
    let screen = Screen::new(list.view());
    const CELL: f32 = 17.0;
    // Everything fits in the top 230 pixels, which menus leave free.
    let row = if players > 2 { 36.0 } else { 50.0 };
    let width = CELL * CELLS as f32;
    let fit = ((screen.half_width * 2.0 - 60.0) / (width + 220.0)).min(1.0);
    // At the very top, where the camera leaves room.
    let top = -690.0;
    screen.place(list, [0.0, top], fit);
    let left = -width * 0.5;
    let height = row * players as f32;
    // The timer's torn paper behind all of it, twice so that a platform passing there does not show through.
    if let Some(plate) = atlas.part("w.plate") {
        let [x0, y0, x1, y1] = atlas.get(plate).bounds;
        let (from, to) = ([left - 260.0, -90.0], [-left + 260.0, height + 150.0]);
        let scale = [(to[0] - from[0]) / (x1 - x0), (to[1] - from[1]) / (y1 - y0)];
        list.to_pigment = -1.0;
        for _ in 0..2 {
            list.sprite(atlas, plate, [from[0] - x0 * scale[0], from[1] - y0 * scale[1]], 0.0, scale);
        }
        list.reset();
    }
    let mut x = left;
    for (name, color) in LEGEND {
        let middle = height + 48.0;
        list.line([x + 8.0, middle], [x + 8.0, middle], 16.0, color);
        x += 24.0 + list.text(atlas, name, [x + 22.0, middle + 9.0], 27.0, Align::Left) + 26.0;
    }
    for i in 0..players {
        let y = i as f32 * row;
        for (k, (cell, safe)) in meter.strip(i).iter().enumerate() {
            let x = left + (k as f32 + 0.5) * CELL;
            list.line([x, y - 9.0], [x, y + 3.0], CELL - 3.0, cell_color(*cell));
            if *safe {
                list.line([x - 4.0, y + 15.0], [x + 4.0, y + 15.0], 4.0, SAFE);
            }
        }
        list.pigment = i as u8;
        list.to_pigment = 1.0;
        let tag = label!("P{}", i + 1);
        list.text(atlas, tag.as_str(), [left - 16.0, y + 8.0], 34.0, Align::Right);
        list.to_pigment = 0.0;
        let m = meter.moves[i];
        if m.total > 0 {
            let counts = if m.hits_on > 0 {
                label!("{}/{}  HIT {}  ACTIVE {}  END {}", m.frame, m.total, m.hits_on, m.active, m.recovery)
            } else {
                label!("{}/{}", m.frame, m.total)
            };
            let x = left + i as f32 * width / players as f32;
            list.text(atlas, counts.as_str(), [x, height + 20.0], 32.0, Align::Left);
        }
    }
    if let Some((attacker, ticks)) = meter.advantage {
        let text = label!("P{} {:+}", attacker + 1, ticks);
        list.pigment = attacker;
        list.to_pigment = if ticks >= 0 { 1.0 } else { 0.0 };
        list.text(atlas, text.as_str(), [left + width + 24.0, 12.0], 46.0, Align::Left);
    }
    list.transform = Transform::IDENTITY;
    list.reset();
}

/// The last true combo each fighter took, from two hits on. Pale once the victim had a way out.
pub fn draw_combos(list: &mut DrawList, atlas: &Atlas, combos: &Combos) {
    let screen = Screen::new(list.view());
    // The row of a victim never moves, whoever else is hit.
    for (row, combo) in combos.all().iter().enumerate().filter(|(_, c)| c.hits >= 2) {
        screen.place(list, [screen.half_width - 90.0, -190.0 + row as f32 * 190.0], 1.0);
        list.line([-250.0, 0.0], [0.0, 0.0], 170.0, PAPER);
        list.alpha = if combo.running { 1.0 } else { 0.6 };
        list.pigment = combo.attacker;
        list.to_pigment = 1.0;
        list.text(atlas, label!("{} HITS", combo.hits).as_str(), [-125.0, 8.0], 84.0, Align::Center);
        list.to_pigment = 0.0;
        list.text(atlas, label!("{:.1}%", combo.damage).as_str(), [-125.0, 58.0], 44.0, Align::Center);
        list.reset();
    }
    list.transform = Transform::IDENTITY;
    list.reset();
}

/// A small controller per player: both sticks, and the buttons held.
pub fn draw_inputs(list: &mut DrawList, atlas: &Atlas, state: &MatchState) {
    let screen = Screen::new(list.view());
    const BUTTONS: [(u16, &str, P2); 6] = [
        (button::ATTACK, "A", [150.0, 24.0]),
        (button::SPECIAL, "B", [108.0, 52.0]),
        (button::JUMP | button::JUMP_ALT, "J", [150.0, -34.0]),
        (button::SHIELD, "S", [238.0, -48.0]),
        (button::GRAB, "G", [238.0, 10.0]),
        (button::TAUNT, "T", [108.0, -8.0]),
    ];
    for i in 0..state.players() {
        let input = state.fighters[i].input.raw();
        screen.place(list, [-screen.half_width + 90.0, -190.0 + i as f32 * 146.0], 0.82);
        list.alpha = 0.88;
        list.line([0.0, 0.0], [240.0, 0.0], 150.0, PAPER);
        list.alpha = 1.0;
        for (stick, center, radius) in [(input.stick, [0.0, 0.0], 50.0), (input.cstick, [194.0, 56.0], 15.0)] {
            list.circle(center, radius, INK);
            let tip =
                [center[0] + f32::from(stick[0]) / 127.0 * radius, center[1] - f32::from(stick[1]) / 127.0 * radius];
            list.line(center, tip, radius * 0.2, INK);
            list.line(tip, tip, radius * 0.62, HIT);
        }
        for (mask, name, at) in BUTTONS {
            let held = input.buttons & mask != 0;
            if held {
                list.line(at, at, 46.0, HIT);
            } else {
                list.circle(at, 22.0, INK);
            }
            list.to_pigment = if held { -1.0 } else { 0.0 };
            list.text(atlas, name, [at[0], at[1] + 11.0], 32.0, Align::Center);
            list.to_pigment = 0.0;
        }
    }
    list.transform = Transform::IDENTITY;
    list.reset();
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::data::{Bounds, FighterDef, Floor, StageDef};

    fn data() -> GameData {
        let bounds = Bounds { left: -240.0, right: 240.0, top: 192.0, bottom: -140.0 };
        let stage = StageDef {
            floors: vec![Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false }],
            blast: bounds,
            camera: bounds,
            ..StageDef::default()
        };
        GameData { fighters: vec![FighterDef::default()], stages: vec![stage] }
    }

    fn launched(launch: Vec2) -> Fighter {
        Fighter {
            action: Action::Hitstun,
            tumble: true,
            launch,
            launch_decay: sim::knockback::launch_decay(launch),
            clock: sim::knockback::HitstunClock { total: 40.0, left: 40.0 },
            pos: vec2(0.0, 0.01),
            ..Fighter::default()
        }
    }

    #[test]
    fn predicted_path_ends_on_the_floor_or_past_a_blast_line() {
        let data = data();
        let mut path = [Vec2::ZERO; LOOK_AHEAD];
        let (count, _) = predict(&data, 0, &launched(vec2(0.8, 1.5)), &mut path);
        let last = path[count - 1];
        assert!(count < LOOK_AHEAD && last.y >= 0.0 && last.y < 3.0, "{count} {last:?}");
        let (count, stunned) = predict(&data, 0, &launched(vec2(9.0, 4.0)), &mut path);
        assert!(path[count - 1].x > 200.0 && stunned < count);
    }

    #[test]
    fn a_hitbox_leaves_a_mark_that_fades() {
        let content = content::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("loads");
        let entrants = [Some(sim::Entrant::default()), None, None, None];
        let setup = sim::MatchSetup { stage: 0, rules: sim::Rules::default(), entrants, seed: 1 };
        let mut state = sim::new_match(&content.game, &setup);
        // The forward tilt.
        let tilt = 2;
        let mv = &content.game.fighters[usize::from(state.fighters[0].def)].moves[tilt];
        let (first, last) = mv.hitboxes.iter().fold((u16::MAX, 0), |(a, b), h| (a.min(h.frames.0), b.max(h.frames.1)));
        let f = &mut state.fighters[0];
        (f.action, f.mv, f.action_serial) = (Action::Move, tilt as u8, 9);
        let (mut traces, mut list) = (Traces::default(), DrawList::new());
        let mut shown = |state: &MatchState| {
            traces.tick(&content.game, state);
            list.begin(draw::View::default());
            traces.draw(&mut list);
            list.quads()
        };
        state.fighters[0].frame = first - 1;
        assert_eq!(shown(&state), 0, "nothing before the first active frame");
        state.fighters[0].frame = first;
        assert_eq!(shown(&state), 0, "the hitbox itself is on screen");
        let once = shown(&state);
        assert!(once > 0);
        assert_eq!(shown(&state), once, "a freeze adds nothing");
        state.fighters[0].frame = last + 1;
        assert_eq!(shown(&state), once, "still there once the move no longer hits");
        for _ in 0..Traces::LIFE {
            shown(&state);
        }
        assert_eq!(shown(&state), 0, "gone after a while");
    }

    #[test]
    fn a_fighter_in_control_has_no_path() {
        let mut path = [Vec2::ZERO; LOOK_AHEAD];
        assert_eq!(predict(&data(), 0, &Fighter::default(), &mut path), (0, 0));
    }
}
