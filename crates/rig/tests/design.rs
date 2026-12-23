//! The clips and the springs move like the design's own runtime. The bake writes the reference values.

use rig::{Pose, Rig};

type Row = (String, String, f32, String, f32, f32);

#[test]
fn poses_and_springs_match_the_design() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let read = |file: &str| std::fs::read_to_string(format!("{root}/{file}")).unwrap();
    let rows: Vec<Row> = ron::from_str(&read("crates/rig/tests/design.ron")).unwrap();
    assert!(rows.len() > 900);
    let mut wrong = Vec::new();
    for fighter in ["zibel", "ghanta", "brame"] {
        let rig = Rig::parse(&read(&format!("data/clips/{fighter}.ron"))).unwrap();
        let mut played = (String::new(), Vec::new());
        for (_, clip, tick, point, x, y) in rows.iter().filter(|r| r.0 == fighter) {
            let id = rig.clip(clip).unwrap();
            let swings = matches!((fighter, point.as_str()), ("zibel", "tail") | ("ghanta", "bell"));
            let at = if swings {
                if played.0 != *clip {
                    played = (clip.clone(), rig.trace(id, point).unwrap());
                }
                played.1[*tick as usize]
            } else {
                let mut pose = Pose::default();
                rig.sample(id, *tick, &mut pose);
                rig.point(&pose, point).unwrap()
            };
            if (at[0] - x).abs().max((at[1] - y).abs()) > 0.5 {
                wrong.push(format!("{fighter} {clip} {tick} {point}: {at:?}, design ({x}, {y})"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), rows.len(), wrong.join("\n"));
}
