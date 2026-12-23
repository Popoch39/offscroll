//! Live ink: strokes that dry along their path, drops that stain the floor, washes, billows, spikes, fronts and dust.
//!
//! Everything lives in fixed-size pools. When one is full the oldest mark gives its place, so nothing is
//! allocated during a match. Effects run on real time. Those of a hit slow down with the fighters it freezes, see
//! [`Beat`], and everything else keeps moving.

use crate::math::*;
use crate::particles::{Beat, Glint, Mote, Shock, Smoke, Splat};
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
    beat: Beat,
    /// Below 0, it has not left yet.
    pub age: f32,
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
    /// Lifted off the paper: broad at the start, and drawn out to a point.
    pub flick: bool,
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
    pub motes: Pool<Mote>,
    pub smokes: Pool<Smoke>,
    pub splats: Pool<Splat>,
    pub shocks: Pool<Shock>,
    pub glints: Pool<Glint>,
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

/// When a spray leaves, and how it moves.
#[derive(Clone, Copy, Debug, Default)]
struct Timing {
    beat: Beat,
    /// Seconds before it leaves.
    delay: f32,
}

impl Timing {
    fn after(delay: f32) -> Timing {
        Timing { beat: Beat::default(), delay }
    }
}

/// Motes thrown out of a point.
#[derive(Clone, Copy, Debug)]
struct Cloud {
    count: usize,
    speed: f32,
    /// Degrees to each side.
    spread: f32,
    radius: f32,
    life: f32,
    slot: u8,
}

/// Smoke thrown out of a point.
#[derive(Clone, Copy, Debug)]
struct Billow {
    /// At the start and at the end.
    radius: (f32, f32),
    speed: f32,
    stretch: f32,
    density: f32,
    life: f32,
    tint: Tint,
}

/// The front of a blow.
#[derive(Clone, Copy, Debug)]
struct Front {
    /// At the start and at the end.
    radius: (f32, f32),
    thickness: f32,
    squash: f32,
    life: f32,
    delay: f32,
    tint: Tint,
    layer: Layer,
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
    pub force: Force,
}

/// What a launch adds to an effect that is already at full strength. The marks around the fighters keep their size:
/// only what flies away from them grows.
#[derive(Clone, Copy, Debug, Default)]
pub struct Force {
    /// Launch speed past that of a finishing smash, 0 to 1. Throws the ink further, and more of it.
    pub surge: f32,
    /// Percent of the victim, 0 when fresh to 1. More ink.
    pub heat: f32,
}

impl Force {
    fn count(self, base: f32) -> usize {
        (base * (1.0 + 0.7 * self.surge + 0.5 * self.heat)) as usize
    }

    fn speed(self, base: f32) -> f32 {
        base * (1.0 + 0.7 * self.surge)
    }
}

