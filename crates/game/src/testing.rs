//! A tiny game to test the loop, the replays and the match flow without reading `data/`.

use sim::data::{Anim, Animation, Bounds, FighterDef, Floor, MoveDef, Slot, StageDef};
use sim::input::button;
use sim::{GameData, Input, MAX_FIGHTERS, vec2};

pub fn data() -> GameData {
    let fighter = |name: &str| FighterDef {
        name: name.to_string(),
        moves: vec![MoveDef { total: 20, ..MoveDef::default() }; Slot::COUNT],
        animations: vec![Animation { frames: 30, ..Animation::default() }; Anim::COUNT + Slot::COUNT],
        ..FighterDef::default()
    };
    let bounds = |x: f32, y: f32| Bounds { left: -x, right: x, top: y, bottom: -y };
    let spawns = vec![vec2(-40.0, 0.0), vec2(40.0, 0.0), vec2(-15.0, 0.0), vec2(15.0, 0.0)];
    let stage = StageDef {
        name: "test".to_string(),
        floors: vec![Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false }],
        blast: bounds(240.0, 190.0),
        camera: bounds(170.0, 130.0),
        respawns: spawns.clone(),
        spawns,
        ..StageDef::default()
    };
    GameData { fighters: vec![fighter("one"), fighter("two")], stages: vec![stage] }
}

/// Inputs that keep every fighter moving, different for each player.
pub fn busy_inputs(tick: u32) -> [Input; MAX_FIGHTERS] {
    std::array::from_fn(|i| {
        let t = tick / (7 + i as u32 * 3);
        let x = [1.0, 0.0, -1.0, 0.4][(t % 4) as usize];
        let buttons = if t.is_multiple_of(5) { button::JUMP } else { 0 };
        Input::new(vec2(x, 0.0), buttons)
    })
}
