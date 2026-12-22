//! A running match over UDP.

use std::io::ErrorKind;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};
use std::{fmt, io};

use sim::{Entrant, Events, GameData, Input, MAX_FIGHTERS, MatchSetup, MatchState, TICKS_PER_SECOND, new_match};

use crate::rollback::Rollback;
use crate::wire::{self, MAX_INPUTS, MAX_PACKET, PackedInputs, Packet, Play, Setup, Stamp};
use crate::{Error, Player};

/// Longest input delay, in ticks.
pub const MAX_DELAY: u8 = 8;

/// Silence before the player is told that a connection is in trouble, then before going on without that peer.
const INTERRUPTED_AFTER: Duration = Duration::from_millis(700);
const LOST_AFTER: Duration = Duration::from_secs(5);
/// Ticks after the end of the match during which we wait for the others to have our last inputs.
const FAREWELL: u32 = 5 * TICKS_PER_SECOND;
/// Packets read in one call. A flood fills the rest of the system's buffer, but cannot freeze the game.
pub(crate) const MAX_PACKETS_READ: usize = 256;

/// How much a tick stretches per tick ahead of the others, and at most.
const PACE_PER_TICK: f32 = 0.015;
const MAX_STRETCH: f32 = 0.05;
const LEAD_SMOOTHING: f32 = 0.1;

/// The socket, with a buffer to build packets.
#[derive(Debug)]
pub(crate) struct Link {
    pub socket: UdpSocket,
    out: Vec<u8>,
}

impl Link {
    pub fn bind(address: SocketAddr) -> io::Result<Link> {
        let socket = UdpSocket::bind(address)?;
        socket.set_nonblocking(true)?;
        Ok(Link { socket, out: Vec::with_capacity(MAX_PACKET) })
    }

    pub fn send(&mut self, packet: &Packet<'_>, to: SocketAddr) {
        packet.write(&mut self.out);
        // A failed send is a lost packet. If it lasts, the connection times out.
        let _ = self.socket.send_to(&self.out, to);
    }

    /// The buffer is one byte too long, so an oversized packet is not mistaken for a full one.
    pub fn receive(&self, buffer: &mut [u8; MAX_PACKET + 1]) -> Option<(usize, SocketAddr)> {
        for _ in 0..MAX_PACKETS_READ {
            match self.socket.recv_from(buffer) {
                Ok(received) => return Some(received),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return None,
                // Some systems report here that an earlier send was refused, or that a packet was too long.
                Err(_) => {}
            }
        }
        None
    }
}

fn micros(now: Duration) -> u32 {
    now.as_micros() as u32
}

/// Round trip time to one peer, measured on every packet.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ping {
    /// Last clock value that came from the peer, and when.
    theirs: Option<(u32, Duration)>,
    /// Smoothed, in seconds.
    trip: Option<f32>,
}

impl Ping {
    /// What to put in the next packet.
    pub fn stamp(&self, now: Duration) -> Stamp {
        let echo = self.theirs.map(|(sent, at)| (sent, micros(now.saturating_sub(at))));
        (micros(now), echo)
    }

    /// Returns false for a packet older than the last one.
    pub fn read(&mut self, (sent, echo): Stamp, now: Duration) -> bool {
        if self.theirs.is_some_and(|(last, _)| (sent.wrapping_sub(last) as i32) < 0) {
            return false;
        }
        self.theirs = Some((sent, now));
        if let Some((mine, held)) = echo {
            let trip = micros(now).wrapping_sub(mine).wrapping_sub(held);
            // Also throws away a forged echo.
            if trip < 10_000_000 {
                let trip = trip as f32 / 1e6;
                self.trip = Some(self.trip.map_or(trip, |old| old + (trip - old) * 0.1));
            }
        }
        true
    }

    pub fn trip(&self) -> Option<Duration> {
        self.trip.map(Duration::from_secs_f32)
    }
}

