//! A small roster and stage, so tests and benchmarks do not depend on the content files.

use sim::data::*;
use sim::math::Capsule;
use sim::{GameData, vec2};

fn capsule(x: f32, y: f32, r: f32) -> Capsule {
    Capsule { a: vec2(x, y), b: vec2(x + r, y), r }
}

/// Every slot gets a move that reaches a neighbour, with timings and strength that vary from slot to slot.
fn moves() -> Vec<MoveDef> {
    let make = |(i, slot): (usize, &Slot)| {
        let n = i as f32;
        let kind = match slot {
            Slot::SmashForward | Slot::SmashUp | Slot::SmashDown => MoveKind::Smash,
            Slot::AirNeutral | Slot::AirForward | Slot::AirBack | Slot::AirUp | Slot::AirDown => MoveKind::Aerial,
            Slot::SpecialNeutral | Slot::SpecialSide | Slot::SpecialUp | Slot::SpecialDown | Slot::FinalSmash => {
                MoveKind::Special
            }
            Slot::Grab | Slot::DashGrab | Slot::PivotGrab => MoveKind::Grab,
            Slot::Pummel => MoveKind::Pummel,
            Slot::ThrowForward | Slot::ThrowBack | Slot::ThrowUp | Slot::ThrowDown => MoveKind::Throw,
            Slot::GetupAttack => MoveKind::Getup,
            Slot::LedgeAttack => MoveKind::LedgeAttack,
            _ => MoveKind::Ground,
        };
        let frames = if kind == MoveKind::Throw { (12, 12) } else { (5, 9) };
        let hitbox = HitboxDef {
            id: 0,
            group: 0,
            frames,
            shapes: vec![capsule(6.0, 8.0, 7.0); usize::from(frames.1 - frames.0) + 1],
            hit: HitDef { damage: 6.0 + n / 3.0, angle: 30 + 2 * i as u16, base: 40.0, ..HitDef::default() },
            kind: if kind == MoveKind::Grab { HitKind::Grab } else { HitKind::Strike },
            ..HitboxDef::default()
        };
        let event = |frame, kind| MoveEvent { frame, when: When::Any, kind };
        let events = match slot {
            Slot::SpecialNeutral => {
                vec![event(10, EventKind::Projectile { id: 0, offset: vec2(8.0, 8.0), angle: 10.0 })]
            }
            Slot::SpecialUp => vec![event(3, EventKind::Aim { speed: 3.0, angle: 75.0, spread: 15.0 })],
            _ if kind == MoveKind::Throw => vec![event(12, EventKind::Release)],
            _ => Vec::new(),
        };
        MoveDef {
            name: slot.name().into(),
            kind,
            total: 28 + i as u16 % 12,
            charge: (kind == MoveKind::Smash).then_some(3),
            helpless: *slot == Slot::SpecialUp,
            landing_lag: 10,
            hitboxes: vec![hitbox],
            events,
            ..MoveDef::default()
        }
    };
    Slot::ALL.iter().enumerate().map(make).collect()
}

fn fighter(name: &str, weight: f32) -> FighterDef {
    let moves = moves();
    let body: Vec<Capsule> = (0..12).map(|i| capsule(-2.0, 1.0 + i as f32, 2.5)).collect();
    let standing = Animation { frames: 1, looping: true, parts: body.len(), hurtboxes: body };
    FighterDef {
        name: name.into(),
        attributes: Attributes { weight, ..Attributes::default() },
        animations: vec![standing; Anim::COUNT + moves.len()],
        moves,
        projectiles: vec![ProjectileDef {
            hit: HitDef { damage: 5.0, base: 25.0, ..HitDef::default() },
            radius: 2.5,
            speed: 1.4,
            lifetime: 75,
            on_ground: OnGround::Bounce,
            reflectable: true,
            ..ProjectileDef::default()
        }],
        mechanic: Mechanic::Signature { strokes: 3, damage: 1.2, knockback: 1.1 },
    }
}

pub fn game() -> GameData {
    // Small, so that random players meet often and fall at times.
    let edge = 60.0;
    let stage = StageDef {
        name: "test".into(),
        floors: vec![
            Floor { x0: -edge, x1: edge, y: 0.0, soft: false },
            Floor { x0: -20.0, x1: 20.0, y: 25.0, soft: true },
        ],
        solids: vec![vec![vec2(-edge, 0.0), vec2(-30.0, -30.0), vec2(30.0, -30.0), vec2(edge, 0.0)]],
        ledges: vec![
            Ledge { corner: vec2(-edge, 0.0), inward: 1.0, floor: 0 },
            Ledge { corner: vec2(edge, 0.0), inward: -1.0, floor: 0 },
        ],
        blast: Bounds { left: -140.0, right: 140.0, top: 110.0, bottom: -80.0 },
        camera: Bounds { left: -90.0, right: 90.0, top: 80.0, bottom: -50.0 },
        spawns: vec![vec2(-30.0, 0.0), vec2(30.0, 0.0), vec2(-10.0, 0.0), vec2(10.0, 0.0)],
        respawns: vec![vec2(-20.0, 50.0), vec2(20.0, 50.0), vec2(-7.0, 50.0), vec2(7.0, 50.0)],
    };
    GameData { fighters: vec![fighter("light", 80.0), fighter("heavy", 120.0)], stages: vec![stage] }
}

/// A player who holds a direction and some buttons for a few ticks, then changes their mind.
#[derive(Clone, Debug)]
pub struct Masher {
    rng: sim::rng::Rng,
    held: sim::Input,
    left: u32,
    side: i8,
}

impl Masher {
    pub fn new(seed: u64) -> Masher {
        Masher { rng: sim::rng::Rng::new(seed), held: sim::Input::default(), left: 0, side: 1 }
    }

    pub fn play(&mut self) -> sim::Input {
        if self.left == 0 {
            self.left = 1 + self.rng.below(12);
            let axis = |v: u32| [-120, -70, 0, 0, 70, 120][v as usize];
            // Back and forth, to stay on the stage for a while.
            self.side = -self.side;
            self.held = sim::Input {
                stick: [axis(3 + self.rng.below(3)) * self.side, axis(self.rng.below(6))],
                cstick: if self.rng.chance(10) { [axis(self.rng.below(6)), 0] } else { [0, 0] },
                buttons: if self.rng.chance(60) { 1 << self.rng.below(7) } else { 0 },
            };
        }
        self.left -= 1;
        self.held
    }
}
