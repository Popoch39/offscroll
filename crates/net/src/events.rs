//! Gives each event once, even though a rollback simulates the same ticks again.

use std::collections::VecDeque;
use std::mem::discriminant;

use sim::{Event, Events, NONE};

use crate::MAX_ROLLBACK;

#[derive(Clone, Copy, Debug)]
struct Given {
    tick: u32,
    event: Event,
    /// Still part of the match after the last correction.
    real: bool,
}

/// Remembers the events of recent ticks.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ledger {
    given: VecDeque<Given>,
    /// Found by a correction, and not given yet.
    late: Events,
}

impl Ledger {
    /// The match goes back to the end of `tick`: what came after may not happen this time.
    pub fn rewind(&mut self, tick: u32) {
        for given in self.given.iter_mut().filter(|g| g.tick > tick) {
            given.real = false;
        }
    }

    /// A tick simulated again.
    pub fn correct(&mut self, tick: u32, events: &Events) {
        for event in events.as_slice() {
            if !self.already_given(tick, event) {
                self.late.push(*event);
            }
        }
    }

    /// A tick simulated for the first time. Puts in `out` what the caller has to hear about.
    pub fn show(&mut self, tick: u32, events: &Events, out: &mut Events) {
        *out = self.late;
        self.late.clear();
        for event in events.as_slice() {
            if !self.already_given(tick, event) {
                out.push(*event);
            }
        }
        // A correction reaches at most this far, and can move an event by about as much.
        while self.given.front().is_some_and(|g| g.tick + 2 * MAX_ROLLBACK < tick) {
            self.given.pop_front();
        }
    }

    /// Looks for the same event among those given by mistake at nearly the same time, and records it either way.
    fn already_given(&mut self, tick: u32, event: &Event) -> bool {
        let twin = self
            .given
            .iter_mut()
            .filter(|g| !g.real && g.tick.abs_diff(tick) <= MAX_ROLLBACK && same(&g.event, event))
            .min_by_key(|g| g.tick.abs_diff(tick));
        if let Some(twin) = twin {
            twin.real = true;
            twin.tick = tick;
            return true;
        }
        self.given.push_back(Given { tick, event: *event, real: true });
        false
    }
}

/// Same kind of event about the same fighters. Positions and numbers may differ after a correction.
fn same(a: &Event, b: &Event) -> bool {
    discriminant(a) == discriminant(b) && subjects(a) == subjects(b)
}

fn subjects(event: &Event) -> (u8, u8) {
    match *event {
        Event::Hit { attacker, victim, .. }
        | Event::Shielded { attacker, victim, .. }
        | Event::Parried { attacker, victim, .. }
        | Event::Grabbed { attacker, victim, .. } => (attacker, victim),
        Event::Footstooled { fighter, victim, .. } => (fighter, victim),
        Event::MoveStarted { fighter, mv } => (fighter, mv),
        Event::Cue { fighter, cue } => (fighter, cue),
        Event::Fired { fighter, projectile, .. } => (fighter, projectile),
        Event::ProjectileEnded { owner, look, .. } => (owner, look),
        Event::Armored { victim: fighter, .. }
        | Event::Countered { fighter, .. }
        | Event::Reflected { fighter, .. }
        | Event::ShieldBroken { fighter, .. }
        | Event::ChargeStarted { fighter }
        | Event::Jumped { fighter, .. }
        | Event::WallJumped { fighter, .. }
        | Event::Landed { fighter, .. }
        | Event::Dashed { fighter, .. }
        | Event::Skidded { fighter, .. }
        | Event::Dodged { fighter, .. }
        | Event::Teched { fighter, .. }
        | Event::Bounced { fighter, .. }
        | Event::LedgeGrabbed { fighter, .. }
        | Event::GrabBroken { fighter, .. }
        | Event::Knockout { fighter, .. }
        | Event::Respawned { fighter, .. }
        | Event::MatchEnded { winner: fighter } => (fighter, NONE),
        Event::Countdown(left) => (left, NONE),
        Event::Clanked { .. } | Event::SuddenDeath => (NONE, NONE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(events: &[Event]) -> Events {
        let mut list = Events::default();
        for event in events {
            list.push(*event);
        }
        list
    }

    fn show(ledger: &mut Ledger, tick: u32, events: &[Event]) -> Vec<Event> {
        let mut out = Events::default();
        ledger.show(tick, &list(events), &mut out);
        out.as_slice().to_vec()
    }

    const CHARGE: Event = Event::ChargeStarted { fighter: 1 };
    const MOVE: Event = Event::MoveStarted { fighter: 1, mv: 3 };

    #[test]
    fn an_event_found_by_a_correction_comes_with_the_next_tick() {
        let mut ledger = Ledger::default();
        for tick in 1..=5 {
            assert!(show(&mut ledger, tick, &[]).is_empty());
        }
        ledger.rewind(2);
        ledger.correct(3, &list(&[MOVE]));
        ledger.correct(4, &list(&[]));
        ledger.correct(5, &list(&[]));
        assert_eq!(show(&mut ledger, 6, &[CHARGE]), [MOVE, CHARGE]);
        assert!(show(&mut ledger, 7, &[]).is_empty());
    }

    #[test]
    fn an_event_confirmed_or_moved_by_a_correction_is_not_repeated() {
        let mut ledger = Ledger::default();
        assert_eq!(show(&mut ledger, 1, &[MOVE]), [MOVE]);
        assert_eq!(show(&mut ledger, 2, &[CHARGE]), [CHARGE]);
        ledger.rewind(0);
        ledger.correct(1, &list(&[MOVE]));
        ledger.correct(2, &list(&[]));
        assert!(show(&mut ledger, 3, &[CHARGE]).is_empty());
        assert_eq!(show(&mut ledger, 4, &[CHARGE]), [CHARGE]);
    }
}
