//! Zibel: joints, springs and paint order. Her tail is a brush.

use draw::{Atlas, DrawList, PartId};

use crate::brush::Brush;
use crate::chain::{Chain, Clock, Spring};
use crate::math::{
    Frame, Vec2, angle_between, bent, direction, hypot, lerp, limb, limb_to, mix, near_zero, polar, sin_cos, through,
    turned, wave,
};
use crate::pose::{Face, Hand, P, Pose};
use crate::skeleton::{Air, Look, Loose};

pub(crate) const PARTS: &[&str] = &[
    "z.tail",
    "z.leg",
    "z.foot",
    "z.arm",
    "z.claw",
    "z.fist",
    "z.scarf",
    "z.flap",
    "z.torso",
    "z.gourd",
    "z.ear",
    "z.lock",
    "z.scarfWrap",
    "z.head",
    "z.headBlink",
    "z.headFierce",
    "z.headFocus",
    "z.headHurt",
    "z.headWide",
];

const TAIL_LINKS: usize = 16;
const TAIL_LENGTH: f32 = 752.0;
/// Sharpest bend between two links. More would crease the tail.
const TAIL_FOLD: f32 = 34.0;
const UPPER_ARM: f32 = 124.0;
const FOREARM: f32 = 126.0;
const THIGH: f32 = 172.0;
const SHIN: f32 = 170.0;
/// The soles are this far below the ankles, so the tail lies on the ground at their level.
const SOLE: f32 = 22.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Joints {
    hip: Vec2,
    waist: Vec2,
    chest: Vec2,
    neck: Vec2,
    neck_angle: f32,
    head: Vec2,
    head_angle: f32,
    /// Shoulder, elbow, hand.
    near_arm: [Vec2; 3],
    far_arm: [Vec2; 3],
    /// Hip, knee, ankle.
    near_leg: [Vec2; 3],
    far_leg: [Vec2; 3],
    near_foot_angle: f32,
    far_foot_angle: f32,
    tail: Vec2,
    scarf: Vec2,
    flap: Vec2,
    gourd: Vec2,
    turn: f32,
}

