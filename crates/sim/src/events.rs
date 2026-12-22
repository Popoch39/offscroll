//! What happened during a tick, for sound, effects and statistics. Never read back by the simulation.

use crate::data::Effect;
use crate::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Hit {
        attacker: u8,
        victim: u8,
        at: Vec2,
        damage: f32,
        knockback: f32,
        angle: f32,
        effect: Effect,
        hitlag: u16,
        /// The victim will cross a blast line unless it survives with DI or a tech.
        lethal: bool,
        /// A `Mechanic` bonus was spent on this hit.
        signed: bool,
    },
    Shielded {
        attacker: u8,
        victim: u8,
        at: Vec2,
        damage: f32,
    },
    Parried {
        attacker: u8,
        victim: u8,
        at: Vec2,
    },
    Armored {
        victim: u8,
        at: Vec2,
    },
    Countered {
        fighter: u8,
        at: Vec2,
    },
    Reflected {
        fighter: u8,
        at: Vec2,
    },
    Clanked {
        at: Vec2,
        damage: f32,
    },
    ShieldBroken {
        fighter: u8,
        at: Vec2,
    },
    MoveStarted {
        fighter: u8,
        mv: u8,
    },
    ChargeStarted {
        fighter: u8,
    },
    Cue {
        fighter: u8,
        cue: u8,
    },
    Jumped {
        fighter: u8,
        at: Vec2,
        in_air: bool,
    },
    WallJumped {
        fighter: u8,
        at: Vec2,
    },
    Footstooled {
        fighter: u8,
        victim: u8,
        at: Vec2,
    },
    Landed {
        fighter: u8,
        at: Vec2,
        hard: bool,
    },
    Dashed {
        fighter: u8,
        at: Vec2,
    },
    Skidded {
        fighter: u8,
        at: Vec2,
    },
    Dodged {
        fighter: u8,
        at: Vec2,
    },
    Teched {
        fighter: u8,
        at: Vec2,
    },
    /// Hit a floor, wall or ceiling in tumble.
    Bounced {
        fighter: u8,
        at: Vec2,
        speed: f32,
    },
    LedgeGrabbed {
        fighter: u8,
        at: Vec2,
    },
    Grabbed {
        attacker: u8,
        victim: u8,
        at: Vec2,
    },
    GrabBroken {
        fighter: u8,
        at: Vec2,
    },
    Fired {
        fighter: u8,
        projectile: u8,
        at: Vec2,
    },
    ProjectileEnded {
        owner: u8,
        look: u8,
        at: Vec2,
    },
    Knockout {
        fighter: u8,
        by: u8,
        at: Vec2,
        kind: Knockout,
    },
    Respawned {
        fighter: u8,
        at: Vec2,
    },
    /// 3, 2, 1, then 0 for "go".
    Countdown(u8),
    SuddenDeath,
    MatchEnded {
        winner: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knockout {
    Side,
    Bottom,
    Top,
    Star,
    Screen,
}

const CAPACITY: usize = 64;

/// Fixed-size list, so a tick never allocates. Events past the capacity are dropped: they are cosmetic.
#[derive(Clone, Copy, Debug)]
pub struct Events {
    list: [Event; CAPACITY],
    len: usize,
}

impl Default for Events {
    fn default() -> Self {
        Events { list: [Event::Countdown(0); CAPACITY], len: 0 }
    }
}

impl Events {
    pub fn push(&mut self, event: Event) {
        if self.len < CAPACITY {
            self.list[self.len] = event;
            self.len += 1;
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn as_slice(&self) -> &[Event] {
        &self.list[..self.len]
    }
}
