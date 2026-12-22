use draw::{Atlas, DrawList, Transform};

use crate::math::Vec2;
use crate::pose::Pose;
use crate::skeleton::{Air, Joints, Parts, Springs};
use crate::{ClipId, FAR_BELOW, Rig, SUBSTEP};

/// How the fighter moves through the world, for the springs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// Feet in paint space.
    pub position: Vec2,
    /// 1 facing right, -1 facing left.
    pub facing: f32,
    /// How far below the feet the ground is, 0 when standing. `None` over the void.
    pub ground: Option<f32>,
}

/// One fighter on screen: the springs of its loose parts, and its painted parts.
#[derive(Clone, Debug)]
pub struct Puppet {
    springs: Springs,
    parts: Parts,
    last: Option<Last>,
    /// Time not yet simulated, less than a substep.
    rest: f32,
}

#[derive(Clone, Copy, Debug)]
struct Last {
    pose: Pose,
    motion: Motion,
}

/// The longest pause the springs catch up with. After more than that they simply go on.
const LONGEST: f32 = 0.1;

impl Puppet {
    pub fn new(rig: &Rig, atlas: &Atlas) -> Puppet {
        Puppet { springs: rig.skeleton.springs(), parts: rig.skeleton.parts(atlas), last: None, rest: 0.0 }
    }

    /// Advances the springs by `dt` seconds, whatever the frame rate, toward the pose about to be drawn.
    /// Skip the call to freeze them with the body during hitlag.
    pub fn step(&mut self, rig: &Rig, pose: &Pose, motion: &Motion, dt: f32) {
        let from = self.last;
        let fresh = from.is_none_or(|l| l.pose.clip != pose.clip || pose.tick < l.pose.tick);
        self.last = Some(Last { pose: *pose, motion: *motion });
        let joints = rig.skeleton.joints(pose);
        let ground = motion.ground.unwrap_or(FAR_BELOW);
        let Some(from) = from else {
            let air = Air { h: SUBSTEP, floor: pose.floor(ground), first: true, ..Air::default() };
            self.springs.step(pose, &joints, &air);
            self.rest = 0.0;
            return;
        };
        let dt = if dt.is_finite() { dt.clamp(0.0, LONGEST) } else { 0.0 };
        self.rest += dt;
        let steps = (self.rest / SUBSTEP) as u32;
        self.rest -= steps as f32 * SUBSTEP;
        if dt == 0.0 {
            return;
        }
        let travel: Vec2 = std::array::from_fn(|i| (motion.position[i] - from.motion.position[i]) / dt);
        let velocity = [travel[0] * motion.facing, travel[1]];
        let mut between = *pose;
        for i in 0..steps {
            // Substeps follow the pose instead of pulling on it once per frame, so the springs feel the same at any
            // frame rate.
            let t = (i + 1) as f32 / steps as f32;
            let current: Joints = if fresh {
                joints
            } else {
                for (b, (from, to)) in between.values.iter_mut().zip(from.pose.values.iter().zip(&pose.values)) {
                    *b = from + (to - from) * t;
                }
                rig.skeleton.joints(&between)
            };
            let floor = between.floor(ground);
            let air = Air { h: SUBSTEP, velocity, floor, first: false, fresh: fresh && i == 0 };
            self.springs.step(&between, &current, &air);
        }
    }

    /// Forgets the past after a teleport: the next step places the springs at rest.
    pub fn snap(&mut self) {
        self.last = None;
    }

    /// Makes the metal of the fighter hum, from 0 to 1.
    pub fn ring(&mut self, strength: f32) {
        self.springs.ring(strength);
    }

    /// Like `Rig::point`, with loose parts where they really are on screen.
    pub fn point(&self, rig: &Rig, pose: &Pose, name: &str) -> Option<Vec2> {
        let joints = rig.skeleton.joints(pose);
        self.springs.point(pose, &joints, name, self.rest / SUBSTEP).map(|p| pose.place(p))
    }

    /// Paints the fighter at the origin of `list.transform`, facing right. The transform places it, and mirrors it
    /// to face left. Opacity, pigment and dissolve come from the state of the list.
    pub fn draw(&self, rig: &Rig, atlas: &Atlas, pose: &Pose, list: &mut DrawList) {
        if !pose.is_visible() {
            return;
        }
        let outside = list.transform;
        let far = list.far;
        let (scale, shift) = pose.placement();
        list.transform = outside.then_inner(&Transform([scale[0], 0.0, 0.0, scale[1], shift[0], shift[1]]));
        list.far = 0.0;
        let joints = rig.skeleton.joints(pose);
        self.parts.draw(&self.springs, atlas, pose, &joints, self.rest / SUBSTEP, list);
        list.transform = outside;
        list.far = far;
    }

    /// The clip last seen, for debugging overlays.
    pub fn clip(&self) -> Option<ClipId> {
        self.last.map(|l| l.pose.clip)
    }
}
