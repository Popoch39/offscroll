//! Counts frames for training mode: startup, active, recovery, and who can act first after a hit.

use sim::data::{EventKind, GameData};
use sim::state::{Action, Fighter};
use sim::{Event, MAX_FIGHTERS, MatchState};

/// What a fighter's frame was worth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cell {
    #[default]
    Free,
    Startup,
    Active,
    Recovery,
    Hitstun,
    Shieldstun,
    /// In the hands of another fighter.
    Held,
    /// Dodging, landing, getting up: busy with something else than an attack.
    Busy,
}

pub const CELLS: usize = 90;
/// Idle ticks after which the next action starts a new strip.
const PAUSE: u8 = 30;

/// Frame data of the last move a fighter used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveCount {
    /// Frame counted from 1, frozen on the last one once the move is over.
    pub frame: u16,
    /// First frame that can strike, 0 when the move has none.
    pub hits_on: u16,
    pub active: u16,
    pub recovery: u16,
    pub total: u16,
}

#[derive(Clone, Copy, Debug)]
struct Exchange {
    attacker: u8,
    victim: u8,
    /// Ticks since the hit at which the attacker and the victim could act again.
    free: [Option<i32>; 2],
    ticks: i32,
}

#[derive(Clone, Debug)]
pub struct Meter {
    cells: [[(Cell, bool); CELLS]; MAX_FIGHTERS],
    len: usize,
    idle: u8,
    pub moves: [MoveCount; MAX_FIGHTERS],
    exchange: Option<Exchange>,
    /// Attacker, then ticks by which it could act before its victim.
    pub advantage: Option<(u8, i32)>,
}

impl Default for Meter {
    fn default() -> Meter {
        Meter {
            cells: [[(Cell::Free, false); CELLS]; MAX_FIGHTERS],
            len: 0,
            idle: PAUSE,
            moves: [MoveCount::default(); MAX_FIGHTERS],
            exchange: None,
            advantage: None,
        }
    }
}

impl Meter {
    /// Frames of the current strip, oldest first, and whether the fighter was protected.
    pub fn strip(&self, fighter: usize) -> &[(Cell, bool)] {
        &self.cells[fighter][..self.len]
    }

    pub fn tick(&mut self, data: &GameData, state: &MatchState, events: &[Event]) {
        for (i, f) in state.fighters.iter().enumerate() {
            if f.action == Action::Move {
                self.moves[i] = count_move(data, f);
            }
        }
        self.judge(state, events);

        // Hitlag stops the fighters, so it does not count as frames.
        if state.fighters.iter().any(|f| f.hitlag > 0) {
            return;
        }
        let now: [Cell; MAX_FIGHTERS] = std::array::from_fn(|i| classify(data, &state.fighters[i]));
        if now.iter().all(|c| *c == Cell::Free) {
            self.idle = self.idle.saturating_add(1);
            if self.idle >= PAUSE {
                return;
            }
        } else {
            if self.idle >= PAUSE {
                self.len = 0;
            }
            self.idle = 0;
        }
        if self.len == CELLS {
            for row in &mut self.cells {
                row.copy_within(1.., 0);
            }
            self.len -= 1;
        }
        for (i, row) in self.cells.iter_mut().enumerate() {
            let f = &state.fighters[i];
            row[self.len] = (now[i], f.intangible > 0 || f.invincible > 0);
        }
        self.len += 1;
    }

    fn judge(&mut self, state: &MatchState, events: &[Event]) {
        for e in events {
            let (Event::Hit { attacker, victim, .. }
            | Event::Shielded { attacker, victim, .. }
            | Event::Parried { attacker, victim, .. }) = *e
            else {
                continue;
            };
            if usize::from(attacker) < MAX_FIGHTERS && attacker != victim {
                self.exchange = Some(Exchange { attacker, victim, free: [None; 2], ticks: 0 });
                self.advantage = None;
            }
        }
        let Some(x) = &mut self.exchange else { return };
        x.ticks += 1;
        for (who, free) in [x.attacker, x.victim].into_iter().zip(&mut x.free) {
            let f = &state.fighters[usize::from(who)];
            if free.is_none() && f.hitlag == 0 && can_act(f) {
                *free = Some(x.ticks);
            }
        }
        if let [Some(attacker), Some(victim)] = x.free {
            self.advantage = Some((x.attacker, victim - attacker));
            self.exchange = None;
        } else if x.ticks > 600 {
            self.exchange = None;
        }
    }
}

fn count_move(data: &GameData, f: &Fighter) -> MoveCount {
    let Some(mv) = data.fighters.get(usize::from(f.def)).and_then(|d| d.moves.get(usize::from(f.mv))) else {
        return MoveCount::default();
    };
    let boxes = mv.hitboxes.iter().filter(|h| h.when.allows(f.grounded())).map(|h| h.frames);
    // A throw strikes through its events, with hitboxes that have no frames.
    let strikes = mv
        .events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Blow(_) | EventKind::Release) && e.when.allows(f.grounded()));
    let live = boxes.filter(|b| b.0 > 0).chain(strikes.map(|e| (e.frame, e.frame)));
    let (first, last) = live.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or_default();
    MoveCount {
        frame: f.frame.clamp(1, mv.total.max(1)),
        hits_on: first,
        active: if first > 0 { last + 1 - first } else { 0 },
        recovery: mv.total.saturating_sub(last),
        total: mv.total,
    }
}

