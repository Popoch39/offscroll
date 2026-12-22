//! A small roster and a stage built in code, so the tests do not depend on the content files.

use sim::data::*;
use sim::math::Capsule;
use sim::{Entrant, GameData, MatchSetup, MatchState, Rules, Vec2, new_match, vec2};

/// An all-rounder, a sprinter and a giant, on a stage with platforms and a flat one.
pub fn game() -> GameData {
    GameData { fighters: vec![all_rounder(), sprinter(), giant()], stages: vec![battlefield(), flat()] }
}

pub fn versus(data: &GameData, stage: u8, fighters: &[u8], rules: Rules, seed: u64) -> MatchState {
    let mut entrants = [None; sim::MAX_FIGHTERS];
    for (slot, &fighter) in entrants.iter_mut().zip(fighters) {
        *slot = Some(Entrant { fighter, ..Entrant::default() });
    }
    new_match(data, &MatchSetup { stage, rules, entrants, seed })
}

// ---------------------------------------------------------------- stages

fn battlefield() -> StageDef {
    let platform = |x0: f32, x1: f32, y: f32| Floor { x0, x1, y, soft: true };
    StageDef {
        name: "battlefield".into(),
        floors: vec![
            Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false },
            platform(-59.4, -24.8, 24.1),
            platform(24.8, 59.4, 24.1),
            platform(-17.3, 17.3, 47.2),
        ],
        ..flat()
    }
}

fn flat() -> StageDef {
    StageDef {
        name: "flat".into(),
        floors: vec![Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false }],
        solids: vec![vec![vec2(-80.0, 0.0), vec2(-55.0, -38.0), vec2(55.0, -38.0), vec2(80.0, 0.0)]],
        ledges: vec![
            Ledge { corner: vec2(-80.0, 0.0), inward: 1.0, floor: 0 },
            Ledge { corner: vec2(80.0, 0.0), inward: -1.0, floor: 0 },
        ],
        blast: Bounds { left: -240.0, right: 240.0, top: 192.0, bottom: -140.0 },
        camera: Bounds { left: -170.0, right: 170.0, top: 130.0, bottom: -80.0 },
        spawns: vec![vec2(-50.0, 0.0), vec2(50.0, 0.0), vec2(-20.0, 0.0), vec2(20.0, 0.0)],
        respawns: vec![vec2(-30.0, 65.0), vec2(30.0, 65.0), vec2(-10.0, 65.0), vec2(10.0, 65.0)],
    }
}

// ---------------------------------------------------------------- moves

