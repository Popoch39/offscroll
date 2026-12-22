//! Development tool: paints the clips of every fighter as strips of poses, to judge them side by side.
//!
//!   cargo run -p rig --example contact_sheet -- OUT_DIR             a selection of frames of every clip
//!   cargo run -p rig --example contact_sheet -- OUT_DIR jab1 grab   every frame of these clips
//!   cargo run -p rig --example contact_sheet -- --boxes OUT_DIR jab1   the same with hitboxes and hurtboxes
//!
//! Active frames are tinted, charge frames carry a dot. Springs and trails run as in the game, for a fighter at rest.
//! It prints what `Rig::flaws` finds in each clip. With `--boxes`, moves run at the speed of data/fighters, and their
//! hitboxes are red and hurtboxes yellow, as the simulation has them.
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use content::{Content, FighterLook};
use draw::{Align, Atlas, DrawList, StrokeRow, Transform, View};
use render::{AtlasImage, Renderer};
use rig::{ClipId, Motion, PAINT_PER_UNIT, Pose, Puppet, Rig};
use sim::data::{FighterDef, MoveKind};
use sim::math::Capsule;

type Failure = Box<dyn std::error::Error>;

const COLUMNS: usize = 12;
const ROWS: usize = 8;
/// Pixels per paint unit, and size of a cell in paint units.
const SCALE: f32 = 0.22;
const CELL: [f32; 2] = [1240.0, 1130.0];
/// The feet in a cell.
const FEET: [f32; 2] = [520.0, 930.0];

struct Cell {
    clip: ClipId,
    frame: u16,
}

/// A fighter as the simulation knows it.
type Known<'a> = (&'a FighterDef, &'a FighterLook);

fn main() -> Result<(), Failure> {
    let (options, args): (Vec<String>, Vec<String>) = std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let (out, wanted) = args.split_first().ok_or("usage: contact_sheet [--boxes] OUT_DIR [CLIP...]")?;
    std::fs::create_dir_all(out)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let content = if options.iter().any(|o| o == "--boxes") { Some(content::load(&root)?) } else { None };
    let assets = root.join("assets");
    let atlas = Atlas::parse(&read(&assets.join("atlas.ron"))?)?;
    let image = AtlasImage::load(&atlas, &assets)?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let size = [COLUMNS as f32 * CELL[0] * SCALE, ROWS as f32 * CELL[1] * SCALE];
    let mut renderer = block_on(Renderer::new(&instance, None, size.map(|v| v as u32), &image))?;
    let mut list = DrawList::new();

    let mut files: Vec<_> =
        std::fs::read_dir(root.join("data/clips"))?.map(|f| f.map(|f| f.path())).collect::<Result<_, _>>()?;
    files.sort();
    for (index, file) in files.iter().filter(|f| !f.to_string_lossy().ends_with("_extra.ron")).enumerate() {
        let id = file.file_stem().ok_or("no file name")?.to_string_lossy();
        let mut rig = Rig::parse(&read(file)?).map_err(|e| format!("{id}: {e}"))?;
        let extra = file.with_file_name(format!("{id}_extra.ron"));
        rig.extend(&read(&extra)?).map_err(|e| format!("{id}_extra: {e}"))?;
        rig.check(&atlas)?;
        let known = content.as_ref().and_then(|c| known(c, &id));
        let mut rows: Vec<Vec<Cell>> = Vec::new();
        for (name, clip) in rig.clips().filter(|(name, _)| wanted.is_empty() || wanted.iter().any(|w| w == name)) {
            let len = rig.clip_info(clip).len;
            let frames = if wanted.is_empty() { chosen(&rig, clip) } else { (1..=len).collect() };
            println!("{id} {name}: {len} frames");
            for flaw in rig.flaws(clip) {
                println!("    {flaw}");
            }
            for row in frames.chunks(COLUMNS) {
                rows.push(row.iter().map(|&frame| Cell { clip, frame }).collect());
            }
        }
        for (page, rows) in rows.chunks(ROWS).enumerate() {
            let zoom = 1.0 / (size[0] / 2560.0).min(size[1] / 1440.0);
            list.begin(View { center: [size[0] / 2.0, size[1] / 2.0], zoom, size, time: 0.0 });
            list.fill([0.957, 0.937, 0.89]);
            list.pigment = index as u8;
            for (y, row) in rows.iter().enumerate() {
                for (x, cell) in row.iter().enumerate() {
                    let at = [x as f32 * CELL[0] * SCALE, y as f32 * CELL[1] * SCALE];
                    list.transform = Transform::new(at, 0.0, [SCALE, SCALE]);
                    paint(&rig, known, &atlas, cell, &mut list);
                }
            }
            let path = Path::new(out).join(format!("{id}-{page}.png"));
            block_on(renderer.capture(&list))?.write_png(&path)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}

/// First, last, active and evenly spread frames.
fn chosen(rig: &Rig, clip: ClipId) -> Vec<u16> {
    let info = rig.clip_info(clip);
    let mut frames = vec![1, 2, info.len];
    for &(from, to) in &info.active {
        frames.extend([from.saturating_sub(2).max(1), from, to]);
    }
    frames.extend(info.charge.map(|c| c.1));
    frames.sort_unstable();
    frames.dedup();
    frames.retain(|&f| f <= info.len);
    // Fills the widest gap until the row is full.
    while frames.len() < COLUMNS.min(usize::from(info.len)) {
        let Some(i) = (1..frames.len()).max_by_key(|&i| (frames[i] - frames[i - 1], usize::MAX - i)) else { break };
        frames.insert(i, frames[i - 1].midpoint(frames[i]));
    }
    frames.truncate(COLUMNS);
    frames
}

fn known<'a>(content: &'a Content, id: &str) -> Option<Known<'a>> {
    let index = content.game.fighters.iter().position(|f| f.name.eq_ignore_ascii_case(id))?;
    Some((&content.game.fighters[index], &content.fighters[index]))
}

