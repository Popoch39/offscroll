//! Captures and benchmarks without a window.

use crate::app::{App, Go};
use crate::bout::{Bout, Plan};
use crate::cli::{FighterOptions, MatchOptions};
use crate::devices::Devices;
use crate::pages::{Outcome, Page, Play};
use crate::report::{Report, Ticks};
use crate::settings::Store;
use crate::{setup, speaker};
use draw::DrawList;
use input::Layout;
use render::Renderer;
use std::path::Path;
use std::time::{Duration, Instant};

pub const SCENES: [&str; 15] = [
    "title", "menu", "rules", "select", "stages", "options", "controls", "online", "replays", "versus", "match",
    "training", "pause", "results", "wipe",
];

const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);

fn start(size: (u32, u32)) -> Result<(App, Renderer), String> {
    let (content, image) = setup::load()?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let renderer =
        pollster::block_on(Renderer::new(&instance, None, [size.0, size.1], &image)).map_err(|e| e.to_string())?;
    let (control, _) = speaker::open(None);
    let app = App::new(content, Store::in_memory(), Devices::new(Layout::Qwerty), control, 1);
    Ok((app, renderer))
}

fn demo(app: &App, lineup: Option<&MatchOptions>, fighters: usize, stocks: u8, time: u16) -> Result<Plan, String> {
    if let Some(lineup) = lineup {
        return setup::plan(lineup, &app.shared);
    }
    let count = app.shared.content.fighters.len().max(1);
    let fighters =
        (0..fighters).map(|i| FighterOptions { fighter: (i % count).to_string(), cpu: Some(9), palette: None });
    let options =
        MatchOptions { fighters: fighters.collect(), stage: None, stocks: Some(stocks), time: Some(time), seed: 3 };
    setup::plan(&options, &app.shared)
}

/// Runs the page as if `ticks` frames had passed at 60 fps.
fn play(app: &mut App, list: &mut DrawList, size: [f32; 2], ticks: u32) {
    for _ in 0..ticks {
        // One nanosecond more than a tick, so that every frame holds exactly one.
        app.update(FRAME + Duration::from_nanos(1), &mut |_| {});
        // Drawing moves the camera and the effects too.
        app.draw(list, size, FRAME.as_secs_f32());
    }
}

pub fn screenshot(
    path: &Path,
    scene: &str,
    tick: Option<u32>,
    lineup: Option<&MatchOptions>,
    size: (u32, u32),
) -> Result<(), String> {
    if !SCENES.contains(&scene) {
        return Err(format!("unknown scene {scene}: there are {}", SCENES.join(", ")));
    }
    let (mut app, mut renderer) = start(size)?;
    let mut list = DrawList::new();
    let pixels = [size.0 as f32, size.1 as f32];
    let mut ticks = tick.unwrap_or(90);
    match scene {
        "menu" => app.open(Go::Menu),
        "rules" => app.open(Go::Rules),
        "select" | "stages" => {
            app.open(Go::Select { training: false });
            if scene == "stages" {
                app.open(Go::Stages);
            }
        }
        "options" => app.open(Go::Options),
        "controls" => app.open(Go::Controls),
        "online" => app.open(Go::Online),
        "replays" => app.open(Go::Replays),
        "versus" => {
            ticks = tick.unwrap_or(45);
            let plan = demo(&app, lineup, 2, 3, 420)?;
            app.open(Go::Fight(Box::new(plan)));
        }
        "match" | "pause" => {
            ticks = tick.unwrap_or(900);
            let mut page = Play::local(&app.shared, demo(&app, lineup, 4, 3, 420)?);
            if scene == "pause" {
                play_page(&mut app, &mut page, &mut list, pixels, ticks);
                page.open_pause();
                ticks = 30;
            }
            app.show(Box::new(page), None);
        }
        "training" => {
            let mut plan = demo(&app, lineup, 2, 3, 0)?;
            plan.setup.rules.training = true;
            ticks = tick.unwrap_or(400);
            let mut page = Play::local(&app.shared, plan);
            page.show_boxes();
            app.show(Box::new(page), None);
        }
        "results" => {
            let plan = demo(&app, lineup, 4, 1, 60)?;
            let data = &app.shared.content.game;
            let mut bout = Bout::new(data, plan, Some(app.shared.fingerprint));
            while bout.tick(data, |_, _| sim::Input::default()) {}
            let replay = bout.finished_replay();
            let outcome = Outcome { plan: bout.plan.clone(), state: bout.state, replay, online: false };
            app.open(Go::Results(Box::new(outcome)));
        }
        "wipe" => {
            app.open(Go::Menu);
            app.go(Go::Options);
            ticks = tick.unwrap_or(7);
        }
        _ => app.open(Go::Title),
    }
    play(&mut app, &mut list, pixels, ticks);
    let image = pollster::block_on(renderer.capture(&list)).map_err(|e| e.to_string())?;
    renderer.check().map_err(|e| e.to_string())?;
    image.write_png(path).map_err(|e| e.to_string())
}

fn play_page(app: &mut App, page: &mut Play, list: &mut DrawList, size: [f32; 2], ticks: u32) {
    for i in 0..ticks {
        let dt = FRAME.as_secs_f32();
        let mut time =
            crate::app::Time { elapsed: FRAME + Duration::from_nanos(1), dt, age: i as f32 * dt, pump: &mut |_| {} };
        page.update(&mut app.shared, &mut time);
        let canvas = crate::app::Canvas { size, age: i as f32 * dt, clock: i as f32 * dt, dt };
        page.draw(&mut app.shared, list, &canvas);
    }
}

/// Four CPUs, drawn as fast as the GPU allows, at a steady 144 simulated frames per second.
pub fn bench(seconds: u32, size: (u32, u32)) -> Result<(), String> {
    let (mut app, mut renderer) = start(size)?;
    app.shared.timings = Some(Ticks::new(seconds as usize * 60 * 20 + 600));
    let page = Play::local(&app.shared, setup::bench_plan(&app.shared.content));
    app.show(Box::new(page), None);
    let target = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("bench"),
        size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: renderer.format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    let step = Duration::from_secs(1) / 144;
    let mut report = Report::new(seconds);
    let mut list = DrawList::new();
    let pixels = [size.0 as f32, size.1 as f32];
    let begin = Instant::now() + Duration::from_secs(1);
    loop {
        let start = Instant::now();
        app.update(step, &mut |_| {});
        let updated = Instant::now();
        app.draw(&mut list, pixels, step.as_secs_f32());
        let drawn = Instant::now();
        renderer.render(&list, &view);
        let submitted = Instant::now();
        renderer.wait();
        if start >= begin {
            report.cpu.push(submitted - start);
            report.draw.push(drawn - updated);
            report.submit.push(submitted - drawn);
            report.frame.push(start.elapsed());
            report.push_gpu(renderer.gpu_time());
        }
        if start >= begin + Duration::from_secs(seconds.into()) {
            break;
        }
    }
    renderer.check().map_err(|e| e.to_string())?;
    let title = format!("offscreen {}x{}, 4 CPU fighters, {}", size.0, size.1, renderer.adapter().get_info().name);
    report.conclude(&title, app.shared.timings.as_ref())
}
