//! What separates a level 1 player from a level 9 one.

/// Percentages are rolled once per occasion, not once per tick.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skill {
    /// Ticks before an opponent's action is noticed.
    pub delay: u8,
    /// Ticks between two decisions, at least and at most.
    pub pace: (u8, u8),
    /// Error on the opponent's position, in units.
    pub blur: f32,
    /// Error on the worth of an attack, in points of damage.
    pub doubt: f32,
    /// Going for an attack that looks good.
    pub zeal: u8,
    /// Ticks of rest after an attack, at most.
    pub rest: u8,
    /// Shielding or dodging an attack seen coming.
    pub guard: u8,
    pub parry: u8,
    pub tech: u8,
    pub influence: u8,
    /// Attacking an opponent that is trying to come back.
    pub edge_guard: u8,
    /// Following an opponent that was just launched.
    pub chase: u8,
    /// Ticks between two inputs when mashing.
    pub mash: u8,
    /// Ways back to the stage examined on each tick.
    pub routes: u8,
}

const LEVELS: [Skill; 9] = [
    level(38, (26, 60), [7.0, 9.0], (70, 14, 1), [30, 5, 0, 5, 0, 0, 0]),
    level(33, (20, 46), [5.5, 7.0], (52, 11, 1), [42, 14, 0, 12, 0, 5, 10]),
    level(28, (15, 34), [4.2, 5.5], (38, 9, 1), [54, 26, 0, 22, 15, 15, 22]),
    level(24, (11, 25), [3.2, 4.2], (26, 7, 2), [65, 38, 0, 34, 30, 28, 36]),
    level(20, (8, 18), [2.4, 3.2], (18, 6, 2), [75, 50, 5, 48, 45, 42, 50]),
    level(18, (6, 13), [1.7, 2.3], (12, 5, 3), [83, 62, 15, 60, 60, 56, 64]),
    level(16, (4, 9), [1.1, 1.5], (7, 4, 3), [90, 74, 30, 74, 75, 70, 78]),
    level(14, (3, 6), [0.6, 0.8], (4, 3, 4), [95, 85, 50, 86, 88, 84, 90]),
    level(12, (1, 3), [0.0, 0.3], (1, 3, 4), [100, 95, 70, 95, 100, 95, 100]),
];

const fn level(
    delay: u8,
    pace: (u8, u8),
    [blur, doubt]: [f32; 2],
    (rest, mash, routes): (u8, u8, u8),
    [zeal, guard, parry, tech, influence, edge_guard, chase]: [u8; 7],
) -> Skill {
    Skill { delay, pace, blur, doubt, zeal, rest, guard, parry, tech, influence, edge_guard, chase, mash, routes }
}

impl Skill {
    pub fn of(level: u8) -> Skill {
        LEVELS[usize::from(level.clamp(1, 9)) - 1]
    }
}
