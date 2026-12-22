//! Ghanta: heavy joints, a bell on a real rope, and a raincape whose straws each swing on their own.

use std::f32::consts::{PI, TAU};

use draw::{Atlas, DrawList, PartId};

use crate::brush::Brush;
use crate::chain::{Chain, Clock, Spring};
use crate::math::{
    Frame, Vec2, add, angle_between, direction, distance, hypot, laid, lerp, limb, limb_to, mix, near_zero, polar,
    sin_cos, through, turned, wave,
};
use crate::pose::{Face, Hand, P, Pose};
use crate::skeleton::{Air, Look, Loose};

pub(crate) const PARTS: &[&str] = &[
    "g.torso",
    "g.upperArm",
    "g.forearm",
    "g.thigh",
    "g.shin",
    "g.hoof",
    "g.fist",
    "g.open",
    "g.head",
    "g.headGrit",
    "g.headRoar",
    "g.headHurt",
    "g.headBlink",
    "g.straw00",
    "g.straw01",
    "g.straw10",
    "g.straw11",
    "g.straw20",
    "g.straw21",
    "g.straw30",
    "g.straw31",
    "g.rope",
    "g.collar",
    "g.sash",
    "g.cord",
    "g.skirt",
    "g.tail",
    "g.charm",
    "g.tally",
    "g.strand",
    "g.bead",
    "g.bell",
];

const ARM: f32 = 215.0;
const THIGH: f32 = 185.0;
const SHIN: f32 = 175.0;
/// Crown to lip of the bell, half its mouth, and where its rim is widest.
const BELL: [f32; 3] = [288.0, 142.0, 270.0];
const SOLE: f32 = 14.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Joints {
    body: Frame,
    body_angle: f32,
    turn: f32,
    near_arm: [Vec2; 3],
    far_arm: [Vec2; 3],
    fist: Vec2,
    near_hand_angle: f32,
    far_hand_angle: f32,
    near_leg: [Vec2; 3],
    far_leg: [Vec2; 3],
    near_foot_angle: f32,
    far_foot_angle: f32,
    head: Vec2,
    head_angle: f32,
    tail: Vec2,
    bell_angle: f32,
}

/// Crown of the bell, hanging from the fist or planted at a point.
fn bell_at(q: &Pose, j: &Joints, angle: f32, floor: f32) -> Vec2 {
    let hanging = polar(j.fist, angle, q.get(P::Rl));
    let mut at = mix(hanging, [q.get(P::Bx), q.get(P::By)], q.get(P::Bp));
    let (s, c) = sin_cos(angle);
    let low = (at[1] + s * BELL[0]).max(at[1] + s * BELL[2] + c.abs() * BELL[1]);
    if low > floor + SOLE {
        at[1] -= low - floor - SOLE;
    }
    at
}

