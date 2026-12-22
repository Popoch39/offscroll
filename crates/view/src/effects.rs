//! Live ink: strokes that dry along their path, drops that stain the floor, washes, spikes, rings and dust.
//!
//! Everything lives in fixed-size pools. When one is full the oldest mark gives its place, so nothing is
//! allocated during a match. Effects run on real time and keep moving while the fighters are frozen in hitlag.

use crate::math::*;
use sim::data::{Effect, Floor};

const GRAVITY: f32 = 5200.0;
const TRAIL_ROWS: usize = 96;
const TRAILS: usize = 24;
/// Seconds a finished trail takes to dry out completely.
const DRYING: f32 = 1.4;

/// Pigment slot, and whether the mark is black ink instead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tint {
    pub slot: u8,
    pub ink: bool,
}

impl Tint {
    pub fn pigment(slot: u8) -> Tint {
        Tint { slot, ink: false }
    }

    pub fn ink(slot: u8) -> Tint {
        Tint { slot, ink: true }
    }
}

/// Fixed-capacity list. Keeps painter's order until it is full.
#[derive(Debug)]
pub struct Pool<T> {
    items: Vec<T>,
    capacity: usize,
    oldest: usize,
}

impl<T> Pool<T> {
    fn new(capacity: usize) -> Pool<T> {
        Pool { items: Vec::with_capacity(capacity), capacity, oldest: 0 }
    }

    fn push(&mut self, item: T) {
        if self.items.len() < self.capacity {
            self.items.push(item);
        } else {
            self.items[self.oldest] = item;
            self.oldest = (self.oldest + 1) % self.capacity;
        }
    }

    fn keep(&mut self, f: impl FnMut(&mut T) -> bool) {
        let before = self.items.len();
        self.items.retain_mut(f);
        if self.items.len() < before {
            self.oldest = 0;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }

    fn clear(&mut self) {
        self.items.clear();
        self.oldest = 0;
    }
}

/// Which side of the fighters a mark is painted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Behind,
    Front,
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub at: P2,
    pub velocity: P2,
    pub radius: f32,
    pub tint: Tint,
    age: f32,
}

/// A drop that landed.
#[derive(Clone, Copy, Debug)]
pub struct Stain {
    pub at: P2,
    pub half: P2,
    pub tint: Tint,
    pub age: f32,
    pub life: f32,
}

/// A pointed mark thrown out of an impact.
#[derive(Clone, Copy, Debug)]
pub struct Spike {
    pub at: P2,
    pub angle: f32,
    pub inner: f32,
    pub reach: f32,
    pub width: f32,
    pub tint: Tint,
    pub kind: u8,
    pub layer: Layer,
    pub age: f32,
    pub life: f32,
}

/// A wash of pigment that spreads on the paper.
#[derive(Clone, Copy, Debug)]
pub struct Bloom {
    pub at: P2,
    pub radius: f32,
    pub density: f32,
    pub tint: Tint,
    pub seed: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub at: P2,
    pub from: f32,
    pub to: f32,
    pub width: f32,
    pub angle: f32,
    /// Width of the ellipse for a height of 1.
    pub squash: f32,
    pub tint: Tint,
    pub layer: Layer,
    pub seed: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub at: P2,
    pub velocity: P2,
    pub angle: f32,
    pub side: f32,
    pub scale: f32,
    pub kind: u8,
    pub age: f32,
    pub life: f32,
}

/// Bare paper showing through at the point of impact.
#[derive(Clone, Copy, Debug)]
pub struct Flash {
    pub at: P2,
    pub scale: f32,
    pub angle: f32,
    pub age: f32,
    pub life: f32,
}

/// A dash drawn as a thin line behind the loaded brush its fighter has become. The line fills all at once when it cuts.
#[derive(Clone, Copy, Debug)]
pub struct Slip {
    pub from: P2,
    pub to: P2,
    pub slot: u8,
    pub seed: f32,
    pub age: f32,
    /// Seconds since the cut.
    pub cut: Option<f32>,
    /// Half the width of the cut.
    pub width: f32,
    /// Its fighter still dashes.
    pub live: bool,
    /// The fighter is only ink for now, and the tip of the stroke stands for it.
    pub loaded: bool,
}

