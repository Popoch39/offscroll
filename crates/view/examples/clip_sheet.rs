//! Pictures of a fighter's clips, frame by frame on one sheet, with the springs running as in the game.
//!
//!     cargo run -p view --example clip_sheet -- <folder> <fighter> [clip,clip,...] [first frame]
//!
//! Without a first frame the pictures are spread over the whole clip. With one, they follow each other from there.

use std::error::Error;
use std::path::Path;

use draw::{DrawList, Transform, View};
use render::{AtlasImage, Renderer};
use rig::{Motion, Pose, Puppet};

const COLUMNS: u32 = 8;
const ROWS: u32 = 3;
const CELL: [f32; 2] = [320.0, 300.0];
/// Pixels per paint unit.
const ZOOM: f32 = 0.2;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("where to write the pictures?")?;
    let fighter = args.next().ok_or("which fighter?")?;
    let only: Vec<String> = args.next().map(|list| list.split(',').map(str::to_owned).collect()).unwrap_or_default();
    let first: Option<u32> = args.next().map(|frame| frame.parse()).transpose()?;
    std::fs::create_dir_all(&folder)?;
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let content = content::load(root)?;
    let index = content.game.fighters.iter().position(|f| f.name.eq_ignore_ascii_case(&fighter));
    let look = &content.fighters[index.ok_or("no fighter has that name")?];
    let pages = AtlasImage::load(&content.atlas, &root.join("assets"))?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let size = [COLUMNS * CELL[0] as u32, ROWS * CELL[1] as u32];
    let mut renderer = pollster::block_on(Renderer::new(&instance, None, size, &pages))?;
    let mut list = DrawList::new();
    for (name, clip) in look.rig.clips().filter(|(name, _)| only.is_empty() || only.iter().any(|o| o == name)) {
        let info = look.rig.clip_info(clip);
        let last = f32::from(info.len) - if info.looping { 0.0 } else { 1.0 };
        let skipped = first.map_or(0, |f| f.saturating_sub(1)).min(u32::from(info.len) - 1);
        let shown = (COLUMNS * ROWS).min(u32::from(info.len) - skipped);
        let mut puppet = Puppet::new(&look.rig, &content.atlas);
        let mut pose = Pose::default();
        let size = size.map(|v| v as f32);
        let zoom = 1.0 / (size[0] / 2560.0).min(size[1] / 1440.0);
        list.begin(View { size, zoom, center: [size[0] * 0.5, size[1] * 0.5], time: 0.0 });
        list.pigments[0] = look.palettes[0].pigment;
        let ground = (!info.air).then_some(0.0);
        let mut show = |tick: f32, puppet: &mut Puppet| {
            look.rig.sample(clip, tick, &mut pose);
            puppet.step(&look.rig, &pose, &Motion { position: [0.0, 0.0], facing: 1.0, ground }, 1.0 / 240.0);
            pose
        };
        let mut played = 0;
        for i in 0..shown {
            let tick = match first {
                Some(_) => (skipped + i) as f32,
                None => last * i as f32 / shown.max(2).saturating_sub(1) as f32,
            };
            while played as f32 / 4.0 < tick {
                show(played as f32 / 4.0, &mut puppet);
                played += 1;
            }
            let pose = show(tick, &mut puppet);
            let corner = [(i % COLUMNS) as f32 * CELL[0], (i / COLUMNS) as f32 * CELL[1]];
            let floor = corner[1] + CELL[1] * if info.air { 0.72 } else { 0.94 };
            let feet = [corner[0] + CELL[0] * 0.42, floor];
            list.transform = Transform::new(feet, 0.0, [ZOOM, ZOOM]);
            puppet.draw(&look.rig, &content.atlas, &pose, &mut list);
        }
        let path = Path::new(&folder).join(format!("{name}.png"));
        pollster::block_on(renderer.capture(&list))?.write_png(&path)?;
        println!("{name}");
    }
    renderer.check()?;
    Ok(())
}
