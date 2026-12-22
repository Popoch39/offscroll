//! Motion as data: the clip files, and the curves they compile to.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, SeqAccess, Visitor};

use crate::math::lerp;
use crate::pose::{Face, Hand, P, Pose};
use crate::skeleton::Skeleton;

/// How a value travels to a key. Without one, keys are joined by a monotone cubic: smooth through the pose, never
/// past it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Ease {
    Lin,
    In,
    In2,
    Out,
    Out2,
    Snap,
    Io,
    /// Passes the pose, then comes back to it.
    Back,
    /// Stays on the previous key until this one.
    Hold,
}

impl Ease {
    pub fn at(self, u: f32) -> f32 {
        let v = 1.0 - u;
        match self {
            Ease::Lin => u,
            Ease::In => u * u * u,
            Ease::In2 => u * u,
            Ease::Out => 1.0 - v * v * v,
            Ease::Out2 => 1.0 - v * v,
            Ease::Snap => 1.0 - v * v * v * v * v,
            Ease::Io if u < 0.5 => 4.0 * u * u * u,
            Ease::Io => 1.0 - (2.0 * v) * (2.0 * v) * (2.0 * v) / 2.0,
            Ease::Back => 1.0 - 2.4 * v * v * v + 1.4 * v * v,
            Ease::Hold => f32::from(u >= 1.0),
        }
    }
}

// ---------------------------------------------------------------- files

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClipFile {
    pub skeleton: Skeleton,
    /// Value of everything a clip does not mention. Only in the first file of a fighter.
    #[serde(default)]
    pub base: Option<Values>,
    /// Named poses, used in keys with `like: "name"`.
    #[serde(default)]
    pub poses: BTreeMap<String, Values>,
    #[serde(default)]
    pub clips: BTreeMap<String, ClipSpec>,
    /// Other names for clips, or for a stretch of one.
    #[serde(default)]
    pub aliases: BTreeMap<String, Alias>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Alias {
    pub clip: String,
    /// First and last tick to keep.
    #[serde(default)]
    pub range: Option<(f32, f32)>,
    /// Drops the root motion, because the simulation moves the fighter.
    #[serde(default)]
    pub still: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClipSpec {
    pub len: f32,
    #[serde(default, rename = "loop")]
    pub looping: bool,
    /// The body rests on the ground instead of sinking a head or a horn through it.
    #[serde(default)]
    pub lift: bool,
    #[serde(default)]
    pub air: bool,
    #[serde(default)]
    pub active: Vec<(u16, u16)>,
    #[serde(default)]
    pub charge: Option<(u16, u16)>,
    #[serde(default)]
    pub boxes: Vec<(String, f32)>,
    #[serde(default)]
    pub echo: Option<Echo>,
    pub keys: Vec<Key>,
    #[serde(default)]
    pub trail: Vec<TrailSpec>,
    #[serde(default)]
    pub fx: Vec<(f32, String, f32)>,
}

/// The other leg does the same thing, some ticks later.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Echo {
    pub shift: f32,
    pub map: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrailSpec {
    pub pt: String,
    pub t: (f32, f32),
    pub w: f32,
    #[serde(default)]
    pub ink: bool,
    #[serde(default = "default_dry")]
    pub dry: f32,
    #[serde(default = "default_rate")]
    pub rate: f32,
}

fn default_dry() -> f32 {
    0.05
}

fn default_rate() -> f32 {
    1.9
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Number(f32),
    Word(String),
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Value, D::Error> {
        struct V;
        impl Visitor<'_> for V {
            type Value = Value;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a number or a word")
            }
            fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
                Ok(Value::Number(v as f32))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
                Ok(Value::Number(v as f32))
            }
            fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
                Ok(Value::Number(v as f32))
            }
            fn visit_str<E>(self, v: &str) -> Result<Value, E> {
                Ok(Value::Word(v.to_owned()))
            }
        }
        d.deserialize_any(V)
    }
}

/// `(hx: -20, face: "head")`, in the order written.
#[derive(Clone, Debug, Default)]
pub(crate) struct Values(pub Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Values {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Values, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Values;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a pose such as (hx: -20, face: \"head\")")
            }
            fn visit_unit<E>(self) -> Result<Values, E> {
                Ok(Values::default())
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Values, A::Error> {
                let mut out = Vec::new();
                while let Some(entry) = map.next_entry::<String, Value>()? {
                    out.push(entry);
                }
                Ok(Values(out))
            }
        }
        d.deserialize_any(V)
    }
}

