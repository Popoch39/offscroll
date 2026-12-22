//! The shipped data loads, and broken data says which file and which field.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use content::{Error, PALETTES};
use sim::data::{Anim, EventKind, HitKind, MoveKind, Slot};
use sim::math::Capsule;
use sim::{Vec2, vec2};

#[test]
fn everything_loads_and_is_coherent() {
    let content = common::load();
    assert_eq!(content.game.fighters.len(), content.fighters.len());
    assert_eq!(content.game.stages.len(), content.stages.len());
    for (def, look) in content.game.fighters.iter().zip(&content.fighters) {
        assert_eq!(look.palettes.len(), PALETTES);
        assert_eq!(def.animations.len(), Anim::COUNT + def.moves.len());
        assert_eq!((look.clips.len(), look.timelines.len()), (def.animations.len(), def.animations.len()));
        for a in &def.animations {
            assert!(a.parts > 0 && a.hurtboxes.len() == a.parts * usize::from(a.frames), "{}", def.name);
            assert!(a.hurtboxes.iter().all(|c| c.a.is_finite() && c.b.is_finite() && c.r > 0.0), "{}", def.name);
        }
        for (i, mv) in def.moves.iter().enumerate() {
            let name = format!("{} {}", def.name, mv.name);
            assert_eq!(def.animations[def.move_animation(i as u8)].frames, mv.total, "{name}");
            assert!(mv.events.is_sorted_by_key(|e| e.frame), "{name}");
            for h in &mv.hitboxes {
                let frames = if mv.kind == MoveKind::Throw { 1 } else { usize::from(h.frames.1 - h.frames.0) + 1 };
                assert_eq!(h.shapes.len(), frames, "{name}");
                assert!(h.shapes.iter().all(|c| c.a.is_finite() && c.b.is_finite()), "{name}");
            }
            let acts = !mv.hitboxes.is_empty()
                || mv.events.iter().any(|e| {
                    matches!(
                        e.kind,
                        EventKind::Projectile { .. } | EventKind::Counter { .. } | EventKind::Reflect { .. }
                    )
                });
            assert!(acts, "{name} does nothing");
            for e in &mv.events {
                if let EventKind::Projectile { id, .. } = e.kind {
                    assert!(usize::from(id) < def.projectiles.len(), "{name}");
                }
            }
        }
        let grab = &def.moves[Slot::Grab as usize];
        assert!(grab.hitboxes.iter().all(|h| h.kind == HitKind::Grab));
    }
}

/// Everything a clip can swing. A fighter has only some of them.
const POINTS: [&str; 22] = [
    "near",
    "far",
    "elbow",
    "farElbow",
    "foot",
    "farFoot",
    "knee",
    "farKnee",
    "hip",
    "body",
    "chest",
    "head",
    "tail",
    "tailMid",
    "tailRoot",
    "bell",
    "bellLip",
    "bellCrown",
    "horn",
    "hornN",
    "brow",
    "belly",
];

#[test]
fn every_hitbox_is_on_a_limb_that_the_player_sees() {
    // The move here comes out of an idle, so a tail or a bell does not hang exactly as in the baked shapes.
    const SLACK: f32 = 2.0;
    let content = common::load();
    let mut stray = Vec::new();
    for (def, look) in content.game.fighters.iter().zip(&content.fighters) {
        let mut pose = rig::Pose::default();
        for (i, mv) in def.moves.iter().enumerate().filter(|(_, m)| m.kind != MoveKind::Throw) {
            let mut puppet = rig::Puppet::new(&look.rig, &content.atlas);
            let mut show = |anim: usize, frame: u16, puppet: &mut rig::Puppet| {
                look.sample(sim::state::Pose { anim, frame: f32::from(frame) }, &mut pose);
                let ground = (!look.rig.clip_info(look.clips[anim]).air).then_some(0.0);
                let motion = rig::Motion { position: [0.0, 0.0], facing: 1.0, ground };
                puppet.step(&look.rig, &pose, &motion, 1.0 / 60.0);
                pose
            };
            (1..30).for_each(|frame| _ = show(Anim::Idle as usize, frame, &mut puppet));
            for frame in 1..=mv.total {
                let pose = show(def.move_animation(i as u8), frame, &mut puppet);
                for h in mv.hitboxes.iter().filter(|h| (h.frames.0..=h.frames.1).contains(&frame)) {
                    let shape = &h.shapes[usize::from(frame - h.frames.0)];
                    let distance = POINTS
                        .iter()
                        .filter_map(|name| puppet.point(&look.rig, &pose, name))
                        .map(|p| vec2(p[0] / rig::PAINT_PER_UNIT, -p[1] / rig::PAINT_PER_UNIT))
                        .map(|p| segment_distance(p, *shape) - shape.r)
                        .fold(f32::MAX, f32::min);
                    if distance > SLACK {
                        stray.push(format!("{} {} frame {frame}: {distance} units away", def.name, mv.name));
                    }
                }
            }
        }
    }
    assert!(stray.is_empty(), "{stray:#?}");
}

fn segment_distance(p: Vec2, s: Capsule) -> f32 {
    let along = s.b - s.a;
    let length = along.dot(along);
    let t = if length > 0.0 { ((p - s.a).dot(along) / length).clamp(0.0, 1.0) } else { 0.0 };
    (p - s.a.lerp(s.b, t)).length()
}

