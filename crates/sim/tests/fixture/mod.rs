//! Match data for the tests and the benchmark: three fighters with the default attributes, one stage.

use sim::data::*;
use sim::math::{Capsule, polar};
use sim::{GameData, vec2};

/// Fighter 0 has no mechanic, fighter 1 is `Signature`, fighter 2 is `Echo`.
pub fn data() -> GameData {
    let plain = fighter();
    let signature =
        FighterDef { mechanic: Mechanic::Signature { strokes: 3, damage: 1.5, knockback: 1.2 }, ..plain.clone() };
    let mut echo = FighterDef { mechanic: Mechanic::Echo { projectile: 1 }, ..plain.clone() };
    echo.moves[Slot::TiltForward as usize].hitboxes[0].hit.effect = Effect::Toll;
    echo.moves[Slot::SpecialSide as usize] = slide();
    GameData { fighters: vec![plain, signature, echo], stages: vec![stage()] }
}

fn stage() -> StageDef {
    let soft = |x0, x1, y| Floor { x0, x1, y, soft: true };
    StageDef {
        name: "test".into(),
        floors: vec![
            Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false },
            soft(-59.4, -24.8, 24.1),
            soft(24.8, 59.4, 24.1),
            soft(-17.3, 17.3, 47.2),
        ],
        solids: vec![vec![vec2(-80.0, 0.0), vec2(-80.0, -60.0), vec2(80.0, -60.0), vec2(80.0, 0.0)]],
        ledges: vec![
            Ledge { corner: vec2(-80.0, 0.0), inward: 1.0, floor: 0 },
            Ledge { corner: vec2(80.0, 0.0), inward: -1.0, floor: 0 },
        ],
        blast: Bounds { left: -240.0, right: 240.0, top: 192.0, bottom: -140.0 },
        camera: Bounds { left: -170.0, right: 170.0, top: 130.0, bottom: -80.0 },
        spawns: vec![vec2(-40.0, 0.0), vec2(40.0, 0.0), vec2(-20.0, 0.0), vec2(20.0, 0.0)],
        respawns: vec![vec2(-30.0, 60.0), vec2(30.0, 60.0), vec2(-10.0, 60.0), vec2(10.0, 60.0)],
    }
}

/// The body lies along its flight, head first, with its lowest point at the position of the fighter.
fn launched() -> Animation {
    let hurtbox = |frame: u16| {
        let along = polar(f32::from(frame) * 5.0, 4.5);
        let center = vec2(0.0, 3.0 + along.y.abs());
        Capsule { a: center - along, b: center + along, r: 3.0 }
    };
    Animation { frames: 72, looping: false, parts: 1, hurtboxes: (0..72).map(hurtbox).collect() }
}

fn fighter() -> FighterDef {
    let moves = moves();
    let body = vec![Capsule { a: vec2(0.0, 3.0), b: vec2(0.0, 12.0), r: 3.0 }];
    let animation = Animation { frames: 1, looping: true, parts: 1, hurtboxes: body };
    let mut animations = vec![animation; Anim::COUNT + moves.len()];
    animations[Anim::Launched as usize] = launched();
    for lying in [Anim::Bounce, Anim::Lying] {
        animations[lying as usize].hurtboxes = vec![Capsule { a: vec2(-4.5, 3.0), b: vec2(4.5, 3.0), r: 3.0 }];
    }
    FighterDef {
        name: "test".into(),
        attributes: Attributes::default(),
        animations,
        moves,
        projectiles: vec![
            ProjectileDef {
                hit: hit(6.0, 361, 20.0, 30.0),
                radius: 2.0,
                speed: 2.0,
                lifetime: 60,
                reflectable: true,
                ..ProjectileDef::default()
            },
            // The echo of a bell: rings on the spot after a delay.
            ProjectileDef {
                hit: HitDef { direction: Direction::Toward, ..hit(3.0, 60, 30.0, 30.0) },
                radius: 6.0,
                lifetime: 5,
                delay: 16,
                on_ground: OnGround::Pass,
                ..ProjectileDef::default()
            },
        ],
        mechanic: Mechanic::None,
    }
}

