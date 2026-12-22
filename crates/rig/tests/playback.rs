//! Springs at any frame rate, and what a clip author reads after a mistake.

use draw::Atlas;
use rig::{Motion, Pose, Puppet, Rig};

fn read(file: &str) -> String {
    std::fs::read_to_string(format!("{}/../../{file}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Plays a clip while the fighter runs, then returns where its loose part is.
fn play(rig: &Rig, atlas: &Atlas, clip: &str, point: &str, frames_per_second: f32) -> [f32; 2] {
    let clip = rig.clip(clip).unwrap();
    let mut puppet = Puppet::new(rig, atlas);
    let mut pose = Pose::default();
    for frame in 0..=(0.4 * frames_per_second) as u32 {
        let seconds = frame as f32 / frames_per_second;
        rig.sample(clip, seconds * 60.0, &mut pose);
        let motion = Motion { position: [seconds * 1500.0, -900.0], facing: 1.0, ground: None };
        puppet.step(rig, &pose, &motion, 1.0 / frames_per_second);
    }
    puppet.point(rig, &pose, point).unwrap()
}

#[test]
fn springs_swing_the_same_at_any_frame_rate() {
    let atlas = Atlas::parse(&read("assets/atlas.ron")).unwrap();
    for (fighter, clip, point) in [("zibel", "dair", "tail"), ("ghanta", "fsmash", "bell")] {
        let rig = Rig::parse(&read(&format!("data/clips/{fighter}.ron"))).unwrap();
        let expected = play(&rig, &atlas, clip, point, 240.0);
        for rate in [60.0, 120.0, 480.0] {
            let at = play(&rig, &atlas, clip, point, rate);
            let gap = (at[0] - expected[0]).abs().max((at[1] - expected[1]).abs());
            assert!(gap < 20.0, "{fighter} at {rate} fps: {at:?}, {gap} from {expected:?}");
        }
    }
}

#[test]
fn a_long_pause_does_not_break_the_springs() {
    let atlas = Atlas::parse(&read("assets/atlas.ron")).unwrap();
    let rig = Rig::parse(&read("data/clips/zibel.ron")).unwrap();
    let mut puppet = Puppet::new(&rig, &atlas);
    let mut pose = Pose::default();
    rig.sample(rig.clip("idle").unwrap(), 0.0, &mut pose);
    for dt in [0.0, 30.0, f32::NAN, f32::INFINITY, -1.0, 1.0 / 144.0] {
        for x in [0.0, 1e6] {
            puppet.step(&rig, &pose, &Motion { position: [x, 0.0], facing: -1.0, ground: Some(0.0) }, dt);
            let tail = puppet.point(&rig, &pose, "tail").unwrap();
            assert!(tail.iter().all(|v| v.abs() < 1200.0), "after {dt} s: {tail:?}");
        }
    }
}

#[test]
fn mistakes_in_a_clip_file_say_where_they_are() {
    let main = read("data/clips/zibel.ron");
    let error = |clips: &str| {
        let mut rig = Rig::parse(&main).unwrap();
        rig.extend(&format!("(skeleton: zibel, {clips})")).expect_err(clips)
    };
    for (clips, expected) in [
        ("clips: {\"poke\": (len: 9, keys: [(4, (elbow: 3))])}", vec!["poke", "4", "elbow"]),
        ("clips: {\"poke\": (len: 9, keys: [(12, (nA: 3))])}", vec!["poke", "12"]),
        ("clips: {\"poke\": (len: 9, keys: [(4, (face: \"headRoar\"))])}", vec!["poke", "4", "headRoar"]),
        ("clips: {\"poke\": (len: 9, keys: [(4, (like: \"nowhere\"))])}", vec!["poke", "4", "nowhere"]),
        ("clips: {\"idle\": (len: 9, keys: [])}", vec!["idle", "twice"]),
        ("aliases: {\"poke\": (clip: \"nothing\")}", vec!["poke", "nothing"]),
        ("clips: {\"poke\": (len: 9, keys: [(4, (nA: 3), bounce)])}", vec!["line 1", "bounce"]),
    ] {
        let message = error(clips);
        assert!(expected.iter().all(|e| message.contains(e)), "{clips}\n  says: {message}");
    }
    let wrong_rig = Rig::parse(&main).unwrap().extend("(skeleton: ghanta)").unwrap_err();
    assert!(wrong_rig.contains("skeleton"), "{wrong_rig}");
}
