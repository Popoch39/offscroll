//! Flaws of a clip that the eye misses on a still picture.

use crate::math::{Vec2, distance};
use crate::pose::Pose;
use crate::rig::{ClipId, Rig};

const JOINTS: [&str; 11] =
    ["near", "far", "elbow", "farElbow", "foot", "farFoot", "knee", "farKnee", "hip", "chest", "head"];
/// Height of an ankle above the sole, in paint units.
const ANKLE: f32 = 26.0;
/// How far a foot may be from the ground and still look right.
const TOLERANCE: f32 = 22.0;
/// Share of its longest reach that a striking limb has from its first active frame.
const REACH: f32 = 0.65;

impl Rig {
    /// What looks wrong in a clip, in words, for whoever animates it. Meant for tools and tests: it is slow.
    pub fn flaws(&self, clip: ClipId) -> Vec<String> {
        let mut found = Vec::new();
        self.find_jumps(clip, &mut found);
        self.find_lost_ground(clip, &mut found);
        self.find_late_limbs(clip, &mut found);
        found
    }

    fn joint(&self, clip: ClipId, tick: f32, name: &str) -> Option<Vec2> {
        let mut pose = Pose::default();
        self.sample(clip, tick, &mut pose);
        self.point(&pose, name)
    }

    /// A joint that is in two places at one instant, inside the clip or where a loop starts again.
    fn find_jumps(&self, clip: ClipId, found: &mut Vec<String>) {
        let info = self.clip_info(clip);
        let steps = if info.looping { u32::from(info.len) } else { u32::from(info.len) - 1 } * 8;
        for name in JOINTS {
            let gap = |a: f32, b: f32| match (self.joint(clip, a, name), self.joint(clip, b, name)) {
                (Some(a), Some(b)) => distance(a, b),
                _ => 0.0,
            };
            for i in 0..steps {
                let (mut a, mut b) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
                // A fast move shrinks with the interval, a jump does not.
                for _ in 0..7 {
                    if gap(a, b) < TOLERANCE {
                        break;
                    }
                    let middle = a.midpoint(b);
                    if gap(a, middle) > gap(middle, b) { b = middle } else { a = middle }
                }
                let jump = gap(a, b);
                if jump >= TOLERANCE {
                    let place = if b >= f32::from(info.len) { "where the loop starts again".into() } else { frame(b) };
                    found.push(format!("{name} jumps by {jump:.0} {place}"));
                }
            }
        }
    }

    /// Feet through the ground, or a move on the ground that ends without touching it.
    fn find_lost_ground(&self, clip: ClipId, found: &mut Vec<String>) {
        let info = self.clip_info(clip);
        if info.air {
            return;
        }
        let soles =
            |tick: u16| ["foot", "farFoot"].map(|f| self.joint(clip, tick.into(), f).map_or(0.0, |p| p[1] + ANKLE));
        let depth = |tick: u16| soles(tick).into_iter().fold(f32::MIN, f32::max);
        let deepest = (0..info.len).max_by(|&a, &b| depth(a).total_cmp(&depth(b))).unwrap_or(0);
        if depth(deepest) > TOLERANCE {
            found.push(format!("a foot sinks {:.0} into the ground {}", depth(deepest), frame(deepest.into())));
        }
        if !info.looping && !self.is_lifted(clip) {
            let last = info.len - 1;
            if depth(last) < -2.0 * TOLERANCE {
                found.push(format!("no foot on the ground {}", frame(last.into())));
            }
        }
    }

    /// A limb still folded or trailing on the first frame where it hits. The trails tell which limb strikes.
    fn find_late_limbs(&self, clip: ClipId, found: &mut Vec<String>) {
        let info = self.clip_info(clip);
        let Some(hips) = self.trace(clip, "hip") else { return };
        let mut names: Vec<&str> = info.trails.iter().map(|t| t.point.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let Some(limb) = self.trace(clip, name) else {
                found.push(format!("no point named \"{name}\""));
                continue;
            };
            let reach = |frame: u16| {
                let i = usize::from(frame) - 1;
                limb.get(i).zip(hips.get(i)).map_or(0.0, |(l, h)| distance(*l, *h))
            };
            for &(from, to) in &info.active {
                // Late means there a frame or two after. A limb that goes on extending is a choice.
                let best = (from..=to.min(from + 2)).map(reach).fold(0.0, f32::max);
                if reach(from) < REACH * best {
                    let (now, best) = (reach(from), best);
                    found.push(format!("{name} reaches {now:.0} on active frame {from}, and {best:.0} later"));
                }
            }
        }
    }
}

fn frame(tick: f32) -> String {
    format!("at frame {:.1}", tick + 1.0)
}