fn hit(damage: f32, angle: u16, growth: f32, base: f32) -> HitDef {
    HitDef { damage, angle, growth, base, ..HitDef::default() }
}

/// A circle in front of the body, at chest height.
fn front(frames: (u16, u16), hit: HitDef) -> HitboxDef {
    let shapes = vec![Capsule::circle(vec2(8.0, 7.0), 4.0)];
    HitboxDef { frames, shapes, hit, ..HitboxDef::default() }
}

fn behind(mut h: HitboxDef) -> HitboxDef {
    for shape in &mut h.shapes {
        *shape = shape.placed(vec2(0.0, 0.0), -1.0);
    }
    h
}

fn attack(kind: MoveKind, total: u16, hitboxes: Vec<HitboxDef>) -> MoveDef {
    MoveDef { kind, total, hitboxes, ..MoveDef::default() }
}

fn aerial(total: u16, landing_lag: u16, autocancel: (u16, u16), h: HitboxDef) -> MoveDef {
    MoveDef { landing_lag, autocancel, ..attack(MoveKind::Aerial, total, vec![h]) }
}

fn special(total: u16, events: Vec<MoveEvent>) -> MoveDef {
    MoveDef { events, landing_lag: 20, ..attack(MoveKind::Special, total, vec![]) }
}

/// Rushes along the ground and past its edge, with other hitboxes and events in the air.
fn slide() -> MoveDef {
    let branch = |when, damage| HitboxDef { when, rehit: 6, ..front((8, 30), hit(damage, 45, 40.0, 40.0)) };
    let on = |frame, when, kind| MoveEvent { frame, when, kind };
    MoveDef {
        landing: Landing::Continue,
        hitboxes: vec![branch(When::Ground, 6.0), HitboxDef { id: 1, ..branch(When::Air, 9.0) }],
        ..special(
            45,
            vec![
                on(5, When::Any, EventKind::Velocity { x: Some(2.0), y: None }),
                on(5, When::Ground, EventKind::Traction(0.0)),
                on(5, When::Air, EventKind::Air { gravity: 0.3, drift: 0.0 }),
                on(20, When::Ground, EventKind::Velocity { x: None, y: Some(1.5) }),
                on(20, When::Air, EventKind::Velocity { x: None, y: Some(-2.0) }),
            ],
        )
    }
}

fn grab(total: u16, frames: (u16, u16)) -> MoveDef {
    let h = HitboxDef { kind: HitKind::Grab, ..front(frames, HitDef::default()) };
    attack(MoveKind::Grab, total, vec![h])
}

fn throw(angle: u16, direction: Direction) -> MoveDef {
    let h = HitboxDef { shapes: vec![], ..front((10, 10), HitDef { direction, ..hit(8.0, angle, 40.0, 60.0) }) };
    MoveDef { events: at(10, EventKind::Release), ..attack(MoveKind::Throw, 30, vec![h]) }
}

fn at(frame: u16, kind: EventKind) -> Vec<MoveEvent> {
    vec![MoveEvent { frame, when: When::Any, kind }]
}