/// Online play compares this number first, and every machine must compute the same one. It changes with any clip, move
/// or stage: after such a change, copy the new value here. If nothing changed, some arithmetic is not deterministic.
#[test]
fn the_fingerprint_only_changes_with_the_data() {
    let content = common::load();
    assert_eq!(content.hash, common::load().hash, "loading twice gives two different results");
    assert_eq!(content.hash, 0x3709_34a7_434c_74af, "new fingerprint {:#018x}", content.hash);
}

// ---------------------------------------------------------------- broken files

/// A copy of the data that a test can damage.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        // Leftovers in the target folder are harmless.
        _ = fs::remove_dir_all(&self.0);
    }
}

impl Copy {
    fn new(name: &str) -> Copy {
        // One folder per process: two test runs at once must not repair each other's files.
        let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
        for folder in ["data", "data/fighters", "data/stages", "data/clips", "assets"] {
            fs::create_dir_all(to.join(folder)).expect("a folder to copy to");
            for entry in fs::read_dir(common::root().join(folder)).expect("the data") {
                let path = entry.expect("a readable folder").path();
                if path.extension().is_some_and(|e| e == "ron") {
                    let name = path.file_name().expect("a file name");
                    fs::copy(&path, to.join(folder).join(name)).expect("a copy");
                }
            }
        }
        Copy(to)
    }

    /// Replaces the first `from` that comes after `section`, and loads the result.
    fn damage(&self, file: &str, section: &str, from: &str, to: &str) -> Error {
        let path = self.0.join(file);
        let text = fs::read_to_string(&path).expect("a copied file");
        let start = text.find(section).unwrap_or_else(|| panic!("{section} is not in {file}"));
        let at = start + text[start..].find(from).unwrap_or_else(|| panic!("{from} is not after {section}"));
        fs::write(&path, format!("{}{to}{}", &text[..at], &text[at + from.len()..])).expect("a damaged file");
        let Err(error) = content::load(&self.0) else { panic!("{from:?} became {to:?} in {file} and was accepted") };
        fs::write(&path, text).expect("a repaired file");
        assert_eq!(error.file, path);
        error
    }
}

#[test]
fn errors_name_the_file_and_the_field() {
    let copy = Copy::new("errors");
    content::load(&copy.0).unwrap_or_else(|e| panic!("the copy is already broken: {e}"));
    let roster = fs::read_to_string(copy.0.join("data/roster.ron")).expect("the roster");
    let id = roster.split('"').nth(1).expect("a first fighter").to_owned();
    let fighter = format!("data/fighters/{id}.ron");
    let cases = [
        ("weight:", "weight: ", "weight: -", "attributes.weight"),
        ("id: \"SmashForward\"", "point: \"", "point: \"no_", "moves.SmashForward.hits[0].point"),
        ("id: \"SmashForward\"", "clip: \"", "clip: \"no_", "moves.SmashForward.clip"),
        ("id: \"SmashForward\"", "frames: (", "frames: (90", "moves.SmashForward.hits[0].frames"),
        ("id: \"SmashForward\"", "radius: ", "radius: -", "moves.SmashForward.hits[0].radius"),
        ("id: \"SmashForward\"", "charge: ", "charge: 9", "moves.SmashForward.charge"),
        ("id: \"AirBack\"", "autocancel: (4", "autocancel: (30", "moves.AirBack.autocancel"),
        ("id: \"AirBack\"", "angle: 361", "angle: 999", "moves.AirBack.hits[0].hit.angle"),
        ("id: \"TiltUp\"", "TiltUp", "TiltDown", "moves.TiltDown"),
        ("id: \"TiltUp\"", "TiltUp", "Unknown", "moves.TiltUp"),
        ("id: \"Jab\"", "next: \"", "next: \"no_", "moves.Jab.follow_up.next"),
        ("id: \"SpecialSide\"", "Velocity(x: 5", "Velocity(x: 50", "moves.SpecialSide.events[3]"),
        (
            "id: \"SpecialSide\"",
            "OnGround(Velocity(x: 5, y: 0))",
            "OnGround(InAir(Flip))",
            "moves.SpecialSide.events[3]",
        ),
        ("palettes:", "pigment: \"", "pigment: \"no_", "palettes[0].pigment"),
    ];
    for (section, from, to, field) in cases {
        let error = copy.damage(&fighter, section, from, to);
        assert_eq!(error.field, field, "{error}");
    }
    // A typo in a field name points at its line.
    let error = copy.damage(&fighter, "id: \"TiltUp\"", "total:", "totl:");
    assert!(error.field.starts_with("line ") && error.message.contains("totl"), "{error}");

    let stage = roster.split('"').filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric())).nth(2);
    let stage = format!("data/stages/{}.ron", stage.expect("a first stage"));
    let error = copy.damage(&stage, "ledges:", "corner: (-80", "corner: (-79");
    assert_eq!(error.field, "ledges[0].corner");
    let error = copy.damage(&stage, "sprites:", "part: \"", "part: \"no_");
    assert_eq!(error.field, "sprites[0].part");
    let error = copy.damage(&stage, "spawns:", ", 0)", ", 3)");
    assert_eq!(error.field, "spawns[0]");
}

#[test]
fn a_missing_file_is_named() {
    let error = content::load(Path::new("/nowhere")).expect_err("there is nothing there");
    assert_eq!(error.file, Path::new("/nowhere/data/roster.ron"));
}