/// Direction the pose wants for the tail, from its root (0) to its tip (1).
fn tail_drive(q: &Pose, turn: f32) -> impl Fn(f32) -> f32 {
    let s = [P::TA, P::TB, P::TC, P::TD].map(|p| q.get(p) + turn);
    move |t| {
        let x = t * 3.0;
        let i = (x as usize).min(2);
        let u = x - i as f32;
        lerp(s[i], s[i + 1], u * u * (3.0 - 2.0 * u) * 0.5 + u * 0.5)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Body;

impl crate::skeleton::Body for Body {
    type Joints = Joints;

    fn delay(p: P) -> f32 {
        match p {
            P::FA => 0.4,
            P::A2 => 0.5,
            P::NH | P::FH => 0.7,
            P::A3 => 1.0,
            P::Hd => 1.4,
            _ => 0.0,
        }
    }

    fn has_face(face: Face) -> bool {
        !matches!(face, Face::Grit | Face::Roar)
    }

    fn joints(q: &Pose) -> Joints {
        let turn = q.get(P::Rot);
        let hip = [q.get(P::Hx), q.get(P::Hy)];
        let [a1, a2, a3, hd] = [P::A1, P::A2, P::A3, P::Hd].map(|p| q.get(p) + turn);
        let stretch = q.get(P::St);
        let waist = polar(hip, a1, 108.0 * stretch);
        let chest = polar(waist, a2, 132.0 * stretch);
        let neck = polar(chest, a3, 95.0 * stretch);
        let shoulders = Frame::new(chest, a2);
        let pelvis = Frame::new(hip, a1);
        let arm = |from: Vec2, a, r, b| {
            let (elbow, hand) = limb(from, q.get(a) + turn, q.get(r), UPPER_ARM, FOREARM, q.get(b));
            [from, elbow, hand]
        };
        let leg = |from: Vec2, x, y, b| {
            let foot = turned(hip, [q.get(x), q.get(y)], turn);
            let (knee, ankle) = limb_to(from, foot, THIGH, SHIN, q.get(b));
            [from, knee, ankle]
        };
        Joints {
            hip,
            waist,
            chest,
            neck,
            neck_angle: a3,
            head: Frame::new(neck, hd).at(54.0, -40.0),
            head_angle: hd,
            near_arm: arm(shoulders.at(-22.0, -10.0), P::NA, P::NR, P::NB),
            far_arm: arm(shoulders.at(-8.0, 24.0), P::FA, P::FR, P::FB),
            near_leg: leg(pelvis.at(4.0, -10.0), P::Lx, P::Ly, P::Lb),
            far_leg: leg(pelvis.at(8.0, 18.0), P::Rx, P::Ry, P::Rb),
            near_foot_angle: q.get(P::La) + turn,
            far_foot_angle: q.get(P::Ra) + turn,
            tail: pelvis.at(-4.0, -44.0),
            scarf: Frame::new(neck, a3).at(-34.0, -34.0),
            flap: pelvis.at(118.0, -34.0),
            gourd: pelvis.at(70.0, 34.0),
            turn,
        }
    }

    fn lowest(j: &Joints, mut visit: impl FnMut(Vec2, f32)) {
        visit(j.head, 74.0);
        visit(j.chest, 50.0);
        visit(j.hip, 50.0);
        visit(j.near_arm[2], 34.0);
        visit(j.far_arm[2], 34.0);
        visit(j.near_leg[2], 26.0);
        visit(j.far_leg[2], 26.0);
        visit(j.near_leg[1], 40.0);
    }

    fn hurtboxes(_: &Pose, j: &Joints, mut visit: impl FnMut(Vec2, Vec2, f32)) {
        let head = Frame::new(j.head, j.head_angle);
        visit(head.at(-18.0, -4.0), head.at(70.0, -6.0), 62.0);
        visit(j.neck, j.chest, 50.0);
        visit(j.chest, j.waist, 60.0);
        visit(j.waist, j.hip, 58.0);
        for [hip, knee, ankle] in [j.near_leg, j.far_leg] {
            visit(hip, knee, 46.0);
            visit(knee, ankle, 34.0);
        }
        for [shoulder, elbow, hand] in [j.near_arm, j.far_arm] {
            visit(shoulder, elbow, 30.0);
            visit(elbow, hand, 28.0);
        }
    }

    fn point(q: &Pose, j: &Joints, name: &str) -> Option<Vec2> {
        let tail = |links: usize| {
            let drive = tail_drive(q, j.turn);
            let link = TAIL_LENGTH / TAIL_LINKS as f32 * q.get(P::Tl);
            (0..links).fold(j.tail, |p, i| polar(p, drive(i as f32 / (TAIL_LINKS - 1) as f32), link))
        };
        Some(match name {
            "near" => j.near_arm[2],
            "far" => j.far_arm[2],
            "elbow" => j.near_arm[1],
            "farElbow" => j.far_arm[1],
            "foot" => j.near_leg[2],
            "farFoot" => j.far_leg[2],
            "knee" => j.near_leg[1],
            "farKnee" => j.far_leg[1],
            "hip" => j.hip,
            "body" => j.waist,
            "chest" => j.chest,
            "head" => j.head,
            "tail" => tail(TAIL_LINKS),
            "tailMid" => tail(10),
            "tailRoot" => j.tail,
            _ => return None,
        })
    }
}

// ---------------------------------------------------------------- springs

#[derive(Clone, Copy, Debug)]
pub(crate) struct Springs {
    tail: Chain<TAIL_LINKS>,
    scarf: (Chain<10>, Chain<9>),
    locks: [Chain<5>; 3],
    flaps: [Chain<4>; 2],
    gourd: Chain<2>,
    ears: Chain<2>,
    /// Slow sway of the tail, and flutter of the cloth, which quickens with the wind.
    sway: Clock,
    flutter: Clock,
    wind: Vec2,
    tail_root: Vec2,
    floor: f32,
}

impl Default for Springs {
    fn default() -> Springs {
        Springs {
            tail: Chain::new(TAIL_LENGTH),
            scarf: (Chain::new(392.0), Chain::new(330.0)),
            locks: [Chain::new(186.0), Chain::new(160.0), Chain::new(130.0)],
            flaps: [Chain::new(150.0); 2],
            gourd: Chain::new(60.0),
            ears: Chain::new(10.0),
            sway: Clock::default(),
            flutter: Clock::default(),
            wind: [0.0; 2],
            tail_root: [0.0; 2],
            floor: f32::MAX,
        }
    }
}

/// How a piece of cloth or hair hangs.
struct Cloth {
    rest: f32,
    weight: f32,
    drag: f32,
    spring: Spring,
    flutter: f32,
    phase: f32,
}

/// 0 at rest, 1 at full speed.
fn rush(wind: Vec2) -> f32 {
    (hypot(wind[0], wind[1]) / 2600.0).min(1.0)
}

impl Springs {
    fn hang<const N: usize>(chain: &mut Chain<N>, air: &Air, wind: Vec2, flutter: Clock, cloth: Cloth) {
        let rush = rush(wind);
        let (s, c) = sin_cos(cloth.rest);
        if air.first {
            chain.snap(|_| cloth.rest);
        }
        chain.step(air.h, cloth.spring, |t, i, now| {
            let x = c * (1.0 - t * 0.6) - wind[0] * cloth.drag;
            let y = s * (1.0 - t * 0.6) + cloth.weight * (0.3 + t) - wind[1] * cloth.drag;
            let flutter = flutter.wave(cloth.phase - i as f32 * 0.95);
            now + near_zero(direction(x, y) + flutter * cloth.flutter * (0.35 + rush) * (0.3 + t) - now)
        });
        chain.relax(34.0);
    }

    fn tail_line(&self, q: &Pose, j: &Joints, blend: f32) -> [Vec2; TAIL_LINKS + 1] {
        let mut line = [[0.0; 2]; TAIL_LINKS + 1];
        self.tail.build(&mut line, j.tail, blend, q.get(P::Tl), self.floor);
        line
    }
}

impl Loose<Body> for Springs {
    fn step(&mut self, q: &Pose, j: &Joints, air: &Air) {
        if air.first {
            self.tail_root = j.tail;
            self.wind = [0.0; 2];
        }
        // Wind is what the root of the tail feels: the fighter's speed plus the motion of the hips.
        let speed: Vec2 = std::array::from_fn(|i| air.velocity[i] + (j.tail[i] - self.tail_root[i]) / air.h);
        self.tail_root = j.tail;
        // Anything faster is a teleport.
        if speed[0].abs() + speed[1].abs() < 90_000.0 {
            let k = 1.0 - libm::expf(-air.h * 38.0);
            self.wind = mix(self.wind, speed, k);
        }
        let wind = self.wind;
        self.floor = air.floor - SOLE;
        self.sway.advance(air.h * (2.6 + rush(wind) * 11.0));
        self.flutter.advance(air.h * (5.0 + rush(wind) * 17.0));
        let (sway, flutter) = (self.sway, self.flutter);

        let drive = tail_drive(q, j.turn);
        if air.first {
            self.tail.snap(&drive);
        } else if air.fresh {
            self.tail.unwind(((drive(0.5) - self.tail.angle[8]) / 360.0).round() * 360.0);
        }
        let tight = q.get(P::Tk);
        let loose = 1.0 - tight;
        let drag = 0.00042 * loose * loose;
        let spring =
            Spring { root: lerp(4.2, 18.0, tight), tip: lerp(3.2, 16.0, tight), damping: lerp(0.7, 0.74, tight) };
        self.tail.whip(air.h, spring, lerp(0.82, 0.4, tight), |t| {
            // A wave that runs to the tip: at rest the tail is never still, and never straight.
            let goal = drive(t) + sway.wave(-t * 5.2) * 28.0 * loose * t;
            let (s, c) = sin_cos(goal);
            goal + near_zero(direction(c - wind[0] * drag * t, s - wind[1] * drag * t) - goal)
        });
        self.tail.relax(TAIL_FOLD);

        let turn = j.turn;
        let spring = |root, tip, damping| Spring { root, tip, damping };
        let cloth = |rest, weight, drag, spring, flutter, phase| Cloth { rest, weight, drag, spring, flutter, phase };
        Self::hang(
            &mut self.scarf.0,
            air,
            wind,
            flutter,
            cloth(172.0 + turn, 0.75, 0.0011, spring(5.0, 2.6, 0.5), 15.0, 0.0),
        );
        Self::hang(
            &mut self.scarf.1,
            air,
            wind,
            flutter,
            cloth(156.0 + turn, 0.85, 0.001, spring(4.4, 2.3, 0.5), 17.0, 1.7),
        );
        for (i, lock) in self.locks.iter_mut().enumerate() {
            let i = i as f32;
            let rest = j.head_angle + 196.0 + i * 17.0;
            Self::hang(lock, air, wind, flutter, cloth(rest, 0.3, 0.0007, spring(7.0, 4.0, 0.42), 8.0, i));
        }
        // A full turn brings the coat back to where it was.
        let half = near_zero(turn) * 0.5;
        Self::hang(
            &mut self.flaps[0],
            air,
            wind,
            flutter,
            cloth(112.0 + half, 0.9, 0.0006, spring(5.5, 3.6, 0.4), 7.0, 0.0),
        );
        Self::hang(
            &mut self.flaps[1],
            air,
            wind,
            flutter,
            cloth(128.0 + half, 0.9, 0.0006, spring(5.1, 3.3, 0.4), 7.0, 1.0),
        );
        Self::hang(&mut self.gourd, air, wind, flutter, cloth(90.0, 1.0, 0.0005, spring(3.4, 3.0, 0.22), 3.0, 0.0));
        let ear = j.head_angle - 112.0;
        Self::hang(&mut self.ears, air, wind, flutter, cloth(ear, 0.0, 0.00022, spring(9.0, 8.0, 0.3), 0.0, 0.0));
    }

    fn point(&self, q: &Pose, j: &Joints, name: &str, blend: f32) -> Option<Vec2> {
        match name {
            "tail" => Some(self.tail_line(q, j, blend)[TAIL_LINKS]),
            "tailMid" => Some(self.tail_line(q, j, blend)[10]),
            _ => <Body as crate::skeleton::Body>::point(q, j, name),
        }
    }
}

// ---------------------------------------------------------------- drawing

#[derive(Clone, Copy, Debug)]
pub(crate) struct Parts {
    tail: Option<PartId>,
    leg: Option<PartId>,
    foot: Option<PartId>,
    arm: Option<PartId>,
    claw: Option<PartId>,
    fist: Option<PartId>,
    scarf: Option<PartId>,
    flap: Option<PartId>,
    torso: Option<PartId>,
    gourd: Option<PartId>,
    ear: Option<PartId>,
    lock: Option<PartId>,
    wrap: Option<PartId>,
    faces: [Option<PartId>; Face::ALL.len()],
}

impl Look<Body, Springs> for Parts {
    fn new(atlas: &Atlas) -> Parts {
        Parts {
            tail: atlas.part("z.tail"),
            leg: atlas.part("z.leg"),
            foot: atlas.part("z.foot"),
            arm: atlas.part("z.arm"),
            claw: atlas.part("z.claw"),
            fist: atlas.part("z.fist"),
            scarf: atlas.part("z.scarf"),
            flap: atlas.part("z.flap"),
            torso: atlas.part("z.torso"),
            gourd: atlas.part("z.gourd"),
            ear: atlas.part("z.ear"),
            lock: atlas.part("z.lock"),
            wrap: atlas.part("z.scarfWrap"),
            faces: std::array::from_fn(|i| atlas.part(&format!("z.{}", Face::ALL[i].1))),
        }
    }

    fn draw(&self, s: &Springs, atlas: &Atlas, q: &Pose, j: &Joints, k: f32, list: &mut DrawList) {
        let mut b = Brush::new(list, atlas);
        let mut line = [[0.0; 2]; 24];
        let tail = |b: &mut Brush<'_>| {
            let width = q.get(P::Tw);
            b.ribbon(self.tail, &s.tail_line(q, j, k), [6.0, TAIL_LENGTH], |_| width);
        };
        let leg = |b: &mut Brush<'_>, [hip, knee, ankle]: [Vec2; 3], angle| {
            b.ribbon(self.leg, &bent(hip, knee, ankle, 0.62), [0.0, 342.0], |_| 1.0);
            b.sprite(self.foot, ankle, angle, 1.0);
        };
        let arm = |b: &mut Brush<'_>, [shoulder, elbow, wrist]: [Vec2; 3], tilt: f32, hand: Hand| {
            b.ribbon(self.arm, &bent(shoulder, elbow, wrist, 0.46), [0.0, 250.0], |_| 1.0);
            let part = if hand == Hand::Fist { self.fist } else { self.claw };
            b.sprite(part, wrist, angle_between(mix(elbow, wrist, 0.6), wrist) + tilt, 1.08);
        };
        let in_front = q.get(P::Tf) > 0.5;
        if !in_front {
            tail(&mut b);
        }
        b.list.far = 0.85;
        arm(&mut b, j.far_arm, q.get(P::FH), q.far_hand);
        leg(&mut b, j.far_leg, j.far_foot_angle);
        b.list.far = 0.0;
        let scarf_width = |t: f32| 1.0 - 0.25 * wave(t * 3.0);
        s.scarf.1.build(&mut line, [j.scarf[0] + 5.0, j.scarf[1] + 7.0], k, 1.0, s.floor);
        b.ribbon(self.scarf, &line[..10], [0.0, 392.0], scarf_width);
        s.scarf.0.build(&mut line, j.scarf, k, 1.0, s.floor);
        b.ribbon(self.scarf, &line[..11], [0.0, 392.0], scarf_width);
        b.list.far = 0.6;
        s.flaps[1].build(&mut line, [j.flap[0] + 14.0, j.flap[1]], k, 1.0, s.floor);
        b.ribbon(self.flap, &line[..5], [0.0, 148.0], |_| 1.0);
        b.list.far = 0.0;
        let n = through(&mut line, &[j.hip, j.waist, j.chest, j.neck], 6);
        b.ribbon(self.torso, &line[..n], [0.0, 335.0], |_| 1.0);
        leg(&mut b, j.near_leg, j.near_foot_angle);
        s.flaps[0].build(&mut line, [j.flap[0] - 6.0, j.flap[1] + 4.0], k, 1.0, s.floor);
        b.ribbon(self.flap, &line[..5], [0.0, 148.0], |_| 1.0);
        b.sprite(self.gourd, j.gourd, lerp(s.gourd.before[1], s.gourd.angle[1], k) - 90.0, 0.8);
        if in_front {
            tail(&mut b);
        }
        let head = Frame::new(j.head, j.head_angle);
        let sway = near_zero(lerp(s.ears.before[1], s.ears.angle[1], k) - (j.head_angle - 112.0));
        b.list.far = 0.5;
        b.sprite(self.ear, head.at(-6.0, -74.0), j.head_angle - 98.0 + sway, 0.84);
        b.list.far = 0.0;
        for lock in s.locks.iter().rev() {
            lock.build(&mut line, head.at(-66.0, -44.0), k, 1.0, s.floor);
            b.ribbon(self.lock, &line[..6], [0.0, 186.0], |_| 1.0);
        }
        b.sprite(self.wrap, Frame::new(j.neck, j.neck_angle).at(-26.0, 0.0), j.neck_angle, 1.02);
        b.sprite(self.faces[q.face as usize], j.head, j.head_angle, 1.18);
        b.sprite(self.ear, head.at(-44.0, -62.0), j.head_angle - 126.0 + sway * 1.3, 0.98);
        arm(&mut b, j.near_arm, q.get(P::NH), q.near_hand);
    }
}
