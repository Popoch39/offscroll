//! The match itself: input history, GGRS, and the simulation under its orders.

use ggrs::{GgrsRequest, P2PSession, PlayerType, SessionBuilder, SessionState};
use sim::{Events, GameData, Input, MAX_FIGHTERS, MatchState, Phase, step};

use crate::bridge::{Config, Mailbox};
use crate::events::Ledger;
use crate::{Error, MAX_ROLLBACK};

/// Ticks between two hashes compared by the players.
const CHECK_EVERY: u32 = 30;
const CHECKS: usize = 8;
const HISTORY: usize = 256;
/// Inputs further ahead than this are not honest: players stop after `MAX_ROLLBACK` ticks without news.
const FAR_AHEAD: u32 = 64;

/// One player's inputs, without a gap from the first tick.
#[derive(Clone, Debug)]
struct History {
    ring: [u64; HISTORY],
    count: u32,
}

impl History {
    /// `None` for the future, and for inputs too old to be kept.
    fn get(&self, frame: u32) -> Option<u64> {
        let kept = frame < self.count && self.count - frame <= HISTORY as u32;
        kept.then(|| self.ring[frame as usize % HISTORY])
    }

    fn push(&mut self, input: u64) {
        self.ring[self.count as usize % HISTORY] = input;
        self.count += 1;
    }
}

/// Runs GGRS requests on a match state.
#[derive(Debug)]
pub(crate) struct Runner {
    pub state: MatchState,
    /// Ticks simulated to reach `state`.
    pub frame: u32,
    /// Ticks already given to the caller.
    shown: u32,
    /// What the latest ticks were simulated with, corrections included.
    used: [[Input; MAX_FIGHTERS]; HISTORY],
    /// Ticks simulated when the match ended.
    pub over: Option<u32>,
    checks: [(u32, u64); CHECKS],
    /// GGRS sync tests compare every saved state.
    pub hash_all: bool,
    ledger: Ledger,
    events: Events,
    out: Events,
}

impl Runner {
    pub fn new(state: MatchState) -> Runner {
        Runner {
            state,
            frame: 0,
            shown: 0,
            used: [[Input::default(); MAX_FIGHTERS]; HISTORY],
            over: None,
            checks: [(0, 0); CHECKS],
            hash_all: false,
            ledger: Ledger::default(),
            events: Events::default(),
            out: Events::default(),
        }
    }

    /// Returns how many ticks were simulated again.
    pub fn fulfil(
        &mut self,
        data: &GameData,
        requests: Vec<GgrsRequest<Config>>,
        mut on_tick: impl FnMut(&MatchState, &Events),
    ) -> Result<u32, Error> {
        let mut again = 0;
        for request in requests {
            match request {
                GgrsRequest::SaveGameState { cell, frame } => {
                    let check = self.frame.is_multiple_of(CHECK_EVERY);
                    let hash = (check || self.hash_all).then(|| self.state.hash());
                    if let Some(hash) = hash.filter(|_| check) {
                        self.checks[(self.frame / CHECK_EVERY) as usize % CHECKS] = (self.frame, hash);
                    }
                    cell.save(frame, Some(self.state), hash.map(u128::from));
                }
                GgrsRequest::LoadGameState { cell, frame } => {
                    let saved =
                        cell.data().ok_or_else(|| Error::Internal(format!("no state saved for tick {frame}")))?;
                    self.state = *saved;
                    self.frame = frame.unsigned_abs();
                    self.ledger.rewind(self.frame);
                }
                GgrsRequest::AdvanceFrame { inputs } => {
                    let mut all = [Input::default(); MAX_FIGHTERS];
                    for (slot, (bits, _)) in all.iter_mut().zip(inputs) {
                        *slot = Input::from_bits(bits);
                    }
                    step(data, &mut self.state, &all, &mut self.events);
                    self.used[self.frame as usize % HISTORY] = all;
                    self.frame += 1;
                    let over = self.state.phase == Phase::Over;
                    self.over = over.then(|| self.over.map_or(self.frame, |end| end.min(self.frame)));
                    if self.frame > self.shown {
                        self.shown = self.frame;
                        self.ledger.show(self.frame, &self.events, &mut self.out);
                        on_tick(&self.state, &self.out);
                    } else {
                        self.ledger.correct(self.frame, &self.events);
                        again += 1;
                    }
                }
            }
        }
        Ok(again)
    }

    pub fn check(&self, frame: u32) -> Option<u64> {
        let (at, hash) = self.checks[(frame / CHECK_EVERY) as usize % CHECKS];
        (at == frame && frame > 0).then_some(hash)
    }
}

pub(crate) struct Rollback {
    session: P2PSession<Config>,
    mail: Mailbox,
    pub runner: Runner,
    me: usize,
    players: usize,
    histories: [History; MAX_FIGHTERS],
    /// Inputs of each player that GGRS has.
    delivered: [u32; MAX_FIGHTERS],
    /// Asked to go on without this player.
    leaving: [bool; MAX_FIGHTERS],
    left: [bool; MAX_FIGHTERS],
    /// Up to here, the match can no longer change.
    pub settled: u32,
    /// Settled ticks already given to the caller.
    told: u32,
}