fn named(q: &Pose, j: &Joints, bell_angle: f32, floor: f32, name: &str) -> Option<Vec2> {
    let bell = |depth: f32| polar(bell_at(q, j, bell_angle, floor), bell_angle, depth);
    let head = Frame::new(j.head, j.head_angle);
    Some(match name {
        "bell" => bell(150.0),
        "bellLip" => bell(262.0),
        "bellCrown" => bell(0.0),
        "near" | "tail" => j.fist,
        "far" => j.far_arm[2],
        "elbow" => j.near_arm[1],
        "farElbow" => j.far_arm[1],
        "foot" => j.near_leg[2],
        "farFoot" => j.far_leg[2],
        "knee" => j.near_leg[1],
        "farKnee" => j.far_leg[1],
        "hip" => j.body.at(0.0, 0.0),
        "body" => j.body.at(150.0, 0.0),
        "chest" => j.body.at(262.0, 40.0),
        "belly" => j.body.at(120.0, 150.0),
        "head" => j.head,
        "brow" => head.at(110.0, 10.0),
        "horn" => head.at(30.0, -400.0),
        "hornN" => head.at(-352.0, -262.0),
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Body;

impl crate::skeleton::Body for Body {
    type Joints = Joints;

    fn delay(p: P) -> f32 {
        match p {
            P::NH | P::FH => 0.6,
            P::Cape => 1.0,
            P::Nx | P::Ny => 1.2,
            P::HeadAng => 1.8,
            _ => 0.0,
        }
    }

    fn has_face(face: Face) -> bool {
        matches!(face, Face::Calm | Face::Blink | Face::Hurt | Face::Grit | Face::Roar)
    }

    fn joints(q: &Pose) -> Joints {
        let turn = q.get(P::Rot);
        let pelvis = [q.get(P::Px), q.get(P::Py)];
        let body_angle = q.get(P::Body) + turn;
        let body = Frame::new(pelvis, body_angle);

        let shoulder = body.at(262.0, 26.0);
        let (elbow, hand) = limb(shoulder, q.get(P::NA) + turn, q.get(P::NR), ARM, ARM, q.get(P::NB));
        let near_arm = [shoulder, elbow, hand];
        let forearm = angle_between(mix(elbow, hand, 0.5), hand);
        let near_hand_angle = forearm + q.get(P::NH);
        let fist = polar(polar(hand, forearm, 14.0), near_hand_angle, 52.0);

        // The far hand can join the near fist on the rope.
        let shoulder = body.at(276.0, 128.0);
        let (angle, reach) = (q.get(P::FA) + turn, q.get(P::FR));
        let joined = q.get(P::Fg);
        let (elbow, hand) = if joined > 0.0 {
            // The design turns the arm toward the fist by the shortest way, which flips it when they are opposite.
            let grip = polar(hand, forearm + 180.0, 8.0);
            let free = polar(shoulder, angle, 2.0 * ARM * reach);
            limb_to(shoulder, mix(free, grip, joined), ARM, ARM, q.get(P::FB))
        } else {
            limb(shoulder, angle, reach, ARM, ARM, q.get(P::FB))
        };
        let far_arm = [shoulder, elbow, hand];

        let leg = |from: Vec2, x, y, b| {
            let foot = turned(pelvis, [q.get(x), q.get(y)], turn);
            let (knee, ankle) = limb_to(from, foot, THIGH, SHIN, q.get(b));
            [from, knee, ankle]
        };
        Joints {
            body,
            body_angle,
            turn,
            near_arm,
            far_arm,
            fist,
            near_hand_angle,
            far_hand_angle: angle_between(mix(elbow, hand, 0.5), hand) + q.get(P::FH),
            near_leg: leg(body.at(0.0, -46.0), P::Lx, P::Ly, P::Lb),
            far_leg: leg(body.at(6.0, 82.0), P::Rx, P::Ry, P::Rb),
            near_foot_angle: q.get(P::La) + turn,
            far_foot_angle: q.get(P::Ra) + turn,
            head: add(body.at(340.0, 40.0), turned([0.0, 0.0], [q.get(P::Nx), q.get(P::Ny)], turn)),
            head_angle: q.get(P::HeadAng) + turn,
            tail: body.at(-40.0, -130.0),
            bell_angle: q.get(P::BA) + turn,
        }
    }

    fn lowest(j: &Joints, mut visit: impl FnMut(Vec2, f32)) {
        let head = Frame::new(j.head, j.head_angle);
        visit(j.body.at(120.0, -90.0), 90.0);
        visit(head.at(-20.0, 0.0), 110.0);
        visit(head.at(30.0, -400.0), 14.0);
        visit(head.at(-352.0, -262.0), 14.0);
        visit(j.near_leg[2], 40.0);
        visit(j.far_leg[2], 40.0);
        visit(j.fist, 60.0);
        visit(j.far_arm[2], 60.0);
        visit(j.near_leg[1], 60.0);
    }

    fn hurtboxes(_: &Pose, j: &Joints, mut visit: impl FnMut(Vec2, Vec2, f32)) {
        let head = Frame::new(j.head, j.head_angle);
        visit(head.at(-10.0, 0.0), head.at(100.0, 20.0), 105.0);
        visit(j.body.at(40.0, 8.0), j.body.at(250.0, 4.0), 168.0);
        for [hip, knee, ankle] in [j.near_leg, j.far_leg] {
            visit(hip, knee, 84.0);
            visit(knee, ankle, 56.0);
        }
        for [shoulder, elbow, hand] in [j.near_arm, j.far_arm] {
            visit(shoulder, elbow, 66.0);
            visit(elbow, hand, 58.0);
        }
    }

    fn point(q: &Pose, j: &Joints, name: &str) -> Option<Vec2> {
        named(q, j, j.bell_angle, f32::MAX, name)
    }
}

// ---------------------------------------------------------------- springs

/// One straw of the raincape: where it is sewn, how it hangs, and the swing of its two halves.
#[derive(Clone, Copy, Debug, Default)]
struct Straw {
    root: Vec2,
    rest: f32,
    swing: f32,
    length: f32,
    width: f32,
    /// Which of the eight painted straws.
    look: usize,
    pace: f32,
    phase: f32,
    upper: [f32; 3],
    lower: [f32; 3],
}

const STRAWS: usize = 124;
/// Straws under the near arm. The others lie over it.
const STRAWS_UNDER: usize = 66;

/// The generator of the design, so the cape is sewn the same way.
fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_add(0x6D2B_79F5);
    let mut t = (*seed ^ (*seed >> 15)).wrapping_mul(1 | *seed);
    t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
    (f64::from(t ^ (t >> 14)) / 4_294_967_296.0) as f32
}

fn sew() -> [Straw; STRAWS] {
    let mut straws = [Straw::default(); STRAWS];
    let mut seed = 31;
    let mut next = 0;
    // How many, how far up the back, how long and how wide, and the angle and height from the first to the last.
    let mut row = |count: usize, up: f32, length: f32, width: f32, hang: [f32; 2], across: [f32; 2], look: usize| {
        for i in 0..count {
            let t = (i as f32 + random(&mut seed) * 0.9) / count as f32;
            // The first straws are sewn lower, where the hump rounds off.
            let drop = (1.0 - t * 6.0).max(0.0);
            straws[next] = Straw {
                root: [up + 26.0 * wave(t * PI) - 70.0 * drop * drop, lerp(across[0], across[1], t)],
                rest: lerp(hang[0], hang[1], t) + (random(&mut seed) - 0.5) * 12.0,
                swing: 1.0 - t * 0.4,
                length: length * (0.78 + random(&mut seed) * 0.4) * (1.0 - 0.25 * t),
                width: width * (0.85 + random(&mut seed) * 0.3),
                look: look * 2 + next % 2,
                pace: 3.2 + random(&mut seed) * 1.6,
                phase: random(&mut seed) * 6.0,
                ..Straw::default()
            };
            next += 1;
        }
    };
    row(36, 296.0, 340.0, 1.05, [8.0, -40.0], [-204.0, 118.0], 0);
    row(30, 330.0, 250.0, 1.0, [14.0, -46.0], [-204.0, 118.0], 1);
    row(32, 338.0, 190.0, 0.95, [20.0, -40.0], [-202.0, 122.0], 2);
    row(26, 366.0, 115.0, 0.85, [26.0, -54.0], [-196.0, 110.0], 3);
    straws
}

/// Direction, speed, direction one substep earlier.
fn swing(s: &mut [f32; 3], goal: f32, pace: f32, damping: f32, h: f32) {
    s[2] = s[0];
    s[1] += (pace * pace * (goal - s[0]) - damping * pace * s[1]) * h;
    s[0] += s[1] * h;
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Springs {
    straws: [Straw; STRAWS],
    tail: Chain<9>,
    beard: [Chain<3>; 6],
    charms: [Chain<4>; 2],
    knot: [Chain<4>; 2],
    bell: [f32; 3],
    hem: [f32; 3],
    /// How hard the bell still hums.
    ringing: f32,
    hum: Clock,
    sway: Clock,
    cape: Clock,
    flutter: Clock,
    wind: Vec2,
    head: Vec2,
    floor: f32,
}

impl Default for Springs {
    fn default() -> Springs {
        Springs {
            straws: sew(),
            tail: Chain::new(330.0),
            beard: [Chain::new(110.0); 6],
            charms: [Chain::new(152.0); 2],
            knot: [Chain::new(120.0), Chain::new(90.0)],
            bell: [90.0, 0.0, 90.0],
            hem: [0.0; 3],
            ringing: 0.0,
            hum: Clock::default(),
            sway: Clock::default(),
            cape: Clock::default(),
            flutter: Clock::default(),
            wind: [0.0; 2],
            head: [0.0; 2],
            floor: f32::MAX,
        }
    }
}

struct Cloth {
    rest: f32,
    stiffness: f32,
    drag: f32,
    weight: f32,
    spring: Spring,
    flutter: f32,
    phase: f32,
}

/// Direction of something that rests at an angle, pulled by the wind and by its weight, close to `now`.
fn blown(wind: Vec2, rest: f32, stiffness: f32, drag: f32, weight: f32, now: f32) -> f32 {
    let (s, c) = sin_cos(rest);
    now + near_zero(direction(c * stiffness - wind[0] * drag, s * stiffness + weight - wind[1] * drag) - now)
}

impl Springs {
    fn hang<const N: usize>(chain: &mut Chain<N>, air: &Air, wind: Vec2, flutter: Clock, cloth: Cloth) {
        let rush = rush(wind);
        if air.first {
            chain.snap(|_| cloth.rest);
        }
        chain.step(air.h, cloth.spring, |t, i, now| {
            let hang =
                blown(wind, cloth.rest, cloth.stiffness * (1.0 - t * 0.5), cloth.drag, cloth.weight * (0.4 + t), now);
            hang + flutter.wave(cloth.phase - i as f32 * 0.9) * cloth.flutter * (0.3 + rush)
        });
        chain.relax(40.0);
    }

    fn bell(&self, q: &Pose, j: &Joints, blend: f32) -> (Vec2, f32) {
        let angle = lerp(lerp(self.bell[2], self.bell[0], blend), j.bell_angle, q.get(P::Bp));
        (bell_at(q, j, angle, self.floor), angle)
    }
}

fn rush(wind: Vec2) -> f32 {
    (hypot(wind[0], wind[1]) / 2400.0).min(1.0)
}

impl Loose<Body> for Springs {
    fn step(&mut self, q: &Pose, j: &Joints, air: &Air) {
        let h = air.h;
        if air.first {
            self.head = j.head;
            self.wind = [0.0; 2];
        }
        let speed: Vec2 = std::array::from_fn(|i| air.velocity[i] + (j.head[i] - self.head[i]) / h);
        self.head = j.head;
        if speed[0].abs() + speed[1].abs() < 90_000.0 {
            self.wind = mix(self.wind, speed, 1.0 - libm::expf(-h * 30.0));
        }
        let wind = self.wind;
        let rush = rush(wind);
        self.floor = air.floor - SOLE;
        self.ringing *= libm::expf(-h * 2.4);
        self.hum.advance(h * 54.0);
        self.sway.advance(h * 1.9);
        self.cape.advance(h * (2.1 + rush * 12.0));
        self.flutter.advance(h * (3.5 + rush * 12.0));
        let (sway, flutter) = (self.sway, self.flutter);

        let lift = q.get(P::Cape);
        for s in &mut self.straws {
            let breeze = self.cape.wave(s.phase) * (1.6 + rush * 7.0);
            let rest = j.body_angle + 180.0 + s.rest + lift * s.swing + breeze;
            if air.first {
                s.upper = [rest, 0.0, rest];
                s.lower = [rest, 0.0, rest];
            }
            let pace = TAU * s.pace;
            let goal = blown(wind, rest, 1.0, 0.00034, 0.16, s.upper[0]);
            swing(&mut s.upper, goal, pace, 0.84, h);
            let upper = s.upper[0];
            let goal = upper + near_zero(blown(wind, upper + 5.0, 1.0, 0.0004, 0.34, s.lower[0]) - upper);
            swing(&mut s.lower, goal, pace * 0.74, 0.72, h);
            s.lower[0] = s.lower[0].clamp(upper - 70.0, upper + 70.0);
        }

        let rest = q.get(P::Tail) + j.turn;
        if air.first {
            self.tail.snap(|_| q.get(P::Tail));
        }
        self.tail.step(h, Spring { root: 3.4, tip: 2.1, damping: 0.42 }, |t, _, now| {
            let curl = if t < 0.3 { 40.0 * (1.0 - t / 0.3) } else { -14.0 * t };
            blown(wind, rest + curl + sway.wave(-t * 3.0) * 8.0 * t, 1.0, 0.0004, 0.1, now)
        });
        self.tail.relax(40.0);

        let spring = |root, tip, damping| Spring { root, tip, damping };
        for (i, strand) in self.beard.iter_mut().enumerate() {
            let phase = i as f32;
            let rest = j.head_angle + 84.0 + phase * 4.0;
            let spring = spring(5.0, 3.4, 0.32);
            let cloth = Cloth { rest, stiffness: 0.5, drag: 0.0005, weight: 0.8, spring, flutter: 6.0, phase };
            Self::hang(strand, air, wind, flutter, cloth);
        }
        for (i, charm) in self.charms.iter_mut().enumerate() {
            let i = i as f32;
            let (rest, phase, spring) = (92.0 + i * 6.0, i * 2.0, spring(3.6, 2.5, 0.26));
            let cloth = Cloth { rest, stiffness: 0.2, drag: 0.0006, weight: 1.0, spring, flutter: 12.0, phase };
            Self::hang(charm, air, wind, flutter, cloth);
        }
        for (i, end) in self.knot.iter_mut().enumerate() {
            let phase = i as f32;
            let (rest, spring) = (90.0 + phase * 10.0, spring(3.6, 2.8, 0.3));
            let cloth = Cloth { rest, stiffness: 0.3, drag: 0.0005, weight: 1.0, spring, flutter: 5.0, phase };
            Self::hang(end, air, wind, flutter, cloth);
        }

        let b = &mut self.bell;
        if air.first {
            *b = [j.bell_angle, 0.0, j.bell_angle];
        } else if air.fresh {
            let turns = ((j.bell_angle - b[0]) / 360.0).round() * 360.0;
            b[0] += turns;
            b[2] += turns;
        }
        // A bell thrown on a long rope is pulled straight; on a short one it swings.
        let pace = TAU * if q.get(P::Rl) > 200.0 { 16.0 } else { 11.0 };
        swing(b, j.bell_angle, pace, 1.15, h);
        if q.get(P::Bp) > 0.95 {
            b[0] = j.bell_angle;
            b[1] = 0.0;
        }
        swing(&mut self.hem, (-wind[0] * 0.05).clamp(-110.0, 110.0), TAU * 2.7, 0.5, h);
    }

    fn point(&self, q: &Pose, j: &Joints, name: &str, blend: f32) -> Option<Vec2> {
        named(q, j, self.bell(q, j, blend).1, self.floor, name)
    }

    fn ring(&mut self, strength: f32) {
        self.ringing = strength;
    }
}

// ---------------------------------------------------------------- drawing

#[derive(Clone, Copy, Debug)]
pub(crate) struct Parts {
    torso: Option<PartId>,
    upper_arm: Option<PartId>,
    forearm: Option<PartId>,
    thigh: Option<PartId>,
    shin: Option<PartId>,
    hoof: Option<PartId>,
    fist: Option<PartId>,
    open: Option<PartId>,
    straws: [Option<PartId>; 8],
    rope: Option<PartId>,
    collar: Option<PartId>,
    sash: Option<PartId>,
    cord: Option<PartId>,
    skirt: Option<PartId>,
    tail: Option<PartId>,
    /// A paper strip and a wooden tally.
    charms: [Option<PartId>; 2],
    strand: Option<PartId>,
    bead: Option<PartId>,
    bell: Option<PartId>,
    faces: [Option<PartId>; Face::ALL.len()],
}

impl Parts {
    /// A length of rope through points. The part is long enough for the longest throw.
    fn lash(&self, b: &mut Brush<'_>, points: &[Vec2], width: f32) {
        let mut line = [[0.0; 2]; 32];
        let n = through(&mut line, points, 6);
        let length: f32 = line[..n].windows(2).map(|w| distance(w[0], w[1])).sum();
        b.rope(self.rope, &line[..n], [4.0, 4.0 + (length / width).min(890.0)], width);
    }

    /// A rigid piece of a limb, from its upper joint to the lower one. It stretches with a smear.
    fn bone(b: &mut Brush<'_>, part: Option<PartId>, from: Vec2, to: Vec2, length: f32) {
        b.stretched(part, from, angle_between(from, to), [distance(from, to) / length, 1.0]);
    }

    fn arm(&self, b: &mut Brush<'_>, [shoulder, elbow, wrist]: [Vec2; 3]) {
        Self::bone(b, self.upper_arm, shoulder, elbow, ARM);
        Self::bone(b, self.forearm, elbow, wrist, ARM);
    }

    fn hand(&self, b: &mut Brush<'_>, [_, elbow, wrist]: [Vec2; 3], angle: f32, hand: Hand) {
        let part = if hand == Hand::Open { self.open } else { self.fist };
        b.sprite(part, polar(wrist, angle_between(elbow, wrist), 14.0), angle, 1.0);
    }

    fn leg(&self, b: &mut Brush<'_>, [hip, knee, ankle]: [Vec2; 3], angle: f32) {
        Self::bone(b, self.thigh, hip, knee, THIGH);
        Self::bone(b, self.shin, knee, ankle, SHIN);
        b.sprite(self.hoof, ankle, angle, 1.0);
    }

    fn bell(&self, b: &mut Brush<'_>, s: &Springs, q: &Pose, j: &Joints, k: f32) {
        let (at, angle) = s.bell(q, j, k);
        let hum = if s.ringing > 0.01 { s.hum.wave(0.0) * 0.035 * s.ringing } else { 0.0 };
        if q.get(P::Bo) == 0.0 || q.get(P::Bp) < 0.5 {
            let gap = distance(j.fist, at);
            let slack = (150.0 - gap).max(0.0) * 0.35 + ((q.get(P::Rl) - gap).max(0.0) * 0.5).min(60.0);
            let crown = polar(at, angle + 180.0, 14.0);
            self.lash(b, &[j.fist, add(mix(j.fist, crown, 0.5), [0.0, slack]), crown], 0.95);
        }
        if q.get(P::Bo) == 0.0 {
            // The near hand closes over the rope.
            self.hand(b, j.near_arm, j.near_hand_angle, q.near_hand);
        }
        b.stretched(self.bell, at, angle, [1.0 + hum * 0.4, 1.0 - hum]);
    }

    fn straws(&self, b: &mut Brush<'_>, straws: &[Straw], j: &Joints, k: f32, floor: f32) {
        for s in straws {
            let root = j.body.at(s.root[0], s.root[1]);
            let upper = lerp(s.upper[2], s.upper[0], k);
            let lower = lerp(s.lower[2], s.lower[0], k);
            let middle = laid(root, polar(root, upper, s.length * 0.45), floor);
            let end =
                laid(middle, polar(middle, (upper + lower) / 2.0 + (lower - upper) * 0.7, s.length * 0.55), floor);
            let line: [Vec2; 5] = std::array::from_fn(|i| {
                let t = i as f32 / 4.0;
                mix(mix(root, middle, t), mix(middle, end, t), t)
            });
            b.ribbon(self.straws[s.look], &line, [0.0, 300.0], |_| s.width);
        }
    }

    /// Belt to hem. The hem follows the knees and swings late.
    fn skirt(&self, b: &mut Brush<'_>, s: &Springs, j: &Joints, k: f32) {
        let (near, far) = (j.near_leg[1], j.far_leg[1]);
        let (back, front) = if near[0] < far[0] { (near, far) } else { (far, near) };
        let sweep = lerp(s.hem[2], s.hem[0], k);
        let hem = [[back[0] - 104.0 + sweep, back[1] + 38.0], [front[0] + 74.0 + sweep * 0.7, front[1] + 30.0]];
        let belt = [j.body.at(54.0, -186.0), j.body.at(68.0, 216.0)];
        let low = hem[0][1].max(hem[1][1]) + 10.0;
        let (_, lean) = sin_cos(j.body_angle);
        b.patch(self.skirt, [8, 5], [-14.0, -10.0, 414.0, 262.0], |u, v| {
            let x = ((u * 428.0 - 14.0) / 400.0).clamp(-0.03, 1.03);
            let y = (v * 272.0 - 10.0) / 250.0;
            let middle = 4.0 * x * (1.0 - x);
            let (mut top, mut bottom) = (mix(belt[0], belt[1], x), mix(hem[0], hem[1], x));
            bottom[1] = lerp(bottom[1], low, middle * 0.7);
            top[0] -= lean * middle * 14.0;
            let bow = wave(y.clamp(0.0, 1.0) * PI);
            let out = (x - 0.5) * 34.0 * bow;
            [lerp(top[0], bottom[0], y) + out - sweep * 0.22 * bow, lerp(top[1], bottom[1], y)]
        });
        let sash = [[74.0, -184.0], [46.0, -60.0], [50.0, 80.0], [76.0, 206.0]];
        let mut line = [[0.0; 2]; 24];
        let n = through(&mut line, &sash.map(|[x, y]| j.body.at(x, y)), 6);
        b.ribbon(self.sash, &line[..n], [0.0, 430.0], |_| 1.0);
        let knot = j.body.at(54.0, 110.0);
        let mut line = [[0.0; 2]; 5];
        for (i, (end, length)) in s.knot.iter().zip([150.0, 128.0]).enumerate() {
            end.build(&mut line, [knot[0] + i as f32 * 9.0, knot[1]], k, 1.0, s.floor);
            b.ribbon(self.cord, &line, [0.0, length], |_| 1.0);
        }
        b.sprite(self.bead, knot, 0.0, 1.15);
    }
}

impl Look<Body, Springs> for Parts {
    fn new(atlas: &Atlas) -> Parts {
        Parts {
            torso: atlas.part("g.torso"),
            upper_arm: atlas.part("g.upperArm"),
            forearm: atlas.part("g.forearm"),
            thigh: atlas.part("g.thigh"),
            shin: atlas.part("g.shin"),
            hoof: atlas.part("g.hoof"),
            fist: atlas.part("g.fist"),
            open: atlas.part("g.open"),
            straws: std::array::from_fn(|i| atlas.part(&format!("g.straw{}{}", i / 2, i % 2))),
            rope: atlas.part("g.rope"),
            collar: atlas.part("g.collar"),
            sash: atlas.part("g.sash"),
            cord: atlas.part("g.cord"),
            skirt: atlas.part("g.skirt"),
            tail: atlas.part("g.tail"),
            charms: [atlas.part("g.charm"), atlas.part("g.tally")],
            strand: atlas.part("g.strand"),
            bead: atlas.part("g.bead"),
            bell: atlas.part("g.bell"),
            faces: std::array::from_fn(|i| atlas.part(&format!("g.{}", Face::ALL[i].1))),
        }
    }

    fn draw(&self, s: &Springs, atlas: &Atlas, q: &Pose, j: &Joints, k: f32, list: &mut DrawList) {
        let mut b = Brush::new(list, atlas);
        let mut line = [[0.0; 2]; 32];
        s.tail.build(&mut line, j.tail, k, 1.0, s.floor);
        b.ribbon(self.tail, &line[..10], [0.0, 326.0], |_| 1.0);
        let bell_behind = q.get(P::Bo) != 0.0;
        if bell_behind {
            self.bell(&mut b, s, q, j, k);
        }
        b.list.far = 0.8;
        self.arm(&mut b, j.far_arm);
        self.hand(&mut b, j.far_arm, j.far_hand_angle, q.far_hand);
        self.leg(&mut b, j.far_leg, j.far_foot_angle);
        b.list.far = 0.0;
        let n = through(&mut line, &[j.body.at(-60.0, 0.0), j.body.at(120.0, -6.0), j.body.at(400.0, 0.0)], 5);
        b.ribbon(self.torso, &line[..n], [-60.0, 400.0], |_| 1.0);
        self.leg(&mut b, j.near_leg, j.near_foot_angle);
        self.skirt(&mut b, s, j, k);
        self.straws(&mut b, &s.straws[..STRAWS_UNDER], j, k, s.floor);
        self.arm(&mut b, j.near_arm);
        if bell_behind {
            self.hand(&mut b, j.near_arm, j.near_hand_angle, q.near_hand);
        }
        self.straws(&mut b, &s.straws[STRAWS_UNDER..], j, k, s.floor);

        let neck = [[330.0, -192.0], [374.0, -150.0], [388.0, -68.0], [376.0, 16.0], [344.0, 104.0], [300.0, 160.0]];
        let n = through(&mut line, &neck.map(|[x, y]| j.body.at(x, y)), 5);
        b.ribbon(self.collar, &line[..n], [0.0, 400.0], |_| 1.0);
        let (_, lean) = sin_cos(j.body_angle);
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let p = mix(j.body.at(366.0, 62.0), j.body.at(262.0, 196.0), t);
            let hang = wave(t * PI);
            let at = [p[0] + lean * 8.0 + hang * 23.0, p[1] + hang * 46.0];
            b.sprite(self.bead, at, 0.0, 0.85 + 0.25 * hang);
        }
        let head = Frame::new(j.head, j.head_angle);
        for (i, strand) in s.beard.iter().enumerate() {
            let i = i as f32;
            strand.build(&mut line, head.at(44.0 + i * 19.0, 40.0 - i * 1.5), k, 1.0, s.floor);
            b.ribbon(self.strand, &line[..4], [0.0, 110.0], |_| 1.1);
        }
        b.sprite(self.faces[q.face as usize], j.head, j.head_angle, 1.0);
        let horn = Frame::scaled(head.at(-32.4, -58.3), j.head_angle - 24.0, 1.08);
        for (i, (charm, part)) in s.charms.iter().zip(self.charms).enumerate() {
            let i = i as f32;
            charm.build(&mut line, horn.at(-154.0 - i * 26.0, -42.0 - i * 32.0), k, 1.0, s.floor);
            b.ribbon(part, &line[..5], [0.0, 155.0], |_| 0.95);
        }
        if !bell_behind {
            self.bell(&mut b, s, q, j, k);
        }
    }
}
