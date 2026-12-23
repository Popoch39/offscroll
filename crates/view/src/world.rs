//! The scenery: distant layers that slide with the camera, mist, and the ground the fighters stand on.

use crate::camera::line_zoom;
use content::{Sprite, StageLook};
use draw::{Atlas, DrawList, Mode, Transform};

/// A distant part at least this wide is a horizon, cut straight at both ends.
const HORIZON: f32 = 3000.0;
/// Texels left out at both ends of a horizon: the outermost ones are soft and would show at the seam.
const TRIM: f32 = 3.0;

/// Everything behind the plane of the fighters.
pub fn draw_distance(list: &mut DrawList, atlas: &Atlas, stage: &StageLook) {
    list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
    let view = *list.view();
    let [x, y] = view.center;
    let zoom = line_zoom(&view);
    let nearest = stage.sprites.iter().rposition(|s| s.depth.is_some() && is_horizon(atlas, s));
    for (i, sprite) in stage.sprites.iter().enumerate() {
        let Some(depth) = sprite.depth else { continue };
        let s = (zoom / 0.375).powf(depth.zoom) / zoom;
        let mut origin = [x - x * depth.follow * s, y - (y + 440.0) * depth.follow * s];
        if nearest == Some(i) {
            // On tall windows its lower edge would show.
            let lower = sprite.at[1] + atlas.get(sprite.part).bounds[3] * sprite.scale[1];
            origin[1] = origin[1].max(y + view.half_extent()[1] + 2.0 - lower * s);
        }
        list.transform = Transform::new(origin, 0.0, [s, s]);
        let half = view.half_extent()[0];
        for k in copies(atlas, sprite, [(x - half - origin[0]) / s, (x + half - origin[0]) / s]) {
            draw_copy(list, atlas, sprite, k);
        }
        draw_mist(list, sprite);
    }
    list.transform = Transform::IDENTITY;
    list.reset();
}

/// The floor and the platforms.
pub fn draw_ground(list: &mut DrawList, atlas: &Atlas, stage: &StageLook) {
    for sprite in stage.sprites.iter().filter(|s| s.depth.is_none()) {
        draw_copy(list, atlas, sprite, 0);
        draw_mist(list, sprite);
    }
    list.reset();
}

fn is_horizon(atlas: &Atlas, sprite: &Sprite) -> bool {
    atlas.get(sprite.part).width() * sprite.scale[0] >= HORIZON
}

/// Left and right ends of a part in its layer.
fn ends(atlas: &Atlas, sprite: &Sprite) -> [f32; 2] {
    let part = atlas.get(sprite.part);
    let trim = if is_horizon(atlas, sprite) { TRIM / part.scale } else { 0.0 };
    let [x0, _, x1, _] = part.bounds;
    [sprite.at[0] + (x0 + trim) * sprite.scale[0], sprite.at[0] + (x1 - trim) * sprite.scale[0]]
}

/// Which copies of a part it takes to fill `seen`, the stretch of its layer on screen. 0 is the part itself.
fn copies(atlas: &Atlas, sprite: &Sprite, seen: [f32; 2]) -> std::ops::RangeInclusive<i32> {
    if !is_horizon(atlas, sprite) {
        return 0..=0;
    }
    let [x0, x1] = ends(atlas, sprite);
    let place = |x: f32| ((x - x0) / (x1 - x0)).floor() as i32;
    place(seen[0]).min(0)..=place(seen[1]).max(0)
}

/// Every second copy of a horizon is mirrored, so the hills meet at the seam.
fn draw_copy(list: &mut DrawList, atlas: &Atlas, sprite: &Sprite, copy: i32) {
    // The scenery's own colour: the first pigment slot no player uses.
    list.pigment = SCENERY;
    if !is_horizon(atlas, sprite) {
        list.sprite(atlas, sprite.part, sprite.at, sprite.angle, sprite.scale);
        return;
    }
    let [x0, x1] = ends(atlas, sprite);
    let (from, to) = (x0 + copy as f32 * (x1 - x0), x1 + copy as f32 * (x1 - x0));
    let (from, to) = if copy % 2 == 0 { (from, to) } else { (to, from) };
    let part = atlas.get(sprite.part);
    let [left, top, right, bottom] = part.bounds;
    let trim = TRIM / part.scale;
    let place = |u: f32, v: f32| [from + (to - from) * u, sprite.at[1] + (top + (bottom - top) * v) * sprite.scale[1]];
    list.patch(atlas, sprite.part, [1, 1], [left + trim, top, right - trim, bottom], place);
}

fn draw_mist(list: &mut DrawList, sprite: &Sprite) {
    if let Some(mist) = sprite.mist {
        let [seed, top, bottom, repeat] = mist.shape;
        list.alpha = mist.alpha;
        list.screen(Mode::Mist, [top, bottom], repeat, seed);
        list.alpha = 1.0;
    }
}

/// Pigment slot of the sun and other scenery. Slots 0 to 3 belong to the players.
pub const SCENERY: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{LINES, Shot};
    use rig::PAINT_PER_UNIT;
    use std::path::Path;

    /// Lists what a layer covers for a camera pressed into each corner of its bounds, near and far.
    #[test]
    fn no_horizon_shows_its_end() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = content::load(&root).expect("the game data loads");
        for (stage, look) in content.game.stages.iter().zip(&content.stages) {
            let b = [stage.camera.left, stage.camera.right, -stage.camera.top, -stage.camera.bottom]
                .map(|v| v * PAINT_PER_UNIT);
            for size in [[1280.0, 960.0], [2560.0, 1440.0], [3440.0, 1440.0], [5120.0, 1440.0]] {
                let widest = ((b[1] - b[0]) * size[1] / size[0]).max((b[3] - b[2]) / 0.79);
                for height in [96.0 * PAINT_PER_UNIT, widest] {
                    let half = [height * size[0] / size[1] * 0.5, height * 0.5];
                    for (x, y) in [(0, 2), (1, 2), (0, 3), (1, 3)] {
                        let sign = |i: usize| if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                        let center = [b[x] + sign(x) * half[0], b[y] + sign(y) * half[1]];
                        let shot = Shot { center, zoom: LINES / height };
                        let mut list = DrawList::new();
                        let mut lowest = f32::MIN;
                        for sprite in &look.sprites {
                            if sprite.depth.is_none() || !is_horizon(&content.atlas, sprite) {
                                continue;
                            }
                            let one =
                                StageLook { title: String::new(), sprites: vec![Sprite { mist: None, ..*sprite }] };
                            list.begin(shot.view(size, 0.0));
                            draw_distance(&mut list, &content.atlas, &one);
                            // The first quad is the paper.
                            let ends = list.vertices()[4..].iter().fold([f32::MAX, f32::MIN], |e, v| {
                                lowest = lowest.max(v.pos[1]);
                                [e[0].min(v.pos[0]), e[1].max(v.pos[0])]
                            });
                            assert!(
                                ends[0] <= center[0] - half[0] && ends[1] >= center[0] + half[0],
                                "{size:?} {ends:?}"
                            );
                        }
                        let bottom = center[1] + half[1];
                        assert!(lowest >= bottom, "{} {size:?} {height}: {lowest} above {bottom}", look.title);
                    }
                }
            }
        }
    }
}
