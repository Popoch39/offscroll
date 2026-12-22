//! A heavy frame in the style of a match: scenery, washes, four figures made of ribbons and sprites, strokes, drops, HUD.
//! It uses whatever parts the atlas has, so it does not depend on any fighter.

use std::f32::consts::TAU;

use draw::{Align, Atlas, DrawList, Mode, PartId, StrokeRow, Transform, View};

#[derive(Debug)]
pub struct Scene {
    scenery: Vec<(PartId, [f32; 2], f32)>,
    slab: Option<PartId>,
    long: Vec<PartId>,
    small: Vec<PartId>,
    spikes: Vec<PartId>,
    points: Vec<[f32; 2]>,
    rows: Vec<StrokeRow>,
}

/// Repeatable noise in 0..1.
fn chance(n: usize) -> f32 {
    let x = (n as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D) as f32 / u32::MAX as f32
}

impl Scene {
    pub fn new(atlas: &Atlas) -> Scene {
        let mut names: Vec<(&str, PartId)> = atlas.names().collect();
        names.sort_unstable_by_key(|(name, _)| *name);
        let of_body = |name: &str| !["w.", "f.", "d.", "n.", "t."].iter().any(|p| name.starts_with(p));
        let pick = |wanted: &dyn Fn(&str, f32) -> bool| -> Vec<PartId> {
            let shape = |id| atlas.get(id).width() / atlas.get(id).height().max(1.0);
            names.iter().filter(|(name, id)| wanted(name, shape(*id))).map(|(_, id)| *id).collect()
        };
        let scenery = [
            ("w.sun", [520.0, -650.0], 1.6),
            ("w.far", [0.0, -300.0], 1.7),
            ("w.temple", [-760.0, -60.0], 1.5),
            ("w.near", [0.0, -130.0], 1.7),
            ("w.water", [0.0, 330.0], 1.7),
        ];
        Scene {
            scenery: scenery.iter().filter_map(|&(n, at, s)| Some((atlas.part(n)?, at, s))).collect(),
            slab: atlas.part("w.slab"),
            long: pick(&|name, shape| of_body(name) && shape > 2.5),
            small: pick(&|name, shape| of_body(name) && shape <= 2.5),
            spikes: pick(&|name, _| name.starts_with("f.spike")),
            points: Vec::with_capacity(64),
            rows: Vec::with_capacity(256),
        }
    }

    /// Draws the frame at `time` seconds.
    pub fn draw(&mut self, atlas: &Atlas, list: &mut DrawList, size: [f32; 2], time: f32) {
        list.begin(View { center: [0.0, -330.0], zoom: 0.55, size, time });
        list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
        for &(id, at, scale) in &self.scenery {
            list.sprite(atlas, id, at, 0.0, [scale; 2]);
        }
        list.alpha = 0.55;
        list.screen(Mode::Mist, [-0.3, 0.75], 1.6, 0.2);
        list.screen(Mode::Mist, [0.05, 1.2], 2.2, 0.7);
        list.reset();
        list.to_pigment = 1.0;
        for i in 0..8 {
            list.pigment = (i % 4) as u8;
            let grown = 0.45 + 0.35 * ((time * 0.7 + i as f32 * 0.37) % 1.0);
            let at = [chance(i) * 3000.0 - 1500.0, chance(i + 50) * -1100.0];
            list.shape(Mode::Bloom, at, [700.0; 2], 0.0, [grown, 0.45, i as f32]);
        }
        list.reset();
        if let Some(slab) = self.slab {
            list.sprite(atlas, slab, [20.0, 0.0], 0.0, [2.2; 2]);
        }
        for i in 0..6 {
            self.stroke(list, i, time);
        }
        for i in 0..4 {
            self.figure(atlas, list, i, time);
        }
        self.splash(atlas, list, time);
        list.transform = Transform::IDENTITY;
        list.reset();
        for (i, text) in ["64%", "127%", "0%", "38%"].iter().enumerate() {
            list.pigment = i as u8;
            list.text(atlas, text, [i as f32 * 900.0 - 1350.0, 880.0], 150.0, Align::Center);
        }
    }

