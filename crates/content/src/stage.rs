//! Stages: geometry for the simulation, and the painted parts around it.

use draw::{Atlas, PartId};
use sim::data::StageDef;
use sim::math::Vec2;

use crate::schema::StageFile;
use crate::{Error, Report};

#[derive(Clone, Debug)]
pub struct StageLook {
    pub title: String,
    /// Back to front.
    pub sprites: Vec<Sprite>,
}

/// One painted part of the scenery, in paint space.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub part: PartId,
    pub at: [f32; 2],
    pub angle: f32,
    pub scale: [f32; 2],
    /// `None` for the plane of the fighters.
    pub depth: Option<Depth>,
    /// Mist drawn right after this part, over everything behind it.
    pub mist: Option<Mist>,
}

/// Parallax of a distant part. With the camera centred on `c` at zoom `z`, and `s = (z / 0.375).powf(zoom) / z`, a
/// point `p` of the layer is drawn at `x = c.x + (p.x - c.x * follow) * s`, `y = c.y + (p.y - (c.y + 440) * follow) * s`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Depth {
    /// 0 stays put on screen, like the horizon. Larger values slide faster.
    pub follow: f32,
    /// 0 keeps its size on screen whatever the zoom.
    pub zoom: f32,
}

/// A sheet of paper-coloured mist across the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mist {
    pub alpha: f32,
    /// Passed to the mist shader as they are.
    pub shape: [f32; 4],
}

pub(crate) fn build(file: StageFile, atlas: &Atlas, report: Report) -> Result<(StageDef, StageLook), Error> {
    let floors: Vec<_> = file.floors.into_iter().map(|f| f.0).collect();
    let ledges: Vec<_> = file.ledges.into_iter().map(|l| l.0).collect();
    let (blast, camera) = (file.blast, file.camera);

    report.check(!floors.is_empty(), "floors", "a stage needs a floor")?;
    for (i, f) in floors.iter().enumerate() {
        report.check(f.x0 < f.x1, format!("floors[{i}]"), "x0 must be left of x1")?;
    }
    for (i, l) in ledges.iter().enumerate() {
        let field = |name: &str| format!("ledges[{i}].{name}");
        report.check(l.inward.abs() == 1.0, field("inward"), "must be 1 or -1")?;
        let floor = floors.get(usize::from(l.floor)).ok_or_else(|| report.error(field("floor"), "no such floor"))?;
        let end = if l.inward > 0.0 { floor.x0 } else { floor.x1 };
        report.check(l.corner == sim::vec2(end, floor.y), field("corner"), "must be the end of its floor")?;
    }
    for (i, solid) in file.solids.iter().enumerate() {
        let n = solid.len();
        let turns_left = (0..n).all(|k| {
            let (a, b, c) = (solid[k], solid[(k + 1) % n], solid[(k + 2) % n]);
            (b - a).cross(c - b) > 0.0
        });
        report.check(n >= 3 && turns_left, format!("solids[{i}]"), "must be convex and counter-clockwise")?;
    }
    for (name, b) in [("blast", blast), ("camera", camera)] {
        report.check(b.left < b.right && b.bottom < b.top, name, "bounds are inside out")?;
    }
    let inside = blast.left < camera.left
        && blast.right > camera.right
        && blast.top > camera.top
        && blast.bottom < camera.bottom;
    report.check(inside, "camera", "must be inside the blast lines")?;

    let on_floor = |p: Vec2| floors.iter().any(|f| f.y == p.y && p.x > f.x0 && p.x < f.x1);
    for (name, points) in [("spawns", &file.spawns), ("respawns", &file.respawns)] {
        report.check(points.len() == sim::MAX_FIGHTERS, name, "needs one per player")?;
        for (i, p) in points.iter().enumerate() {
            report.check(camera.contains(*p), format!("{name}[{i}]"), "is outside the camera")?;
            report.check(name != "spawns" || on_floor(*p), format!("{name}[{i}]"), "is not on a floor")?;
        }
    }

    let mut sprites = Vec::with_capacity(file.sprites.len());
    for (i, s) in file.sprites.into_iter().enumerate() {
        let part = atlas
            .part(&s.part)
            .ok_or_else(|| report.error(format!("sprites[{i}].part"), format!("no part {:?} in the atlas", s.part)))?;
        sprites.push(Sprite {
            part,
            at: s.at.into(),
            angle: s.angle,
            scale: s.scale.into(),
            depth: s.depth.map(|(follow, zoom)| Depth { follow, zoom }),
            mist: s.mist.map(|(alpha, (a, b, c, d))| Mist { alpha, shape: [a, b, c, d] }),
        });
    }

    let def = StageDef {
        name: file.name.clone(),
        floors,
        solids: file.solids,
        ledges,
        blast,
        camera,
        spawns: file.spawns,
        respawns: file.respawns,
    };
    Ok((def, StageLook { title: file.name, sprites }))
}
