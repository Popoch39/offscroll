//! Draws the effects. Everything here is a brush mark: strokes, spikes and stains of ink.

use crate::effects::*;
use crate::math::*;
use crate::parts::Parts;
use draw::{Atlas, DrawList, Mode, StrokeRow};

/// Longest stroke, in cross-sections.
const ROWS: usize = 640;
/// Pixels between two cross-sections of a trail.
const STEP: f32 = 18.0;

/// How the brush is loaded for one stroke.
#[derive(Clone, Copy, Debug)]
pub struct Load {
    pub half_width: f32,
    pub dryness: f32,
    /// Share of the stroke already painted, 0 to 1.
    pub done: f32,
    pub seed: f32,
}

/// Scratch space for strokes, kept between frames.
#[derive(Debug)]
pub struct Brush {
    rows: Vec<StrokeRow>,
}

impl Brush {
    pub fn new() -> Brush {
        Brush { rows: Vec::with_capacity(ROWS) }
    }

    pub fn clear(&mut self) {
        self.rows.clear();
    }

    /// Adds a cross-section and keeps count of the length.
    pub fn row(&mut self, at: P2, half_width: f32, dryness: f32) {
        if self.rows.len() == ROWS {
            return;
        }
        let length = self.rows.last().map_or(0.0, |r| r.length + length(sub(at, r.at)));
        self.rows.push(StrokeRow { at, half_width, dryness, length });
    }

    pub fn paint(&self, list: &mut DrawList, seed: f32, tone: f32) {
        list.stroke(&self.rows, seed, tone);
    }

    fn length(&self) -> f32 {
        self.rows.last().map_or(0.0, |r| r.length)
    }

    /// A straight stroke, pointed at both ends, painted up to `done` (0 to 1).
    pub fn line(&mut self, list: &mut DrawList, from: P2, to: P2, load: Load) {
        let Load { half_width, dryness, done, seed } = load;
        const N: usize = 24;
        self.clear();
        for i in 0..=N {
            let u = i as f32 / N as f32;
            let body = (u * (1.0 - u) * 4.0).max(0.0).powf(0.28);
            let wave = (u * 9.0 + seed).sin() * half_width * 0.12;
            let p = mix(from, to, u * done);
            self.row([p[0], p[1] + wave], half_width * body, dryness * (0.4 + 0.9 * u));
        }
        self.paint(list, seed, 1.0);
    }

    /// A broad stroke with round ends, loaded at the start and dry at the end. Something is written in it.
    pub fn banner(&mut self, list: &mut DrawList, half_length: f32, load: Load) {
        const N: usize = 56;
        let Load { half_width, dryness, done, seed } = load;
        self.clear();
        for i in 0..=N {
            let u = i as f32 / N as f32;
            let body = round_end(u.min(1.0 - u) * 2.0 * half_length, half_width * 0.8)
                * (1.0 + 0.05 * (u * 11.0 + seed).sin());
            let x = lerp(-half_length, half_length, u * done);
            // Only the tail past the word runs dry.
            let tail = smoothstep(1.0 - 0.7 * half_width / half_length, 1.0, u);
            self.row([x, (0.5 - u) * 26.0], half_width * body, dryness + 0.55 * tail);
        }
        self.paint(list, seed, 1.0);
    }

    /// A circle painted in one stroke, up to `done` (0 to 1), starting from the top left.
    pub fn enso(&mut self, list: &mut DrawList, at: P2, radius: f32, load: Load) {
        let Load { half_width, dryness, done, seed } = load;
        const N: usize = 56;
        self.clear();
        for i in 0..=N {
            let u = i as f32 / N as f32 * done;
            let wobble = 1.0 + 0.035 * (u * 5.0 + seed).sin() + 0.05 * u;
            let p = add(at, polar(-130.0 + u * 342.0, radius * wobble));
            let body = smoothstep(0.0, 0.08, u) * (1.0 - 0.75 * smoothstep(0.7, 1.0, u));
            // While it is being painted, the stroke ends in the round tip of the brush.
            let tip = round_end((done - u) * 342.0_f32.to_radians() * radius, half_width);
            self.row(p, half_width * (0.25 + 0.75 * body) * tip, dryness + 0.55 * u * u);
        }
        self.paint(list, seed, 1.0);
    }
}

