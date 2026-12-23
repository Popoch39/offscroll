//! Brame: deer legs in four segments, hands that follow a greatsword in three pieces, and a mantle of real cloth.

use std::f32::consts::{PI, TAU};

use draw::{Atlas, DrawList, PartId};

use crate::brush::Brush;
use crate::chain::{Chain, Clock, Spring};
use crate::math::{
    Frame, Vec2, angle_between, direction, distance, hypot, lerp, limb_to, mix, near_zero, polar, random, sin_cos,
    smoothstep, through, turned, wave,
};
use crate::pose::{Face, Hand, P, Pose};
use crate::skeleton::{Air, Look, Loose};

pub(crate) const PARTS: &[&str] = &[
    "b.torso",
    "b.neck",
    "b.tuft0",
    "b.tuft1",
    "b.tuft2",
    "b.tuft3",
    "b.link",
    "b.linkGold",
    "b.head",
    "b.headHard",
    "b.headPain",
    "b.headShut",
    "b.jaw",
    "b.ear",
    "b.antler",
    "b.antlerBroken",
    "b.upperArm",
    "b.forearm",
    "b.elbow",
    "b.fist",
    "b.open",
    "b.plate0",
    "b.plate1",
    "b.plate2",
    "b.plate3",
    "b.femur",
    "b.tibia",
    "b.cannon",
    "b.hoof",
    "b.tunic",
    "b.tabard",
    "b.mantle",
    "b.hilt",
    "b.shard0",
    "b.shard1",
    "b.shard2",
    "b.vein",
];

/// His parts are painted larger than he stands.
const SCALE: f32 = 0.8;
const SPINE: [f32; 3] = [62.0, 94.0, 112.0];
const NECK: [f32; 2] = [84.0, 88.0];
const UPPER_ARM: f32 = 141.0;
const FOREARM: f32 = 134.0;
const ARM: f32 = UPPER_ARM + FOREARM;
const FEMUR: f32 = 151.0;
const TIBIA: f32 = 150.0;
const CANNON: f32 = 95.0;
/// From the near hand to the point, and how much further the gold lets the point go.
const BLADE: f32 = 540.0;
const OPENING: f32 = 118.0;
/// The blade was painted shorter than he wields it.
const STRETCH: f32 = BLADE / 446.0;
/// From the near hand to the ground when the sword is planted. The rest of the blade is under it.
const PLANTED: f32 = 448.0;

/// How much lower the near side of a turn around him looks than its far side: the eye is a little above him.
const LEAN: f32 = 0.24;

/// Hip, knee, hock and fetlock, then the pitch of the hoof.
#[derive(Clone, Copy, Debug)]
struct Leg {
    joints: [Vec2; 4],
    hoof_angle: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Joints {
    /// Pelvis, two vertebrae, base of the neck, middle of the neck, base of the skull.
    spine: [Vec2; 6],
    pelvis_angle: f32,
    turn: f32,
    chest_angle: f32,
    neck_angle: [f32; 2],
    head: Vec2,
    head_angle: f32,
    /// Shoulder, elbow, hand.
    near_arm: [Vec2; 3],
    far_arm: [Vec2; 3],
    far_hand_angle: f32,
    near_leg: Leg,
    far_leg: Leg,
    grip: Vec2,
    sword_angle: f32,
    opening: f32,
    /// How much of the length of the blade we see: a swing that would dig into the ground comes towards us instead.
    shown: f32,
}

/// Shoulder blades glide towards what the hands reach for.
fn glide(shoulder: Vec2, hand: Vec2) -> Vec2 {
    let reach = distance(shoulder, hand);
    if reach > 1.0 {
        polar(shoulder, angle_between(shoulder, hand), ((reach - 215.0) * 0.55).clamp(-10.0, 40.0))
    } else {
        shoulder
    }
}

/// Where something that points at `pitch` appears once turned around him, and how much of its length we see.
/// `across` is its share along the picture, `near` its share towards us.
fn around(pitch: f32, across: f32, near: f32) -> (f32, f32) {
    let (s, c) = sin_cos(pitch);
    let seen = [c * across, s + c * near * LEAN];
    (direction(seen[0], seen[1]), hypot(seen[0], seen[1]))
}

/// The blade is on the far side of the body.
fn is_beyond(q: &Pose) -> bool {
    sin_cos(q.get(P::Az) + q.get(P::Aw)).0 < -0.1
}

impl Joints {
    fn chest(&self) -> Frame {
        Frame::new(self.spine[3], self.chest_angle)
    }

    fn skull(&self) -> Frame {
        Frame::scaled(self.head, self.head_angle, SCALE)
    }

