use std::collections::{BTreeMap, BTreeSet};

use draw::Atlas;

use crate::clip::{Clip, ClipFile, ClipInfo, ClipSpec, Value, Values, apply};
use crate::math::{Vec2, angle_between};
use crate::pose::{Face, P, Pose};
use crate::skeleton::{Air, Skeleton};
use crate::{FAR_BELOW, SUBSTEP};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ClipId(pub(crate) u16);

/// A fighter's skeleton with all its animations.
#[derive(Clone, Debug)]
pub struct Rig {
    pub(crate) skeleton: Skeleton,
    base: Pose,
    known: BTreeSet<P>,
    poses: BTreeMap<String, Values>,
    specs: BTreeMap<String, ClipSpec>,
    clips: Vec<Clip>,
    names: BTreeMap<String, ClipId>,
}

impl Rig {
    /// Reads the main clip file of a fighter, `data/clips/<fighter>.ron`. Errors name the clip and the key.
    pub fn parse(ron: &str) -> Result<Rig, String> {
        let file = read(ron)?;
        let values = file.base.clone().ok_or("base: missing")?;
        let mut base = Pose::default();
        apply(&values, &mut base).map_err(|e| format!("base: {e}"))?;
        let number = |(n, v): &(String, Value)| if matches!(v, Value::Number(_)) { P::parse(n) } else { None };
        let mut rig = Rig {
            skeleton: file.skeleton,
            base,
            known: values.0.iter().filter_map(number).collect(),
            poses: BTreeMap::new(),
            specs: BTreeMap::new(),
            clips: Vec::new(),
            names: BTreeMap::new(),
        };
        rig.add(file)?;
        Ok(rig)
    }

    /// Adds the clips of another file, such as `data/clips/<fighter>_extra.ron`.
    pub fn extend(&mut self, ron: &str) -> Result<(), String> {
        let file = read(ron)?;
        if file.skeleton != self.skeleton {
            return Err(format!("skeleton: {:?} clips cannot play on {:?}", file.skeleton, self.skeleton));
        }
        if file.base.is_some() {
            return Err("base: only the main file has one".into());
        }
        self.add(file)
    }

    fn add(&mut self, file: ClipFile) -> Result<(), String> {
        self.poses.extend(file.poses);
        for (name, spec) in file.clips {
            let clip = Clip::compile(&name, &spec, &self.base, &self.poses, &self.known, self.skeleton)
                .map_err(|e| format!("clips.{name}: {e}"))?;
            self.insert(&name, clip)?;
            self.specs.insert(name, spec);
        }
        for (name, alias) in file.aliases {
            let missing = || format!("aliases.{name}: no clip named \"{}\"", alias.clip);
            let original = self.clip(&alias.clip).ok_or_else(missing)?;
            let spec = self.specs.get(&alias.clip).ok_or_else(missing)?;
            let clip = self.clips[usize::from(original.0)].alias(&name, &alias, spec);
            self.insert(&name, clip.map_err(|e| format!("aliases.{name}: {e}"))?)?;
        }
        Ok(())
    }

    fn insert(&mut self, name: &str, clip: Clip) -> Result<(), String> {
        if self.names.contains_key(name) {
            return Err(format!("\"{name}\" is defined twice"));
        }
        let id = u16::try_from(self.clips.len()).map_err(|_| "too many clips")?;
        self.names.insert(name.to_owned(), ClipId(id));
        self.clips.push(clip);
        Ok(())
    }

    /// Looks a clip up by name. Do it once at load time and keep the id.
    pub fn clip(&self, name: &str) -> Option<ClipId> {
        self.names.get(name).copied()
    }

    pub fn clip_info(&self, clip: ClipId) -> &ClipInfo {
        &self.clips[usize::from(clip.0)].info
    }

    /// Every clip, in alphabetical order.
    pub fn clips(&self) -> impl Iterator<Item = (&str, ClipId)> {
        self.names.iter().map(|(n, &id)| (n.as_str(), id))
    }

    /// The pose at any time. Tick 0 is the first frame. Past its end a clip repeats, or holds its last frame.
    pub fn sample(&self, clip: ClipId, tick: f32, out: &mut Pose) {
        let c = &self.clips[usize::from(clip.0)];
        let end = f32::from(c.info.len) - 1.0;
        out.clip = clip;
        c.sample(if c.info.looping { tick } else { tick.clamp(0.0, end) }, &self.base, out);
        if c.lift {
            let squash = out.get(P::Sy);
            let mut low = 0.0_f32;
            self.skeleton.joints(out).lowest(|p, r| low = low.max(p[1] * squash + r));
            out.set(P::My, out.get(P::My) - low);
        }
    }