/// Share of the full width at a distance from the end of a stroke, for an end as round as the brush.
fn round_end(distance: f32, radius: f32) -> f32 {
    let u = (distance / radius).clamp(0.0, 1.0);
    (u * (2.0 - u)).sqrt()
}

fn load(list: &mut DrawList, tint: Tint) {
    list.pigment = tint.slot;
    list.to_pigment = if tint.ink { 0.0 } else { 1.0 };
}

impl Effects {
    /// Washes in the paper itself, behind the stage.
    pub fn draw_washes(&self, list: &mut DrawList) {
        for p in self.blooms.iter() {
            load(list, p.tint);
            let u = p.age / p.life;
            let spread = 0.95 * (1.0 - (-p.age * 5.5).exp()) + 0.05 * u;
            let density = p.density * (1.0 - smoothstep(0.2, 1.0, u));
            list.shape(Mode::Bloom, p.at, [p.radius; 2], 0.0, [spread * 0.8, density, p.seed]);
        }
        list.reset();
    }

    /// Everything on the stage but behind the fighters.
    pub fn draw_behind(&self, list: &mut DrawList, atlas: &Atlas, parts: &Parts, brush: &mut Brush) {
        for p in self.stains.iter() {
            load(list, p.tint);
            list.alpha = 1.0 - smoothstep(0.5, 1.0, p.age / p.life);
            let half = [p.half[0] * (0.4 + p.age * 14.0).min(1.0), p.half[1]];
            list.shape(Mode::Drop, p.at, half, 0.0, [0.0; 3]);
        }
        list.reset();
        for p in self.splats.iter() {
            load(list, p.tint);
            let open = ease_snap((p.age / 0.09).min(1.0));
            let dried = smoothstep(0.35, 1.0, p.age / p.life);
            list.shape(Mode::Splat, p.at, p.half, p.angle, [open, dried, p.seed]);
        }
        list.reset();
        self.draw_shocks(list, Layer::Behind);
        for t in self.trails.iter().filter(|t| t.rows.len() >= 2) {
            self.draw_trail(list, brush, t);
        }
        for p in self.slashes.iter().filter(|p| p.age >= 0.0) {
            draw_slash(list, brush, p);
        }
        self.draw_smokes(list);
        for p in self.slips.iter() {
            draw_slip(list, brush, p);
        }
        self.draw_rings(list, brush, Layer::Behind);
        self.draw_spikes(list, atlas, parts, Layer::Behind);
        for p in self.puffs.iter() {
            let Some(part) = parts.dust[usize::from(p.kind)] else {
                continue;
            };
            let u = p.age / p.life;
            let s = p.scale * (0.6 + 1.1 * ease_out(u));
            // Thins out like a diluted wash. Dissolving something this small would leave grain.
            list.alpha = 0.85 * (1.0 - smoothstep(0.15, 1.0, u));
            list.far = 0.5;
            list.sprite(atlas, part, [p.at[0], p.at[1] - s * 16.0], p.angle * p.side, [s * p.side, s]);
        }
        list.reset();
        self.draw_glints(list, 1.0);
        self.draw_flashes(list, atlas, parts, 1.0);
    }

    /// Whole behind the fighters. In front, only its heart: a star must not hide them.
    fn draw_glints(&self, list: &mut DrawList, size: f32) {
        for p in self.glints.iter() {
            list.pigment = p.slot;
            // The light ones are small enough as they are.
            let size = size.max(200.0 / p.half[0]).min(1.0);
            list.shape(Mode::Glint, p.at, p.half.map(|h| h * size), p.angle, [p.age / p.life, 0.0, 0.0]);
        }
    }