/// One straight brush stroke, drawn fast and left to dry: clanks, cuts, lightning.
#[derive(Clone, Copy, Debug)]
pub struct Slash {
    pub from: P2,
    pub to: P2,
    /// Sideways bend at the middle.
    pub bow: f32,
    /// Sideways zigzag, for lightning.
    pub jag: f32,
    pub width: f32,
    pub tint: Tint,
    pub seed: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TrailRow {
    pub at: P2,
    pub time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrailStyle {
    pub width: f32,
    pub tint: Tint,
    /// A second, thinner stroke of this pigment down the middle.
    pub core: Option<u8>,
    pub dry: f32,
    /// How fast it dries, in dryness per second.
    pub rate: f32,
}

#[derive(Debug)]
pub struct Trail {
    pub rows: Vec<TrailRow>,
    pub style: TrailStyle,
    pub seed: f32,
    pub live: bool,
    pub ended: f32,
    serial: u32,
}

/// Handle on a trail being painted. Goes stale harmlessly when the pool reuses the slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailId {
    slot: u8,
    serial: u32,
}

#[derive(Debug)]
pub struct Effects {
    pub time: f32,
    pub drops: Pool<Drop>,
    pub stains: Pool<Stain>,
    pub spikes: Pool<Spike>,
    pub blooms: Pool<Bloom>,
    pub rings: Pool<Ring>,
    pub puffs: Pool<Puff>,
    pub flashes: Pool<Flash>,
    pub slashes: Pool<Slash>,
    pub slips: Pool<Slip>,
    pub trails: Vec<Trail>,
    serial: u32,
    pub dice: Dice,
}

/// Drops thrown out of a point.
#[derive(Clone, Copy, Debug)]
pub struct Spray {
    pub count: usize,
    pub speed: f32,
    /// Degrees to each side.
    pub spread: f32,
    pub radius: f32,
    /// `None` mixes ink with the pigment of `slot`.
    pub tint: Option<Tint>,
    pub slot: u8,
}

/// A ring seen from any side.
#[derive(Clone, Copy, Debug)]
pub struct Hoop {
    /// At the start and at the end.
    pub radius: (f32, f32),
    pub width: f32,
    pub life: f32,
    pub tint: Tint,
    pub angle: f32,
    pub squash: f32,
    pub layer: Layer,
}

#[derive(Clone, Copy, Debug)]
struct Burst {
    count: usize,
    radius: f32,
    power: f32,
    slot: u8,
    /// Seconds the spikes wait before they fade.
    hold: f32,
}

/// What a hit looks like.
#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub at: P2,
    /// Launch direction in paint space.
    pub angle: f32,
    /// 0 for a jab, 1 for a finishing smash.
    pub power: f32,
    pub slot: u8,
    pub effect: Effect,
    /// Seconds of hitlag.
    pub freeze: f32,
}

impl Effects {
    pub fn new() -> Effects {
        let style = TrailStyle { width: 0.0, tint: Tint::default(), core: None, dry: 0.0, rate: 1.0 };
        let trail = |_| Trail {
            rows: Vec::with_capacity(TRAIL_ROWS),
            style,
            seed: 0.0,
            live: false,
            ended: f32::MIN,
            serial: 0,
        };
        Effects {
            time: 0.0,
            drops: Pool::new(512),
            stains: Pool::new(192),
            spikes: Pool::new(224),
            blooms: Pool::new(16),
            rings: Pool::new(40),
            puffs: Pool::new(96),
            flashes: Pool::new(12),
            slashes: Pool::new(32),
            slips: Pool::new(8),
            trails: (0..TRAILS).map(trail).collect(),
            serial: 0,
            dice: Dice::new(77),
        }
    }

    pub fn clear(&mut self) {
        self.drops.clear();
        self.stains.clear();
        self.spikes.clear();
        self.blooms.clear();
        self.rings.clear();
        self.puffs.clear();
        self.flashes.clear();
        self.slashes.clear();
        self.slips.clear();
        for t in &mut self.trails {
            t.rows.clear();
            t.live = false;
        }
    }

    pub fn step(&mut self, floors: &[Floor], lowest: f32, dt: f32) {
        self.time += dt;
        let Effects { drops, stains, dice, .. } = self;
        drops.keep(|p| {
            let before = p.at;
            p.age += dt;
            p.velocity[1] += GRAVITY * dt;
            let drag = (-1.5 * dt).exp();
            p.velocity = [p.velocity[0] * drag, p.velocity[1] * drag];
            p.at = [before[0] + p.velocity[0] * dt, before[1] + p.velocity[1] * dt];
            if let Some(floor) = crossed(floors, before, p.at) {
                let stretch = 2.0 + (p.velocity[0].abs() * 0.0012).min(4.0);
                stains.push(Stain {
                    at: [p.at[0], floor + dice.range(4.0, 14.0)],
                    half: [p.radius * stretch, p.radius * 0.5],
                    tint: p.tint,
                    age: 0.0,
                    life: 3.2,
                });
                return false;
            }
            p.at[1] < lowest && p.age < 3.0
        });
        stains.keep(|p| older(&mut p.age, p.life, dt));
        self.spikes.keep(|p| older(&mut p.age, p.life, dt));
        self.blooms.keep(|p| older(&mut p.age, p.life, dt));
        // A new wash dilutes the older ones under it, or they would pile up behind the fight.
        let washes = &mut self.blooms.items;
        for i in 0..washes.len() {
            let p = washes[i];
            let covers = |q: &&Bloom| q.age < p.age && length(sub(q.at, p.at)) < (q.radius + p.radius) * 0.6;
            let above = washes.iter().filter(covers).count();
            washes[i].density *= (-3.5 * above as f32 * dt).exp();
        }
        self.rings.keep(|p| older(&mut p.age, p.life, dt));
        self.flashes.keep(|p| older(&mut p.age, p.life, dt));
        self.slashes.keep(|p| older(&mut p.age, p.life, dt));
        self.slips.keep(|p| {
            p.age += dt;
            match &mut p.cut {
                Some(since) => older(since, 1.5, dt),
                // The dash was interrupted.
                None => p.age < 1.2,
            }
        });
        self.puffs.keep(|p| {
            let drag = (-6.0 * dt).exp();
            p.velocity = [p.velocity[0] * drag, p.velocity[1] * drag];
            p.at = [p.at[0] + p.velocity[0] * dt, p.at[1] + p.velocity[1] * dt];
            older(&mut p.age, p.life, dt)
        });
        for t in &mut self.trails {
            if !t.live && !t.rows.is_empty() && self.time - t.ended > DRYING {
                t.rows.clear();
            }
        }
    }