    /// A point of the sword, from the near hand along the blade.
    fn sword(&self, along: f32) -> Vec2 {
        polar(self.grip, self.sword_angle, along * self.shown)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Body;

impl crate::skeleton::Body for Body {
    type Joints = Joints;

    fn delay(p: P) -> f32 {
        match p {
            P::A3 => 0.4,
            P::K1 => 1.0,
            P::K2 => 1.6,
            P::Hd => 2.2,
            P::Ear => 1.5,
            P::FH => 0.6,
            _ => 0.0,
        }
    }

    fn has_face(face: Face) -> bool {
        matches!(face, Face::Calm | Face::Hard | Face::Pain | Face::Shut)
    }

    fn joints(q: &Pose) -> Joints {
        let turn = q.get(P::Rot);
        let pelvis = [q.get(P::Px), q.get(P::Py)];
        let [a1, a2, a3, k1, k2, head_angle] = [P::A1, P::A2, P::A3, P::K1, P::K2, P::Hd].map(|p| q.get(p) + turn);
        let mut spine = [pelvis; 6];
        for (i, (angle, length)) in [a1, a2, a3, k1, k2].into_iter().zip(SPINE.into_iter().chain(NECK)).enumerate() {
            spine[i + 1] = polar(spine[i], angle, length);
        }
        let (chest, hips) = (Frame::new(spine[3], a3), Frame::new(pelvis, a1));

        // The near arm carries the hilt. Planted, the ground does, and both arms follow.
        let (mut arm, mut reach, mut pitch, mut seen) = (q.get(P::NA), q.get(P::NR), q.get(P::SA), 1.0);
        let (arm_turn, wrist_turn) = (q.get(P::Az), q.get(P::Aw));
        if arm_turn != 0.0 || wrist_turn != 0.0 {
            // The turn is measured in the picture, whichever way the body faces meanwhile.
            let yaw = q.get(P::Yaw);
            let flat = |turn: f32| {
                let (near, along) = sin_cos(turn);
                (along * yaw / (yaw * yaw).max(0.09), near)
            };
            let (across, near) = flat(arm_turn);
            let share;
            (arm, share) = around(arm, across.clamp(-1.0, 1.0), near);
            reach *= share;
            let (across, near) = flat(arm_turn + wrist_turn);
            (pitch, seen) = around(pitch, across, near);
        }
        let sword_angle = pitch + turn;
        let twist = q.get(P::Tw);
        let near = chest.at(-30.0, -34.0 - twist * 26.0);
        let far = chest.at(-22.0, 30.0 + twist * 30.0);
        let slide = -q.get(P::Gp) * 84.0 * SCALE;
        let carried = polar(near, arm + turn, reach * ARM);
        let planted = polar([q.get(P::Plx), 0.0], q.get(P::SA) + 180.0, PLANTED - slide);
        // The ground can only hold a blade that points at it. Otherwise the hand would follow the hilt underground.
        let hold = smoothstep(0.3, 0.8, sin_cos(q.get(P::SA)).0);
        let stuck = q.get(P::Pl).clamp(0.0, 1.0) * hold;
        let hilt = mix(carried, planted, stuck);
        let near = glide(near, hilt);
        let (elbow, hand) = limb_to(near, hilt, UPPER_ARM, FOREARM, q.get(P::NB));
        let near_arm = [near, elbow, hand];
        let grip = polar(hand, sword_angle, -slide);
        let held = polar(grip, sword_angle, slide + q.get(P::Fo));
        let free = polar(far, q.get(P::FA) + turn, q.get(P::FR) * ARM);
        let joined = q.get(P::Fg);
        let goal = mix(free, held, joined);
        let far = glide(far, goal);
        let (elbow, hand) = limb_to(far, goal, UPPER_ARM, FOREARM, q.get(P::FB));
        let wrist = angle_between(elbow, hand) + q.get(P::FH);

        // The cannon bone folds as the leg closes, and rises when the heel leaves the ground.
        let leg = |hip: Vec2, [x, y, pitch, bend]: [P; 4]| {
            let pitch = q.get(pitch);
            let hoof_angle = pitch + turn;
            let sole = turned(pelvis, [q.get(x), q.get(y)], turn);
            let fetlock = polar(sole, hoof_angle - 90.0, 42.0 * SCALE);
            let closed = (1.0 - distance(hip, fetlock) / (FEMUR + TIBIA + CANNON - 8.0)).clamp(0.0, 1.0);
            let hock = polar(fetlock, -99.0 - 78.0 * closed + pitch * 0.62 + turn, CANNON);
            let (knee, hock) = limb_to(hip, hock, FEMUR, TIBIA, q.get(bend));
            Leg { joints: [hip, knee, hock, fetlock], hoof_angle }
        };
        let near_leg = leg(hips.at(4.0, -12.0), [P::Lx, P::Ly, P::La, P::Lb]);
        let far_leg = leg(hips.at(8.0, 26.0), [P::Rx, P::Ry, P::Ra, P::Rb]);

        let opening = q.get(P::Sp);
        let dip = sin_cos(sword_angle).0 * (BLADE + opening * OPENING) * seen;
        let room = -14.0 - grip[1];
        let shown = if q.get(P::Gd) > 0.5 && dip > room { (room / dip).clamp(0.3, 1.0) } else { 1.0 };
        let shown = shown * seen.max(0.12) * lerp(1.0, PLANTED / BLADE, stuck);
        Joints {
            spine,
            pelvis_angle: a1,
            turn,
            chest_angle: a3,
            neck_angle: [k1, k2],
            head: polar(spine[5], head_angle - 20.0, 22.0),
            head_angle,
            near_arm,
            far_arm: [far, elbow, hand],
            far_hand_angle: wrist + near_zero(sword_angle - wrist) * joined,
            near_leg,
            far_leg,
            grip,
            sword_angle,
            opening,
            shown,
        }
    }

    fn lowest(j: &Joints, mut visit: impl FnMut(Vec2, f32)) {
        let skull = j.skull();
        visit(j.spine[2], 84.0);
        visit(j.spine[0], 74.0);
        visit(skull.at(0.0, 0.0), 60.0);
        visit(skull.at(120.0, 10.0), 30.0);
        visit(skull.at(-40.0, -400.0), 8.0);
        for leg in [&j.near_leg, &j.far_leg] {
            visit(leg.joints[1], 34.0);
            visit(leg.joints[3], 34.0);
        }
        visit(j.near_arm[2], 26.0);
        visit(j.far_arm[2], 26.0);
    }

    /// Neither the antlers nor the mantle: he is hit where his body is.
    fn hurtboxes(_: &Pose, j: &Joints, mut visit: impl FnMut(Vec2, Vec2, f32)) {
        let skull = j.skull();
        visit(skull.at(0.0, 4.0), skull.at(110.0, 12.0), 50.0);
        visit(j.spine[3], j.spine[5], 50.0);
        visit(j.spine[0], j.spine[2], 82.0);
        visit(j.spine[2], j.spine[3], 84.0);
        for Leg { joints: [hip, knee, hock, fetlock], .. } in [j.near_leg, j.far_leg] {
            visit(hip, knee, 50.0);
            visit(knee, hock, 34.0);
            visit(hock, fetlock, 28.0);
        }
        for [shoulder, elbow, hand] in [j.near_arm, j.far_arm] {
            visit(shoulder, elbow, 38.0);
            visit(elbow, hand, 34.0);
        }
    }

    fn point(_: &Pose, j: &Joints, name: &str) -> Option<Vec2> {
        let skull = j.skull();
        Some(match name {
            "tip" | "tail" => j.sword(BLADE + j.opening * OPENING),
            "blade" => j.sword(400.0 + j.opening * 0.7 * OPENING),
            "mid" => j.sword(242.0 + j.opening * 0.4 * OPENING),
            "guard" => j.sword(50.0),
            "near" => j.near_arm[2],
            "far" => j.far_arm[2],
            "elbow" => j.near_arm[1],
            "farElbow" => j.far_arm[1],
            "foot" => j.near_leg.joints[3],
            "farFoot" => j.far_leg.joints[3],
            "knee" => j.near_leg.joints[1],
            "farKnee" => j.far_leg.joints[1],
            "hip" => j.spine[0],
            "body" => j.spine[2],
            "chest" => j.spine[3],
            "head" => j.head,
            "mouth" => skull.at(170.0, 26.0),
            "antler" => skull.at(-40.0, -400.0),
            "antlerLow" => skull.at(90.0, -230.0),
            _ => return None,
        })
    }
}

// ---------------------------------------------------------------- springs

const FOLDS: usize = 6;
const ROWS: usize = 13;
const POINTS: usize = FOLDS * ROWS;
const LENGTH: f32 = 570.0;
const ROW: f32 = LENGTH / (ROWS - 1) as f32;
/// Width of the mantle at the collar and at the hem.
const COLLAR: f32 = 84.0;
const HEM: f32 = 270.0;
const GRAVITY: f32 = 7200.0;
/// How far under the soles the hem may drag.
const DRAG: f32 = 5.0;

/// A sheet of cloth hung from its top row. It moves in the fighter's own frame, which slides under it.
#[derive(Clone, Copy, Debug)]
struct Mantle {
    at: [Vec2; POINTS],
    /// The same one substep earlier: for the speed of each point, then for drawing.
    last: [Vec2; POINTS],
    shown: [Vec2; POINTS],
}

/// What moves the mantle during one substep.
struct Weather {
    h: f32,
    /// How far the fighter moved.
    shift: Vec2,
    floor: f32,
    wind: Vec2,
    gust: f32,
    clocks: [Clock; 2],
    /// Hips and knees, with their radius: they push the cloth behind him.
    bodies: [(Vec2, f32); 3],
}

fn width(row: usize) -> f32 {
    lerp(COLLAR, HEM, row as f32 / (ROWS - 1) as f32)
}

impl Mantle {
    fn hang(&mut self, pin: impl Fn(f32) -> Vec2, floor: f32) {
        for (i, at) in self.at.iter_mut().enumerate() {
            let (across, row) = ((i % FOLDS) as f32 / (FOLDS - 1) as f32, (i / FOLDS) as f32);
            let top = pin(across);
            *at = [top[0] - row * ROW * 0.22 * (1.0 - across), (top[1] + row * ROW).min(floor)];
        }
        self.last = self.at;
        self.shown = self.at;
    }

    fn step(&mut self, pin: impl Fn(f32) -> Vec2, w: &Weather) {
        let h = w.h;
        // The body moves under the cloth. A cut in the animation carries it along instead of stretching it.
        let top = pin(0.0);
        let gap: Vec2 = std::array::from_fn(|i| top[i] - (self.at[0][i] - w.shift[i]));
        let carry = if hypot(gap[0], gap[1]) > 260.0 { gap } else { [0.0; 2] };
        for p in self.at.iter_mut().chain(&mut self.last) {
            *p = std::array::from_fn(|i| p[i] - w.shift[i] + carry[i]);
        }
        self.shown = self.at;
        let slow = libm::expf(-h * 4.4);
        let fall = libm::expf(-h * 14.0);
        let fastest = 5200.0 * h;
        for i in 0..POINTS {
            let (fold, row) = (i % FOLDS, i / FOLDS);
            let across = fold as f32 / (FOLDS - 1) as f32;
            if row == 0 {
                self.at[i] = pin(across);
                self.last[i] = self.at[i];
                continue;
            }
            let (f, r) = (fold as f32, row as f32);
            let down = r / (ROWS - 1) as f32;
            let mut v: Vec2 = std::array::from_fn(|k| (self.at[i][k] - self.last[i][k]) * slow);
            let speed = hypot(v[0], v[1]);
            if speed > fastest {
                v = v.map(|v| v * fastest / speed);
            }
            let gust = w.clocks[0].wave(f * 0.9 - r * 0.55) * 0.6 + w.clocks[1].wave(f * 1.7 - r * 0.8) * 0.4;
            // Air caught underneath: it is thrown up less than it falls.
            if v[1] < 0.0 {
                v[1] *= fall;
            }
            // A mantle belongs behind him.
            v[0] -= (self.at[i][0] - self.at[fold][0]).max(0.0) * 70.0 * h * h;
            // Each fold has its own fall, so the heavy cloth fans out at rest.
            let flare = GRAVITY * 0.3 * (1.0 - 0.8 * across);
            let push = [
                w.wind[0] * (0.3 + down) - flare + gust * w.gust * down,
                GRAVITY + w.wind[1] * down + gust * w.gust * 0.25 * down,
            ];
            self.last[i] = self.at[i];
            self.at[i] = std::array::from_fn(|k| self.at[i][k] + v[k] + push[k] * h * h);
        }
        // Stiffness is a force, so weight always wins over it and a thrown mantle falls back down.
        for i in 2 * FOLDS..POINTS {
            self.stiffen(i - 2 * FOLDS, i, ROW * 1.9, h);
        }
        for i in FOLDS..POINTS {
            if (i + 1) % FOLDS != 0 {
                self.stiffen(i, i + 1, width(i / FOLDS) / (FOLDS - 1) as f32 * 0.8, h);
            }
        }
        for pass in 0..9 {
            // Ropes, not rods: a fold can close up towards us, otherwise the sheet stands on its collar like a tent.
            for i in FOLDS..POINTS {
                self.tie(i - FOLDS, i, ROW, 1.0, if i < 2 * FOLDS { 1.0 } else { 0.5 });
            }
            for i in FOLDS..POINTS {
                if (i + 1) % FOLDS != 0 {
                    self.tie(i, i + 1, width(i / FOLDS) / (FOLDS - 1) as f32 * 1.25, 0.6, 0.5);
                }
            }
            for i in FOLDS..POINTS {
                if self.at[i][1] > w.floor {
                    self.at[i][1] = w.floor;
                    self.last[i][0] = lerp(self.last[i][0], self.at[i][0], 0.16);
                }
            }
            if pass > 5 {
                self.keep_behind(&w.bodies);
            }
        }
    }

    fn keep_behind(&mut self, bodies: &[(Vec2, f32)]) {
        for &([x, y], radius) in bodies {
            for i in FOLDS..POINTS {
                let weight = 1.0 - (i % FOLDS) as f32 / (FOLDS - 1) as f32;
                let up = self.at[i][1] - y;
                if weight < 0.5 || up.abs() >= radius {
                    continue;
                }
                let edge = x - (radius * radius - up * up).sqrt();
                let at = self.at[i][0];
                if at > edge && at < x + radius {
                    let push = (edge - at).max(-30.0) * 0.3 * weight;
                    self.at[i][0] += push;
                    self.last[i][0] += push * 0.92;
                }
            }
        }
    }

    fn stiffen(&mut self, a: usize, b: usize, rest: f32, h: f32) {
        let d: Vec2 = std::array::from_fn(|i| self.at[b][i] - self.at[a][i]);
        let length = hypot(d[0], d[1]).max(1e-4);
        if length >= rest {
            return;
        }
        let push = 1300.0 * (1.0 - length / rest) * h * h / length;
        self.at[b] = std::array::from_fn(|i| self.at[b][i] + d[i] * push);
        if a >= FOLDS {
            self.at[a] = std::array::from_fn(|i| self.at[a][i] - d[i] * push);
        }
    }

    /// Brings two points back within a length of each other. `share` is what the second one does of it.
    fn tie(&mut self, a: usize, b: usize, length: f32, strength: f32, share: f32) {
        let d: Vec2 = std::array::from_fn(|i| self.at[b][i] - self.at[a][i]);
        let now = hypot(d[0], d[1]);
        if now <= length {
            return;
        }
        let pull = (now - length) / now * strength;
        self.at[b] = std::array::from_fn(|i| self.at[b][i] - d[i] * pull * share);
        self.at[a] = std::array::from_fn(|i| self.at[a][i] + d[i] * pull * (1.0 - share));
    }

    /// Point of the sheet across and down it, smooth from row to row.
    fn point(&self, across: f32, down: f32, blend: f32) -> Vec2 {
        let across = across.clamp(0.0, 1.0) * (FOLDS - 1) as f32;
        let fold = (across as usize).min(FOLDS - 2);
        let down = down.clamp(0.0, 1.0) * (ROWS - 1) as f32;
        let row = (down as usize).min(ROWS - 2);
        let t = down - row as f32;
        let (t2, t3) = (t * t, t * t * t);
        let weights = [
            0.5 * (2.0 * t2 - t - t3),
            0.5 * (2.0 - 5.0 * t2 + 3.0 * t3),
            0.5 * (t + 4.0 * t2 - 3.0 * t3),
            0.5 * (t3 - t2),
        ];
        let rows = [row.saturating_sub(1), row, row + 1, (row + 2).min(ROWS - 1)];
        let column = |fold: usize| {
            let mut sum = [0.0; 2];
            for (row, weight) in rows.into_iter().zip(weights) {
                let i = row * FOLDS + fold;
                let p = mix(self.shown[i], self.at[i], blend);
                sum = [sum[0] + p[0] * weight, sum[1] + p[1] * weight];
            }
            sum
        };
        mix(column(fold), column(fold + 1), across - fold as f32)
    }
}

/// Position, speed, position one substep earlier.
#[derive(Clone, Copy, Debug, Default)]
struct Swing([f32; 3]);

impl Swing {
    fn step(&mut self, goal: f32, pace: f32, damping: f32, h: f32) {
        let s = &mut self.0;
        let w = TAU * pace;
        s[2] = s[0];
        s[1] += (w * w * (goal - s[0]) - 2.0 * damping * w * s[1]) * h;
        s[0] += s[1] * h;
    }

    fn snap(&mut self, to: f32) {
        self.0 = [to, 0.0, to];
    }

    fn at(&self, blend: f32) -> f32 {
        lerp(self.0[2], self.0[0], blend)
    }
}

/// One lock of the ruff: where it grows on the neck, how it lies, and the swing of its two halves.
#[derive(Clone, Copy, Debug, Default)]
struct Tuft {
    along: f32,
    across: f32,
    rest: f32,
    length: f32,
    look: usize,
    pace: f32,
    phase: f32,
    root: Swing,
    tip: Swing,
}

const TUFTS: usize = 47;
/// Tufts of the back of the neck. The others lie over them.
const TUFTS_BEHIND: usize = 11;

/// The ruff grows as in the design.
fn grow() -> [Tuft; TUFTS] {
    let mut tufts = [Tuft::default(); TUFTS];
    let mut seed = 19;
    let mut next = 0;
    let mut row = |count: usize, along: [f32; 2], across: [f32; 2], rest: f32, length: f32, white: usize| {
        let behind = next == 0;
        for i in 0..count {
            let f = (i as f32 + random(&mut seed) * 0.5) / count as f32;
            let along = lerp(along[0], along[1], if behind { f } else { random(&mut seed) });
            let fan = if behind { 14.0 * f } else { (f - 0.5) * 44.0 };
            tufts[next] = Tuft {
                along,
                across: lerp(across[0], across[1], f),
                rest: rest - fan + (random(&mut seed) - 0.5) * 12.0,
                length: length * (0.85 + random(&mut seed) * 0.3),
                look: white * 2 + i % 2,
                pace: 3.6 + random(&mut seed) * 1.8,
                phase: random(&mut seed) * 6.0,
                ..Tuft::default()
            };
            next += 1;
        }
    };
    row(TUFTS_BEHIND, [0.0, 0.95], [-52.0, -32.0], 172.0, 1.12, 0);
    row(10, [0.04, 0.12], [-56.0, 66.0], 192.0, 1.28, 0);
    row(8, [0.2, 0.28], [-46.0, 60.0], 188.0, 1.12, 1);
    row(10, [0.4, 0.48], [-42.0, 52.0], 190.0, 1.08, 0);
    row(8, [0.68, 0.76], [-32.0, 42.0], 186.0, 0.86, 0);
    tufts
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Springs {
    mantle: Mantle,
    tufts: [Tuft; TUFTS],
    tabard: Chain<6>,
    /// Near and far.
    ears: [Swing; 2],
    plates: [Swing; 4],
    /// The chain of office, sideways and down.
    chain: [Swing; 2],
    hem: Swing,
    gusts: [Clock; 2],
    ruff: Clock,
    idle: Clock,
    flutter: Clock,
    wind: Vec2,
    chest: Vec2,
    floor: f32,
}

impl Default for Springs {
    fn default() -> Springs {
        let sheet = [[0.0; 2]; POINTS];
        Springs {
            mantle: Mantle { at: sheet, last: sheet, shown: sheet },
            tufts: grow(),
            tabard: Chain::new(196.0),
            ears: [Swing::default(); 2],
            plates: [Swing::default(); 4],
            chain: [Swing::default(); 2],
            hem: Swing::default(),
            gusts: [Clock::default(); 2],
            ruff: Clock::default(),
            idle: Clock::default(),
            flutter: Clock::default(),
            wind: [0.0; 2],
            chest: [0.0; 2],
            floor: f32::MAX,
        }
    }
}

/// Direction of something that rests at an angle, pulled by the wind and by its weight, close to `now`.
fn blown(wind: Vec2, rest: f32, drag: f32, weight: f32, now: f32) -> f32 {
    let (s, c) = sin_cos(rest);
    now + near_zero(direction(c - wind[0] * drag, s + weight - wind[1] * drag) - now)
}

impl Loose<Body> for Springs {
    fn step(&mut self, q: &Pose, j: &Joints, air: &Air) {
        let h = air.h;
        let size = q.get(P::Sy).max(0.1);
        let chest = j.spine[3];
        if air.first {
            self.chest = chest;
            self.wind = [0.0; 2];
        }
        let travel = air.velocity.map(|v| v / size);
        let speed: Vec2 = std::array::from_fn(|i| travel[i] + (chest[i] - self.chest[i]) / h);
        self.chest = chest;
        if speed[0].abs() + speed[1].abs() < 90_000.0 {
            self.wind = mix(self.wind, speed, 1.0 - libm::expf(-h * 34.0));
        }
        let wind = self.wind;
        let rush = (hypot(wind[0], wind[1]) / 2400.0).min(1.0);
        self.gusts[0].advance(h * 2.3);
        self.gusts[1].advance(h * 3.7);
        self.ruff.advance(h * (2.0 + rush * 13.0));
        self.idle.advance(h * 0.9);
        self.flutter.advance(h * (3.0 + rush * 11.0));

        // Below the edge of a stage everything hangs freely.
        self.floor = if j.spine[0][1] > air.floor { f32::MAX } else { air.floor - DRAG };
        let frame = j.chest();
        let pin = |across: f32| frame.at(lerp(-44.0, 2.0, across), lerp(-66.0, 4.0, across));
        if air.first {
            self.mantle.hang(pin, self.floor);
        }
        let blow = q.get(P::Wd);
        self.mantle.step(
            pin,
            &Weather {
                h,
                shift: travel.map(|v| v.clamp(-12_000.0, 12_000.0) * h),
                floor: self.floor,
                wind: [blow * -5200.0 - 190.0, -blow.abs() * 900.0],
                gust: 230.0 + rush * 900.0,
                clocks: self.gusts,
                bodies: [(j.spine[0], 84.0), (j.near_leg.joints[1], 40.0), (j.far_leg.joints[1], 40.0)],
            },
        );

        let [low, high] = j.neck_angle;
        for t in &mut self.tufts {
            let breeze = self.ruff.wave(t.phase) * (1.4 + rush * 6.0);
            let rest = lerp(low, high, t.along) + t.rest + breeze;
            if air.first {
                t.root.snap(rest);
                t.tip.snap(rest);
            }
            let goal = blown(wind, rest, 0.00026, 0.1, t.root.0[0]);
            t.root.step(goal, t.pace, 0.45, h);
            let root = t.root.0[0];
            let goal = root + near_zero(blown(wind, root, 0.0003, 0.2, t.tip.0[0]) - root);
            t.tip.step(goal, t.pace * 0.8, 0.4, h);
            t.tip.0[0] = t.tip.0[0].clamp(root - 60.0, root + 60.0);
        }

        let set = |swing: &mut Swing, goal: f32, pace: f32, damping: f32| {
            if air.first {
                swing.snap(goal);
            }
            swing.step(goal, pace, damping, h);
        };
        // Ears swing back with speed, and pin flat when he strains.
        for (i, ear) in self.ears.iter_mut().enumerate() {
            let i = i as f32;
            let back = wind[0] * 0.008 + q.get(P::Ear) * 26.0 + self.idle.wave(i * 2.0) * 2.0;
            set(ear, back.clamp(-40.0, 34.0) - (wind[1] * 0.006).clamp(-40.0, 40.0), 4.6 + i * 0.5, 0.26);
        }
        // Each leaf of the pauldron follows the arm a little more, and a little later, than the one above it.
        let shoulder = j.chest_angle + 180.0;
        let lift = near_zero(angle_between(j.near_arm[0], j.near_arm[1]) - shoulder);
        for (i, plate) in self.plates.iter_mut().enumerate() {
            let i = i as f32;
            let goal = shoulder + lift * (0.16 + i * 0.2);
            let goal = if air.first { goal } else { plate.0[0] + near_zero(goal - plate.0[0]) };
            set(plate, goal, 7.5 - i * 0.9, 0.34);
        }
        set(&mut self.hem, (-wind[0] * 0.045).clamp(-90.0, 90.0), 2.9, 0.26);
        set(&mut self.chain[0], (-wind[0] * 0.02).clamp(-34.0, 34.0), 3.1, 0.25);
        set(&mut self.chain[1], (-wind[1] * 0.018).clamp(-30.0, 26.0), 3.1, 0.25);

        // The tabard hangs, and is carried by whichever thigh comes forward.
        let thigh = |leg: &Leg| angle_between(leg.joints[0], leg.joints[1]);
        let rest = (thigh(&j.near_leg).min(thigh(&j.far_leg)) + 10.0).clamp(22.0, 92.0);
        if air.first {
            self.tabard.snap(|_| 90.0);
        }
        let flutter = self.flutter;
        self.tabard.step(h, Spring { root: 5.4, tip: 3.1, damping: 0.36 }, |t, i, now| {
            let hang = blown(wind, lerp(rest, 90.0, t * 0.7), 0.00032, 0.5, now);
            hang + flutter.wave(-(i as f32) * 0.9) * 4.0 * (0.3 + rush)
        });
        self.tabard.relax(38.0);
    }

    fn point(&self, q: &Pose, j: &Joints, name: &str, _: f32) -> Option<Vec2> {
        <Body as crate::skeleton::Body>::point(q, j, name)
    }
}

// ---------------------------------------------------------------- drawing

#[derive(Clone, Copy, Debug)]
pub(crate) struct Parts {
    torso: Option<PartId>,
    neck: Option<PartId>,
    tufts: [Option<PartId>; 4],
    link: Option<PartId>,
    gold_link: Option<PartId>,
    jaw: Option<PartId>,
    ear: Option<PartId>,
    antler: Option<PartId>,
    broken_antler: Option<PartId>,
    upper_arm: Option<PartId>,
    forearm: Option<PartId>,
    elbow: Option<PartId>,
    fist: Option<PartId>,
    open: Option<PartId>,
    plates: [Option<PartId>; 4],
    femur: Option<PartId>,
    tibia: Option<PartId>,
    cannon: Option<PartId>,
    hoof: Option<PartId>,
    tunic: Option<PartId>,
    tabard: Option<PartId>,
    mantle: Option<PartId>,
    hilt: Option<PartId>,
    shards: [Option<PartId>; 3],
    vein: Option<PartId>,
    faces: [Option<PartId>; Face::ALL.len()],
}

/// A rigid piece from one joint to the next. It stretches with a smear.
fn bone(b: &mut Brush<'_>, part: Option<PartId>, from: Vec2, to: Vec2, length: f32) {
    b.stretched(part, from, angle_between(from, to), [distance(from, to) / length * SCALE, SCALE]);
}

impl Parts {
    fn leg(&self, b: &mut Brush<'_>, leg: &Leg) {
        let [hip, knee, hock, fetlock] = leg.joints;
        bone(b, self.cannon, hock, fetlock, CANNON);
        b.sprite(self.hoof, fetlock, leg.hoof_angle, SCALE);
        bone(b, self.tibia, knee, hock, TIBIA);
        bone(b, self.femur, hip, knee, FEMUR);
    }

    fn arm(&self, b: &mut Brush<'_>, [shoulder, elbow, wrist]: [Vec2; 3]) {
        bone(b, self.upper_arm, shoulder, elbow, UPPER_ARM);
        bone(b, self.forearm, elbow, wrist, FOREARM);
        b.sprite(self.elbow, elbow, angle_between(shoulder, wrist), SCALE);
    }

    /// Three pieces, with the gold that holds them together stretched between them.
    fn sword(&self, b: &mut Brush<'_>, j: &Joints) {
        let (angle, open, shown) = (j.sword_angle, j.opening, j.shown);
        if open > 0.01 {
            let (from, to) = (j.sword(50.0), j.sword(400.0 * STRETCH + open * OPENING));
            let bends = [
                from,
                polar(mix(from, to, 0.33), angle + 90.0, 6.0 * open),
                polar(mix(from, to, 0.66), angle - 90.0, 7.0 * open),
                to,
            ];
            let mut line = [[0.0; 2]; 24];
            let n = through(&mut line, &bends, 6);
            let width = SCALE * (1.15 - open * 0.35);
            b.ribbon(self.vein, &line[..n], [0.0, 600.0], |_| width);
        }
        b.stretched(self.hilt, j.grip, angle, [SCALE * lerp(1.0, shown, 0.5), SCALE]);
        let pieces = [(0.16, 0.0, 0.0), (0.52, 5.0, -2.4), (1.0, -4.0, 1.8)];
        for (shard, (along, aside, tilt)) in self.shards.into_iter().zip(pieces).rev() {
            let at = polar(j.sword(along * open * OPENING), angle + 90.0, aside * open);
            b.stretched(shard, at, angle + tilt * open, [SCALE * shown * STRETCH, SCALE]);
        }
    }

    fn mantle(&self, b: &mut Brush<'_>, m: &Mantle, j: &Joints, k: f32) {
        // Drawn from its first pin, so the collar never leaves the shoulders between two substeps.
        let (collar, first) = (j.chest().at(-44.0, -66.0), m.point(0.0, 0.0, k));
        let shift = [collar[0] - first[0], collar[1] - first[1]];
        b.patch(self.mantle, [10, 18], [-24.0, -32.0, 320.0, 746.0], |u, v| {
            let across = (u * 344.0 - 24.0) / 300.0;
            let down = (v * 778.0 - 32.0) / 720.0;
            let wide = lerp(COLLAR, HEM, down.clamp(0.0, 1.0));
            let mut p = m.point(across, down, k);
            let middle = m.point(0.5, down, k);
            let (above, below) = (m.point(0.5, down - 0.17, k), m.point(0.5, down + 0.17, k));
            let length = distance(above, below).max(1.0);
            let side = [(below[1] - above[1]) / length, (above[0] - below[0]) / length];
            let now = (p[0] - middle[0]) * side[0] + (p[1] - middle[1]) * side[1];
            // Whichever way the mantle flies it keeps showing its width, never its edge.
            let least = (across.clamp(0.0, 1.0) - 0.5) * wide * 0.62 * smoothstep(0.0, 0.3, down);
            let add = if least < 0.0 { (least - now).min(0.0) } else { (least - now).max(0.0) };
            p = [p[0] + side[0] * add, p[1] + side[1] * add];
            let over = |t: f32| t.min(0.0) + (t - 1.0).max(0.0);
            [p[0] + shift[0] + over(across) * wide, p[1] + shift[1] + over(down) * LENGTH]
        });
    }

    fn tunic(&self, b: &mut Brush<'_>, s: &Springs, j: &Joints, k: f32) {
        const DROP: f32 = 196.0;
        let sweep = s.hem.at(k);
        // Worked out as if he stood upright, then turned over with him: the hem stays on the side of the hooves.
        let upright = |p: Vec2| turned(j.spine[0], p, -j.turn);
        let (near, far) = (upright(j.near_leg.joints[1]), upright(j.far_leg.joints[1]));
        let (back, front) = if near[0] < far[0] { (near, far) } else { (far, near) };
        let hips = Frame::new(j.spine[0], j.pelvis_angle);
        let belt = [hips.at(22.0, -78.0), hips.at(22.0, 80.0)].map(upright);
        // The cloth keeps its length whatever the knees do.
        let fit = |top: Vec2, hem: Vec2| {
            let length = distance(top, hem);
            if length > DROP * 1.12 {
                mix(top, hem, DROP * 1.12 / length)
            } else if length < DROP * 0.84 {
                polar(top, angle_between(top, hem), DROP * 0.84)
            } else {
                hem
            }
        };
        let hem = [
            fit(belt[0], [(back[0] - 52.0).min(lerp(belt[0][0], back[0], 0.9) - 26.0) + sweep, back[1] + 34.0]),
            fit(
                belt[1],
                [(front[0] + 34.0).max(lerp(belt[1][0], front[0], 0.8) + 14.0) + sweep * 0.7, front[1] + 26.0],
            ),
        ];
        b.patch(self.tunic, [9, 7], [-16.0, -22.0, 280.0, 296.0], |u, v| {
            let x = (u * 296.0 - 16.0) / 260.0;
            let y = (v * 318.0 - 22.0) / 250.0;
            let inside = x.clamp(0.0, 1.0);
            let (top, mut bottom) = (mix(belt[0], belt[1], x), mix(hem[0], hem[1], x));
            bottom[1] += 80.0 * inside * (1.0 - inside);
            let bow = wave(y.clamp(0.0, 1.0) * PI);
            let across = lerp(top[0], bottom[0], y) + (x - 0.5) * 26.0 * bow - sweep * 0.2 * bow;
            turned(j.spine[0], [across, lerp(top[1], bottom[1], y)], j.turn)
        });
        let mut line = [[0.0; 2]; 7];
        s.tabard.build(&mut line, hips.at(18.0, 34.0), k, 1.0, s.floor);
        b.ribbon(self.tabard, &line, [0.0, 244.0], |_| SCALE);
    }

    fn ruff(&self, b: &mut Brush<'_>, tufts: &[Tuft], j: &Joints, k: f32) {
        let [low, high] = j.neck_angle;
        for t in tufts {
            let half = t.along * 2.0;
            let on =
                if half < 1.0 { mix(j.spine[3], j.spine[4], half) } else { mix(j.spine[4], j.spine[5], half - 1.0) };
            let root = Frame::new(on, lerp(low, high, t.along)).at(0.0, t.across);
            let (a, c) = (t.root.at(k), t.tip.at(k));
            let length = 118.0 * t.length * SCALE;
            let middle = polar(root, a, length * 0.45);
            let end = polar(middle, a.midpoint(c) + (c - a) * 0.7, length * 0.55);
            let line: [Vec2; 5] = std::array::from_fn(|i| {
                let u = i as f32 / 4.0;
                mix(mix(root, middle, u), mix(middle, end, u), u)
            });
            b.ribbon(self.tufts[t.look], &line, [-6.0, 118.0], |_| SCALE * 1.35);
        }
    }

    fn chain(&self, b: &mut Brush<'_>, s: &Springs, j: &Joints, k: f32) {
        let chest = j.chest();
        let (from, to) = (chest.at(-34.0, -58.0), chest.at(-26.0, 62.0));
        let sway = s.chain.map(|c| c.at(k));
        let link = |t: f32| {
            let (p, hang) = (mix(from, to, t), wave(t * PI));
            [p[0] + sway[0] * hang, p[1] + (62.0 + sway[1]) * hang]
        };
        for i in 0..11 {
            let t = i as f32 / 10.0;
            let part = if i == 8 { self.gold_link } else { self.link };
            b.sprite(part, link(t), angle_between(link(t), link(t + 0.02)), SCALE * 0.9);
        }
    }
}

impl Look<Body, Springs> for Parts {
    fn new(atlas: &Atlas) -> Parts {
        let part = |name: &str| atlas.part(name);
        Parts {
            torso: part("b.torso"),
            neck: part("b.neck"),
            tufts: std::array::from_fn(|i| atlas.part(&format!("b.tuft{i}"))),
            link: part("b.link"),
            gold_link: part("b.linkGold"),
            jaw: part("b.jaw"),
            ear: part("b.ear"),
            antler: part("b.antler"),
            broken_antler: part("b.antlerBroken"),
            upper_arm: part("b.upperArm"),
            forearm: part("b.forearm"),
            elbow: part("b.elbow"),
            fist: part("b.fist"),
            open: part("b.open"),
            plates: std::array::from_fn(|i| atlas.part(&format!("b.plate{i}"))),
            femur: part("b.femur"),
            tibia: part("b.tibia"),
            cannon: part("b.cannon"),
            hoof: part("b.hoof"),
            tunic: part("b.tunic"),
            tabard: part("b.tabard"),
            mantle: part("b.mantle"),
            hilt: part("b.hilt"),
            shards: std::array::from_fn(|i| atlas.part(&format!("b.shard{i}"))),
            vein: part("b.vein"),
            faces: std::array::from_fn(|i| atlas.part(&format!("b.{}", Face::ALL[i].1))),
        }
    }

    fn draw(&self, s: &Springs, atlas: &Atlas, q: &Pose, j: &Joints, k: f32, list: &mut DrawList) {
        let mut b = Brush::new(list, atlas);
        let mut line = [[0.0; 2]; 24];
        let skull = j.skull();
        let behind = q.get(P::Sb) > 0.5 || is_beyond(q);
        let open_hand = q.get(P::Fg) < 0.5;
        self.mantle(&mut b, &s.mantle, j, k);

        b.list.far = 0.8;
        b.sprite(self.broken_antler, skull.at(26.0, -44.0), j.head_angle - 84.0, SCALE * 0.86);
        self.leg(&mut b, &j.far_leg);
        b.list.far = 0.0;
        if behind {
            self.sword(&mut b, j);
        }
        b.list.far = 0.8;
        self.arm(&mut b, j.far_arm);
        if open_hand {
            let hand = if q.far_hand == Hand::Open { self.open } else { self.fist };
            b.sprite(hand, j.far_arm[2], j.far_hand_angle, SCALE);
        }
        b.list.far = 0.0;

        self.leg(&mut b, &j.near_leg);
        self.tunic(&mut b, s, j, k);
        let [pelvis, waist, middle, chest, nape, skull_base] = j.spine;
        let trunk = [polar(pelvis, j.pelvis_angle, -10.0), pelvis, waist, middle, chest];
        let n = through(&mut line, &trunk, 5);
        let breath = SCALE * q.get(P::Br);
        b.ribbon(self.torso, &line[..n], [-12.0, 335.0], |_| breath);
        let root = polar(chest, j.chest_angle, -34.0);
        let n = through(&mut line, &[root, chest, nape, skull_base, polar(skull_base, j.head_angle - 24.0, 24.0)], 5);
        b.ribbon(self.neck, &line[..n], [-26.0, 216.0], |_| SCALE);
        self.chain(&mut b, s, j, k);
        self.ruff(&mut b, &s.tufts, j, k);

        let ears = s.ears.map(|e| e.at(k));
        b.sprite(self.jaw, skull.at(6.0, 34.0), j.head_angle + q.get(P::Jw) * 27.0, SCALE);
        b.list.far = 0.4;
        b.sprite(self.ear, skull.at(-34.0, -34.0), j.head_angle + 184.0 + ears[1], SCALE * 0.9);
        b.list.far = 0.0;
        b.sprite(self.faces[q.face as usize], j.head, j.head_angle, SCALE);
        b.sprite(self.ear, skull.at(-46.0, -26.0), j.head_angle + 168.0 + ears[0], SCALE * 1.02);
        b.sprite(self.antler, skull.at(-14.0, -52.0), j.head_angle - 104.0, SCALE * 1.02);

        if !behind {
            self.sword(&mut b, j);
        }
        if !open_hand {
            b.list.far = 0.35;
            b.sprite(self.fist, j.far_arm[2], j.far_hand_angle, SCALE);
            b.list.far = 0.0;
        }
        self.arm(&mut b, j.near_arm);
        b.sprite(self.fist, j.near_arm[2], j.sword_angle, SCALE);
        let arm = angle_between(j.near_arm[0], j.near_arm[1]);
        for (i, (part, plate)) in self.plates.into_iter().zip(&s.plates).enumerate().rev() {
            let i = i as f32;
            let at = polar(polar(j.near_arm[0], j.chest_angle + 180.0, i * 3.0), arm, i * 23.0);
            b.sprite(part, at, plate.at(k), SCALE * 1.02);
        }
    }
}