    fn draw_smokes(&self, list: &mut DrawList) {
        for p in self.smokes.iter().filter(|p| p.age >= 0.0) {
            load(list, p.tint);
            let u = p.age / p.life;
            let r = lerp(p.radius.0, p.radius.1, ease_out(u));
            // The long ones are round again once they have slowed down.
            let long = lerp(p.stretch, 1.0, u * 0.6);
            let density = p.density * (1.0 - 0.6 * u);
            list.shape(Mode::Smoke, p.at, [r * long, r], p.angle, [u, density, p.seed]);
        }
        list.reset();
    }

    fn draw_shocks(&self, list: &mut DrawList, layer: Layer) {
        for p in self.shocks.iter().filter(|p| p.layer == layer && p.age >= 0.0) {
            load(list, p.tint);
            let u = p.age / p.life;
            let r = lerp(p.radius.0, p.radius.1, ease_out(u));
            list.shape(Mode::Shock, p.at, [r * p.squash, r], p.angle, [u, p.thickness, p.seed]);
        }
        list.reset();
    }

    fn draw_spikes(&self, list: &mut DrawList, atlas: &Atlas, parts: &Parts, layer: Layer) {
        for p in self.spikes.iter().filter(|p| p.layer == layer && p.age >= 0.0) {
            draw_spike(list, atlas, parts, p);
        }
        list.reset();
    }

    fn draw_flashes(&self, list: &mut DrawList, atlas: &Atlas, parts: &Parts, size: f32) {
        for p in self.flashes.iter() {
            let u = p.age / p.life;
            let s = p.scale.min(2.0 / size) * size * (0.75 + 0.5 * ease_out(u));
            list.to_pigment = -1.0;
            list.alpha = 1.0 - smoothstep(0.6, 1.0, u);
            for (part, turn, size) in [(parts.blots[0], 0.0, 1.0), (parts.blots[2], 70.0, 0.9)] {
                if let Some(part) = part {
                    list.sprite(atlas, part, p.at, p.angle + turn, [s * size; 2]);
                }
            }
        }
        list.reset();
    }

    /// Thin marks that may pass in front of a fighter without hiding it.
    pub fn draw_front(&self, list: &mut DrawList, atlas: &Atlas, parts: &Parts, brush: &mut Brush) {
        self.draw_flashes(list, atlas, parts, 0.4);
        self.draw_spikes(list, atlas, parts, Layer::Front);
        self.draw_rings(list, brush, Layer::Front);
        self.draw_shocks(list, Layer::Front);
        for p in self.motes.iter().filter(|p| p.age >= 0.0) {
            load(list, p.tint);
            let u = p.age / p.life;
            let v = length(p.velocity);
            let r = p.radius * (1.0 - smoothstep(0.45, 1.0, u));
            let half = [r * (1.0 + (v * 0.0016).min(5.0)), r];
            list.shape(Mode::Drop, p.at, half, angle_of(p.velocity), [(v * 0.001).min(1.0), 0.0, 0.0]);
        }
        for p in self.drops.iter().filter(|p| p.age >= 0.0) {
            load(list, p.tint);
            let v = length(p.velocity);
            let stretch = 1.0 + (v * 0.0011).min(4.5);
            // A slow drop quivers.
            let quiver = 0.16 * (p.age * 46.0 + p.radius).sin() * (1.0 - (v * 0.0007).min(1.0));
            let half = [p.radius * stretch * (1.0 + quiver), p.radius * (1.0 - quiver)];
            let wet = smoothstep(9.0, 15.0, p.radius);
            list.shape(Mode::Drop, p.at, half, angle_of(p.velocity), [(v * 0.001).min(1.0), wet, 0.0]);
        }
        self.draw_glints(list, 0.62);
        list.reset();
    }