/// Hurtboxes and hitboxes of the first move or animation that plays this clip.
fn boxes(&(def, look): &Known, cell: &Cell, list: &mut DrawList) {
    let Some(animation) = look.clips.iter().position(|&c| c == cell.clip) else { return };
    let mut capsule = |c: &Capsule, color| {
        let at = |x: f32, y: f32| [x * PAINT_PER_UNIT, -y * PAINT_PER_UNIT];
        list.capsule(at(c.a.x, c.a.y), at(c.b.x, c.b.y), c.r * PAINT_PER_UNIT, color);
    };
    for hurtbox in def.animations[animation].hurtboxes_at(f32::from(cell.frame)) {
        capsule(hurtbox, [0.95, 0.8, 0.1, 0.35]);
    }
    let Some(played) = (0..def.moves.len()).find(|&m| def.move_animation(m as u8) == animation) else { return };
    // The hitboxes of a throw are not places in space.
    for hit in def.moves[played].hitboxes.iter().filter(|_| def.moves[played].kind != MoveKind::Throw) {
        if (hit.frames.0..=hit.frames.1).contains(&cell.frame) {
            capsule(&hit.shapes[usize::from(cell.frame - hit.frames.0)], [0.9, 0.05, 0.1, 0.45]);
        }
    }
}

fn paint(rig: &Rig, known: Option<Known>, atlas: &Atlas, cell: &Cell, list: &mut DrawList) {
    let info = rig.clip_info(cell.clip);
    let tick = f32::from(cell.frame) - 1.0;
    let timeline = known.and_then(|(_, look)| Some(&look.timelines[look.clips.iter().position(|&c| c == cell.clip)?]));
    // Clip time after some frames of the move, which content may play faster or slower.
    let played = |frames: f32| timeline.map_or(frames, |t| t.tick(frames + 1.0));
    let inside = |&(from, to): &(u16, u16)| (from..=to).contains(&cell.frame);
    if info.active.iter().any(inside) {
        list.capsule([140.0, CELL[1] / 2.0], [CELL[0] - 140.0, CELL[1] / 2.0], 130.0, [0.96, 0.72, 0.4, 0.45]);
    }
    if info.charge.is_some_and(|c| c.1 == cell.frame) {
        list.circle([CELL[0] - 90.0, 90.0], 40.0, [0.2, 0.4, 0.8, 0.8]);
    }
    if !info.air {
        list.line([30.0, FEET[1]], [CELL[0] - 30.0, FEET[1]], 6.0, [0.2, 0.2, 0.2, 0.5]);
    }
    let label = if cell.frame == 1 { format!("{} 1/{}", info.name, info.len) } else { cell.frame.to_string() };
    list.text(atlas, &label, [40.0, CELL[1] - 40.0], 92.0, Align::Left);

    let outside = list.transform;
    list.transform = outside.then_inner(&Transform::new(FEET, 0.0, [1.0, 1.0]));
    let mut puppet = Puppet::new(rig, atlas);
    let mut pose = Pose::default();
    let motion = Motion { position: [0.0; 2], facing: 1.0, ground: (!info.air).then_some(0.0) };
    let mut trails: Vec<Vec<[f32; 2]>> = vec![Vec::new(); info.trails.len()];
    // A loop is shown once its springs have settled.
    let warm = if info.looping { f32::from(info.len) } else { 0.0 };
    let steps = ((warm + tick) * 4.0) as u32;
    for i in 0..=steps {
        let now = i as f32 / 4.0;
        let shown = if info.looping { now } else { played(now) };
        rig.sample(cell.clip, shown, &mut pose);
        puppet.step(rig, &pose, &motion, 1.0 / 240.0);
        for (trail, points) in info.trails.iter().zip(&mut trails) {
            let now = shown - warm;
            if now >= trail.from && now <= trail.to {
                points.extend(puppet.point(rig, &pose, &trail.point));
            }
        }
    }
    for (trail, points) in info.trails.iter().zip(&trails) {
        let age = (if info.looping { tick } else { played(tick) } - trail.to).max(0.0) / 60.0;
        // Lighter than in the game, to leave the neighbouring poses readable.
        list.alpha = 0.45;
        list.to_pigment = if trail.ink { 0.0 } else { 1.0 };
        let mut length = 0.0;
        let rows: Vec<StrokeRow> = points
            .iter()
            .enumerate()
            .map(|(i, &at)| {
                let before = points[i.saturating_sub(1)];
                length +=
                    ((at[0] - before[0]) * (at[0] - before[0]) + (at[1] - before[1]) * (at[1] - before[1])).sqrt();
                let t = i as f32 / (points.len() - 1).max(1) as f32;
                StrokeRow {
                    at,
                    half_width: trail.width * (t * 3.0).min(1.0),
                    dryness: trail.dry + age * trail.rate,
                    length,
                }
            })
            .collect();
        list.stroke(&rows, 0.3, 1.0);
        list.to_pigment = 0.0;
        list.alpha = 1.0;
    }
    puppet.draw(rig, atlas, &pose, list);
    if let Some(known) = &known {
        boxes(known, cell, list);
    }
    list.transform = outside;
}

fn read(path: &Path) -> Result<String, Failure> {
    Ok(std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?)
}

/// Native wgpu futures only need to be polled again: nothing here waits on another task.
fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        std::thread::yield_now();
    }
}
