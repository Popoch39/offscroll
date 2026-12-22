//! A living fighter in a menu: same puppet and clips as in a match.

use content::Content;
use draw::{DrawList, Transform, View};
use rig::{Motion, Pose, Puppet};
use sim::data::Anim;

#[derive(Clone, Debug)]
pub struct Portrait {
    pub fighter: usize,
    anim: Anim,
    frame: f32,
    pose: Pose,
    puppet: Puppet,
    /// Left, top and right edges of everything the animation paints, with the feet at (0, 0), facing right.
    reach: [f32; 3],
}

impl Portrait {
    pub fn new(content: &Content, fighter: usize, anim: Anim) -> Portrait {
        let look = &content.fighters[fighter];
        let mut portrait = Portrait {
            fighter,
            anim,
            frame: 1.0,
            pose: Pose::default(),
            puppet: Puppet::new(&look.rig, &content.atlas),
            reach: [0.0; 3],
        };
        portrait.reach = portrait.clone().measure(content);
        portrait.update(content, 0.0);
        portrait
    }

    fn measure(mut self, content: &Content) -> [f32; 3] {
        const STEP: f32 = 4.0;
        let frames = content.game.fighters[self.fighter].animations[self.anim as usize].frames;
        let mut list = DrawList::new();
        // Far enough back that nothing is outside the view.
        list.begin(View { center: [0.0, 0.0], zoom: 0.1, size: [2560.0, 1440.0], time: 0.0 });
        for _ in 0..=(f32::from(frames) / STEP) as u32 {
            self.update(content, STEP / 60.0);
            self.draw(content, &mut list, [0.0, 0.0], 1.0, 1.0, 0);
        }
        let start = [f32::MAX, f32::MAX, f32::MIN];
        list.vertices().iter().fold(start, |r, v| [r[0].min(v.pos[0]), r[1].min(v.pos[1]), r[2].max(v.pos[0])])
    }

    /// Largest scale at which the whole animation stays inside a box.
    pub fn fit(&self, width: f32, height: f32) -> f32 {
        let [left, top, right] = self.reach;
        (width / (right - left).max(1.0)).min(height / (-top).max(1.0))
    }

    /// Like `draw`, with what is painted centred on `at` instead of the feet.
    pub fn draw_centred(
        &self,
        content: &Content,
        list: &mut DrawList,
        at: [f32; 2],
        scale: f32,
        facing: f32,
        pigment: u8,
    ) {
        let middle = (self.reach[0] + self.reach[2]) * 0.5 * scale * facing;
        self.draw(content, list, [at[0] - middle, at[1]], scale, facing, pigment);
    }

    /// Plays another animation once, then goes back to breathing.
    pub fn play(&mut self, anim: Anim) {
        (self.anim, self.frame) = (anim, 1.0);
    }

    #[cfg(test)]
    pub fn frame(&self) -> f32 {
        self.frame
    }

    pub fn update(&mut self, content: &Content, dt: f32) {
        let look = &content.fighters[self.fighter];
        let animation = &content.game.fighters[self.fighter].animations[self.anim as usize];
        let length = f32::from(animation.frames.max(1));
        self.frame += dt * 60.0;
        if self.frame >= length + 1.0 {
            if animation.looping {
                self.frame = 1.0 + (self.frame - 1.0) % length;
            } else if self.anim == Anim::Taunt {
                self.play(Anim::Idle);
            } else {
                self.frame = length;
            }
        }
        look.sample(sim::state::Pose { anim: self.anim as usize, frame: self.frame }, &mut self.pose);
        let motion = Motion { position: [0.0, 0.0], facing: 1.0, ground: Some(0.0) };
        self.puppet.step(&look.rig, &self.pose, &motion, dt);
    }

    /// Feet at `at`. The pigment is the slot of the list to paint with.
    pub fn draw(&self, content: &Content, list: &mut DrawList, at: [f32; 2], scale: f32, facing: f32, pigment: u8) {
        let before = list.transform;
        list.transform = before.then_inner(&Transform::new(at, 0.0, [scale * facing, scale]));
        list.pigment = pigment;
        self.puppet.draw(&content.fighters[self.fighter].rig, &content.atlas, &self.pose, list);
        list.transform = before;
        list.reset();
    }
}
