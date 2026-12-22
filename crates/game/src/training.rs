//! Training mode: what the player can change. The frame counts are measured and drawn by `view`.

use ai::{Drill, Influence, Stance, Tech};

/// Speeds of the match, in percent.
pub const SPEEDS: [u32; 4] = [100, 50, 25, 10];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Partner {
    /// Repeats the drill.
    #[default]
    Dummy,
    /// Plays at this level.
    Cpu(u8),
    /// Fights with the first controller that is not the player's.
    Human,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub boxes: bool,
    pub frame_data: bool,
    /// Counts the hits of true combos.
    pub combos: bool,
    pub speed: u32,
    /// The match only moves one tick at a time.
    pub frozen: bool,
    pub partner: Partner,
    pub drill: Drill,
    /// Percent given back to the partner when it is reset, or after a combo when `hold` is on.
    pub percent: u16,
    pub hold: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            boxes: false,
            frame_data: true,
            combos: true,
            speed: SPEEDS[0],
            frozen: false,
            partner: Partner::Dummy,
            drill: Drill::default(),
            percent: 0,
            hold: false,
        }
    }
}

pub const STANCES: [(Stance, &str); 4] =
    [(Stance::Stand, "Stand"), (Stance::Crouch, "Crouch"), (Stance::Jump, "Jump"), (Stance::Shield, "Shield")];
pub const INFLUENCES: [(Influence, &str); 6] = [
    (Influence::None, "None"),
    (Influence::In, "In"),
    (Influence::Away, "Away"),
    (Influence::Up, "Up"),
    (Influence::Down, "Down"),
    (Influence::Random, "Random"),
];
pub const TECHS: [(Tech, &str); 5] = [
    (Tech::Miss, "Miss"),
    (Tech::InPlace, "In place"),
    (Tech::RollIn, "Roll in"),
    (Tech::RollAway, "Roll away"),
    (Tech::Random, "Random"),
];

/// Next value of a list of choices, wrapping.
pub fn cycle<T: PartialEq + Copy>(choices: &[(T, &str)], now: T, forward: bool) -> T {
    let at = choices.iter().position(|(c, _)| *c == now).unwrap_or(0);
    let step = if forward { 1 } else { choices.len() - 1 };
    choices[(at + step) % choices.len()].0
}

pub fn label<T: PartialEq + Copy>(choices: &[(T, &'static str)], now: T) -> &'static str {
    choices.iter().find(|(c, _)| *c == now).map_or("", |(_, name)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycling_wraps_both_ways() {
        assert_eq!(cycle(&TECHS, Tech::Random, true), Tech::Miss);
        assert_eq!(cycle(&TECHS, Tech::Miss, false), Tech::Random);
        assert_eq!(label(&STANCES, Stance::Shield), "Shield");
    }
}