fn capsule(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Capsule {
    Capsule { a: vec2(x0, y0), b: vec2(x1, y1), r }
}

fn hit(frames: (u16, u16), shape: Capsule, damage: f32, angle: u16, growth: f32, base: f32) -> HitboxDef {
    HitboxDef {
        id: 0,
        group: 0,
        frames,
        rehit: 0,
        shapes: vec![shape; usize::from(frames.1 - frames.0 + 1)],
        hit: HitDef { damage, angle, growth, base, direction: Direction::Forward, ..HitDef::default() },
        kind: HitKind::Strike,
        ..HitboxDef::default()
    }
}

fn ground(total: u16, hitbox: HitboxDef) -> MoveDef {
    MoveDef { total, hitboxes: vec![hitbox], ..MoveDef::default() }
}

fn smash(total: u16, charge: u16, hitboxes: Vec<HitboxDef>) -> MoveDef {
    MoveDef { kind: MoveKind::Smash, total, charge: Some(charge), hitboxes, ..MoveDef::default() }
}

fn aerial(total: u16, landing_lag: u16, autocancel: (u16, u16), hitbox: HitboxDef) -> MoveDef {
    MoveDef { kind: MoveKind::Aerial, total, landing_lag, autocancel, hitboxes: vec![hitbox], ..MoveDef::default() }
}

fn grab(total: u16, frames: (u16, u16), reach: f32) -> MoveDef {
    let mut hitbox = hit(frames, capsule(3.0, 8.0, reach, 8.0, 3.0), 0.0, 0, 0.0, 0.0);
    hitbox.kind = HitKind::Grab;
    MoveDef { kind: MoveKind::Grab, total, hitboxes: vec![hitbox], ..MoveDef::default() }
}

fn throw(total: u16, release: u16, damage: f32, angle: u16, growth: f32, base: f32) -> MoveDef {
    let mut hitbox = hit((release, release), capsule(9.0, 8.0, 9.0, 8.0, 3.0), damage, angle, growth, base);
    if angle > 90 {
        hitbox.hit.angle = 180 - angle;
        hitbox.hit.direction = Direction::Backward;
    }
    MoveDef {
        kind: MoveKind::Throw,
        total,
        hitboxes: vec![hitbox],
        events: vec![event(release, EventKind::Release)],
        ..MoveDef::default()
    }
}

fn event(frame: u16, kind: EventKind) -> MoveEvent {
    MoveEvent { frame, when: When::Any, kind }
}

fn special(total: u16, landing_lag: u16, hitboxes: Vec<HitboxDef>, events: Vec<MoveEvent>) -> MoveDef {
    MoveDef { kind: MoveKind::Special, total, landing_lag, hitboxes, events, ..MoveDef::default() }
}

/// `reach` stretches every hitbox, `power` scales damage.
fn move_set(reach: f32, power: f32, lag: f32) -> Vec<MoveDef> {
    let r = |x: f32| x * reach;
    let d = |x: f32| x * power;
    let t = |n: u16| (f32::from(n) * lag).round() as u16;
    let mut back_air = hit((6, 9), capsule(-3.0, 8.0, r(-15.0), 8.0, 3.5), d(12.0), 361, 95.0, 25.0);
    back_air.hit.direction = Direction::Backward;
    let mut late_forward = hit((17, 21), capsule(4.0, 12.0, r(11.0), 4.0, 4.0), d(12.0), 280, 80.0, 20.0);
    late_forward.hit.effect = Effect::Normal;
    let mut moves = vec![MoveDef::default(); Slot::COUNT];
    let mut set = |slot: Slot, mv: MoveDef| {
        moves[slot as usize] = MoveDef { name: slot.name().into(), ..mv };
    };

    set(Slot::Jab, ground(t(18), hit((3, 5), capsule(3.0, 9.0, r(12.0), 9.0, 3.0), d(3.0), 361, 40.0, 25.0)));
    set(
        Slot::DashAttack,
        MoveDef {
            events: vec![event(1, EventKind::Velocity { x: Some(1.8), y: None }), event(1, EventKind::Traction(0.4))],
            ..ground(t(37), hit((8, 14), capsule(2.0, 5.0, r(10.0), 6.0, 4.0), d(8.0), 65, 70.0, 60.0))
        },
    );
    set(Slot::TiltForward, ground(t(28), hit((6, 8), capsule(3.0, 8.0, r(17.0), 9.0, 3.0), d(8.0), 361, 90.0, 25.0)));
    set(Slot::TiltUp, ground(t(27), hit((5, 11), capsule(-6.0, 15.0, r(8.0), 18.0, 4.5), d(6.0), 92, 110.0, 35.0)));
    set(Slot::TiltDown, ground(t(24), hit((5, 7), capsule(3.0, 2.5, r(15.0), 2.5, 2.5), d(6.0), 75, 70.0, 45.0)));
    set(
        Slot::SmashForward,
        smash(t(47), 6, vec![hit((15, 18), capsule(4.0, 9.0, r(20.0), 9.0, 4.0), d(16.0), 361, 100.0, 32.0)]),
    );
    set(
        Slot::SmashUp,
        smash(t(40), 4, vec![hit((9, 13), capsule(-4.0, 18.0, r(6.0), 22.0, 6.0), d(14.0), 88, 98.0, 34.0)]),
    );
    set(
        Slot::SmashDown,
        smash(
            t(44),
            3,
            vec![
                hit((5, 7), capsule(3.0, 3.0, r(16.0), 3.0, 3.0), d(11.0), 30, 88.0, 40.0),
                HitboxDef { id: 1, ..hit((14, 16), capsule(-3.0, 3.0, r(-16.0), 3.0, 3.0), d(12.0), 30, 88.0, 40.0) },
            ],
        ),
    );

    set(
        Slot::AirNeutral,
        aerial(t(45), 6, (3, 39), hit((3, 24), capsule(-5.0, 7.0, r(7.0), 7.0, 5.0), d(7.0), 361, 95.0, 20.0)),
    );
    set(
        Slot::AirForward,
        aerial(t(49), 12, (4, 42), hit((9, 12), capsule(4.0, 9.0, r(14.0), 8.0, 4.0), d(11.0), 361, 88.0, 30.0)),
    );
    set(Slot::AirBack, aerial(t(33), 9, (4, 28), back_air));
    set(
        Slot::AirUp,
        aerial(t(30), 9, (3, 24), hit((5, 10), capsule(-7.0, 17.0, r(8.0), 18.0, 4.5), d(7.0), 78, 90.0, 28.0)),
    );
    set(Slot::AirDown, aerial(t(44), 16, (4, 36), late_forward));

    set(
        Slot::SpecialNeutral,
        special(
            t(48),
            0,
            vec![],
            vec![event(16, EventKind::Projectile { id: 0, offset: vec2(8.0, 8.0), angle: -20.0 })],
        ),
    );
    set(
        Slot::SpecialSide,
        MoveDef {
            once_per_air: true,
            ..special(
                t(46),
                14,
                vec![hit((9, 20), capsule(2.0, 8.0, r(9.0), 8.0, 4.0), d(9.0), 50, 75.0, 50.0)],
                vec![
                    event(8, EventKind::Velocity { x: Some(2.2), y: Some(0.3) }),
                    event(8, EventKind::Air { gravity: 0.3, drift: 0.2 }),
                    event(24, EventKind::Air { gravity: 1.0, drift: 0.6 }),
                ],
            )
        },
    );
    set(
        Slot::SpecialUp,
        MoveDef {
            helpless: true,
            once_per_air: true,
            ledge_from: 10,
            landing: Landing::Lag,
            ..special(
                t(36),
                24,
                vec![hit((3, 12), capsule(0.0, 8.0, r(6.0), 14.0, 5.0), d(10.0), 74, 70.0, 60.0)],
                vec![
                    event(3, EventKind::Aim { speed: 3.1, angle: 72.0, spread: 18.0 }),
                    event(3, EventKind::Air { gravity: 1.0, drift: 0.7 }),
                    event(3, EventKind::Intangible(4)),
                ],
            )
        },
    );
    set(
        Slot::SpecialDown,
        special(t(40), 10, vec![hit((8, 26), capsule(-10.0, 9.0, r(10.0), 9.0, 4.0), d(9.0), 361, 60.0, 50.0)], vec![]),
    );

    set(Slot::Grab, grab(34, (6, 7), r(12.0)));
    set(Slot::DashGrab, grab(42, (9, 10), r(14.0)));
    set(Slot::PivotGrab, grab(36, (10, 11), r(16.0)));
    set(
        Slot::Pummel,
        MoveDef {
            kind: MoveKind::Pummel,
            ..ground(6, hit((1, 1), capsule(4.0, 8.0, 12.0, 8.0, 4.0), 1.3, 0, 0.0, 0.0))
        },
    );
    set(Slot::ThrowForward, throw(28, 13, d(8.0), 45, 70.0, 60.0));
    set(Slot::ThrowBack, throw(40, 25, d(11.0), 135, 75.0, 65.0));
    set(Slot::ThrowUp, throw(36, 18, d(7.0), 90, 72.0, 70.0));
    set(Slot::ThrowDown, throw(34, 17, d(5.0), 70, 45.0, 75.0));
    set(
        Slot::GetupAttack,
        MoveDef {
            kind: MoveKind::Getup,
            events: vec![event(1, EventKind::Intangible(22))],
            ..ground(45, hit((18, 22), capsule(-14.0, 4.0, 14.0, 4.0, 3.0), 7.0, 361, 50.0, 60.0))
        },
    );
    set(
        Slot::LedgeAttack,
        MoveDef {
            kind: MoveKind::LedgeAttack,
            events: vec![event(1, EventKind::Intangible(26))],
            ..ground(55, hit((24, 26), capsule(3.0, 5.0, r(20.0), 5.0, 4.0), 9.0, 45, 20.0, 90.0))
        },
    );
    set(
        Slot::FinalSmash,
        special(80, 20, vec![hit((20, 30), capsule(0.0, 10.0, 40.0, 10.0, 10.0), 30.0, 45, 80.0, 50.0)], vec![]),
    );
    moves
}

fn shot() -> ProjectileDef {
    ProjectileDef {
        hit: HitDef { damage: 5.0, angle: 361, growth: 20.0, base: 25.0, ..HitDef::default() },
        radius: 2.5,
        speed: 1.4,
        gravity: 0.06,
        lifetime: 75,
        on_ground: OnGround::Bounce,
        reflectable: true,
        max_active: 2,
        ..ProjectileDef::default()
    }
}

fn fighter(name: &str, attributes: Attributes, moves: Vec<MoveDef>) -> FighterDef {
    let (w, h) = (attributes.half_width, attributes.height);
    let still = |parts: Vec<Capsule>| Animation { frames: 30, looping: true, parts: parts.len(), hurtboxes: parts };
    let standing = still(vec![capsule(0.0, w, 0.0, h * 0.5, w), capsule(0.0, h * 0.5, 0.0, h - w, w)]);
    let low = |height: f32| still(vec![capsule(-w, height * 0.5, w, height * 0.5, height * 0.5)]);
    let mut animations = vec![standing; Anim::COUNT + moves.len()];
    animations[Anim::Crouch as usize] = low(h * 0.6);
    animations[Anim::Lying as usize] = low(h * 0.3);
    animations[Anim::Bounce as usize] = low(h * 0.3);
    FighterDef { name: name.into(), attributes, moves, projectiles: vec![shot()], animations, mechanic: Mechanic::None }
}

fn all_rounder() -> FighterDef {
    fighter("all-rounder", Attributes::default(), move_set(1.0, 1.0, 1.0))
}

fn sprinter() -> FighterDef {
    let attributes = Attributes {
        weight: 79.0,
        walk_speed: 1.5,
        dash_speed: 2.1,
        run_speed: 2.4,
        air_speed: 1.15,
        gravity: 0.17,
        fall_speed: 1.95,
        fast_fall_speed: 3.1,
        full_hop: 35.0,
        short_hop: 16.4,
        air_jump: 37.0,
        half_width: 3.0,
        height: 13.5,
        ..Attributes::default()
    };
    fighter("sprinter", attributes, move_set(0.85, 0.85, 0.85))
}

fn giant() -> FighterDef {
    let attributes = Attributes {
        weight: 130.0,
        walk_speed: 0.95,
        dash_speed: 1.9,
        run_speed: 1.7,
        air_speed: 1.1,
        gravity: 0.12,
        fall_speed: 1.77,
        fast_fall_speed: 2.83,
        full_hop: 33.0,
        short_hop: 15.7,
        air_jump: 32.6,
        half_width: 5.0,
        height: 20.0,
        shield_radius: 13.0,
        ledge_hang: Vec2 { x: 4.0, y: -20.0 },
        ledge_reach: Vec2 { x: 11.0, y: 23.0 },
        ..Attributes::default()
    };
    fighter("giant", attributes, move_set(1.3, 1.25, 1.2))
}
