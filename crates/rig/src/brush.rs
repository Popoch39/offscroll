use draw::{Atlas, DrawList, PartId};

use crate::math::Vec2;

/// Draws the parts that exist. `Rig::check` reports the missing ones when the game loads.
pub struct Brush<'a> {
    pub list: &'a mut DrawList,
    atlas: &'a Atlas,
}

impl<'a> Brush<'a> {
    pub fn new(list: &'a mut DrawList, atlas: &'a Atlas) -> Brush<'a> {
        Brush { list, atlas }
    }

    pub fn sprite(&mut self, part: Option<PartId>, at: Vec2, angle: f32, scale: f32) {
        self.stretched(part, at, angle, [scale, scale]);
    }

    pub fn stretched(&mut self, part: Option<PartId>, at: Vec2, angle: f32, scale: [f32; 2]) {
        if let Some(part) = part {
            self.list.sprite(self.atlas, part, at, angle, scale);
        }
    }

    /// Lays the stretch `u` of a part along a line.
    pub fn ribbon(&mut self, part: Option<PartId>, line: &[Vec2], u: [f32; 2], width: impl Fn(f32) -> f32) {
        if let Some(part) = part {
            self.list.ribbon(self.atlas, part, line, u, width);
        }
    }

    /// The same, without what the part has beyond `u`.
    pub fn rope(&mut self, part: Option<PartId>, line: &[Vec2], u: [f32; 2], width: f32) {
        if let Some(part) = part {
            self.list.ribbon_cut(self.atlas, part, line, u, |_| width);
        }
    }

    pub fn patch(&mut self, part: Option<PartId>, grid: [usize; 2], area: [f32; 4], shape: impl Fn(f32, f32) -> Vec2) {
        if let Some(part) = part {
            self.list.patch(self.atlas, part, grid, area, shape);
        }
    }
}