impl Rollback {
    /// `delay` ticks pass before a local input takes effect.
    pub fn new(state: MatchState, me: usize, delay: u32) -> Result<Rollback, Error> {
        let players = state.players();
        let mail = Mailbox::default();
        let mut builder = SessionBuilder::<Config>::new()
            .with_num_players(players)?
            .with_max_prediction_window(MAX_ROLLBACK as usize)
            .with_input_delay(delay as usize);
        for player in 0..players {
            let kind = if player == me { PlayerType::Local } else { PlayerType::Remote(player as u8) };
            builder = builder.add_player(kind, player)?;
        }
        let mut session = builder.start_p2p_session(mail.clone())?;
        // The mailbox answers at once, so this is five or six polls. The players have really met in the lobby.
        for _ in 0..32 {
            session.poll_remote_clients();
        }
        if session.current_state() != SessionState::Running {
            return Err(Error::Internal("GGRS did not start".into()));
        }
        let mut histories = [const { History { ring: [0; HISTORY], count: 0 } }; MAX_FIGHTERS];
        // Nothing can be pressed before the first input arrives.
        histories[me].count = delay;
        Ok(Rollback {
            session,
            mail,
            runner: Runner::new(state),
            me,
            players,
            histories,
            delivered: [0; MAX_FIGHTERS],
            leaving: [false; MAX_FIGHTERS],
            left: [false; MAX_FIGHTERS],
            settled: 0,
            told: 0,
        })
    }

    /// Ticks of input known for each player.
    pub fn have(&self) -> [u32; MAX_FIGHTERS] {
        std::array::from_fn(|p| self.histories[p].count)
    }

    pub fn history(&self, player: usize, first: u32) -> impl Iterator<Item = u64> + '_ {
        (first..self.histories[player].count).map_while(move |frame| self.histories[player].get(frame))
    }

    /// Takes what extends the player's history, and ignores the rest.
    pub fn receive(&mut self, player: usize, first: u32, inputs: impl Iterator<Item = u64>) {
        if player >= self.players || player == self.me || self.leaving[player] {
            return;
        }
        let limit = self.runner.frame + FAR_AHEAD;
        for (i, input) in (0..).zip(inputs) {
            let next = self.histories[player].count;
            if next < limit && first.checked_add(i) == Some(next) {
                self.histories[player].push(input);
            }
        }
    }

    /// From now on this player stands still. Everyone left must have the same inputs for them.
    pub fn retire(&mut self, player: usize) {
        self.leaving[player] = true;
    }

    /// Simulates one more tick, correcting the past if needed. `None` if another player is too far behind. In that case
    /// `local` is not used.
    pub fn advance(
        &mut self,
        data: &GameData,
        local: u64,
        on_tick: impl FnMut(&MatchState, &Events),
    ) -> Result<Option<u32>, Error> {
        for player in (0..self.players).filter(|p| *p != self.me) {
            if self.left[player] {
                continue;
            }
            self.mail.acknowledge(player as u8);
            let first = self.delivered[player];
            let before = first.checked_sub(1).and_then(|f| self.histories[player].get(f)).unwrap_or(0);
            self.mail.inputs(player as u8, self.players, first, before, self.history(player, first));
            self.delivered[player] = self.histories[player].count;
        }
        self.session.poll_remote_clients();

        let frame = self.runner.frame;
        for player in 0..self.players {
            // GGRS panics when asked to correct the tick it is about to simulate: wait for the next one.
            if self.leaving[player] && !self.left[player] && self.histories[player].count != frame {
                self.session.disconnect_player(player)?;
                self.left[player] = true;
                // One per call: GGRS only remembers the last tick to correct from. If the match still has to wait after
                // this, it goes on once whoever has the shortest history is retired too, and theirs is the earliest.
                break;
            }
        }

        let confirmed = self.session.confirmed_frame();
        if frame.saturating_sub(confirmed.max(0).unsigned_abs()) >= MAX_ROLLBACK {
            return Ok(None);
        }
        self.session.add_local_input(self.me, local)?;
        let requests = self.session.advance_frame()?;
        self.histories[self.me].push(local);
        let again = self.runner.fulfil(data, requests, on_tick)?;
        self.settled = self.settled.max(frame.min((confirmed + 1).unsigned_abs()));
        Ok(Some(again))
    }

    /// The tick that ended the match, once it is certain.
    pub fn end(&self) -> Option<u32> {
        self.runner.over.filter(|end| *end <= self.settled)
    }

    /// Gives the inputs of each settled tick once, up to the end of the match.
    pub fn tell_settled(&mut self, mut each: impl FnMut(u32, &[Input; MAX_FIGHTERS])) {
        let last = self.end().unwrap_or(self.settled);
        let kept = self.runner.frame.saturating_sub(HISTORY as u32);
        for tick in self.told.max(kept)..last {
            each(tick, &self.runner.used[tick as usize % HISTORY]);
        }
        self.told = last;
    }

    /// The latest settled tick to compare with the other players.
    pub fn check(&self) -> (u32, u64) {
        let frame = self.settled - self.settled % CHECK_EVERY;
        self.runner.check(frame).map_or((0, 0), |hash| (frame, hash))
    }

    /// False if another player's hash proves that the matches differ.
    pub fn agrees(&self, (frame, hash): (u32, u64)) -> bool {
        frame > self.settled || self.runner.check(frame).is_none_or(|mine| mine == hash)
    }
}