/// Something to tell the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Nothing comes from this player any more. The match waits for them.
    Interrupted {
        player: u8,
    },
    Resumed {
        player: u8,
    },
    /// Quit the match. Their fighter stands still from now on.
    Left {
        player: u8,
    },
    /// Silent for too long. Their fighter stands still from now on.
    Lost {
        player: u8,
    },
}

/// The result of one `advance`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Status {
    /// False when the match had to wait for a player: nothing moved and `on_tick` was not called.
    pub ticked: bool,
    /// Ticks simulated again to correct the past.
    pub rolled_back: u32,
    /// Ticks ahead of the slowest player, on average. Negative when behind.
    pub ahead: f32,
    /// Multiply the length of the next tick by this. It is slightly above 1 when ahead of the others, which lets them
    /// catch up without a visible pause.
    pub pace: f32,
    /// The player the match is waiting for.
    pub waiting_for: Option<u8>,
}

#[derive(Clone, Copy, Debug)]
struct Peer {
    address: SocketAddr,
    heard: Duration,
    interrupted: bool,
    ping: Ping,
    /// How far we run ahead of this peer, by our measure and by theirs.
    lead: f32,
    their_lead: f32,
    /// Inputs this peer has, per player.
    have: [u32; MAX_FIGHTERS],
    /// Players this peer has lost.
    gone: u8,
}

impl Peer {
    /// Has given up on `player` too, with the same last input.
    fn agrees_on(&self, player: usize, have: u32) -> bool {
        self.gone & bit(player) != 0 && self.have[player] == have
    }
}

#[derive(Clone, Copy, Debug)]
enum Fatal {
    Dropped,
    Desync(u32),
}

pub struct Session {
    link: Link,
    epoch: Instant,
    token: u64,
    me: usize,
    players: [Option<Player>; MAX_FIGHTERS],
    setup: MatchSetup,
    peers: [Option<Peer>; MAX_FIGHTERS],
    rollback: Rollback,
    /// Players we lost, a bit each. Their last inputs are being shared among those who remain.
    gone: u8,
    /// Lost players whose last input everyone agrees on.
    retired: u8,
    waiting_since: Option<Duration>,
    /// Presses that came while the match was waiting.
    missed: u16,
    last_buttons: u16,
    notices: Vec<Notice>,
    fatal: Option<Fatal>,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("me", &self.me)
            .field("tick", &self.rollback.runner.frame)
            .field("peers", &self.peers)
            .field("gone", &self.gone)
            .finish_non_exhaustive()
    }
}

/// Everything the lobby agreed on.
#[derive(Debug)]
pub(crate) struct Agreement {
    pub token: u64,
    pub me: u8,
    pub setup: Setup,
    pub addresses: [Option<SocketAddr>; MAX_FIGHTERS],
}

fn bit(player: usize) -> u8 {
    1 << player
}

impl Session {
    pub(crate) fn new(
        link: Link,
        epoch: Instant,
        now: Duration,
        data: &GameData,
        agreement: &Agreement,
        delay: u8,
    ) -> Result<Session, Error> {
        let Setup { stage, rules, seed, players } = agreement.setup;
        let entrants = players.map(|p| p.map(|p| Entrant { fighter: p.fighter, controls: p.controls }));
        let setup = MatchSetup { stage, rules, entrants, seed };
        let state = new_match(data, &setup);
        let me = usize::from(agreement.me);
        let peer = |address| Peer {
            address,
            heard: now,
            interrupted: false,
            ping: Ping::default(),
            lead: 0.0,
            their_lead: 0.0,
            have: [0; MAX_FIGHTERS],
            gone: 0,
        };
        Ok(Session {
            link,
            epoch,
            token: agreement.token,
            me,
            players,
            setup,
            peers: agreement.addresses.map(|a| a.map(peer)),
            rollback: Rollback::new(state, me, u32::from(delay.min(MAX_DELAY)))?,
            gone: 0,
            retired: 0,
            waiting_since: None,
            missed: 0,
            last_buttons: 0,
            notices: Vec::new(),
            fatal: None,
        })
    }

    /// Our own seat, from 0.
    pub fn me(&self) -> u8 {
        self.me as u8
    }