    fn stroke(&mut self, list: &mut DrawList, i: usize, time: f32) {
        self.rows.clear();
        let spin = time * 1.5 + i as f32 * 1.1;
        let center = [i as f32 * 560.0 - 1400.0, -500.0];
        let mut length = 0.0;
        for j in 0..90 {
            let f = j as f32 / 89.0;
            let angle = spin + f * 4.0;
            let radius = 330.0 + 90.0 * (f * 5.0).sin();
            length += radius * 4.0 / 89.0;
            self.rows.push(StrokeRow {
                at: [center[0] + angle.cos() * radius, center[1] + angle.sin() * radius],
                half_width: 62.0 * (0.12 + f).min(1.0) * (1.0 - f.powi(12) * 0.9),
                dryness: 0.6 * (1.0 - f),
                length,
            });
        }
        list.pigment = (i % 4) as u8;
        list.to_pigment = if i.is_multiple_of(3) { 0.0 } else { 1.0 };
        list.stroke(&self.rows, i as f32 * 0.73, 1.0);
    }

    fn figure(&mut self, atlas: &Atlas, list: &mut DrawList, i: usize, time: f32) {
        let facing = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        list.reset();
        list.pigment = i as u8;
        list.transform = Transform::new([i as f32 * 620.0 - 930.0, -240.0], 0.0, [facing, 1.0]);
        for j in 0..56 {
            let Some(&part) = self.long.get(j % self.long.len().max(1)) else { break };
            let p = atlas.get(part);
            let bend = 0.06 * (time * 4.0 + j as f32).sin();
            let start = j as f32 * 0.45 + time * 0.3;
            let mut at = [chance(j) * 160.0 - 80.0, chance(j + 9) * 240.0 - 120.0];
            let step = p.width().min(420.0) * 0.6 / 11.0;
            self.points.clear();
            for k in 0..12 {
                self.points.push(at);
                let angle = start + bend * k as f32;
                at = [at[0] + angle.cos() * step, at[1] + angle.sin() * step];
            }
            list.far = if j < 12 { 0.6 } else { 0.0 };
            list.ribbon(atlas, part, &self.points, [p.bounds[0], p.bounds[2]], |_| 0.5);
        }
        for j in 0..24 {
            let Some(&part) = self.small.get((i * 7 + j) % self.small.len().max(1)) else { break };
            let at = [chance(j + 100) * 260.0 - 130.0, chance(j + 200) * 420.0 - 210.0];
            list.sprite(atlas, part, at, 12.0 * (time * 3.0 + j as f32).sin(), [0.7; 2]);
        }
    }

    fn splash(&mut self, atlas: &Atlas, list: &mut DrawList, time: f32) {
        list.transform = Transform::IDENTITY;
        list.reset();
        for i in 0..1600 {
            let life = (time * 0.9 + chance(i)) % 1.0;
            let angle = chance(i + 1000) * TAU;
            let speed = 300.0 + 900.0 * chance(i + 2000);
            let from = [((i % 4) as f32 - 1.5) * 620.0, -420.0];
            let at = [from[0] + angle.cos() * speed * life, from[1] + angle.sin() * speed * life + 700.0 * life * life];
            let radius = 3.0 + 13.0 * chance(i + 3000).powi(3);
            list.pigment = (i % 4) as u8;
            list.to_pigment = if i % 5 > 1 { 1.0 } else { 0.0 };
            list.shape(Mode::Drop, at, [radius * 2.0, radius], angle.to_degrees(), [0.7, 0.0, 0.0]);
        }
        for i in 0..160 {
            let Some(&part) = self.spikes.get(i % self.spikes.len().max(1)) else { break };
            let angle = chance(i + 5000) * TAU;
            let from = [((i % 4) as f32 - 1.5) * 620.0, -420.0];
            let reach = 80.0 + 200.0 * ((time * 2.0 + chance(i + 6000)) % 1.0);
            let point = |r: f32| [from[0] + angle.cos() * r, from[1] + angle.sin() * r];
            list.pigment = (i % 4) as u8;
            list.to_pigment = (i % 2) as f32;
            list.ribbon(atlas, part, &[point(reach), point(reach + 160.0), point(reach + 320.0)], [0.0, 260.0], |_| {
                0.9
            });
        }
    }
}