/// A body thrown into a surface.
#[derive(Clone, Copy, Debug)]
pub struct Slam {
    pub at: P2,
    /// Out of the surface, in paint space.
    pub away: f32,
    /// Degrees the ink leans, in the direction the body was sliding.
    pub lean: f32,
    /// Size of the marks, 1 for a strong one.
    pub strength: f32,
    pub slot: u8,
    /// Seconds the body stays stuck.
    pub freeze: f32,
    pub force: Force,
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
            drops: Pool::new(640),
            motes: Pool::new(768),
            smokes: Pool::new(160),
            splats: Pool::new(20),
            shocks: Pool::new(32),
            glints: Pool::new(12),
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
        self.motes.clear();
        self.smokes.clear();
        self.splats.clear();
        self.shocks.clear();
        self.glints.clear();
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
        let time = self.time;
        let Effects { drops, motes, stains, dice, .. } = self;
        drops.keep(|p| {
            let before = p.at;
            let dt = p.beat.step(dt);
            p.age += dt;
            if p.age < 0.0 {
                return true;
            }
            p.velocity[1] += GRAVITY * dt;
            let drag = (-1.5 * dt).exp();
            p.velocity = [p.velocity[0] * drag, p.velocity[1] * drag];
            p.at = [before[0] + p.velocity[0] * dt, before[1] + p.velocity[1] * dt];
            // A big fast drop tears, and leaves flecks behind.
            let speed = length(p.velocity);
            if p.radius > 7.0 && speed > 700.0 && dice.unit() < 1.0 - (-34.0 * dt).exp() {
                motes.push(Mote {
                    at: p.at,
                    velocity: add(p.velocity.map(|v| v * 0.3), polar(dice.range(0.0, 360.0), 90.0)),
                    radius: p.radius * dice.range(0.2, 0.45),
                    tint: p.tint,
                    pull: None,
                    beat: Beat::default(),
                    age: 0.0,
                    life: dice.range(0.3, 0.8),
                });
            }
            if let Some(floor) = crossed(floors, before, p.at) {
                // What is left of it hops off the floor.
                for _ in 0..if p.radius > 8.0 { 3 } else { 0 } {
                    motes.push(Mote {
                        at: [p.at[0], floor - 4.0],
                        velocity: [
                            p.velocity[0] * 0.25 + dice.spread() * 420.0,
                            -dice.range(0.15, 0.4) * p.velocity[1].min(2600.0),
                        ],
                        radius: p.radius * dice.range(0.2, 0.4),
                        tint: p.tint,
                        pull: None,
                        beat: Beat::default(),
                        age: 0.0,
                        life: dice.range(0.2, 0.45),
                    });
                }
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
        self.motes.keep(|p| p.step(time, dt));
        self.smokes.keep(|p| p.step(time, dt));
        self.splats.keep(|p| older(&mut p.age, p.life, dt));
        self.shocks.keep(|p| older(&mut p.age, p.life, dt));
        self.glints.keep(|p| older(&mut p.age, p.life, dt));
        self.stains.keep(|p| older(&mut p.age, p.life, dt));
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
        self.spray_in(at, angle, spray, Timing::default());
    }

    fn spray_in(&mut self, at: P2, angle: f32, spray: Spray, Timing { beat, delay }: Timing) {
        let Spray { count, speed, spread, radius, tint, slot } = spray;
        for _ in 0..count {
            let d = &mut self.dice;
            let direction = angle + d.spread() * spread;
            let v = speed * (0.25 + d.unit().powf(1.6) * 1.1);
            let size = radius * (0.25 + 1.1 * d.unit().powi(3));
            let tint = tint.unwrap_or(Tint { slot, ink: d.unit() < 0.4 });
            self.drops.push(Drop { at, velocity: polar(direction, v), radius: size, tint, beat, age: -delay });
        }
    }

    /// Flecks light enough to drift long after the drops have fallen.
    fn motes(&mut self, at: P2, angle: f32, cloud: Cloud, Timing { beat, delay }: Timing) {
        let Cloud { count, speed, spread, radius, life, slot } = cloud;
        for _ in 0..count {
            let d = &mut self.dice;
            let velocity = polar(angle + d.spread() * spread, speed * d.range(0.15, 1.0));
            let radius = radius * (0.5 + 1.3 * d.unit() * d.unit());
            let tint = Tint { slot, ink: d.unit() < 0.35 };
            let life = life * d.range(0.4, 1.0);
            self.motes.push(Mote { at, velocity, radius, tint, pull: None, beat, age: -delay, life });
        }
    }

    /// Flecks from all around that rush to a point.
    pub fn gather(&mut self, at: P2, reach: f32, count: usize, slot: u8) {
        for _ in 0..count {
            let d = &mut self.dice;
            let angle = d.range(0.0, 360.0);
            self.motes.push(Mote {
                at: add(at, polar(angle, reach * d.range(0.6, 1.0))),
                // Sideways, so that they spiral in.
                velocity: polar(angle + 90.0, reach * 3.0),
                radius: d.range(3.0, 8.0),
                tint: Tint { slot, ink: d.unit() < 0.3 },
                pull: Some(at),
                beat: Beat::default(),
                age: 0.0,
                life: d.range(0.18, 0.34),
            });
        }
    }

    fn smoke(&mut self, at: P2, angle: f32, billow: Billow, delay: f32) {
        let Billow { radius: (from, to), speed, stretch, density, life, tint } = billow;
        let d = &mut self.dice;
        let size = d.range(0.75, 1.2);
        self.smokes.push(Smoke {
            at,
            velocity: polar(angle, speed),
            radius: (from * size, to * size),
            stretch,
            // Round billows can face anywhere, the long ones follow their way.
            angle: if stretch > 1.0 { angle } else { d.range(0.0, 360.0) },
            spin: d.spread() * 130.0,
            density,
            tint,
            seed: d.range(0.0, 9.0),
            beat: Beat::default(),
            age: -delay,
            life: life * d.range(0.8, 1.2),
        });
    }

    fn splat(&mut self, at: P2, half: P2, angle: f32, life: f32, tint: Tint) {
        let seed = self.dice.range(0.0, 9.0);
        self.splats.push(Splat { at, half, angle, tint, seed, age: 0.0, life });
    }

    fn shock(&mut self, at: P2, angle: f32, front: Front) {
        let Front { radius, thickness, squash, life, delay, tint, layer } = front;
        let seed = self.dice.range(0.0, 9.0);
        self.shocks.push(Shock { at, radius, thickness, angle, squash, tint, layer, seed, age: -delay, life });
    }

    fn shine(&mut self, at: P2, half: P2, angle: f32, life: f32, slot: u8) {
        self.glints.push(Glint { at, half, angle, slot, age: 0.0, life });
    }

    /// The wave a body sends along the floor, or through the air it kicks away.
    fn ripple(&mut self, at: P2, reach: f32, life: f32, tint: Tint) {
        for (share, delay, layer) in [(1.0, 0.0, Layer::Behind), (0.62, 0.05, Layer::Front)] {
            let front =
                Front { radius: (reach * 0.2, reach * share), thickness: 0.22, squash: 0.13, life, delay, tint, layer };
            self.shock(at, 90.0, front);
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
        self.slashes.push(Slash { from, to, bow, jag, flick: false, width, tint, seed, age: 0.0, life });
    }

    /// A slash that ends in a point.
    fn cut(&mut self, from: P2, to: P2, width: f32, life: f32, tint: Tint) {
        let bow = self.dice.range(0.05, 0.11) * length(sub(to, from));
        let seed = self.dice.range(0.0, 5.0);
        self.slashes.push(Slash { from, to, bow, jag: 0.0, flick: true, width, tint, seed, age: 0.0, life });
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
            let front = power < 0.3 || i % 6 == 0;
            let (layer, width) = if front { (Layer::Front, width * 0.8) } else { (Layer::Behind, width) };
            self.spikes.push(Spike { at, angle: a, inner, reach, width, tint, kind, layer, age, life });
        }
    }

    // ------------------------------------------------------------ what happens in a match

    pub fn impact(&mut self, hit: Impact) {
        let Impact { at, angle, power, slot, effect, freeze, force } = hit;
        let radius = 170.0 + power * 400.0;
        let pigment = Tint::pigment(slot);
        let held = Timing { beat: Beat::frozen(freeze), delay: 0.0 };
        // Contact: a star of light, the splash behind it, and marks that leap out and hang there.
        let star = 150.0 + power * 260.0;
        self.shine(at, [star, star * 0.8], angle, freeze * 0.8 + 0.16, slot);
        self.flash(at, 1.2 + power * 2.2, (freeze * 0.55 + 0.03).min(0.2));
        if power > 0.15 {
            self.splat(at, [150.0 + power * 300.0, 120.0 + power * 220.0], angle, freeze + 0.34, pigment);
        }
        self.spikes_around(
            at,
            angle,
            Burst { count: (10.0 + power * 18.0) as usize, radius, power, slot, hold: freeze * 0.7 },
        );
        let forward = Spray {
            count: force.count(14.0 + power * 34.0),
            speed: force.speed(1400.0 + power * 2700.0),
            spread: 62.0,
            radius: 11.0 + power * 13.0,
            tint: None,
            slot,
        };
        self.spray_in(at, angle, forward, held);
        let backward =
            Spray { count: (5.0 + power * 12.0) as usize, speed: 1100.0, spread: 90.0, radius: 9.0, tint: None, slot };
        self.spray_in(at, angle + 180.0, backward, held);
        let flecks = Cloud {
            count: force.count(8.0 + power * 30.0),
            speed: force.speed(1500.0 + power * 2400.0),
            spread: 180.0,
            radius: 5.0 + power * 3.0,
            life: 0.6 + power * 0.7,
            slot,
        };
        self.motes(at, angle, flecks, held);
        if power > 0.25 {
            self.let_go(hit);
        }
        if power > 0.35 {
            // A stain dragged along the launch, never a round one.
            for i in 0..3 {
                let i = i as f32;
                let ahead = add(at, polar(angle + self.dice.spread() * 14.0, 60.0 + i * (90.0 + power * 110.0)));
                let radius = (150.0 + power * 170.0) * (1.0 - i * 0.24);
                self.bloom(ahead, radius, 0.2 + power * 0.08, 0.6 + power * 0.5, pigment);
            }
        }
        match effect {
            Effect::Normal => {}
            Effect::Slash => {
                // Shorter on the way down, or it would run through the floor.
                let short = |p: P2| [p[0] * 0.45, p[1] * 0.45];
                let reach = polar(angle - 62.0, radius * (0.9 + power * 0.5));
                self.cut(sub(at, short(reach)), add(at, reach), 16.0 + power * 32.0, freeze + 0.42, pigment);
                let thin = polar(angle - 74.0, radius * (0.7 + power * 0.5));
                self.cut(sub(at, short(thin)), add(at, thin), 6.0 + power * 9.0, freeze + 0.3, Tint::ink(slot));
            }
            Effect::Electric => {
                for i in 0..5 {
                    let reach =
                        polar(angle + i as f32 * 72.0 + self.dice.spread() * 30.0, radius * self.dice.range(0.8, 1.5));
                    let tint = Tint { slot, ink: i % 2 == 0 };
                    self.slash(at, add(at, reach), 8.0 + power * 10.0, freeze + 0.16, tint, 46.0 + power * 40.0);
                }
                // It strikes again, elsewhere, for as long as the victim is held.
                for i in 0..6 {
                    let from = add(at, polar(self.dice.range(0.0, 360.0), radius * 0.35));
                    let to = add(from, polar(self.dice.range(0.0, 360.0), radius * self.dice.range(0.4, 0.8)));
                    let seed = self.dice.range(0.0, 5.0);
                    self.slashes.push(Slash {
                        from,
                        to,
                        bow: 0.0,
                        jag: 40.0 + power * 26.0,
                        flick: false,
                        width: 5.0 + power * 6.0,
                        tint: Tint { slot, ink: i % 3 == 0 },
                        seed,
                        age: -0.05 - i as f32 * (freeze + 0.1) / 6.0,
                        life: 0.12,
                    });
                }
            }
            Effect::Toll => {
                // The bell shakes the ink off the victim, in three beats.
                for i in 0..3 {
                    let i = i as f32;
                    let cloud = Cloud {
                        count: (10.0 + power * 12.0) as usize,
                        speed: 2300.0 + i * 700.0,
                        spread: 180.0,
                        radius: 9.0 - i * 1.5,
                        life: 0.5,
                        slot,
                    };
                    self.motes(at, angle, cloud, Timing::after(i * 0.07));
                    // Upwards, or they would run through the floor.
                    let across = -90.0 + (i - 1.0) * 55.0;
                    self.streaks(at, across, 34.0, 0.3, slot, i * 0.07);
                }
            }
        }
    }

    /// The end of the freeze: the victim leaves, and drags the ink along.
    fn let_go(&mut self, Impact { at, angle, power, slot, freeze, force, .. }: Impact) {
        let count = force.count(2.0 + power * 6.0);
        for i in 0..count {
            let along = i as f32 / count as f32;
            let toward = angle + self.dice.spread() * (46.0 - 26.0 * along);
            let billow = Billow {
                radius: (40.0 + power * 60.0, (150.0 + power * 170.0) * (1.0 - 0.4 * along)),
                speed: force.speed((500.0 + 2900.0 * along) * (0.4 + power)),
                stretch: 1.0 + along * 0.8,
                density: 0.75,
                life: 0.5 + power * 0.35,
                tint: Tint { slot, ink: i % 3 == 1 },
            };
            self.smoke(at, toward, billow, freeze + along * 0.03);
        }
        let jet = Spray {
            count: force.count(8.0 + power * 26.0),
            speed: force.speed(2200.0 + power * 3400.0),
            // The faster the launch, the tighter the jet.
            spread: 24.0 - 9.0 * force.surge,
            radius: 10.0 + power * 9.0,
            tint: None,
            slot,
        };
        self.spray_in(at, angle, jet, Timing::after(freeze));
        self.streaks(at, angle, 30.0, 0.2 + 0.4 * power + 0.4 * force.surge, slot, freeze);
    }

    /// Brush strokes that shoot out of a point, more of them and longer as `force` goes from 0 to 1.
    fn streaks(&mut self, at: P2, angle: f32, spread: f32, force: f32, slot: u8, delay: f32) {
        let count = (force * 7.0).ceil() as usize;
        for i in 0..count {
            let d = &mut self.dice;
            let toward = angle + d.spread() * spread;
            let reach = d.range(800.0, 1500.0) * (0.4 + force);
            let (width, bow) = (d.range(16.0, 38.0) * (0.6 + 0.4 * force), d.spread() * 0.06 * reach);
            let (seed, life) = (d.range(0.0, 5.0), d.range(0.26, 0.42));
            let (from, to) = (add(at, polar(toward, 90.0)), add(at, polar(toward, reach)));
            let (tint, age) = (Tint { slot, ink: i % 3 == 1 }, -delay - d.unit() * 0.04);
            self.slashes.push(Slash { from, to, bow, jag: 0.0, flick: true, width, tint, seed, age, life });
        }
    }

    /// The column of ink where a fighter crossed the blast line. `angle` points back into the stage.
    pub fn blast(&mut self, at: P2, angle: f32, size: f32, slot: u8, force: Force) {
        // How far it reaches into the stage.
        let far = 0.7 + 0.7 * force.surge;
        // Broad strokes first, then a few thin ones that outrun them.
        for i in 0..7 {
            let d = &mut self.dice;
            let across = i as f32 - 3.0;
            let toward = angle + across * 10.0 + d.spread() * 6.0;
            let reach = d.range(1300.0, 2700.0) * size * far;
            let (width, seed) = (d.range(40.0, 100.0) * size, d.range(0.0, 5.0));
            // The outer ones curl away from the column.
            let bow = (d.spread() * 0.06 - across * 0.05) * reach;
            let (from, to) = (sub(at, polar(toward, 160.0 * size)), add(at, polar(toward, reach)));
            let (tint, life) = (Tint { slot, ink: i % 3 == 1 }, d.range(0.36, 0.6));
            let age = -d.unit() * 0.05;
            self.slashes.push(Slash { from, to, bow, jag: 0.0, flick: true, width, tint, seed, age, life });
        }
        for i in 0..12 {
            let d = &mut self.dice;
            let a = angle + d.spread() * 44.0;
            let (reach, width) = (d.range(1000.0, 2900.0) * size * far, d.range(0.9, 2.6) * size);
            let (age, life) = (-d.unit() * 0.04, d.range(0.26, 0.5));
            let tint = Tint { slot, ink: i % 3 == 0 };
            let (inner, kind) = (30.0 * size, (i % 4) as u8);
            let layer = Layer::Behind;
            self.spikes.push(Spike { at, angle: a, inner, reach, width, tint, kind, layer, age, life });
        }
        // The column itself: billows that race into the stage, the furthest ones first and thinnest.
        for i in 0..16 {
            let along = i as f32 / 15.0;
            let toward = angle + self.dice.spread() * (34.0 - 22.0 * along);
            let billow = Billow {
                radius: ((90.0 + 60.0 * (1.0 - along)) * size, (420.0 - 210.0 * along) * size),
                speed: (900.0 + 9200.0 * along) * size * far,
                stretch: 1.0 + 0.9 * along,
                density: 0.95,
                life: 0.95 + 0.35 * (1.0 - along),
                tint: Tint { slot, ink: i % 3 == 1 },
            };
            self.smoke(at, toward, billow, 0.05 * (1.0 - along));
        }
        self.splat(at, [620.0 * size; 2], angle, 0.9, Tint::pigment(slot));
        // Waves that run out of the blast line, each one further.
        for (reach, squash, delay, ink) in
            [(900.0, 0.7, 0.0, true), (1500.0, 0.6, 0.07, false), (2100.0, 0.5, 0.15, true)]
        {
            let front = Front {
                radius: (120.0 * size, reach * size),
                thickness: 0.17,
                squash,
                life: 0.42 + delay,
                delay,
                tint: Tint { slot, ink },
                layer: Layer::Behind,
            };
            self.shock(at, angle, front);
        }
        self.bloom(at, 1500.0 * size, 0.42, 1.7, Tint::pigment(slot));
        self.bloom(add(at, polar(angle, 700.0 * size)), 900.0 * size, 0.3, 1.5, Tint::pigment(slot));
        self.spray(
            at,
            angle,
            Spray {
                count: force.count(80.0),
                speed: 6200.0 * size * far,
                spread: 40.0 - 8.0 * force.surge,
                radius: 21.0 * size,
                tint: None,
                slot,
            },
        );
        // What is left of the fighter rains down on the stage.
        let ashes = Cloud {
            count: force.count(95.0),
            speed: 7600.0 * size * far,
            spread: 52.0,
            radius: 9.0 * size,
            life: 2.2,
            slot,
        };
        self.motes(at, angle, ashes, Timing::default());
    }

    /// Dust kicked up at the feet. `lean` pushes it sideways, -1 to 1.
    pub fn dust(&mut self, at: P2, strength: f32, lean: f32) {
        // A low cloud that rolls away from the feet.
        for i in 0..4 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let way = side * (1.0 - lean.abs()) + lean * self.dice.range(0.6, 1.2);
            let from = [at[0] + way * self.dice.range(10.0, 50.0), at[1] - 45.0 * strength];
            let billow = Billow {
                radius: (55.0 * strength, self.dice.range(130.0, 215.0) * strength),
                speed: way.abs() * self.dice.range(1100.0, 2300.0) * strength,
                stretch: 1.5,
                density: 0.5,
                life: 0.38 + 0.18 * strength,
                tint: Tint::ink(0),
            };
            // Slightly upward on either side.
            self.smoke(from, if way < 0.0 { 188.0 } else { -8.0 }, billow, 0.0);
        }
        for i in 0..4 {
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
        self.grit(at, angle, strength);
    }

    /// Black flecks off the floor.
    fn grit(&mut self, at: P2, angle: f32, strength: f32) {
        for _ in 0..(5.0 + 5.0 * strength) as usize {
            let d = &mut self.dice;
            let velocity = polar(angle + d.spread() * 85.0, d.range(500.0, 3000.0) * strength);
            let (radius, life) = (d.range(4.0, 10.0), d.range(0.25, 0.65));
            let (tint, beat) = (Tint::ink(0), Beat::default());
            let at = [at[0] + d.spread() * 50.0, at[1] - 6.0];
            self.motes.push(Mote { at, velocity, radius, tint, pull: None, beat, age: 0.0, life });
        }
    }

    /// One stride of a run: two specks off the foot, and no smoke, as it comes back several times a second.
    /// `lean` is -1 or 1, away from the run.
    pub fn stride(&mut self, at: P2, strength: f32, lean: f32) {
        self.spray(
            [at[0], at[1] - 4.0],
            -90.0 + lean * 55.0,
            Spray { count: 2, speed: 340.0 * strength, spread: 50.0, radius: 5.0, tint: Some(Tint::ink(0)), slot: 0 },
        );
    }

    /// What a foot leaves when a fighter jumps, lands, turns or dodges: specks and one faint wisp. A fighter moves all
    /// the time, so this stays far lighter than the `dust` of an attack. `lean` pushes it sideways, -1 to 1.
    pub fn kick(&mut self, at: P2, strength: f32, lean: f32) {
        let side = if lean == 0.0 { self.dice.spread().signum() } else { lean.signum() };
        let wisp = Billow {
            radius: (20.0 * strength, 70.0 * strength),
            speed: 600.0 * strength,
            stretch: 1.7,
            density: 0.13,
            life: 0.24,
            tint: Tint::ink(0),
        };
        self.smoke([at[0] + side * 20.0, at[1] - 16.0 * strength], if side < 0.0 { 188.0 } else { -8.0 }, wisp, 0.0);
        let angle = -90.0 + lean * 50.0;
        self.spray(
            [at[0], at[1] - 4.0],
            angle,
            Spray { count: 5, speed: 420.0 * strength, spread: 70.0, radius: 6.0, tint: Some(Tint::ink(0)), slot: 0 },
        );
    }

    /// The start of a run: dust thrown back, and the air drawn in thin lines. `lean` is -1 or 1, away from the run.
    pub fn dash(&mut self, at: P2, strength: f32, lean: f32) {
        self.kick(at, strength, lean);
        for height in [90.0, 210.0, 330.0] {
            let d = &mut self.dice;
            let from = [at[0] + lean * d.range(120.0, 220.0), at[1] - height - d.range(0.0, 70.0)];
            let to = [from[0] + lean * d.range(260.0, 520.0), from[1]];
            let (width, life) = (d.range(4.0, 8.0), d.range(0.18, 0.28));
            self.cut(from, to, width, life, Tint::ink(0));
        }
    }

    /// A landing hard enough to send a wave along the floor.
    pub fn thud(&mut self, at: P2, strength: f32) {
        self.ripple(at, 640.0 * strength, 0.38, Tint::ink(0));
        self.kick(at, strength, 0.0);
    }

    /// A body thrown into a surface splashes ink along it. `away` points out of the surface.
    pub fn slam(&mut self, slam: Slam) {
        let Slam { at, away, lean, strength, slot, force, .. } = slam;
        for side in [-1.0, 1.0] {
            let count = force.count(6.0 + 12.0 * strength);
            let (speed, radius) = (force.speed(1900.0 * strength), 13.0 * strength);
            self.spray(at, away + side * 62.0 + lean, Spray { count, speed, spread: 22.0, radius, tint: None, slot });
        }
        // Strokes that skim the surface, both ways.
        for side in [-1.0, 1.0] {
            self.streaks(at, away + side * 78.0, 9.0, 0.3 * strength + 0.3 * force.surge, slot, 0.0);
        }
        for side in [-1.0, -0.4, 0.4, 1.0_f32] {
            let billow = Billow {
                radius: (50.0 * strength, 190.0 * strength),
                speed: (700.0 + 1300.0 * side.abs()) * strength,
                stretch: 1.3,
                density: 0.6,
                life: 0.6,
                tint: Tint { slot, ink: side.abs() < 0.5 },
            };
            self.smoke(at, away + side * 74.0, billow, 0.0);
        }
        let flecks = Cloud {
            count: force.count(26.0),
            speed: force.speed(2300.0 * strength),
            spread: 85.0,
            radius: 7.0,
            life: 1.0,
            slot,
        };
        self.motes(at, away + lean, flecks, Timing::default());
        let power = 0.5 * strength;
        self.spikes_around(at, away, Burst { count: 9, radius: 230.0 * strength, power, slot, hold: 0.05 });
        if force.surge > 0.0 {
            self.erupt(slam);
        }
    }

    /// A body thrown faster than any smash: the surface gives, and the ink gushes out of it once the body lets go.
    fn erupt(&mut self, slam: Slam) {
        let Slam { at, away, lean, strength, slot, freeze, force } = slam;
        let surge = force.surge;
        let up = away + lean;
        // Flat along the surface, under the body.
        let half = [(260.0 + 420.0 * surge) * strength, (60.0 + 70.0 * surge) * strength];
        self.splat(at, half, away + 90.0, freeze + 0.4, Tint::pigment(slot));
        // Waves that race along the surface, both ways.
        for side in [-1.0, 1.0] {
            for i in 0..3 {
                let along = (i + 1) as f32 / 3.0;
                let billow = Billow {
                    radius: (50.0, (210.0 - 60.0 * along) * strength),
                    speed: (1600.0 + 5600.0 * surge) * along,
                    stretch: 1.7,
                    density: 0.6,
                    life: 0.5 + 0.2 * surge,
                    tint: Tint { slot, ink: i == 1 },
                };
                self.smoke(at, away + side * 84.0, billow, 0.0);
            }
        }
        // The gush, thin at the top.
        let count = 3 + (surge * 5.0) as usize;
        for i in 0..count {
            let along = (i + 1) as f32 / count as f32;
            let billow = Billow {
                radius: (60.0, (230.0 - 110.0 * along) * strength),
                speed: (1400.0 + 9000.0 * surge) * along,
                stretch: 1.2 + 0.8 * along,
                density: 0.8,
                life: 0.55 + 0.25 * surge,
                tint: Tint { slot, ink: i % 3 == 1 },
            };
            let toward = up + self.dice.spread() * 12.0;
            self.smoke(at, toward, billow, freeze + 0.03 * (1.0 - along));
        }
        let gush = Spray {
            count: force.count(14.0 + 16.0 * surge),
            speed: 2800.0 + 4800.0 * surge,
            spread: 26.0,
            radius: 15.0,
            tint: None,
            slot,
        };
        self.spray_in(at, up, gush, Timing::after(freeze));
        self.streaks(at, up, 52.0, surge, slot, freeze);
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
        self.ripple([at[0], at[1] + 20.0], 480.0, 0.36, Tint::pigment(slot));
        for side in [-1.0, 1.0] {
            let billow = Billow {
                radius: (50.0, 200.0),
                speed: 1500.0,
                stretch: 1.4,
                density: 0.14,
                life: 0.42,
                tint: Tint::ink(slot),
            };
            self.smoke([at[0], at[1] + 30.0], 90.0 - side * 66.0, billow, 0.0);
        }
    }

    pub fn blocked(&mut self, at: P2, power: f32, slot: u8) {
        self.flash(at, 0.7 + power, 0.09);
        self.shine(at, [110.0 + power * 130.0; 2], 45.0, 0.2, slot);
        let flecks =
            Cloud { count: 8 + (power * 12.0) as usize, speed: 1500.0, spread: 180.0, radius: 5.0, life: 0.5, slot };
        self.motes(at, 0.0, flecks, Timing::default());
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
        self.shine(at, [430.0, 430.0], 0.0, 0.42, slot);
        let flecks = Cloud { count: 44, speed: 3000.0, spread: 180.0, radius: 6.0, life: 1.0, slot };
        self.motes(at, 0.0, flecks, Timing { beat: Beat::frozen(0.12), delay: 0.0 });
        for (reach, delay) in [(560.0, 0.0), (760.0, 0.07)] {
            // One half of the wave to each side, thin at the top and the bottom.
            for toward in [0.0, 180.0] {
                let front = Front {
                    radius: (80.0, reach),
                    thickness: 0.12,
                    squash: 1.0,
                    life: 0.4,
                    delay,
                    tint: Tint { slot, ink: delay > 0.0 },
                    layer: Layer::Behind,
                };
                self.shock(at, toward, front);
            }
        }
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
        self.shine(at, [220.0 + power * 160.0; 2], 45.0, 0.26, 0);
        self.grit(at, -90.0, 1.6 + power);
        for toward in [-90.0, 90.0] {
            let front = Front {
                radius: (40.0, 260.0 + power * 220.0),
                thickness: 0.16,
                squash: 1.3,
                life: 0.28,
                delay: 0.0,
                tint: Tint::ink(0),
                layer: Layer::Behind,
            };
            self.shock(at, toward, front);
        }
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
        self.shine(at, [130.0; 2], 0.0, 0.18, slot);
        self.spray(
            at,
            -90.0,
            Spray { count: 10, speed: 800.0, spread: 180.0, radius: 8.0, tint: Some(Tint::ink(slot)), slot },
        );
    }

    pub fn counter(&mut self, at: P2, slot: u8) {
        self.flash(at, 2.0, 0.16);
        self.gather(at, 560.0, 30, slot);
        self.shine(at, [340.0; 2], 0.0, 0.36, slot);
        self.ring(at, (620.0, 60.0), 20.0, 0.3, Tint::pigment(slot));
        self.ring(at, (60.0, 420.0), 12.0, 0.5, Tint::ink(slot));
    }

    pub fn shield_break(&mut self, at: P2, slot: u8) {
        self.flash(at, 3.4, 0.2);
        self.shine(at, [480.0; 2], 22.5, 0.4, slot);
        self.splat(at, [520.0; 2], 0.0, 0.7, Tint::pigment(slot));
        for i in 0..8 {
            let billow = Billow {
                radius: (80.0, 260.0),
                speed: 1700.0,
                stretch: 1.0,
                density: 0.7,
                life: 0.8,
                tint: Tint { slot, ink: i % 4 == 0 },
            };
            self.smoke(at, i as f32 * 45.0, billow, 0.0);
        }
        let flecks = Cloud { count: 70, speed: 4200.0, spread: 180.0, radius: 8.0, life: 1.6, slot };
        self.motes(at, 0.0, flecks, Timing { beat: Beat::frozen(0.1), delay: 0.0 });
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
        self.shine(at, [130.0; 2], 0.0, 0.24, slot);
        let flecks = Cloud { count: 9, speed: 1000.0, spread: 180.0, radius: 4.0, life: 0.45, slot };
        self.motes(at, 0.0, flecks, Timing::default());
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
        self.shine(at, [330.0 * size; 2], 0.0, 0.75, slot);
        let flecks = Cloud { count: 34, speed: 1500.0 * size, spread: 180.0, radius: 6.0 * size, life: 1.3, slot };
        self.motes(at, 0.0, flecks, Timing::default());
    }

    /// What a body sheds while it flies: smoke that stays behind, flecks, and a few drops.
    pub fn wake(&mut self, at: P2, angle: f32, speed: f32, slot: u8) {
        let strength = (speed / 5.0).clamp(0.35, 1.2);
        let ink = self.dice.unit() < 0.35;
        let billow = Billow {
            radius: (70.0 + 40.0 * strength, 130.0 + 100.0 * strength),
            speed: 700.0 * strength,
            stretch: 1.9,
            density: 0.62,
            life: 0.42 + 0.2 * strength,
            tint: Tint { slot, ink },
        };
        self.smoke(at, angle, billow, 0.0);
        let flecks = Cloud { count: 3, speed: 900.0, spread: 60.0, radius: 6.0, life: 0.8, slot };
        self.motes(at, angle, flecks, Timing::default());
    }

    /// Flecks that a body falling into the sky leaves in its track. `size` is that of the body.
    pub fn stardust(&mut self, at: P2, size: f32, dt: f32, slot: u8) {
        // As many whatever the frame rate.
        for _ in 0..3 {
            if self.dice.unit() < 1.0 - (-22.0 * dt).exp() {
                let radius = 6.0 * size.max(0.4);
                let flecks = Cloud { count: 1, speed: 260.0 * size, spread: 180.0, radius, life: 0.9, slot };
                self.motes(at, 0.0, flecks, Timing::default());
            }
        }
    }

    /// A fighter comes back: flecks rush in, then light.
    pub fn arrive(&mut self, at: P2, slot: u8) {
        self.gather(at, 460.0, 40, slot);
        self.shine(at, [260.0; 2], 0.0, 0.5, slot);
        self.ring(at, (40.0, 260.0), 12.0, 0.5, Tint::pigment(slot));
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
                    flick: false,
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
        for i in 0..6 {
            let toward = -90.0 + (i as f32 - 2.5) * 30.0;
            let billow = Billow {
                radius: (50.0 * strength, 210.0 * strength),
                speed: 1900.0 * strength,
                stretch: 1.3,
                density: 0.6,
                life: 0.6,
                tint: Tint { slot, ink: i % 3 == 1 },
            };
            self.smoke([at[0], at[1] - 30.0], toward, billow, 0.0);
        }
        self.ripple(at, size * 1.05, 0.4, Tint::ink(slot));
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
            self.slashes.push(Slash {
                from,
                to,
                bow,
                jag: 0.0,
                flick: false,
                width: 34.0,
                tint,
                seed,
                age: 0.0,
                life: 0.4,
            });
        }
        self.spray(at, -90.0, Spray { count: 26, speed: 2300.0, spread: 34.0, radius: 14.0, tint: None, slot });
    }

    /// Roots that burst from the floor all along a hitbox, and fork like antlers.
    pub fn roots(&mut self, from: P2, to: P2, radius: f32, slot: u8) {
        const SHOOTS: usize = 7;
        let along = polar(angle_of(sub(to, from)), radius);
        let (from, to) = (sub(from, along), add(to, along));
        let floor = from[1].max(to[1]) + radius * 0.6;
        for i in 0..SHOOTS {
            let u = (i as f32 + 0.5) / SHOOTS as f32;
            // They lean away from the blade, and the ones next to it are the tallest.
            let out = u * 2.0 - 1.0;
            let foot = [lerp(from[0], to[0], u), floor];
            let height = radius * (5.0 - 2.4 * out.abs()) * self.dice.range(0.8, 1.15);
            let top = [foot[0] + out * height * 0.55, foot[1] - height];
            let (width, life) = (radius * 0.24, 0.66 - 0.16 * out.abs());
            let ink = i % 2 == 1;
            self.cut(foot, top, width, life, Tint { slot, ink });
            for (up, side) in [(0.4, 1.0), (0.62, -1.0)] {
                let fork = mix(foot, top, up);
                let tine = [fork[0] + side * height * 0.24, fork[1] - height * 0.27];
                self.cut(fork, tine, width * 0.62, life, Tint { slot, ink: !ink });
            }
            let lift = Spray { count: 4, speed: 1900.0, spread: 34.0, radius: 11.0, tint: None, slot };
            self.spray([foot[0], foot[1] - 10.0], -90.0 + out * 24.0, lift);
        }
    }

    /// One wave of a roar, as large as the hitbox it belongs to. The next one starts further from the mouth.
    pub fn roar(&mut self, at: P2, radius: f32, facing: f32, slot: u8) {
        for (from, to, squash, width, ink) in [(0.45, 1.0, 0.72, 26.0, false), (0.3, 0.78, 0.5, 15.0, true)] {
            let hoop = Hoop {
                radius: (radius * from, radius * to),
                width,
                life: 0.34,
                tint: Tint { slot, ink },
                angle: 0.0,
                squash,
                layer: Layer::Behind,
            };
            self.oval(at, hoop);
        }
        for side in [-1.0, 0.0, 1.0] {
            // Breath torn off the edge of the wave.
            let way = polar(side * 34.0, 1.0);
            let [from, to] = [0.55, 1.2].map(|r| add(at, [facing * way[0] * radius * r, way[1] * radius * r]));
            self.cut(from, to, 20.0, 0.24, Tint { slot, ink: side == 0.0 });
        }
        let way = if facing < 0.0 { 180.0 } else { 0.0 };
        self.spray(at, way, Spray { count: 7, speed: 2200.0, spread: 34.0, radius: 9.0, tint: None, slot });
    }

    /// The gold flares between the pieces of a blade.
    pub fn flare(&mut self, at: P2, strength: f32, slot: u8) {
        self.ring(at, (40.0 * strength, 250.0 * strength), 22.0 * strength, 0.2, Tint::pigment(slot));
        let turn = self.dice.range(0.0, 60.0);
        for i in 0..6 {
            let angle = turn + 60.0 * i as f32;
            let reach = strength * self.dice.range(170.0, 260.0);
            let (from, to) = (add(at, polar(angle, 46.0 * strength)), add(at, polar(angle, reach)));
            self.cut(from, to, 17.0 * strength, 0.2, Tint::pigment(slot));
        }
        self.spray(at, -90.0, Spray { count: 6, speed: 1300.0, spread: 120.0, radius: 8.0, tint: None, slot });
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

    const FULL: Force = Force { surge: 1.0, heat: 1.0 };
    const FLOOR: Floor = Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false };

    fn hit(power: f32, effect: Effect) -> Impact {
        Impact { at: [0.0, -300.0], angle: -40.0, power, slot: 1, effect, freeze: 0.2, force: FULL }
    }

    fn slam() -> Slam {
        Slam { at: [0.0, 0.0], away: -90.0, lean: 20.0, strength: 1.4, slot: 0, freeze: 0.1, force: FULL }
    }

    #[test]
    fn nothing_grows_past_its_first_size() {
        let mut fx = Effects::new();
        let sizes = |fx: &Effects| {
            [
                fx.drops.items.capacity(),
                fx.motes.items.capacity(),
                fx.smokes.items.capacity(),
                fx.splats.items.capacity(),
                fx.shocks.items.capacity(),
                fx.glints.items.capacity(),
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
            fx.blast([0.0, 0.0], 0.0, 1.0, 0, FULL);
            fx.slam(slam());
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
    fn a_faster_slam_throws_more_ink_further() {
        let thrown = |force: Force| {
            let mut fx = Effects::new();
            fx.slam(Slam { force, ..slam() });
            let fastest = fx.drops.iter().map(|d| length(d.velocity)).fold(0.0, f32::max);
            (fx.drops.items.len(), fastest)
        };
        let (calm, fast) = (thrown(Force::default()), thrown(Force { surge: 1.0, heat: 0.0 }));
        assert!(fast.0 > calm.0 && fast.1 > calm.1 * 1.4, "{calm:?} {fast:?}");
        assert!(thrown(Force { surge: 0.0, heat: 1.0 }).0 > calm.0);
    }

    #[test]
    fn everything_fades_away() {
        let mut fx = Effects::new();
        fx.impact(hit(1.0, Effect::Toll));
        fx.slam(slam());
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
            + fx.motes.items.len()
            + fx.smokes.items.len()
            + fx.splats.items.len()
            + fx.shocks.items.len()
            + fx.glints.items.len()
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
            [0.0, -30.0 * rig::PAINT_PER_UNIT],
            90.0,
            Spray { count: 40, speed: 100.0, spread: 5.0, radius: 9.0, tint: None, slot: 0 },
        );
        for _ in 0..144 {
            fx.step(&[FLOOR, platform], 5000.0, 1.0 / 144.0);
        }
        assert_eq!(fx.stains.items.len(), 40);
        assert!(fx.stains.iter().all(|s| (s.at[1] + 24.0 * rig::PAINT_PER_UNIT - 9.0).abs() < 6.0));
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