    /// Raises a pose that sinks into the ground, `ground` being how far below the feet it is. For poses that no longer
    /// come straight from a clip.
    pub fn keep_above(&self, pose: &mut Pose, ground: f32) {
        let mut low = f32::MIN;
        let floor = pose.floor(ground);
        self.skeleton.joints(pose).lowest(|p, r| low = low.max(p[1] + r));
        if low > floor {
            pose.raise((low - floor) * pose.placement().0[1]);
        }
    }

    /// Direction of the trunk in degrees, clockwise on screen from the way the fighter faces: -90 when upright.
    pub fn lean(&self, pose: &Pose) -> f32 {
        let joints = self.skeleton.joints(pose);
        let at = |name| joints.point(pose, name).map(|p| pose.place(p)).unwrap_or_default();
        angle_between(at("hip"), at("chest"))
    }

    /// Turns the whole body about its hips. A clip that rests on its lowest point still does.
    pub fn roll(&self, pose: &mut Pose, degrees: f32) {
        let lowest = |pose: &Pose| {
            let squash = pose.get(P::Sy);
            let mut low = f32::MIN;
            self.skeleton.joints(pose).lowest(|p, r| low = low.max(p[1] * squash + r));
            low
        };
        let before = lowest(pose);
        pose.set(P::Rot, pose.get(P::Rot) + degrees * pose.placement().0[0].signum());
        if self.is_lifted(pose.clip) {
            pose.raise(lowest(pose) - before);
        }
    }

    pub(crate) fn is_lifted(&self, clip: ClipId) -> bool {
        self.clips[usize::from(clip.0)].lift
    }

    /// Adds the body's capsules (two ends and a radius) in paint space, facing right, feet at (0, 0).
    /// Every pose of a fighter gives the same number of them, in the same order.
    pub fn hurtboxes(&self, pose: &Pose, out: &mut Vec<(Vec2, Vec2, f32)>) {
        self.skeleton.joints(pose).hurtboxes(pose, |a, b, r| out.push((pose.place(a), pose.place(b), r)));
    }

    /// A named point of the pose in paint space, or `None` for a name this skeleton does not have.
    ///
    /// Both skeletons have: near, far (hands), elbow, farElbow, foot, farFoot, knee, farKnee, hip, body, chest,
    /// head, tail (the tip, or the weapon hand). What hangs or whips is where the pose wants it; for a
    /// hitbox, use `trace`, which includes its inertia.
    pub fn point(&self, pose: &Pose, name: &str) -> Option<Vec2> {
        self.skeleton.joints(pose).point(pose, name).map(|p| pose.place(p))
    }

    /// Where a point is on each frame of a clip, springs included, as the player sees it. For load time: it plays
    /// the whole clip and allocates. The result has `clip_info(clip).len` entries.
    pub fn trace(&self, clip: ClipId, name: &str) -> Option<Vec<Vec2>> {
        let info = self.clip_info(clip);
        let ground = if info.air { FAR_BELOW } else { 0.0 };
        let mut springs = self.skeleton.springs();
        let mut pose = Pose::default();
        let mut out = Vec::with_capacity(usize::from(info.len));
        let per_tick = (1.0 / (60.0 * SUBSTEP)).round() as u32;
        for tick in 0..info.len {
            for i in 0..per_tick {
                let at = f32::from(tick) - (per_tick - 1 - i) as f32 / per_tick as f32;
                self.sample(clip, at.max(0.0), &mut pose);
                let joints = self.skeleton.joints(&pose);
                let first = tick == 0 && i == 0;
                springs.step(&pose, &joints, &Air { h: SUBSTEP, floor: pose.floor(ground), first, ..Air::default() });
            }
            let joints = self.skeleton.joints(&pose);
            out.push(pose.place(springs.point(&pose, &joints, name, 1.0)?));
        }
        Some(out)
    }

    /// Fails when the atlas lacks a painted part of this fighter.
    pub fn check(&self, atlas: &Atlas) -> Result<(), String> {
        let missing: Vec<&str> = self.skeleton.part_names().filter(|n| atlas.part(n).is_none()).collect();
        if missing.is_empty() { Ok(()) } else { Err(format!("missing parts: {}", missing.join(", "))) }
    }

    /// Whether a face drawing exists for this fighter.
    pub fn has_face(&self, face: Face) -> bool {
        self.skeleton.has_face(face)
    }
}

fn read(ron: &str) -> Result<ClipFile, String> {
    let options = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    options.from_str(ron).map_err(|e| format!("line {}: {}", e.span.start.line, e.code))
}
