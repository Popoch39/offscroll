//! GPU time and upload time of real match frames at 2560x1440, comparable even on a busy machine.
//!
//!     cargo run --release -p view --example gpu_cost -- [showings]

use std::error::Error;
use std::path::Path;
use std::time::{Duration, Instant};

use ai::Cpu;
use draw::DrawList;
use render::{AtlasImage, Renderer};
use sim::events::Events;
use sim::{Entrant, MatchSetup, Rules};
use view::{Overlay, View};

const SIZE: [u32; 2] = [2560, 1440];
const TICKS: usize = 3600;
/// One frame out of this many is kept.
const EVERY: usize = 12;

fn main() -> Result<(), Box<dyn Error>> {
    // Each frame is drawn this many times and keeps its best time, which leaves out what other programs do.
    let showings: usize = std::env::args().nth(1).map_or(Ok(12), |a| a.parse())?;
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let content = content::load(root)?;
    let pages = AtlasImage::load(&content.atlas, &root.join("assets"))?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let mut renderer = pollster::block_on(Renderer::new(&instance, None, SIZE, &pages))?;
    let target = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("gpu cost"),
        size: wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: renderer.format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target = target.create_view(&Default::default());

    for stage in 0..content.stages.len() {
        let entrants = std::array::from_fn(|i| Some(Entrant { fighter: i as u8 % 2, ..Entrant::default() }));
        let rules = Rules { stocks: 99, final_smash: true, ..Rules::default() };
        let mut state = sim::new_match(&content.game, &MatchSetup { stage: stage as u8, rules, entrants, seed: 5 });
        let mut players: [Cpu; 4] = std::array::from_fn(|i| Cpu::new(9, i as u64 + 1));
        let mut view = View::new(&content, &state, &Default::default());
        let (mut list, mut events, mut film) = (DrawList::new(), Events::default(), Vec::new());
        for tick in 0..TICKS {
            let held = std::array::from_fn(|i| players[i].think(&content.game, &state, i as u8));
            events.clear();
            sim::step(&content.game, &mut state, &held, &mut events);
            view.tick(&content, &state, events.as_slice());
            view.frame(&content, 1.0, 1.0 / 60.0, SIZE.map(|v| v as f32), &Overlay::default(), &mut list);
            if tick % EVERY == 0 {
                film.push(list.clone());
            }
        }
        let mut gpu = vec![Duration::MAX; film.len()];
        let mut submit = gpu.clone();
        for _ in 0..showings {
            for ((list, gpu), submit) in film.iter().zip(&mut gpu).zip(&mut submit) {
                let start = Instant::now();
                renderer.render(list, &target);
                *submit = start.elapsed().min(*submit);
                renderer.wait();
                *gpu = renderer.gpu_time().ok_or("this GPU has no timestamp queries")?.min(*gpu);
            }
        }
        renderer.check()?;
        let quads = film.iter().map(DrawList::quads);
        let average = quads.clone().sum::<usize>() / film.len();
        let most = quads.max().unwrap_or_default();
        println!("{}: {} frames, {average} quads on average, {most} at most", content.stages[stage].title, film.len());
        for (name, mut times) in [("gpu", gpu), ("submit", submit)] {
            times.sort_unstable();
            let us = |share: f64| times[((times.len() - 1) as f64 * share) as usize].as_secs_f64() * 1e6;
            println!("  {name:<7} median {:.0} us, 99% {:.0} us, worst {:.0} us", us(0.5), us(0.99), us(1.0));
        }
    }
    Ok(())
}