    // ------------------------------------------------------------ trails

    pub fn start_trail(&mut self, style: TrailStyle) -> TrailId {
        let slot = self
            .trails
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let rank = |t: &Trail| {
                    if t.rows.is_empty() && !t.live { f32::MIN } else { t.ended }
                };
                rank(a).total_cmp(&rank(b))
            })
            .map_or(0, |(i, _)| i);
        self.serial = self.serial.wrapping_add(1);
        let seed = self.dice.range(0.0, 5.0);
        let t = &mut self.trails[slot];
        t.rows.clear();
        t.style = style;
        t.seed = seed;
        t.live = true;
        t.ended = f32::MAX;
        t.serial = self.serial;
        TrailId { slot: slot as u8, serial: self.serial }
    }

    pub fn extend_trail(&mut self, id: TrailId, at: P2) {
        let time = self.time;
        let t = &mut self.trails[usize::from(id.slot)];
        if t.serial != id.serial || !t.live {
            return;
        }
        // A frozen brush does not pile up rows on one spot.
        if t.rows.last().is_some_and(|last| length(sub(last.at, at)) < 3.0) {
            return;
        }
        if t.rows.len() == TRAIL_ROWS {
            let mut index = 0;
            t.rows.retain(|_| {
                index += 1;
                index % 2 == 1
            });
        }
        t.rows.push(TrailRow { at, time });
    }

    pub fn end_trail(&mut self, id: TrailId) {
        let time = self.time;
        let t = &mut self.trails[usize::from(id.slot)];
        if t.serial == id.serial && t.live {
            t.live = false;
            t.ended = time;
        }
    }

    // ------------------------------------------------------------ building blocks

    pub fn spray(&mut self, at: P2, angle: f32, spray: Spray) {
        let Spray { count, speed, spread, radius, tint, slot } = spray;
        for _ in 0..count {
            let d = &mut self.dice;
            let direction = angle + d.spread() * spread;
            let v = speed * (0.25 + d.unit().powf(1.6) * 1.1);
            let size = radius * (0.25 + 1.1 * d.unit().powi(3));
            let tint = tint.unwrap_or(Tint { slot, ink: d.unit() < 0.4 });
            self.drops.push(Drop { at, velocity: polar(direction, v), radius: size, tint, age: 0.0 });
        }
    }

    pub fn bloom(&mut self, at: P2, radius: f32, density: f32, life: f32, tint: Tint) {
        let seed = self.dice.range(0.0, 9.0);
        self.blooms.push(Bloom { at, radius, density, tint, seed, age: 0.0, life });
    }

    pub fn ring(&mut self, at: P2, (from, to): (f32, f32), width: f32, life: f32, tint: Tint) {
        self.oval(at, Hoop { radius: (from, to), width, life, tint, angle: 0.0, squash: 1.0, layer: Layer::Behind });
    }

    pub fn oval(&mut self, at: P2, hoop: Hoop) {
        let Hoop { radius: (from, to), width, life, tint, angle, squash, layer } = hoop;
        let seed = self.dice.range(0.0, 5.0);
        self.rings.push(Ring { at, from, to, width, angle, squash, tint, layer, seed, age: 0.0, life });
    }

    pub fn slash(&mut self, from: P2, to: P2, width: f32, life: f32, tint: Tint, jag: f32) {
        let bow = self.dice.range(-0.06, 0.06) * length(sub(to, from));
        let seed = self.dice.range(0.0, 5.0);
        self.slashes.push(Slash { from, to, bow, jag, width, tint, seed, age: 0.0, life });
    }

    fn flash(&mut self, at: P2, scale: f32, life: f32) {
        let angle = self.dice.range(0.0, 360.0);
        self.flashes.push(Flash { at, scale, angle, age: 0.0, life });
    }

    /// Spikes all around a point, longer toward `angle`.
    fn spikes_around(&mut self, at: P2, angle: f32, burst: Burst) {
        let Burst { count, radius, power, slot, hold } = burst;
        for i in 0..count {
            let d = &mut self.dice;
            let a = angle + (i as f32 + (d.unit() - 0.5) * 0.8) / count as f32 * 360.0;
            let toward = (0.5 + 0.5 * (a - angle).to_radians().cos()).powf(1.6);
            let reach = radius * (0.35 + 0.7 * d.unit()) * (0.45 + 1.05 * toward);
            let width = 0.5 + 1.3 * d.unit().powi(2) + toward * 0.5 + power * 0.3;
            let (age, life) = (-d.unit() * 0.025, hold + d.range(0.16, 0.34));
            let (kind, tint) = (d.pick(4) as u8, Tint { slot, ink: i % 5 <= 2 });
            let inner = radius * 0.17;
            // Light hits are small enough to paint over the fighters. Strong ones stay behind, but for a few thin marks.
            let front = power < 0.3 || i % 4 == 0;
            let (layer, width) = if front { (Layer::Front, width * 0.8) } else { (Layer::Behind, width) };
            self.spikes.push(Spike { at, angle: a, inner, reach, width, tint, kind, layer, age, life });
        }
    }

    // ------------------------------------------------------------ what happens in a match

    pub fn impact(&mut self, hit: Impact) {
        let Impact { at, angle, power, slot, effect, freeze } = hit;
        let radius = 170.0 + power * 400.0;
        let pigment = Tint::pigment(slot);
        self.flash(at, 1.2 + power * 2.6, (freeze * 0.55 + 0.03).min(0.2));
        self.spikes_around(
            at,
            angle,
            Burst { count: (12.0 + power * 22.0) as usize, radius, power, slot, hold: freeze * 0.7 },
        );
        self.spray(
            at,
            angle,
            Spray {
                count: (14.0 + power * 46.0) as usize,
                speed: 1200.0 + power * 2300.0,
                spread: 62.0,
                radius: 11.0 + power * 15.0,
                tint: None,
                slot,
            },
        );
        self.spray(
            at,
            angle + 180.0,
            Spray { count: (5.0 + power * 12.0) as usize, speed: 900.0, spread: 90.0, radius: 9.0, tint: None, slot },
        );
        self.oval(
            at,
            Hoop {
                radius: (40.0, radius * 1.05),
                width: 10.0 + power * 14.0,
                life: 0.34 + power * 0.2,
                tint: Tint::ink(slot),
                angle,
                squash: 0.34,
                layer: Layer::Front,
            },
        );
        if power > 0.35 {
            let ahead = add(at, polar(angle, 90.0));
            self.bloom(ahead, 280.0 + power * 400.0, 0.28 + power * 0.12, 0.7 + power * 0.6, pigment);
        }
        match effect {
            Effect::Normal => {}
            Effect::Slash => {
                // Shorter on the way down, or it would run through the floor.
                let short = |p: P2| [p[0] * 0.45, p[1] * 0.45];
                let reach = polar(angle - 62.0, radius * (0.9 + power * 0.5));
                self.slash(sub(at, short(reach)), add(at, reach), 14.0 + power * 30.0, freeze + 0.42, pigment, 0.0);
                let thin = polar(angle - 74.0, radius * (0.7 + power * 0.5));
                self.slash(sub(at, short(thin)), add(at, thin), 5.0 + power * 8.0, freeze + 0.3, Tint::ink(slot), 0.0);
            }
            Effect::Electric => {
                for i in 0..5 {
                    let reach =
                        polar(angle + i as f32 * 72.0 + self.dice.spread() * 30.0, radius * self.dice.range(0.8, 1.5));
                    let tint = Tint { slot, ink: i % 2 == 0 };
                    self.slash(at, add(at, reach), 8.0 + power * 10.0, freeze + 0.16, tint, 46.0 + power * 40.0);
                }
            }
            Effect::Toll => {
                for i in 0..3 {
                    let i = i as f32;
                    let to = radius * (1.1 + i * 0.45);
                    let seed = self.dice.range(0.0, 5.0);
                    self.rings.push(Ring {
                        at,
                        from: 70.0,
                        to,
                        width: 30.0 - i * 8.0,
                        angle: 0.0,
                        squash: 1.0,
                        tint: pigment,
                        layer: Layer::Behind,
                        seed,
                        age: -i * 0.06,
                        life: 0.5 + i * 0.1,
                    });
                }
            }
        }
    }

    /// The column of ink where a fighter crossed the blast line. `angle` points back into the stage.
    pub fn blast(&mut self, at: P2, angle: f32, size: f32, slot: u8) {
        for i in 0..34 {
            let d = &mut self.dice;
            let a = angle + d.spread() * 44.0;
            let (reach, width) = (d.range(900.0, 2900.0) * size, d.range(3.0, 9.0) * size);
            let (age, life) = (-d.unit() * 0.06, d.range(0.45, 0.85));
            let tint = Tint { slot, ink: i % 3 == 0 };
            let (inner, kind) = (30.0 * size, (i % 4) as u8);
            let layer = Layer::Behind;
            self.spikes.push(Spike { at, angle: a, inner, reach, width, tint, kind, layer, age, life });
        }
        self.bloom(at, 1500.0 * size, 0.5, 1.5, Tint::pigment(slot));
        self.bloom(add(at, polar(angle, 700.0 * size)), 900.0 * size, 0.38, 1.3, Tint::pigment(slot));
        self.spray(
            at,
            angle,
            Spray { count: 90, speed: 5200.0 * size, spread: 50.0, radius: 20.0 * size, tint: None, slot },
        );
    }

    /// Dust kicked up at the feet. `lean` pushes it sideways, -1 to 1.
    pub fn dust(&mut self, at: P2, strength: f32, lean: f32) {
        for i in 0..6 {
            let d = &mut self.dice;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let v = d.range(160.0, 620.0) * strength;
            self.puffs.push(Puff {
                at: [at[0] + side * d.range(10.0, 60.0), at[1] - 6.0],
                velocity: [
                    side * v * (1.0 - lean.abs() * 0.7) + lean * 700.0 * strength,
                    -d.range(20.0, 190.0) * strength,
                ],
                angle: d.range(-20.0, 20.0),
                side,
                scale: d.range(0.5, 1.1) * strength,
                kind: d.pick(4) as u8,
                age: 0.0,
                life: d.range(0.28, 0.5),
            });
        }
        let angle = -90.0 + lean * 50.0;
        self.spray(
            [at[0], at[1] - 4.0],
            angle,
            Spray { count: 7, speed: 420.0 * strength, spread: 80.0, radius: 7.0, tint: Some(Tint::ink(0)), slot: 0 },
        );
    }

    /// A body thrown into a surface splashes ink along it. `away` points out of the surface.
    pub fn slam(&mut self, at: P2, away: f32, strength: f32, slot: u8) {
        let hoop =
            |radius, width, life, tint, layer| Hoop { radius, width, life, tint, angle: away, squash: 0.18, layer };
        self.oval(at, hoop((50.0, 480.0 * strength), 26.0 * strength, 0.42, Tint::ink(slot), Layer::Behind));
        self.oval(at, hoop((30.0, 300.0 * strength), 12.0 * strength, 0.34, Tint::pigment(slot), Layer::Front));
        for side in [-1.0, 1.0] {
            let count = (6.0 + 12.0 * strength) as usize;
            let (speed, radius) = (1900.0 * strength, 13.0 * strength);
            self.spray(at, away + side * 62.0, Spray { count, speed, spread: 22.0, radius, tint: None, slot });
        }
        let power = 0.5 * strength;
        self.spikes_around(at, away, Burst { count: 9, radius: 230.0 * strength, power, slot, hold: 0.05 });
    }

    /// A jump in mid-air pushes off a puddle of ink.
    pub fn puddle(&mut self, at: P2, slot: u8) {
        self.oval(
            [at[0], at[1] + 20.0],
            Hoop {
                radius: (20.0, 210.0),
                width: 17.0,
                life: 0.45,
                tint: Tint::ink(slot),
                angle: 90.0,
                squash: 0.2,
                layer: Layer::Behind,
            },
        );
        self.spray(
            [at[0], at[1] + 20.0],
            90.0,
            Spray { count: 16, speed: 900.0, spread: 70.0, radius: 11.0, tint: Some(Tint::ink(slot)), slot },
        );
    }

    pub fn blocked(&mut self, at: P2, power: f32, slot: u8) {
        self.flash(at, 0.7 + power, 0.09);
        self.ring(at, (30.0, 150.0 + power * 200.0), 12.0, 0.3, Tint::ink(slot));
        self.ring(at, (20.0, 90.0 + power * 140.0), 6.0, 0.24, Tint::pigment(slot));
        self.spray(
            at,
            -90.0,
            Spray { count: 6 + (power * 12.0) as usize, speed: 700.0, spread: 160.0, radius: 7.0, tint: None, slot },
        );
    }

    pub fn parry(&mut self, at: P2, slot: u8) {
        self.flash(at, 2.6, 0.2);
        self.ring(at, (60.0, 520.0), 22.0, 0.42, Tint::ink(slot));
        self.ring(at, (30.0, 340.0), 10.0, 0.5, Tint::pigment(slot));
        for i in 0..12 {
            let long = i % 3 == 0;
            self.spikes.push(Spike {
                at,
                angle: i as f32 * 30.0,
                inner: 90.0,
                reach: if long { 420.0 } else { 210.0 },
                width: if long { 1.7 } else { 0.9 },
                tint: Tint { slot, ink: !long },
                kind: (i % 4) as u8,
                layer: Layer::Behind,
                age: 0.0,
                life: 0.4,
            });
        }
    }

    pub fn clank(&mut self, at: P2, power: f32) {
        self.flash(at, 1.3 + power, 0.12);
        for angle in [38.0, 142.0] {
            let reach = polar(angle, 190.0 + power * 200.0);
            self.slash(sub(at, reach), add(at, reach), 16.0 + power * 12.0, 0.38, Tint::ink(0), 0.0);
        }
        for angle in [0.0, 180.0] {
            self.spray(
                at,
                angle,
                Spray { count: 12, speed: 1500.0, spread: 34.0, radius: 9.0, tint: Some(Tint::ink(0)), slot: 0 },
            );
        }
    }

    pub fn armor(&mut self, at: P2, slot: u8) {
        self.ring(at, (150.0, 70.0), 26.0, 0.26, Tint::ink(slot));
        self.spray(
            at,
            -90.0,
            Spray { count: 10, speed: 800.0, spread: 180.0, radius: 8.0, tint: Some(Tint::ink(slot)), slot },
        );
    }

    pub fn counter(&mut self, at: P2, slot: u8) {
        self.flash(at, 2.0, 0.16);
        self.ring(at, (620.0, 60.0), 20.0, 0.3, Tint::pigment(slot));
        self.ring(at, (60.0, 420.0), 12.0, 0.5, Tint::ink(slot));
    }

    pub fn shield_break(&mut self, at: P2, slot: u8) {
        self.flash(at, 3.4, 0.2);
        self.spikes_around(at, -90.0, Burst { count: 30, radius: 620.0, power: 1.0, slot, hold: 0.2 });
        self.bloom(at, 700.0, 0.42, 1.2, Tint::pigment(slot));
        self.ring(at, (120.0, 760.0), 34.0, 0.6, Tint::pigment(slot));
        self.spray(
            at,
            -90.0,
            Spray { count: 54, speed: 2400.0, spread: 120.0, radius: 20.0, tint: Some(Tint::pigment(slot)), slot },
        );
    }

    /// The sparkle of a ledge grab or a tech.
    pub fn glint(&mut self, at: P2, slot: u8) {
        self.flash(at, 0.8, 0.12);
        for i in 0..6 {
            self.spikes.push(Spike {
                at,
                angle: i as f32 * 60.0 + 30.0,
                inner: 26.0,
                reach: 120.0,
                width: 0.6,
                tint: Tint::ink(slot),
                kind: (i % 4) as u8,
                layer: Layer::Behind,
                age: 0.0,
                life: 0.24,
            });
        }
    }

    /// Last sight of a fighter thrown into the sky.
    pub fn twinkle(&mut self, at: P2, size: f32, slot: u8) {
        for i in 0..8 {
            let long = i % 2 == 0;
            self.spikes.push(Spike {
                at,
                angle: i as f32 * 45.0,
                inner: 4.0 * size,
                reach: if long { 340.0 } else { 140.0 } * size,
                width: if long { 1.6 } else { 0.8 } * size,
                tint: Tint { slot, ink: false },
                kind: (i % 4) as u8,
                layer: Layer::Behind,
                age: 0.0,
                life: 0.7,
            });
        }
        self.ring(at, (20.0 * size, 300.0 * size), 12.0 * size, 0.7, Tint::pigment(slot));
    }

    /// A curl of ink left behind by a fast launch.
    pub fn loop_of_smoke(&mut self, at: P2, angle: f32, radius: f32, slot: u8) {
        self.oval(
            at,
            Hoop {
                radius: (radius * 0.7, radius * 1.25),
                width: 9.0,
                life: 0.34,
                tint: Tint::ink(slot),
                angle,
                squash: 0.32,
                layer: Layer::Behind,
            },
        );
    }

    /// Four broad strokes and a wash: a signature spent on this hit.
    pub fn stamp(&mut self, at: P2, slot: u8) {
        for (from, to) in crate::hud::SEAL.iter().take(4) {
            let place = |p: &P2| [at[0] + p[0] * 330.0, at[1] + p[1] * 330.0];
            self.slash(place(from), place(to), 46.0, 0.7, Tint::pigment(slot), 0.0);
        }
        self.bloom(at, 800.0, 0.45, 1.3, Tint::pigment(slot));
    }

    pub fn start_slip(&mut self, at: P2, facing: f32, slot: u8) {
        let seed = self.dice.range(0.0, 5.0);
        // The stroke starts at the tail, so it has a body from the first frame.
        let from = [at[0] - 170.0 * facing, at[1]];
        self.slips.push(Slip { from, to: at, slot, seed, age: 0.0, cut: None, width: 0.0, live: true, loaded: false });
        self.dust([at[0], at[1] + 190.0], 1.3, facing);
        self.spray(
            at,
            90.0 - 90.0 * facing,
            Spray { count: 14, speed: 1900.0, spread: 26.0, radius: 10.0, tint: Some(Tint::ink(slot)), slot },
        );
    }

    fn open_slip(&mut self, slot: u8) -> Option<&mut Slip> {
        self.slips.items.iter_mut().rev().find(|s| s.slot == slot && s.live && s.cut.is_none())
    }

    /// Moves the free end of a dash that has not cut yet.
    pub fn stretch_slip(&mut self, to: P2, slot: u8, loaded: bool) {
        if let Some(slip) = self.open_slip(slot) {
            (slip.to, slip.loaded) = (to, loaded);
        }
    }

    /// The dash is over: what is left of its line dries where it is.
    pub fn end_slip(&mut self, slot: u8) {
        if let Some(slip) = self.open_slip(slot) {
            (slip.live, slip.loaded) = (false, false);
        }
    }

    /// Opens the dash along the hitbox that it leaves behind. False when this player has no dash to cut.
    pub fn cut_slip(&mut self, from: P2, to: P2, radius: f32, slot: u8) -> bool {
        let Some(slip) = self.open_slip(slot) else {
            return false;
        };
        slip.cut = Some(0.0);
        slip.width = radius;
        // The ends of the hitbox are round, those of the stroke are thin.
        let along = polar(angle_of(sub(to, from)), radius);
        (slip.from, slip.to) = (sub(from, along), add(to, along));
        for i in 0..9 {
            let p = mix(from, to, (i as f32 + 0.5) / 9.0);
            self.spray(
                [p[0], p[1] - 10.0],
                -90.0,
                Spray { count: 6, speed: 1300.0, spread: 60.0, radius: 12.0, tint: None, slot },
            );
        }
        true
    }

    /// An inkwell turned over: a crown of ink that leaps from the floor on both sides.
    pub fn splash(&mut self, at: P2, strength: f32, slot: u8) {
        let size = strength * 600.0;
        for side in [-1.0, 1.0] {
            // Two waves to each side, the far one low and the near one high, that curl outward.
            for (reach, height, width, ink) in
                [(1.1, 0.42, 44.0, false), (0.62, 0.8, 34.0, false), (0.88, 0.5, 13.0, true)]
            {
                let from = [at[0] + side * 40.0, at[1] - 40.0];
                let to = [at[0] + side * size * reach, at[1] - size * height];
                let seed = self.dice.range(0.0, 5.0);
                let (tint, life) = (Tint { slot, ink }, 0.42);
                let bow = side * size * 0.09;
                self.slashes.push(Slash {
                    from,
                    to,
                    bow,
                    jag: 0.0,
                    width: width * strength,
                    tint,
                    seed,
                    age: 0.0,
                    life,
                });
            }
            self.spray(
                [at[0] + side * 120.0, at[1] - 20.0],
                -90.0 + side * 38.0,
                Spray { count: 22, speed: 2100.0 * strength, spread: 26.0, radius: 17.0, tint: None, slot },
            );
        }
        for i in 0..11 {
            let across = i as f32 / 5.0 - 1.0;
            let reach = size * (0.95 - 0.35 * across.abs()) * self.dice.range(0.75, 1.1);
            self.spikes.push(Spike {
                at: [at[0], at[1] - 10.0],
                angle: -90.0 + across * 76.0,
                inner: 70.0,
                reach,
                width: 1.5,
                tint: Tint { slot, ink: i % 3 == 1 },
                kind: (i % 4) as u8,
                layer: Layer::Behind,
                age: 0.0,
                life: 0.34,
            });
        }
        self.bloom([at[0], at[1] - 60.0], size * 1.1, 0.4, 0.9, Tint::pigment(slot));
        self.dust(at, 1.3 * strength, 0.0);
    }

    /// One turn of a whirl seen from the side: half of the loop passes behind the body, half in front.
    pub fn whirl(&mut self, at: P2, strength: f32, slot: u8) {
        let radius = 540.0 * strength;
        for (layer, tint, grown, width) in
            [(Layer::Behind, Tint::pigment(slot), 1.0, 34.0), (Layer::Front, Tint::ink(slot), 0.86, 11.0)]
        {
            let radius = (radius * grown * 0.7, radius * grown);
            self.oval(at, Hoop { radius, width, life: 0.3, tint, angle: 90.0, squash: 0.2, layer });
        }
        self.spray(at, -90.0, Spray { count: 8, speed: 1300.0, spread: 85.0, radius: 9.0, tint: None, slot });
    }

    /// The end of a whirl: everything it gathered goes up.
    pub fn crown(&mut self, at: P2, strength: f32, slot: u8) {
        let radius = 560.0 * strength;
        let hoop = Hoop {
            radius: (radius * 0.6, radius),
            width: 40.0,
            life: 0.36,
            tint: Tint::pigment(slot),
            angle: 90.0,
            squash: 0.24,
            layer: Layer::Behind,
        };
        self.oval(at, hoop);
        for side in [-1.0, 1.0] {
            let from = [at[0] + side * radius * 0.75, at[1] + 120.0];
            let to = [at[0] + side * radius * 0.3, at[1] - radius];
            let seed = self.dice.range(0.0, 5.0);
            let (tint, bow) = (Tint::pigment(slot), side * 90.0);
            self.slashes.push(Slash { from, to, bow, jag: 0.0, width: 34.0, tint, seed, age: 0.0, life: 0.4 });
        }
        self.spray(at, -90.0, Spray { count: 26, speed: 2300.0, spread: 34.0, radius: 14.0, tint: None, slot });
    }

    /// The bell's voice: wide rings that cross the stage.
    pub fn toll(&mut self, at: P2, slot: u8) {
        for i in 0..3 {
            let i = i as f32;
            let seed = self.dice.range(0.0, 5.0);
            self.rings.push(Ring {
                at,
                from: 90.0,
                to: 760.0 + i * 330.0,
                width: 46.0 - i * 11.0,
                angle: 0.0,
                squash: 1.0,
                tint: Tint::pigment(slot),
                layer: Layer::Behind,
                seed,
                age: -i * 0.07,
                life: 0.62 + i * 0.12,
            });
        }
        self.bloom(at, 760.0, 0.4, 1.1, Tint::pigment(slot));
    }
}