    fn draw_rings(&self, list: &mut DrawList, brush: &mut Brush, layer: Layer) {
        const N: usize = 48;
        for p in self.rings.iter().filter(|p| p.layer == layer && p.age >= 0.0) {
            load(list, p.tint);
            let u = p.age / p.life;
            let r = lerp(p.from, p.to, ease_out(u));
            let (s, c) = p.angle.to_radians().sin_cos();
            brush.clear();
            for i in 0..=N {
                let t = i as f32 / N as f32;
                let (y, x) = (t * std::f32::consts::TAU * 0.93 + p.seed * 7.0).sin_cos();
                let (x, y) = (x * r * p.squash, y * r);
                let body = (std::f32::consts::PI * (t + 0.04).min(1.0)).sin().max(0.0).sqrt();
                let at = [p.at[0] + x * c - y * s, p.at[1] + x * s + y * c];
                brush.row(at, p.width * body * (1.0 - u * 0.5), 0.05 + u * u * 1.1);
            }
            brush.paint(list, p.seed, 1.0);
        }
        list.reset();
    }

    fn draw_trail(&self, list: &mut DrawList, brush: &mut Brush, t: &Trail) {
        // The recorded path is resampled with a spline, so a whip crack stays a curve.
        let at = |i: isize| t.rows[i.clamp(0, t.rows.len() as isize - 1) as usize].at;
        let budget = ROWS / t.rows.len();
        let pixels = list.view().scale();
        brush.clear();
        for (i, pair) in t.rows.windows(2).enumerate() {
            let gap = length(sub(pair[1].at, pair[0].at));
            let steps = ((gap * pixels / STEP).ceil() as usize).clamp(1, budget.min(8));
            let i = i as isize;
            let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            for j in 0..steps {
                let u = j as f32 / steps as f32;
                let p = [0, 1].map(|c| {
                    0.5 * (2.0 * p1[c]
                        + (p2[c] - p0[c]) * u
                        + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * u * u
                        + (3.0 * p1[c] - p0[c] - 3.0 * p2[c] + p3[c]) * u * u * u)
                });
                // The time of the passage travels in the dryness until the length is known.
                brush.row(p, 0.0, lerp(pair[0].time, pair[1].time, u));
            }
        }
        if let Some(last) = t.rows.last() {
            brush.row(last.at, 0.0, last.time);
        }
        let total = brush.length();
        if total < 12.0 {
            return;
        }
        let ended = if t.live { 0.0 } else { self.time - t.ended };
        let style = t.style;
        let tail = if t.live { 0.2 } else { 0.72 };
        let swell = 1.0 + 0.12 * (ended * 3.0).min(1.0);
        for row in &mut brush.rows {
            let f = row.length / total;
            let age = self.time - row.dryness;
            let shape = (0.12 + (f * 2.6).powf(0.8)).min(1.0) * (1.0 - tail * smoothstep(0.8, 1.0, f));
            row.half_width = style.width * shape * swell * round_end(total - row.length, style.width * 0.8);
            row.dryness =
                style.dry + age * style.rate * (0.75 + 0.5 * (1.0 - f)) + 0.34 * (1.0 - f) * (1.0 - f) + ended * 0.35;
        }
        load(list, style.tint);
        brush.paint(list, t.seed, 1.0);
        if let Some(slot) = style.core {
            load(list, Tint::pigment(slot));
            for row in &mut brush.rows {
                row.half_width *= 0.3;
            }
            brush.paint(list, t.seed + 1.0, 1.0);
        }
        list.reset();
    }
}

fn draw_spike(list: &mut DrawList, atlas: &Atlas, parts: &Parts, p: &Spike) {
    let Some(part) = parts.spikes[usize::from(p.kind)] else {
        return;
    };
    load(list, p.tint);
    let u = p.age / p.life;
    let outer = p.inner + p.reach * ease_snap(u);
    let inner = p.inner + p.reach * 0.96 * ease_in(u);
    let along = |r| add(p.at, polar(p.angle, r));
    let points = [along(inner), along((inner + outer) * 0.5), along(outer)];
    let width = p.width * (1.0 - u * u * 0.7);
    list.ribbon(atlas, part, &points, [0.0, 260.0], |_| width);
}