    pub fn players(&self) -> &[Option<Player>; MAX_FIGHTERS] {
        &self.players
    }

    pub fn state(&self) -> &MatchState {
        &self.rollback.runner.state
    }

    /// What the match started from. With the inputs of `settled`, this is a replay.
    pub fn setup(&self) -> MatchSetup {
        self.setup
    }

    /// Gives, once and in order, each tick that can no longer change, with the inputs it was simulated with: the input
    /// delay is applied, and a player who left stands still. Stops at the tick that ends the match.
    ///
    /// Everyone who plays to the end gets the same ticks. Somebody cut off from the others does not: their own last inputs
    /// are in it, even those that never arrived.
    ///
    /// Call it after every `advance`. Only the last few seconds are kept, so older ticks are skipped if it is not
    /// called for long: the tick number, from 0, then jumps.
    pub fn settled(&mut self, each: impl FnMut(u32, &[Input; MAX_FIGHTERS])) {
        self.rollback.tell_settled(each);
    }

    /// True once the match is over for good and the others have what they need to see the same end. Until then, keep
    /// calling `advance`, even when the state says that the match is over. This takes about a round trip, and never much
    /// longer than it takes to give up on a lost player.
    pub fn finished(&self) -> bool {
        self.rollback.end().is_some_and(|end| {
            let served = self.connected().all(|(_, p)| p.have[self.me] >= end);
            served || self.rollback.runner.frame >= end + FAREWELL
        })
    }

    /// Round trip to another player.
    pub fn ping(&self, player: u8) -> Option<Duration> {
        self.peers.get(usize::from(player))?.as_ref()?.ping.trip()
    }

    /// Other players still in the match.
    pub fn opponents(&self) -> usize {
        self.connected().count()
    }

