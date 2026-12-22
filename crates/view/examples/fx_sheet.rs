//! Films every effect of a match on a staged scene, one folder of pictures for each.
//!
//!     cargo run --profile play -p view --example fx_sheet -- <folder> [scene]
//!
//! `tools/fx/film.sh` turns them into the videos of `tools/fx/index.html`.

use std::error::Error;
use std::path::Path;

use draw::DrawList;
use render::{AtlasImage, Renderer};
use sim::data::Effect;
use sim::events::{Events, Knockout};
use sim::{Action, Entrant, Event, Fighter, Input, MatchSetup, MatchState, Phase, Rules, Vec2, vec2};
use view::{Overlay, PlayerLook, View};

const SIZE: [u32; 2] = [1280, 720];
/// Ticks filmed, and the one on which the effect starts.
const LENGTH: u32 = 130;
const START: u32 = 6;

/// Changes the match on each tick, counted from the start of the effect, and says what happened.
type Script = fn(u32, &mut MatchState, &mut Events);

const SCENES: [(&str, Script); 26] = [
    ("hit-light", |t, s, e| hit(t, s, e, Blow { knockback: 40.0, damage: 4.0, ..Blow::default() })),
    ("hit-medium", |t, s, e| hit(t, s, e, Blow { knockback: 95.0, damage: 11.0, ..Blow::default() })),
    ("hit-strong", |t, s, e| hit(t, s, e, Blow { knockback: 160.0, damage: 18.0, ..Blow::default() })),
    ("hit-finisher", |t, s, e| hit(t, s, e, Blow { lethal: true, ..Blow::default() })),
    ("hit-slash", |t, s, e| hit(t, s, e, Blow { effect: Effect::Slash, ..Blow::default() })),
    ("hit-electric", |t, s, e| hit(t, s, e, Blow { effect: Effect::Electric, ..Blow::default() })),
    ("hit-toll", |t, s, e| hit(t, s, e, Blow { effect: Effect::Toll, ..Blow::default() })),
    ("ko-side", |t, s, e| knock_out(t, s, e, Knockout::Side)),
    ("ko-bottom", |t, s, e| knock_out(t, s, e, Knockout::Bottom)),
    ("ko-top", |t, s, e| knock_out(t, s, e, Knockout::Top)),
    ("ko-star", |t, s, e| knock_out(t, s, e, Knockout::Star)),
    ("ko-screen", |t, s, e| knock_out(t, s, e, Knockout::Screen)),
    ("shield", |t, _, e| once(t, e, Event::Shielded { attacker: 0, victim: 1, at: vec2(4.0, 9.0), damage: 14.0 })),
    ("parry", |t, _, e| once(t, e, Event::Parried { attacker: 0, victim: 1, at: vec2(4.0, 9.0) })),
    ("clank", |t, _, e| once(t, e, Event::Clanked { at: vec2(2.0, 9.0), damage: 12.0 })),
    ("shield-break", |t, _, e| once(t, e, Event::ShieldBroken { fighter: 1, at: vec2(10.0, 8.0) })),
    ("slam", |t, s, e| {
        if t == 0 {
            s.fighters[1].action = Action::Hitstun;
        }
        once(t, e, Event::Bounced { fighter: 1, at: vec2(10.0, 0.0), speed: 3.0 });
    }),
    ("landing", |t, _, e| once(t, e, Event::Landed { fighter: 0, at: vec2(-10.0, 0.0), hard: true })),
    ("dash", |t, _, e| once(t, e, Event::Dashed { fighter: 0, at: vec2(-10.0, 0.0) })),
    ("air-jump", |t, _, e| once(t, e, Event::Jumped { fighter: 0, at: vec2(-10.0, 12.0), in_air: true })),
    ("hit-monster", |t, s, e| {
        s.fighters[1].percent = 160.0;
        hit(t, s, e, Blow { knockback: 380.0, damage: 24.0, ..Blow::default() });
    }),
    // The simulation plays these: slow and fresh, then fast and battered.
    ("spike-slow", |t, s, _| throw(t, s, vec2(10.0, 40.0), vec2(0.3, -3.2), 10.0)),
    ("spike-fast", |t, s, _| throw(t, s, vec2(4.0, 40.0), vec2(2.0, -8.0), 150.0)),
    ("ko-slow", |t, s, _| throw(t, s, vec2(215.0, 40.0), vec2(3.0, 0.5), 20.0)),
    ("ko-fast", |t, s, _| throw(t, s, vec2(170.0, 40.0), vec2(10.0, 0.5), 170.0)),
    // Played with the stick: see `main`.
    ("run", |_, _, _| {}),
];
/// Ticks the heavy fighter runs for, before the edge of the stage.
const RUN: u32 = 45;

struct Blow {
    knockback: f32,
    damage: f32,
    effect: Effect,
    lethal: bool,
}

impl Default for Blow {
    fn default() -> Blow {
        Blow { knockback: 200.0, damage: 20.0, effect: Effect::Normal, lethal: false }
    }
}

fn once(t: u32, events: &mut Events, event: Event) {
    if t == 0 {
        events.push(event);
    }
}