fn draw_slip(list: &mut DrawList, brush: &mut Brush, p: &Slip) {
    const N: usize = 64;
    let across = sub(p.to, p.from);
    let fill = |half: &dyn Fn(f32) -> f32, dry: &dyn Fn(f32) -> f32, drop: f32, brush: &mut Brush| {
        brush.clear();
        for i in 0..N {
            let u = i as f32 / (N - 1) as f32;
            let bend = (-(u * std::f32::consts::PI * 1.9).sin() * 34.0 - u * 26.0) * (length(across) / 700.0).min(1.0);
            let body = (std::f32::consts::PI * (u * 0.96 + 0.02)).sin().max(0.0).powf(0.45);
            let at = [p.from[0] + across[0] * u, p.from[1] + across[1] * u + bend + drop];
            brush.row(at, body * half(u), dry(u));
        }
    };
    load(list, Tint { slot: p.slot, ink: p.cut.is_none() });
    match p.cut {
        None => {
            let thin = 5.0 + 26.0 * (-p.age * 13.0).exp();
            // How far along the tip of the brush, which is as long and as thick as a crouching body.
            let far = |u: f32| (1.0 - u) * length(across);
            let belly =
                |u: f32| if p.loaded { smoothstep(0.0, 110.0, far(u)) * smoothstep(420.0, 120.0, far(u)) } else { 0.0 };
            fill(&|u| thin + 74.0 * belly(u), &|_| 0.02 + 0.8 * smoothstep(0.7, 1.2, p.age), 0.0, brush);
            brush.paint(list, p.seed, 1.0);
            if p.loaded {
                load(list, Tint::pigment(p.slot));
                fill(&|u| 30.0 * belly(u), &|_| 0.1, 0.0, brush);
                brush.paint(list, p.seed + 1.0, 1.0);
            }
        }
        Some(since) => {
            let open = ease_snap((since / 0.07).min(1.0)) * (1.0 - 0.25 * smoothstep(0.1, 0.7, since));
            let wide = 7.0 + p.width * open;
            let dry = |u: f32| 0.02 + 1.15 * (since / 0.95 + (1.0 - u) * 0.15).clamp(0.0, 1.0).powi(2);
            fill(&|_| wide, &dry, 0.0, brush);
            brush.paint(list, p.seed, 1.0);
            load(list, Tint::ink(p.slot));
            fill(&|_| wide * 0.16, &dry, 46.0, brush);
            brush.paint(list, p.seed + 2.0, 1.0);
        }
    }
    list.reset();
}

fn draw_slash(list: &mut DrawList, brush: &mut Brush, p: &Slash) {
    const N: usize = 28;
    load(list, p.tint);
    let u = p.age / p.life;
    let done = ease_out((p.age / 0.06).min(1.0));
    let across = sub(p.to, p.from);
    let l = length(across).max(1.0);
    let side = [-across[1] / l, across[0] / l];
    brush.clear();
    for i in 0..=N {
        let t = i as f32 / N as f32;
        let zigzag = if p.jag > 0.0 {
            let step = t * 7.0 + p.seed;
            let saw = (step.fract() - 0.5).abs() * 4.0 - 1.0;
            saw * p.jag * (0.5 + 0.5 * (step.floor() * 12.9 + p.seed).sin()) * (1.0 - t * 0.5)
        } else {
            0.0
        };
        let bend = p.bow * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0)) + zigzag;
        let at = mix(p.from, p.to, t * done);
        let body = if p.jag > 0.0 {
            1.0 - t
        } else if p.flick {
            (t * 7.0).min(1.0).sqrt() * (1.0 - t).powf(0.75)
        } else {
            (t * (1.0 - t) * 4.0).max(0.0).powf(0.45)
        };
        let width = p.width * body * (1.0 - 0.6 * u);
        brush.row([at[0] + side[0] * bend, at[1] + side[1] * bend], width, 0.02 + 1.15 * u * u + 0.2 * t);
    }
    brush.paint(list, p.seed, 1.0);
    list.reset();
}