    /// What happened since the last call.
    pub fn notices(&mut self) -> std::vec::Drain<'_, Notice> {
        self.notices.drain(..)
    }

    /// Tells the others at once, instead of letting them wait. Dropping the session does the same.
    pub fn leave(self) {}

    /// Call once per tick, with what the local player holds. See the crate documentation for `on_tick`.
    ///
    /// After an error the match is over, and every call returns the same error.
    pub fn advance(
        &mut self,
        data: &GameData,
        local: Input,
        on_tick: impl FnMut(&MatchState, &Events),
    ) -> Result<Status, Error> {
        self.advance_at(self.epoch.elapsed(), data, local, on_tick)
    }

    pub(crate) fn advance_at(
        &mut self,
        now: Duration,
        data: &GameData,
        local: Input,
        on_tick: impl FnMut(&MatchState, &Events),
    ) -> Result<Status, Error> {
        self.receive(now);
        match self.fatal {
            Some(Fatal::Dropped) => return Err(Error::Dropped),
            Some(Fatal::Desync(tick)) => {
                // Lets the others find out too.
                self.send(now);
                return Err(Error::Desync { tick });
            }
            None => {}
        }
        self.watch_silence(now);
        self.give_up_waiting(now);
        self.retire_the_gone();

        // A press during a wait counts on the next tick, however short it was.
        self.missed |= local.buttons & !self.last_buttons;
        self.last_buttons = local.buttons;
        let input = Input { buttons: local.buttons | self.missed, ..local };
        let done = self.rollback.advance(data, input.to_bits(), on_tick)?;
        if done.is_some() {
            self.missed = 0;
            self.waiting_since = None;
        } else {
            self.waiting_since.get_or_insert(now);
        }
        self.send(now);

        let ahead = self.connected().map(|(_, p)| (p.lead - p.their_lead) / 2.0).reduce(f32::max).unwrap_or(0.0);
        let have = self.rollback.have();
        Ok(Status {
            ticked: done.is_some(),
            rolled_back: done.unwrap_or(0),
            ahead,
            pace: 1.0 + (ahead * PACE_PER_TICK).clamp(0.0, MAX_STRETCH),
            waiting_for: match done {
                Some(_) => None,
                None => (0..MAX_FIGHTERS)
                    .filter(|p| self.peers[*p].is_some() && self.retired & bit(*p) == 0)
                    .min_by_key(|p| have[*p])
                    .map(|p| p as u8),
            },
        })
    }

    fn connected(&self) -> impl Iterator<Item = (usize, &Peer)> {
        let gone = self.gone;
        self.peers
            .iter()
            .enumerate()
            .filter(move |(p, _)| gone & bit(*p) == 0)
            .filter_map(|(p, peer)| Some((p, peer.as_ref()?)))
    }

    fn lose(&mut self, player: usize, notice: Notice) {
        if self.gone & bit(player) == 0 {
            self.gone |= bit(player);
            self.notices.push(notice);
            // Agreeing on their last input takes a moment.
            self.waiting_since = None;
        }
    }

    fn receive(&mut self, now: Duration) {
        let mut buffer = [0; MAX_PACKET + 1];
        for _ in 0..MAX_PACKETS_READ {
            let Some((length, from)) = self.link.receive(&mut buffer) else { break };
            let Some(player) = self.peers.iter().position(|p| p.is_some_and(|p| p.address == from)) else { continue };
            match wire::read(&buffer[..length]) {
                Some(Packet::Play(play)) if play.token == self.token && usize::from(play.from) == player => {
                    if self.gone & bit(player) == 0 {
                        self.on_play(player, &play, now);
                    } else {
                        // Back after we gave up on them: the match went on, tell them.
                        self.link.send(&Packet::Bye { secret: self.token, dropped: true }, from);
                    }
                }
                Some(Packet::Bye { secret, dropped }) if secret == self.token => {
                    if dropped && self.gone & bit(player) == 0 {
                        self.fatal.get_or_insert(Fatal::Dropped);
                    }
                    self.lose(player, Notice::Left { player: player as u8 });
                }
                _ => {}
            }
        }
    }

    fn on_play(&mut self, player: usize, play: &Play<'_>, now: Duration) {
        if play.gone & bit(self.me) != 0 {
            self.fatal.get_or_insert(Fatal::Dropped);
            return;
        }
        let frame = self.rollback.runner.frame;
        let Some(peer) = &mut self.peers[player] else { return };
        peer.heard = now;
        if std::mem::take(&mut peer.interrupted) {
            self.notices.push(Notice::Resumed { player: player as u8 });
        }
        if peer.ping.read(play.stamp, now) {
            let trip = peer.ping.trip().unwrap_or_default().as_secs_f32();
            let theirs = play.frame as f32 + trip / 2.0 * TICKS_PER_SECOND as f32;
            // Bounded: a peer with a wild clock must not stretch our ticks for long.
            let lead = (frame as f32 - theirs).clamp(-60.0, 60.0);
            peer.lead += (lead - peer.lead) * LEAD_SMOOTHING;
            peer.their_lead = play.lead.clamp(-60.0, 60.0);
        }
        for (known, count) in peer.have.iter_mut().zip(play.have) {
            *known = (*known).max(count);
        }
        peer.gone |= play.gone;

        // Whoever one player has lost, all give up: the match cannot wait for someone that only some can hear.
        for lost in 0..MAX_FIGHTERS {
            if play.gone & bit(lost) != 0 && self.peers[lost].is_some() {
                self.lose(lost, Notice::Lost { player: lost as u8 });
            }
        }
        for inputs in play.inputs.iter().flatten() {
            let about = usize::from(inputs.player);
            // Their own, or the last ones of somebody who is gone.
            if about == player || self.gone & play.gone & bit(about) != 0 {
                self.rollback.receive(about, inputs.first, inputs.iter());
            }
        }
        if !self.rollback.agrees(play.check) {
            self.fatal.get_or_insert(Fatal::Desync(play.check.0));
        }
    }

    fn watch_silence(&mut self, now: Duration) {
        for player in 0..MAX_FIGHTERS {
            let Some(peer) = &mut self.peers[player] else { continue };
            let silence = now.saturating_sub(peer.heard);
            if self.gone & bit(player) != 0 {
                continue;
            }
            if silence >= LOST_AFTER {
                self.lose(player, Notice::Lost { player: player as u8 });
            } else if silence >= INTERRUPTED_AFTER && !peer.interrupted {
                peer.interrupted = true;
                self.notices.push(Notice::Interrupted { player: player as u8 });
            }
        }
    }

    /// Somebody who keeps talking but holds back what the match needs is not playing any more.
    fn give_up_waiting(&mut self, now: Duration) {
        let waited = self.waiting_since.map_or(Duration::ZERO, |since| now.saturating_sub(since));
        if waited < LOST_AFTER {
            return;
        }
        let have = self.rollback.have();
        let disagreed = |player: usize| self.gone & !self.retired & bit(player) != 0;
        let blocks = |p: &Peer| (0..MAX_FIGHTERS).any(|d| disagreed(d) && !p.agrees_on(d, have[d]));
        let culprits = if (0..MAX_FIGHTERS).any(disagreed) {
            self.connected().filter(|(_, p)| blocks(p)).fold(0, |bits, (player, _)| bits | bit(player))
        } else {
            // Someone may be late only because they wait too, so look at what everybody misses.
            let least = |player: usize| {
                let told = self.connected().filter(|(p, _)| *p != player).map(|(_, p)| p.have[player]);
                told.fold(have[player], u32::min)
            };
            let slowest = self.connected().map(|(player, _)| player).min_by_key(|p| least(*p));
            // If our own inputs are what is missing, the fault may be on our side: leave the others time to decide.
            slowest.filter(|p| least(*p) <= least(self.me) || waited >= 2 * LOST_AFTER).map_or(0, bit)
        };
        for player in (0..MAX_FIGHTERS).filter(|p| culprits & bit(*p) != 0) {
            self.lose(player, Notice::Lost { player: player as u8 });
        }
    }

    /// The last packets of a lost player may have reached only some of us. Those who have more pass it on, and once
    /// everyone has the same, the match goes on without that player from the same tick everywhere.
    fn retire_the_gone(&mut self) {
        let have = self.rollback.have();
        for (player, have) in have.into_iter().enumerate() {
            if self.gone & !self.retired & bit(player) == 0 {
                continue;
            }
            let agreed = self.connected().all(|(_, p)| p.agrees_on(player, have));
            if agreed {
                self.rollback.retire(player);
                self.retired |= bit(player);
            }
        }
    }

    fn send(&mut self, now: Duration) {
        let have = self.rollback.have();
        let check = self.rollback.check();
        for to in 0..MAX_FIGHTERS {
            let Some(peer) = self.peers[to].filter(|_| self.gone & bit(to) == 0) else { continue };
            let packed: [Option<(u32, PackedInputs)>; MAX_FIGHTERS] = std::array::from_fn(|about| {
                let relay = self.gone & bit(about) != 0;
                let first = peer.have[about];
                (about == self.me || relay)
                    .then(|| (first, PackedInputs::new(self.rollback.history(about, first).take(MAX_INPUTS))))
            });
            let play = Play {
                token: self.token,
                from: self.me as u8,
                stamp: peer.ping.stamp(now),
                frame: self.rollback.runner.frame,
                lead: peer.lead,
                gone: self.gone,
                have,
                check,
                inputs: std::array::from_fn(|about| {
                    let (first, inputs) = packed[about].as_ref()?;
                    inputs.section(about as u8, *first)
                }),
            };
            self.link.send(&Packet::Play(play), peer.address);
        }
    }

    #[cfg(test)]
    pub(crate) fn rollback(&self) -> &Rollback {
        &self.rollback
    }

    #[cfg(test)]
    pub(crate) fn token(&self) -> u64 {
        self.token
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for player in 0..MAX_FIGHTERS {
            let Some(peer) = self.peers[player].filter(|_| self.gone & bit(player) == 0) else { continue };
            for _ in 0..3 {
                self.link.send(&Packet::Bye { secret: self.token, dropped: false }, peer.address);
            }
        }
    }
}
