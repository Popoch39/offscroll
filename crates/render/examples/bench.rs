//! Measures a heavy frame at 2560x1440 without a window. Run it with --release.
//!
//! cargo run --release -p render --example bench -- [frames] [assets]

mod support;

use std::path::PathBuf;
use std::time::Instant;

use draw::DrawList;

const SIZE: [u32; 2] = [2560, 1440];

/// Average, and average of the slowest 1%, in milliseconds.
fn summary(name: &str, samples: &mut [f64]) {
    samples.sort_by(f64::total_cmp);
    let mean = |s: &[f64]| s.iter().sum::<f64>() / s.len().max(1) as f64;
    let slowest = &samples[samples.len() - samples.len().div_ceil(100)..];
    println!("{name:<28} average {:6.3} ms   1% low {:6.3} ms", mean(samples), mean(slowest));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let frames: usize = args.next().map_or(Ok(2000), |n| n.parse())?;
    let assets = args.next().map_or(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets")), PathBuf::from);
    let (atlas, mut renderer) = support::open(&assets, SIZE)?;
    let info = renderer.adapter().get_info();
    println!("{} ({:?}), {}x{}", info.name, info.backend, SIZE[0], SIZE[1]);

    let target = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("bench"),
        size: wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: renderer.format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    let mut scene = support::scene::Scene::new(&atlas);
    let mut list = DrawList::new();
    let (mut build, mut submit, mut gpu, mut total) = (vec![], vec![], vec![], vec![]);
    let mut quads = 0;
    let warm_up = 60;
    for frame in 0..frames + warm_up {
        let start = Instant::now();
        scene.draw(&atlas, &mut list, SIZE.map(|v| v as f32), frame as f32 / 144.0);
        let built = Instant::now();
        renderer.render(&list, &view);
        let submitted = Instant::now();
        renderer.wait();
        let done = Instant::now();
        let gpu_time = renderer.gpu_time();
        if frame < warm_up {
            continue;
        }
        quads = quads.max(list.quads());
        build.push((built - start).as_secs_f64() * 1e3);
        submit.push((submitted - built).as_secs_f64() * 1e3);
        total.push((done - start).as_secs_f64() * 1e3);
        gpu.extend(gpu_time.map(|t| t.as_secs_f64() * 1e3));
    }
    renderer.check()?;
    println!("{frames} frames, up to {quads} quads");
    summary("CPU: build the draw list", &mut build);
    summary("CPU: upload and submit", &mut submit);
    if gpu.is_empty() {
        println!("this GPU has no timestamp queries");
    } else {
        summary("GPU", &mut gpu);
    }
    summary("whole frame, no overlap", &mut total);
    Ok(())
}