fn moves() -> Vec<MoveDef> {
    let counter_hit = Slot::COUNT as u8;
    let mut moves: Vec<MoveDef> = Slot::ALL
        .iter()
        .map(|slot| match slot {
            Slot::Jab => attack(MoveKind::Ground, 20, vec![front((3, 4), hit(4.0, 361, 50.0, 20.0))]),
            Slot::DashAttack => attack(MoveKind::Ground, 35, vec![front((8, 11), hit(8.0, 70, 60.0, 60.0))]),
            // First row of the test vectors in `docs/mechanics.md`.
            Slot::TiltForward => attack(MoveKind::Ground, 25, vec![front((5, 6), hit(10.0, 361, 100.0, 30.0))]),
            Slot::TiltUp => attack(MoveKind::Ground, 24, vec![front((5, 7), hit(6.0, 90, 100.0, 40.0))]),
            Slot::TiltDown => attack(MoveKind::Ground, 20, vec![front((4, 5), hit(5.0, 361, 20.0, 10.0))]),
            Slot::SmashForward => MoveDef {
                charge: Some(8),
                ..attack(MoveKind::Smash, 50, vec![front((15, 17), hit(14.0, 361, 95.0, 40.0))])
            },
            Slot::SmashUp => MoveDef {
                charge: Some(5),
                ..attack(MoveKind::Smash, 45, vec![front((10, 12), hit(14.0, 90, 95.0, 40.0))])
            },
            Slot::SmashDown => attack(MoveKind::Smash, 45, vec![front((8, 9), hit(12.0, 270, 90.0, 50.0))]),
            Slot::AirNeutral => aerial(45, 6, (3, 39), front((3, 20), hit(8.0, 361, 80.0, 30.0))),
            Slot::AirForward => aerial(50, 14, (4, 45), front((10, 12), hit(12.0, 270, 80.0, 40.0))),
            Slot::AirBack => {
                let back = HitDef { direction: Direction::Backward, ..hit(10.0, 361, 90.0, 30.0) };
                aerial(35, 9, (3, 30), behind(front((6, 8), back)))
            }
            Slot::AirUp => aerial(30, 7, (3, 26), front((4, 8), hit(7.0, 80, 90.0, 30.0))),
            Slot::AirDown => aerial(40, 12, (3, 35), HitboxDef { rehit: 5, ..front((5, 20), hit(2.0, 367, 0.0, 0.0)) }),
            Slot::SpecialNeutral => {
                special(40, at(12, EventKind::Projectile { id: 0, offset: vec2(6.0, 7.0), angle: 0.0 }))
            }
            Slot::SpecialSide => {
                special(40, at(5, EventKind::Reflect { frames: 20, damage: 1.4, speed: 1.3, lifetime: 1.0 }))
            }
            Slot::SpecialUp => MoveDef {
                helpless: true,
                once_per_air: true,
                ledge_from: 10,
                ..special(30, at(5, EventKind::Velocity { x: None, y: Some(3.0) }))
            },
            Slot::SpecialDown => {
                let kind = EventKind::Counter { frames: 20, multiplier: 1.3, min: 8.0, max: 50.0, next: counter_hit };
                special(40, at(5, kind))
            }
            Slot::Grab => grab(34, (6, 7)),
            Slot::DashGrab => grab(42, (9, 10)),
            Slot::PivotGrab => grab(36, (10, 11)),
            Slot::Pummel => attack(MoveKind::Pummel, 5, vec![front((1, 1), hit(1.3, 0, 0.0, 0.0))]),
            Slot::ThrowForward => throw(45, Direction::Forward),
            Slot::ThrowBack => throw(45, Direction::Backward),
            Slot::ThrowUp => throw(90, Direction::Forward),
            Slot::ThrowDown => throw(60, Direction::Forward),
            Slot::GetupAttack => {
                let strike = front((15, 16), hit(7.0, 361, 50.0, 60.0));
                let hitboxes = vec![strike.clone(), behind(strike)];
                MoveDef { events: at(1, EventKind::Intangible(16)), ..attack(MoveKind::Getup, 45, hitboxes) }
            }
            Slot::LedgeAttack => attack(MoveKind::LedgeAttack, 55, vec![front((24, 26), hit(9.0, 361, 50.0, 60.0))]),
            Slot::FinalSmash => attack(MoveKind::Special, 60, vec![front((20, 25), hit(30.0, 40, 90.0, 60.0))]),
        })
        .collect();
    moves.push(attack(MoveKind::Special, 30, vec![front((5, 8), hit(1.0, 361, 80.0, 40.0))]));
    for (mv, slot) in moves.iter_mut().zip(Slot::ALL) {
        mv.name = slot.name().into();
    }
    moves
}