fn hit(t: u32, state: &mut MatchState, events: &mut Events, blow: Blow) {
    if t > 0 {
        return;
    }
    let Blow { knockback, damage, effect, lethal } = blow;
    let hitlag = (damage * 0.65 + 6.0) as u16 + if lethal { 8 } else { 0 };
    let [a, v, ..] = &mut state.fighters;
    a.hitlag = hitlag;
    v.start_late(Action::Hitstun, sim::knockback::hitstun(knockback, 0.0, false));
    (v.hitlag, v.floor, v.tumble) = (hitlag, sim::NONE, sim::knockback::causes_tumble(knockback));
    v.launch = vec2(0.77, 0.64) * (knockback * 0.03);
    v.launch_speed = v.launch.length();
    v.launch_decay = sim::knockback::launch_decay(v.launch);
    v.clock = sim::knockback::HitstunClock::tumble(knockback, 0.0);
    let at = vec2(6.0, 9.0);
    events.push(Event::Hit {
        attacker: 0,
        victim: 1,
        at,
        damage,
        knockback,
        angle: 40.0,
        effect,
        hitlag,
        lethal,
        signed: false,
    });
}

/// Launches the second fighter from a place, and lets the simulation do the rest.
fn throw(t: u32, state: &mut MatchState, from: Vec2, launch: Vec2, percent: f32) {
    if t > 0 {
        return;
    }
    let f: &mut Fighter = &mut state.fighters[1];
    f.start_late(Action::Hitstun, 90);
    (f.pos, f.last_pos, f.floor, f.tumble, f.percent) = (from, from, sim::NONE, true, percent);
    (f.launch, f.launch_speed) = (launch, launch.length());
    f.launch_decay = sim::knockback::launch_decay(launch);
}

fn knock_out(t: u32, state: &mut MatchState, events: &mut Events, kind: Knockout) {
    if t > 0 {
        return;
    }
    let blast = state_blast();
    let f: &mut Fighter = &mut state.fighters[1];
    f.floor = sim::NONE;
    let (at, action) = match kind {
        Knockout::Side => (vec2(blast[0], 40.0), Action::Dead),
        Knockout::Bottom => (vec2(30.0, blast[1]), Action::Dead),
        Knockout::Top => (vec2(30.0, blast[2]), Action::Dead),
        Knockout::Star => (vec2(30.0, blast[2]), Action::StarKo),
        Knockout::Screen => (vec2(30.0, blast[2]), Action::ScreenKo),
    };
    f.start_late(action, sim::consts::STAR_KO_FRAMES);
    f.pos = at;
    events.push(Event::Knockout { fighter: 1, by: 0, at, kind });
}

/// Right, bottom and top of the first stage's blast zone, or close enough for a picture.
fn state_blast() -> [f32; 3] {
    [240.0, -140.0, 192.0]
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("where to write the pictures?")?;
    let only = args.next();
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let content = content::load(root)?;
    let pages = AtlasImage::load(&content.atlas, &root.join("assets"))?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let mut renderer = pollster::block_on(Renderer::new(&instance, None, SIZE, &pages))?;
    for (name, script) in SCENES.iter().filter(|(name, _)| only.as_ref().is_none_or(|o| name.contains(o.as_str()))) {
        let folder = Path::new(&folder).join(name);
        std::fs::create_dir_all(&folder)?;
        let mut entrants = [None; sim::MAX_FIGHTERS];
        for (fighter, slot) in entrants.iter_mut().take(2).enumerate() {
            *slot = Some(Entrant { fighter: fighter as u8, ..Entrant::default() });
        }
        let rules = Rules { training: true, ..Rules::default() };
        let mut state = sim::new_match(&content.game, &MatchSetup { stage: 0, rules, entrants, seed: 3 });
        (state.phase, state.phase_ticks) = (Phase::Fight, 500);
        for (f, (x, facing)) in state.fighters.iter_mut().zip([(-10.0, 1.0), (10.0, -1.0)]) {
            (f.pos, f.last_pos, f.facing) = (vec2(x, 0.0), vec2(x, 0.0), facing);
            (f.action, f.floor) = (Action::Idle, 0);
        }
        let looks = std::array::from_fn(|i| PlayerLook { palette: i as u8, tag: String::new() });
        let mut view = View::new(&content, &state, &looks);
        let (mut list, mut events) = (DrawList::new(), Events::default());
        for tick in 0..LENGTH {
            events.clear();
            let mut inputs = [Input::default(); sim::MAX_FIGHTERS];
            if *name == "run" && (START..START + RUN).contains(&tick) {
                inputs[1].stick = [-127, 0];
            }
            sim::step(&content.game, &mut state, &inputs, &mut events);
            if let Some(t) = tick.checked_sub(START) {
                script(t, &mut state, &mut events);
            }
            view.tick(&content, &state, events.as_slice());
            let size = SIZE.map(|v| v as f32);
            view.frame(&content, 1.0, 1.0 / 60.0, size, &Overlay::default(), &mut list);
            pollster::block_on(renderer.capture(&list))?.write_png(&folder.join(format!("{tick:03}.png")))?;
        }
        renderer.check()?;
        println!("{name}");
    }
    Ok(())
}