/// `(tick, (pose))` or `(tick, (pose), ease)`.
#[derive(Clone, Debug)]
pub(crate) struct Key(pub f32, pub Values, pub Option<Ease>);

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Key, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Key;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a key such as (12, (hx: -20), out)")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Key, A::Error> {
                use serde::de::Error;
                let tick = seq.next_element()?.ok_or_else(|| A::Error::invalid_length(0, &self))?;
                let pose = seq.next_element()?.ok_or_else(|| A::Error::invalid_length(1, &self))?;
                Ok(Key(tick, pose, seq.next_element()?))
            }
        }
        d.deserialize_tuple(3, V)
    }
}

// ---------------------------------------------------------------- compiled clips

/// What the rest of the game needs to know about a clip. Frame 1 is tick 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipInfo {
    pub name: String,
    /// Length in frames. A clip that does not loop holds its last frame.
    pub len: u16,
    pub looping: bool,
    /// Played above the ground.
    pub air: bool,
    /// First and last frame on which the limb covers its target.
    pub active: Vec<(u16, u16)>,
    /// A smash is charged between these frames: it holds the second one, or anywhere from the first one.
    pub charge: Option<(u16, u16)>,
    /// Suggested hitboxes on the active frames: a point of the rig and a radius in paint units.
    pub boxes: Vec<(String, f32)>,
    pub trails: Vec<Trail>,
    pub cues: Vec<Cue>,
}

/// A brush stroke left by a point of the rig.
#[derive(Clone, Debug, PartialEq)]
pub struct Trail {
    pub point: String,
    /// Ticks from the start of the clip.
    pub from: f32,
    pub to: f32,
    /// Half width in paint units.
    pub width: f32,
    /// Black instead of the fighter's pigment.
    pub ink: bool,
    /// Dryness when painted, and how fast it dries, per second.
    pub dry: f32,
    pub rate: f32,
}

/// A named effect: dust, charge, ring...
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub tick: f32,
    pub name: String,
    pub strength: f32,
}

#[derive(Clone, Copy, Debug)]
struct Knot {
    t: f32,
    v: f32,
    slope: f32,
    ease: Option<Ease>,
}

#[derive(Clone, Debug)]
struct Track {
    param: P,
    delay: f32,
    knots: Vec<Knot>,
}

#[derive(Clone, Copy, Debug)]
enum Word {
    Face(Face),
    Near(Hand),
    Far(Hand),
}

#[derive(Clone, Debug)]
pub(crate) struct Clip {
    pub info: ClipInfo,
    pub lift: bool,
    /// Clip time of the first frame, and length of the whole cycle.
    start: f32,
    cycle: f32,
    still: bool,
    tracks: Vec<Track>,
    words: Vec<(f32, Word)>,
}

fn word(name: &str, value: &str) -> Result<Word, String> {
    let parsed = match name {
        "face" => Face::parse(value).map(Word::Face),
        "nh" => Hand::parse(value).map(Word::Near),
        "fh" => Hand::parse(value).map(Word::Far),
        _ => return Err(format!("{name}: expected a number, found \"{value}\"")),
    };
    parsed.ok_or_else(|| format!("{name}: unknown drawing \"{value}\""))
}

fn param(name: &str) -> Result<P, String> {
    P::parse(name).ok_or_else(|| format!("unknown value \"{name}\""))
}

/// Writes a pose given in full, without any interpolation.
pub(crate) fn apply(values: &Values, pose: &mut Pose) -> Result<(), String> {
    for (name, value) in &values.0 {
        match value {
            Value::Number(v) => pose.set(param(name)?, *v),
            Value::Word(v) => match word(name, v)? {
                Word::Face(f) => pose.face = f,
                Word::Near(h) => pose.near_hand = h,
                Word::Far(h) => pose.far_hand = h,
            },
        }
    }
    Ok(())
}

