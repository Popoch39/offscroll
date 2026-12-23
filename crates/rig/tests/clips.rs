//! Every clip of every fighter in data/clips, as the game plays it.

use rig::{Pose, Rig};

const FIGHTERS: [&str; 3] = ["zibel", "ghanta", "brame"];

fn load(fighter: &str) -> Rig {
    let read =
        |file: String| std::fs::read_to_string(format!("{}/../../data/clips/{file}", env!("CARGO_MANIFEST_DIR")));
    let mut rig = Rig::parse(&read(format!("{fighter}.ron")).unwrap()).unwrap();
    rig.extend(&read(format!("{fighter}_extra.ron")).unwrap()).unwrap();
    rig
}

#[test]
fn clips_have_no_visible_flaw() {
    let mut flaws = Vec::new();
    for fighter in FIGHTERS {
        let rig = load(fighter);
        for (name, clip) in rig.clips() {
            flaws.extend(rig.flaws(clip).into_iter().map(|f| format!("{fighter} {name}: {f}")));
        }
    }
    assert!(flaws.is_empty(), "\n{}", flaws.join("\n"));
}

#[test]
fn every_pose_of_a_fighter_has_the_same_number_of_hurtboxes() {
    for fighter in FIGHTERS {
        let rig = load(fighter);
        let (mut pose, mut count) = (Pose::default(), None);
        for (name, clip) in rig.clips() {
            for tick in 0..rig.clip_info(clip).len {
                let mut boxes = Vec::new();
                rig.sample(clip, tick.into(), &mut pose);
                rig.hurtboxes(&pose, &mut boxes);
                assert_eq!(boxes.len(), *count.get_or_insert(boxes.len()), "{fighter} {name} tick {tick}");
                assert!(boxes.iter().all(|(a, b, r)| a.iter().chain(b).all(|v| v.is_finite()) && *r > 0.0), "{name}");
            }
        }
    }
}

/// The simulation puts a fighter that attacks from the ledge on the stage at once, so the clip has to start where the
/// body hung: `ledge_hang` of data/fighters away from the corner, itself 3 units behind the feet.
#[test]
fn an_attack_from_the_ledge_starts_where_the_fighter_hung() {
    for (fighter, hang) in [("zibel", [2.25, 10.88]), ("ghanta", [3.0, 14.25]), ("brame", [2.63, 12.75])] {
        let rig = load(fighter);
        let moved = [(3.0 + hang[0]) * rig::PAINT_PER_UNIT, -hang[1] * rig::PAINT_PER_UNIT];
        for point in ["near", "far", "hip", "head"] {
            let at = |clip: &str, tick| {
                let mut pose = Pose::default();
                rig.sample(rig.clip(clip).unwrap(), tick, &mut pose);
                rig.point(&pose, point).unwrap()
            };
            let (from, to) = (at("ledge_hang", 0.0), at("ledge_attack", 0.0));
            let gap = [0, 1].map(|i| to[i] + moved[i] - from[i]);
            // The first frame already climbs.
            assert!(gap[0].abs() < 120.0 && gap[1].abs() < 120.0, "{fighter}: {point} jumps by {gap:?}");
        }
    }
}