fn classify(data: &GameData, f: &Fighter) -> Cell {
    match f.action {
        Action::Move => {
            let count = count_move(data, f);
            if f.frame < count.hits_on || f.charging {
                Cell::Startup
            } else if f.frame < count.hits_on + count.active {
                Cell::Active
            } else {
                Cell::Recovery
            }
        }
        Action::Hitstun | Action::JabLock => Cell::Hitstun,
        Action::Grabbed => Cell::Held,
        Action::ShieldStun => Cell::Shieldstun,
        _ if can_act(f) => Cell::Free,
        _ => Cell::Busy,
    }
}

/// Whether the fighter would answer an attack button on the next tick.
pub fn can_act(f: &Fighter) -> bool {
    use Action::*;
    // A tripped fighter stays seated, then picks how to get up.
    let seated = f.action == Trip && f.frame > sim::consts::TRIP_FRAMES;
    seated
        || matches!(
            f.action,
            Out | Idle
                | Walk
                | Dash
                | Run
                | Turn
                | Crouch
                | Air
                | AirJump
                | Tumble
                | Shield
                | GrabHold
                | LedgeHang
                | Lying
                | Taunt
                | RespawnWait
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::data::{FighterDef, HitboxDef, MoveDef, MoveEvent, When};
    use sim::math::vec2;

    fn data() -> GameData {
        let hitbox = |frames| HitboxDef { frames, ..HitboxDef::default() };
        let mv = MoveDef { total: 25, hitboxes: vec![hitbox((5, 6)), hitbox((7, 8))], ..MoveDef::default() };
        GameData { fighters: vec![FighterDef { moves: vec![mv], ..FighterDef::default() }], stages: Vec::new() }
    }

    fn state(attacker: (Action, u16), victim: (Action, u16)) -> MatchState {
        let mut s = MatchState::default();
        for (f, (action, frame)) in s.fighters.iter_mut().zip([attacker, victim]) {
            f.action = action;
            f.frame = frame;
            f.mv = 0;
        }
        s
    }

    #[test]
    fn splits_a_move_into_startup_active_and_recovery() {
        let data = data();
        let mut meter = Meter::default();
        for frame in 1..=25 {
            meter.tick(&data, &state((Action::Move, frame), (Action::Idle, 1)), &[]);
        }
        let count = |cell| meter.strip(0).iter().filter(|c| c.0 == cell).count();
        assert_eq!((count(Cell::Startup), count(Cell::Active), count(Cell::Recovery)), (4, 4, 17));
        let m = meter.moves[0];
        assert_eq!((m.hits_on, m.active, m.recovery, m.total), (5, 4, 17, 25));
        assert!(meter.strip(1).iter().all(|c| c.0 == Cell::Free));
    }

    #[test]
    fn a_throw_is_active_from_its_first_blow_to_its_release() {
        let event = |frame, kind| MoveEvent { frame, when: When::Any, kind };
        let mut data = data();
        // The hitboxes of a throw have no frames of their own: its events strike with them.
        data.fighters[0].moves[0] = MoveDef {
            total: 40,
            hitboxes: vec![HitboxDef { frames: (0, 0), ..HitboxDef::default() }; 2],
            events: vec![event(3, EventKind::Cue(0)), event(10, EventKind::Blow(1)), event(24, EventKind::Release)],
            ..MoveDef::default()
        };
        let mut meter = Meter::default();
        for frame in 1..=40 {
            let victim = if frame < 24 { Action::Grabbed } else { Action::Hitstun };
            meter.tick(&data, &state((Action::Move, frame), (victim, frame)), &[]);
        }
        let count = |fighter, cell| meter.strip(fighter).iter().filter(|c| c.0 == cell).count();
        assert_eq!((count(0, Cell::Startup), count(0, Cell::Active), count(0, Cell::Recovery)), (9, 15, 16));
        assert_eq!((count(1, Cell::Held), count(1, Cell::Hitstun)), (23, 17));
        let m = meter.moves[0];
        assert_eq!((m.hits_on, m.active, m.recovery, m.total), (10, 15, 16, 40));
    }

    #[test]
    fn measures_the_advantage_after_a_hit() {
        let data = data();
        let hit = Event::Shielded { attacker: 0, victim: 1, at: vec2(0.0, 0.0), damage: 7.0 };
        let mut meter = Meter::default();
        meter.tick(&data, &state((Action::Move, 5), (Action::ShieldStun, 1)), &[hit]);
        for i in 0..30u16 {
            let attacker = if i < 20 { (Action::Move, 6 + i) } else { (Action::Idle, 1) };
            let victim = if i < 7 { (Action::ShieldStun, 2 + i) } else { (Action::Shield, 1) };
            meter.tick(&data, &state(attacker, victim), &[]);
        }
        assert_eq!(meter.advantage, Some((0, -13)));
    }

    #[test]
    fn a_long_exchange_scrolls() {
        let data = data();
        let mut meter = Meter::default();
        for frame in 1..=500 {
            meter.tick(&data, &state((Action::Hitstun, frame), (Action::Idle, 1)), &[]);
        }
        assert_eq!(meter.strip(0).len(), CELLS);
    }
}