fn older(age: &mut f32, life: f32, dt: f32) -> bool {
    *age += dt;
    *age < life
}

/// Height in paint space of the floor crossed on the way down, if any.
fn crossed(floors: &[Floor], from: P2, to: P2) -> Option<f32> {
    if to[1] <= from[1] {
        return None;
    }
    floors.iter().find_map(|f| {
        let y = -f.y * rig::PAINT_PER_UNIT;
        let (x0, x1) = (f.x0 * rig::PAINT_PER_UNIT, f.x1 * rig::PAINT_PER_UNIT);
        (from[1] <= y && to[1] > y && to[0] >= x0 && to[0] <= x1).then_some(y)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: Floor = Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false };

    fn hit(power: f32, effect: Effect) -> Impact {
        Impact { at: [0.0, -300.0], angle: -40.0, power, slot: 1, effect, freeze: 0.2 }
    }

    #[test]
    fn nothing_grows_past_its_first_size() {
        let mut fx = Effects::new();
        let sizes = |fx: &Effects| {
            [
                fx.drops.items.capacity(),
                fx.stains.items.capacity(),
                fx.spikes.items.capacity(),
                fx.blooms.items.capacity(),
                fx.rings.items.capacity(),
                fx.puffs.items.capacity(),
                fx.flashes.items.capacity(),
                fx.slashes.items.capacity(),
                fx.trails.iter().map(|t| t.rows.capacity()).sum(),
            ]
        };
        let before = sizes(&fx);
        let mut trails = Vec::new();
        for i in 0..2000 {
            for effect in [Effect::Normal, Effect::Slash, Effect::Electric, Effect::Toll] {
                fx.impact(hit(1.0, effect));
            }
            fx.blast([0.0, 0.0], 0.0, 1.0, 0);
            fx.dust([0.0, 0.0], 1.0, 0.0);
            if i % 10 == 0 {
                trails.push(fx.start_trail(TrailStyle {
                    width: 60.0,
                    tint: Tint::default(),
                    core: None,
                    dry: 0.0,
                    rate: 2.0,
                }));
            }
            for id in &trails {
                fx.extend_trail(*id, [i as f32 * 10.0, 0.0]);
            }
            fx.step(&[FLOOR], 5000.0, 1.0 / 144.0);
        }
        assert_eq!(before, sizes(&fx));
    }

    #[test]
    fn everything_fades_away() {
        let mut fx = Effects::new();
        fx.impact(hit(1.0, Effect::Toll));
        fx.shield_break([0.0, -200.0], 0);
        fx.clank([0.0, -200.0], 1.0);
        fx.dust([0.0, 0.0], 1.0, 1.0);
        let id = fx.start_trail(TrailStyle { width: 60.0, tint: Tint::default(), core: None, dry: 0.0, rate: 2.0 });
        fx.extend_trail(id, [0.0, 0.0]);
        fx.end_trail(id);
        for _ in 0..144 * 8 {
            fx.step(&[FLOOR], 5000.0, 1.0 / 144.0);
        }
        let left = fx.drops.items.len()
            + fx.stains.items.len()
            + fx.spikes.items.len()
            + fx.blooms.items.len()
            + fx.rings.items.len()
            + fx.puffs.items.len()
            + fx.flashes.items.len()
            + fx.slashes.items.len()
            + fx.trails.iter().map(|t| t.rows.len()).sum::<usize>();
        assert_eq!(left, 0);
    }

    #[test]
    fn drops_stain_the_floor_they_cross() {
        let mut fx = Effects::new();
        let platform = Floor { x0: -10.0, x1: 10.0, y: 24.0, soft: true };
        fx.spray(
            [0.0, -30.0 * 36.0],
            90.0,
            Spray { count: 40, speed: 100.0, spread: 5.0, radius: 9.0, tint: None, slot: 0 },
        );
        for _ in 0..144 {
            fx.step(&[FLOOR, platform], 5000.0, 1.0 / 144.0);
        }
        assert_eq!(fx.stains.items.len(), 40);
        assert!(fx.stains.iter().all(|s| (s.at[1] + 24.0 * 36.0 - 9.0).abs() < 6.0));
    }

    #[test]
    fn a_stale_trail_handle_does_nothing() {
        let mut fx = Effects::new();
        let style = TrailStyle { width: 60.0, tint: Tint::default(), core: None, dry: 0.0, rate: 2.0 };
        let old = fx.start_trail(style);
        for _ in 0..TRAILS {
            fx.start_trail(style);
        }
        fx.extend_trail(old, [9.0, 9.0]);
        assert!(fx.trails.iter().all(|t| t.rows.is_empty()));
        fx.end_trail(old);
        assert!(fx.trails.iter().all(|t| t.live));
    }
}
