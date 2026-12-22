//! Short input sequences: what a hand does once a move is chosen.

use sim::{Input, Vec2, vec2};

#[derive(Clone, Copy, Debug, Default)]
struct Step {
    stick: Vec2,
    buttons: u16,
    ticks: u8,
}

const STEPS: usize = 5;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Script {
    steps: [Step; STEPS],
    count: u8,
    /// Sideways stick held once the steps are done.
    drift: f32,
}

impl Script {
    pub fn new() -> Script {
        Script::default()
    }

    pub fn then(mut self, stick: Vec2, buttons: u16, ticks: u8) -> Script {
        let i = usize::from(self.count);
        if i < STEPS && ticks > 0 {
            self.steps[i] = Step { stick, buttons, ticks };
            self.count += 1;
        }
        self
    }

    pub fn drifting(mut self, x: f32) -> Script {
        self.drift = x;
        self
    }

    /// Ticks taken by the steps.
    pub fn len(&self) -> u16 {
        self.steps[..usize::from(self.count)].iter().map(|s| u16::from(s.ticks)).sum()
    }

    /// The input on tick `t`, from 0.
    pub fn at(&self, t: u16) -> Input {
        let mut left = t;
        for step in &self.steps[..usize::from(self.count)] {
            let ticks = u16::from(step.ticks);
            if left < ticks {
                return Input::new(step.stick, step.buttons);
            }
            left -= ticks;
        }
        Input::new(vec2(self.drift, 0.0), 0)
    }
}