impl Clip {
    pub fn compile(
        name: &str,
        spec: &ClipSpec,
        base: &Pose,
        poses: &BTreeMap<String, Values>,
        known: &BTreeSet<P>,
        skeleton: Skeleton,
    ) -> Result<Clip, String> {
        let len = spec.len;
        if !(1.0..=6000.0).contains(&len) {
            return Err(format!("len: {len}"));
        }
        let mut numbers: BTreeMap<P, Vec<Knot>> = BTreeMap::new();
        let mut words = Vec::new();
        for Key(t, values, ease) in &spec.keys {
            if !(*t >= 0.0 && *t <= len) {
                return Err(format!("key {t}: outside of the clip"));
            }
            let here = |e: String| format!("key {t}: {e}");
            // Values written in the key win over those of the pose it is like.
            let mut merged: BTreeMap<&str, &Value> = BTreeMap::new();
            for (n, v) in &values.0 {
                if n == "like" {
                    let Value::Word(like) = v else { return Err(here("like: expected the name of a pose".into())) };
                    let pose = poses.get(like).ok_or_else(|| here(format!("like: no pose named \"{like}\"")))?;
                    for (n, v) in &pose.0 {
                        merged.entry(n).or_insert(v);
                    }
                } else {
                    merged.insert(n, v);
                }
            }
            for (n, v) in merged {
                match v {
                    Value::Word(v) => {
                        let word = word(n, v).map_err(here)?;
                        if matches!(word, Word::Face(f) if !skeleton.has_face(f)) {
                            return Err(here(format!("face: this skeleton has no \"{v}\"")));
                        }
                        words.push((*t, word));
                    }
                    Value::Number(v) => {
                        let p = param(n).map_err(here)?;
                        if !known.contains(&p) {
                            return Err(here(format!("\"{n}\" does not exist on this skeleton")));
                        }
                        let knot = |t| Knot { t, v: *v, slope: 0.0, ease: *ease };
                        numbers.entry(p).or_default().push(knot(*t));
                        if let Some(echo) = &spec.echo
                            && let Some(other) = echo.map.get(n)
                        {
                            let p = param(other).map_err(here)?;
                            numbers.entry(p).or_default().push(knot((t + echo.shift) % len));
                        }
                    }
                }
            }
        }
        words.sort_by(|a, b| a.0.total_cmp(&b.0));
        let tracks = numbers
            .into_iter()
            .map(|(param, mut knots)| {
                knots.sort_by(|a, b| a.t.total_cmp(&b.t));
                if spec.looping {
                    if knots.len() > 1 {
                        knots = wrapped(knots, len);
                    }
                } else if knots[0].t > 0.0 {
                    // A value first mentioned mid-clip leaves the base pose at the key before it, not at tick 0.
                    let first = knots[0].t;
                    let before = spec.keys.iter().map(|k| k.0).filter(|t| *t < first).fold(0.0, f32::max);
                    let rest = |t| Knot { t, v: base.get(param), slope: 0.0, ease: None };
                    knots.insert(0, rest(before));
                    if before > 0.0 {
                        knots.insert(0, rest(0.0));
                    }
                }
                Track { param, delay: skeleton.delay(param), knots: smooth(knots) }
            })
            .collect();
        // Frame 1 is already one tick into the motion: an action shows on the very frame it starts.
        let start = if spec.looping { 0.0 } else { 1.0 };
        let mut clip = Clip {
            info: ClipInfo { name: name.to_owned(), looping: spec.looping, air: spec.air, ..ClipInfo::default() },
            lift: spec.lift,
            start,
            cycle: len,
            still: false,
            tracks,
            words,
        };
        clip.describe(spec, start, len);
        Ok(clip)
    }

    /// The same motion under another name, cut to a range of ticks.
    pub fn alias(&self, name: &str, alias: &Alias, spec: &ClipSpec) -> Result<Clip, String> {
        let mut clip = self.clone();
        clip.info.name = name.to_owned();
        clip.still = alias.still;
        if let Some((from, to)) = alias.range {
            if self.info.looping || !(from >= 0.0 && from < to && to <= spec.len) {
                return Err(format!("range: {from} to {to} is not inside \"{}\"", alias.clip));
            }
            clip.start = from;
            clip.describe(spec, from, to);
        }
        Ok(clip)
    }

