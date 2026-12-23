//! What the view does to a thrown body, on the real clips.

use rig::{Limp, Pose, Rig};
use std::path::Path;

fn load(name: &str) -> Rig {
    let read = |file: String| {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/clips").join(file)).unwrap()
    };
    let mut rig = Rig::parse(&read(format!("{name}.ron"))).unwrap();
    rig.extend(&read(format!("{name}_extra.ron"))).unwrap();
    rig
}

/// Height of the lowest joint, Y down: positive is under the feet.
fn lowest(rig: &Rig, pose: &Pose) -> f32 {
    ["near", "far", "elbow", "farElbow", "foot", "farFoot", "knee", "farKnee", "hip", "head"]
        .map(|name| rig.point(pose, name).unwrap()[1])
        .into_iter()
        .fold(f32::MIN, f32::max)
}

#[test]
fn limbs_that_whip_down_never_push_the_body_into_the_floor() {
    const DT: f32 = 1.0 / 144.0;
    for name in ["zibel", "ghanta", "brame"] {
        let rig = load(name);
        let clip = rig.clip("launched").unwrap();
        let mut deepest = f32::MIN;
        for frame in 0..72 {
            // Falls fast in this direction, then stops dead.
            let (mut limp, mut pose) = (Limp::default(), Pose::default());
            for step in 0..60 {
                rig.sample(clip, frame as f32, &mut pose);
                limp.step(&mut pose, [0.0, if step < 30 { 9000.0 } else { 0.0 }], 1.0, DT);
                deepest = deepest.max(lowest(&rig, &pose));
                rig.keep_above(&mut pose, 0.0);
                let low = lowest(&rig, &pose);
                assert!(low < 0.0, "{name} sinks by {low} on frame {frame}, step {step}");
            }
        }
        assert!(deepest > 0.0, "{name} stays above the floor on its own: {deepest}");
    }
}
