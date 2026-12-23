//! Pictures of the damage plates and the timer at every stage of a match, to judge them side by side.
//!
//!     cargo run -p view --example hud_sheet -- <folder>

use std::error::Error;
use std::path::Path;

use draw::DrawList;
use render::{AtlasImage, Renderer};
use sim::events::Events;
use sim::{Action, Entrant, Input, MatchSetup, Phase, Rules, vec2};
use view::{Overlay, PlayerLook, View};

struct Sheet {
    name: &'static str,
    size: [u32; 2],
    percents: &'static [f32],
    stocks: &'static [u8],
    seconds: u32,
    /// Damage each fighter takes just before the picture.
    hit: f32,
    /// Share of the Final Smash meter, when the rule is on.
    meter: Option<f32>,
}

const SHEETS: [Sheet; 7] = [
    sheet("duel-fresh", &[0.0, 8.4], &[3, 3], 420),
    sheet("duel-late", &[64.3, 127.8], &[1, 2], 95),
    Sheet { hit: 14.0, ..sheet("duel-hit", &[22.0, 96.5], &[2, 3], 200) },
    Sheet { meter: Some(0.6), ..sheet("four-heat", &[18.0, 47.5, 88.2, 156.9], &[3, 2, 1, 3], 10) },
    Sheet { meter: Some(1.0), ..sheet("four-out", &[33.0, 0.0, 111.1, 999.0], &[9, 0, 4, 12], 7) },
    Sheet { size: [1280, 720], ..sheet("small", &[18.0, 47.5, 88.2, 156.9], &[3, 2, 1, 3], 61) },
    Sheet { size: [1280, 960], ..sheet("narrow", &[18.0, 47.5, 188.8], &[3, 2, 1], 61) },
];

const fn sheet(name: &'static str, percents: &'static [f32], stocks: &'static [u8], seconds: u32) -> Sheet {
    Sheet { name, size: [2560, 1440], percents, stocks, seconds, hit: 0.0, meter: None }
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).ok_or("where to write the pictures?")?;
    std::fs::create_dir_all(&folder)?;
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let content = content::load(root)?;
    let pages = AtlasImage::load(&content.atlas, &root.join("assets"))?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    for sheet in &SHEETS {
        let mut renderer = pollster::block_on(Renderer::new(&instance, None, sheet.size, &pages))?;
        let players = sheet.percents.len();
        let entrants =
            std::array::from_fn(|i| (i < players).then(|| Entrant { fighter: i as u8 % 2, ..Entrant::default() }));
        let most = sheet.stocks.iter().copied().max().unwrap_or(3);
        let rules = Rules { stocks: most, time: 420, final_smash: sheet.meter.is_some(), ..Rules::default() };
        let mut state = sim::new_match(&content.game, &MatchSetup { stage: 0, rules, entrants, seed: 3 });
        (state.phase, state.phase_ticks) = (Phase::Fight, 500);
        state.time_left = sheet.seconds * sim::TICKS_PER_SECOND - 20;
        for (i, f) in state.fighters.iter_mut().take(players).enumerate() {
            f.pos = vec2((i as f32 - (players - 1) as f32 * 0.5) * 34.0, 0.0);
            (f.last_pos, f.action, f.floor) = (f.pos, Action::Idle, 0);
            (f.percent, f.stocks) = (sheet.percents[i], sheet.stocks[i]);
            if f.stocks == 0 {
                f.action = Action::Out;
            }
            // Someone else's signature, one stroke further on each fighter.
            if i % 2 == 1 {
                (f.strokes_by, f.strokes) = (0, if i == 1 { 0x0201 } else { 0x04030201 });
            }
            if let Some(share) = sheet.meter {
                f.meter = (share * f32::from(sim::consts::FINAL_SMASH_METER)) as u16;
                f.meter_ready = if share >= 1.0 { 600 } else { 0 };
            }
        }
        let looks = std::array::from_fn(|i| PlayerLook { palette: i as u8 & 2, tag: format!("P{}", i + 1) });
        let mut view = View::new(&content, &state, &looks);
        let (mut list, mut events) = (DrawList::new(), Events::default());
        let size = sheet.size.map(|v| v as f32);
        for tick in 0..90 {
            events.clear();
            if tick == 87 {
                state.fighters.iter_mut().take(players).for_each(|f| f.percent += sheet.hit);
            }
            sim::step(&content.game, &mut state, &[Input::default(); sim::MAX_FIGHTERS], &mut events);
            view.tick(&content, &state, events.as_slice());
            view.frame(&content, 1.0, 1.0 / 60.0, size, &Overlay::default(), &mut list);
        }
        let path = Path::new(&folder).join(format!("{}.png", sheet.name));
        pollster::block_on(renderer.capture(&list))?.write_png(&path)?;
        renderer.check()?;
        println!("{}", sheet.name);
    }
    Ok(())
}