    /// Fills the metadata for the ticks `from..=to` of the file.
    fn describe(&mut self, spec: &ClipSpec, from: f32, to: f32) {
        let frame = |t: u16| (f32::from(t) - from) as u16 + 1;
        let inside = |t: f32| t >= from && t <= to;
        let i = &mut self.info;
        i.len = if spec.looping { to as u16 } else { (to - from) as u16 + 1 };
        let within = |(a, b): (u16, u16)| inside(f32::from(a)) && inside(f32::from(b));
        i.active = spec.active.iter().filter(|a| within(**a)).map(|&(a, b)| (frame(a), frame(b))).collect();
        i.charge = spec.charge.filter(|c| within(*c)).map(|(a, b)| (frame(a), frame(b)));
        i.boxes = if i.active.is_empty() { Vec::new() } else { spec.boxes.clone() };
        i.trails = spec
            .trail
            .iter()
            .filter(|t| inside(t.t.0))
            .map(|t| Trail {
                point: t.pt.clone(),
                from: t.t.0 - from,
                to: t.t.1.min(to) - from,
                width: t.w,
                ink: t.ink,
                dry: t.dry,
                rate: t.rate,
            })
            .collect();
        i.cues = spec
            .fx
            .iter()
            .filter(|(t, _, _)| inside(t.max(from)) && *t >= from.floor() - 1.0)
            .map(|(t, name, strength)| Cue { tick: t.max(from) - from, name: name.clone(), strength: *strength })
            .collect();
    }

    /// Overlap: parts further from the hips read the clip slightly late, so motion travels through the body.
    pub fn sample(&self, tick: f32, base: &Pose, out: &mut Pose) {
        let clip = out.clip;
        *out = *base;
        out.clip = clip;
        out.tick = tick;
        let wrap = |t: f32| if self.info.looping { t.rem_euclid(self.cycle) } else { t.max(0.0) };
        let now = self.start + tick;
        for track in &self.tracks {
            out.set(track.param, track.at(wrap(now - track.delay)));
        }
        let now = wrap(now);
        let mut seen = [false; 3];
        for (t, word) in &self.words {
            let kind = match word {
                Word::Face(_) => 0,
                Word::Near(_) => 1,
                Word::Far(_) => 2,
            };
            // The first drawing named also covers the ticks before its key.
            if *t > now + 1e-6 && seen[kind] {
                continue;
            }
            seen[kind] = true;
            match *word {
                Word::Face(f) => out.face = f,
                Word::Near(h) => out.near_hand = h,
                Word::Far(h) => out.far_hand = h,
            }
        }
        if self.still {
            out.set(P::Mx, 0.0);
            out.set(P::My, 0.0);
        }
    }
}

/// Repeats a cycle before and after itself, so its curve has no seam. A key on the last tick that differs from the
/// first one adds up from one cycle to the next, as a body that keeps turning.
fn wrapped(mut knots: Vec<Knot>, len: f32) -> Vec<Knot> {
    let first = knots[0];
    if knots[knots.len() - 1].t != len {
        knots.push(Knot { t: len, ..first });
    }
    let turn = knots[knots.len() - 1].v - first.v;
    let inner: Vec<Knot> = knots.iter().copied().filter(|k| k.t < len).collect();
    let shifted = |t: f32, v: f32| inner.iter().map(move |k| Knot { t: k.t + t, v: k.v + v, ..*k });
    shifted(-len, -turn).chain(shifted(0.0, 0.0)).chain(shifted(len, turn)).collect()
}

/// Slopes of a monotone cubic (Fritsch and Carlson).
fn smooth(mut knots: Vec<Knot>) -> Vec<Knot> {
    let slope = |a: Knot, b: Knot| (b.v - a.v) / (b.t - a.t).max(1e-6);
    for i in 1..knots.len().saturating_sub(1) {
        let (a, k, b) = (knots[i - 1], knots[i], knots[i + 1]);
        let (before, after) = (slope(a, k), slope(k, b));
        if before * after > 0.0 {
            let (left, right) = (k.t - a.t, b.t - k.t);
            let (w1, w2) = (2.0 * right + left, right + 2.0 * left);
            knots[i].slope = (w1 + w2) / (w1 / before + w2 / after);
        }
    }
    knots
}

impl Track {
    fn at(&self, t: f32) -> f32 {
        let k = &self.knots;
        let last = k.len() - 1;
        if t <= k[0].t {
            return k[0].v;
        }
        if t >= k[last].t {
            return k[last].v;
        }
        let i = k.partition_point(|k| k.t < t);
        let (a, b) = (k[i - 1], k[i]);
        let h = b.t - a.t;
        let u = (t - a.t) / h;
        if let Some(ease) = b.ease {
            return lerp(a.v, b.v, ease.at(u));
        }
        let (u2, u3) = (u * u, u * u * u);
        (2.0 * u3 - 3.0 * u2 + 1.0) * a.v
            + (u3 - 2.0 * u2 + u) * h * a.slope
            + (3.0 * u2 - 2.0 * u3) * b.v
            + (u3 - u2) * h * b.slope
    }
}
