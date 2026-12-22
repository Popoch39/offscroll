//! The only source of randomness in a match. Its state is part of the match state, so it rolls back too.

use crate::digest::state;

state! {
    /// SplitMix64.
    pub struct Rng {
        pub state: u64 = 0,
    }
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    pub fn draw(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// True `percent` times out of 100.
    pub fn chance(&mut self, percent: u32) -> bool {
        self.draw() % 100 < u64::from(percent)
    }

    pub fn below(&mut self, n: u32) -> u32 {
        (self.draw() % u64::from(n.max(1))) as u32
    }
}
