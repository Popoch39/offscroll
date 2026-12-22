//! Before the match: who plays, with what, and whether everyone can reach everyone.
//!
//! Every message repeats the sender's whole situation a few times per second, so a lost packet needs no special care.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use sim::{GameData, MAX_FIGHTERS, Rules};

use crate::identity::{Identity, secret};
use crate::session::{Agreement, Link, MAX_PACKETS_READ, Ping, Session};
use crate::wire::{self, MAX_PACKET, Packet, Refusal, Setup};
use crate::{Error, PALETTES, Player};

/// Used when an address does not name a port.
pub const DEFAULT_PORT: u16 = 7475;

const SEND_EVERY: Duration = Duration::from_millis(50);
const NO_ANSWER_AFTER: Duration = Duration::from_secs(8);
const SILENT_AFTER: Duration = Duration::from_secs(5);
/// Time for all players to reach each other once the host has started the match.
const MEET_WITHIN: Duration = Duration::from_secs(10);

/// Where the lobby stands, for the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// No answer from the host yet.
    Connecting,
    /// Choosing fighters.
    Open,
    /// The host has started the match, the players are finding each other.
    Starting,
}

#[derive(Clone, Copy, Debug)]
struct Guest {
    address: SocketAddr,
    nonce: u64,
    player: Player,
    heard: Duration,
    ping: Ping,
}

#[derive(Debug)]
enum Role {
    Host {
        /// Given to guests who prove that they receive at their address.
        token: u64,
        guests: Vec<Guest>,
    },
    /// Looking up the host's name, which can take seconds.
    Resolving(Receiver<Option<SocketAddr>>),
    Guest {
        host: SocketAddr,
        nonce: u64,
        token: u64,
        seat: Option<u8>,
        heard: Duration,
        ping: Ping,
    },
}

/// The players meeting each other directly, before the first tick.
#[derive(Debug)]
struct Meeting {
    agreement: Agreement,
    since: Duration,
    /// Players we hear, a bit each.
    heard: u8,
    /// Players who hear everyone.
    ready: u8,
}

impl Meeting {
    fn everyone(&self) -> u8 {
        (0..MAX_FIGHTERS).filter(|p| self.agreement.setup.players[*p].is_some()).fold(0, |bits, p| bits | 1 << p)
    }

    fn others(&self) -> u8 {
        self.everyone() & !(1 << self.agreement.me)
    }
}

#[derive(Debug)]
pub struct Lobby {
    /// Gone once the match has taken it, or while the host's name is being looked up.
    link: Option<Link>,
    epoch: Instant,
    identity: Identity,
    me: Player,
    players: [Option<Player>; MAX_FIGHTERS],
    role: Role,
    meeting: Option<Meeting>,
    next_send: Duration,
    /// Ticks before a local input takes effect, up to `MAX_DELAY`. Each tick of delay hides 17 ms of latency, and is
    /// felt by the player. Can be changed until the match starts, and may differ between players.
    pub delay: u8,
}

impl Lobby {
    /// Opens a lobby on this port, 0 for any free one.
    pub fn host(port: u16, identity: Identity, me: Player) -> Result<Lobby, Error> {
        let link = Link::bind((Ipv4Addr::UNSPECIFIED, port).into())?;
        Ok(Lobby::new(Some(link), identity, me, Role::Host { token: secret(), guests: Vec::new() }))
    }

    /// Joins a host given as `address`, `address:port`, `name` or `name:port`. Returns at once: poll to know more.
    pub fn join(address: &str, identity: Identity, me: Player) -> Result<Lobby, Error> {
        let bad = || Error::BadAddress(address.to_owned());
        let text = address.trim();
        if let Some(host) = parse_ip(text) {
            if host.port() == 0 {
                return Err(bad());
            }
            let mut lobby = Lobby::new(None, identity, me, Role::Resolving(channel().1));
            lobby.call(host, Duration::ZERO)?;
            return Ok(lobby);
        }
        let (name, port) = match text.rsplit_once(':') {
            Some((name, port)) => (name, port.parse().ok().filter(|p| *p != 0).ok_or_else(bad)?),
            None => (text, DEFAULT_PORT),
        };
        if name.is_empty() || name.contains(|c: char| c.is_whitespace() || c == ':' || c == '/') {
            return Err(bad());
        }
        let (name, (sender, receiver)) = (name.to_owned(), channel());
        thread::Builder::new().name("resolve host".into()).spawn(move || {
            let found: Vec<SocketAddr> =
                (name.as_str(), port).to_socket_addrs().map(Iterator::collect).unwrap_or_default();
            // The host listens on IPv4.
            let best = found.iter().find(|a| a.is_ipv4()).or(found.first()).copied();
            // Nobody listens any more if the player gave up.
            let _ = sender.send(best);
        })?;
        Ok(Lobby::new(None, identity, me, Role::Resolving(receiver)))
    }

    fn new(link: Option<Link>, identity: Identity, me: Player, role: Role) -> Lobby {
        let mut lobby = Lobby {
            link,
            epoch: Instant::now(),
            identity,
            me,
            players: [None; MAX_FIGHTERS],
            role,
            meeting: None,
            next_send: Duration::ZERO,
            delay: 2,
        };
        lobby.seat_everyone();
        lobby
    }

    fn call(&mut self, host: SocketAddr, now: Duration) -> Result<(), Error> {
        let any = if host.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
        self.link = Some(Link::bind(SocketAddr::new(any, 0))?);
        self.role = Role::Guest { host, nonce: secret(), token: 0, seat: None, heard: now, ping: Ping::default() };
        Ok(())
    }

    /// The port to give to the others.
    pub fn port(&self) -> Option<u16> {
        Some(self.link.as_ref()?.socket.local_addr().ok()?.port())
    }

    pub fn stage(&self) -> Stage {
        match &self.role {
            _ if self.meeting.is_some() => Stage::Starting,
            Role::Resolving(_) | Role::Guest { seat: None, .. } => Stage::Connecting,
            Role::Host { .. } | Role::Guest { .. } => Stage::Open,
        }
    }

    /// Everyone's choices, by seat. The host is first.
    pub fn players(&self) -> &[Option<Player>; MAX_FIGHTERS] {
        &self.players
    }

    /// Our own seat. It moves up when somebody before us leaves.
    pub fn seat(&self) -> Option<u8> {
        match self.role {
            Role::Host { .. } => Some(0),
            Role::Guest { seat, .. } => seat,
            Role::Resolving(_) => None,
        }
    }

    /// Round trip to the host, or for the host to its slowest guest.
    pub fn ping(&self) -> Option<Duration> {
        match &self.role {
            Role::Host { guests, .. } => guests.iter().filter_map(|g| g.ping.trip()).max(),
            Role::Guest { ping, .. } => ping.trip(),
            Role::Resolving(_) => None,
        }
    }

    /// Changes our own choices.
    pub fn choose(&mut self, me: Player) {
        self.me = me;
        self.seat_everyone();
    }

    fn seat_everyone(&mut self) {
        if let Role::Host { guests, .. } = &self.role {
            self.players = [None; MAX_FIGHTERS];
            let everyone = std::iter::once(self.me).chain(guests.iter().map(|g| g.player));
            for (seat, player) in self.players.iter_mut().zip(everyone) {
                *seat = Some(player);
            }
        }
    }

    /// Host only: closes the lobby and starts the match. Everyone has to be ready.
    pub fn start(&mut self, stage: u8, rules: Rules) -> Result<(), Error> {
        self.start_at(self.epoch.elapsed(), stage, rules)
    }

    pub(crate) fn start_at(&mut self, now: Duration, stage: u8, rules: Rules) -> Result<(), Error> {
        let Role::Host { guests, .. } = &self.role else { return Err(Error::CannotStart) };
        let rules = Rules { players: guests.len() as u8 + 1, training: false, ..rules };
        let setup = Setup { stage, rules, seed: secret(), players: self.players };
        let all_ready = self.players.iter().flatten().all(|p| p.ready);
        if !all_ready || self.meeting.is_some() || !is_playable(&setup, &self.identity) {
            return Err(Error::CannotStart);
        }
        let mut addresses = [None; MAX_FIGHTERS];
        for (slot, guest) in addresses.iter_mut().skip(1).zip(guests) {
            *slot = Some(guest.address);
        }
        let agreement = Agreement { token: secret(), me: 0, setup, addresses };
        self.meeting = Some(Meeting { agreement, since: now, heard: 0, ready: 0 });
        self.next_send = now;
        Ok(())
    }

    /// Call once per frame. Gives the match once everyone can reach everyone. After that, or after an error, the lobby
    /// is of no use any more. The first tick is due at once, so everything has to be loaded before.
    pub fn poll(&mut self, data: &GameData) -> Result<Option<Session>, Error> {
        self.poll_at(self.epoch.elapsed(), data)
    }

    pub(crate) fn poll_at(&mut self, now: Duration, data: &GameData) -> Result<Option<Session>, Error> {
        if let Role::Resolving(answer) = &self.role {
            match answer.try_recv() {
                Ok(Some(host)) => self.call(host, now)?,
                Ok(None) | Err(TryRecvError::Disconnected) => return Err(Error::NoAnswer),
                Err(TryRecvError::Empty) => return Ok(None),
            }
        }
        let mut buffer = [0; MAX_PACKET + 1];
        for _ in 0..MAX_PACKETS_READ {
            let Some((length, from)) = self.link.as_ref().and_then(|l| l.receive(&mut buffer)) else { break };
            if let Some(packet) = wire::read(&buffer[..length]) {
                self.on_packet(&packet, from, now)?;
            }
        }
        self.watch_silence(now)?;
        if now >= self.next_send {
            self.next_send = now + SEND_EVERY;
            self.send(now);
        }
        let met = self.meeting.as_ref().is_some_and(|m| m.heard == m.others() && m.ready == m.others());
        match self.meeting.take_if(|_| met).zip(self.link.take_if(|_| met)) {
            Some((meeting, link)) => {
                Session::new(link, self.epoch, now, data, &meeting.agreement, self.delay).map(Some)
            }
            None => Ok(None),
        }
    }

    fn on_packet(&mut self, packet: &Packet<'_>, from: SocketAddr, now: Duration) -> Result<(), Error> {
        if let Some(meeting) = &mut self.meeting {
            let Agreement { token, me, addresses, .. } = &mut meeting.agreement;
            let seat = |a: &[Option<SocketAddr>; MAX_FIGHTERS]| a.iter().position(|a| *a == Some(from));
            match *packet {
                Packet::Meet { token: t, from: player, heard } if t == *token && player != *me => {
                    let slot = &mut addresses[usize::from(player)];
                    let bit = 1 << player;
                    // The host may see a player at another address than we do: trust the first who knows the token.
                    if slot.is_some() && meeting.heard & bit == 0 {
                        *slot = Some(from);
                        meeting.heard |= bit;
                    }
                    if *slot == Some(from) && (heard | bit) & meeting.everyone() == meeting.everyone() {
                        meeting.ready |= bit;
                    }
                }
                // Somebody is already playing, so they know that everyone hears everyone.
                Packet::Play(play) if play.token == *token && seat(addresses).is_some() => {
                    if meeting.heard == meeting.others() {
                        meeting.ready = meeting.heard;
                    }
                }
                Packet::Bye { secret, .. } if secret == *token => {
                    if let Some(player) = seat(addresses) {
                        return Err(Error::Unreachable { player: player as u8 });
                    }
                }
                _ => {}
            }
        }
        match &mut self.role {
            Role::Host { .. } => {
                self.on_guest_packet(packet, from, now);
                Ok(())
            }
            Role::Guest { host, .. } if *host == from => self.on_host_packet(packet, now),
            Role::Guest { .. } | Role::Resolving(_) => Ok(()),
        }
    }

    fn on_guest_packet(&mut self, packet: &Packet<'_>, from: SocketAddr, now: Duration) {
        let Role::Host { token, guests } = &mut self.role else { return };
        match *packet {
            Packet::Join { nonce, token: given, build, content, player, stamp } => {
                let Some(link) = &mut self.link else { return };
                let known = guests.iter().position(|g| g.address == from);
                let refusal = if build != self.identity.build {
                    Some(Refusal::Build)
                } else if content != self.identity.content {
                    Some(Refusal::Content)
                } else if self.meeting.is_some() && known.is_none() {
                    Some(Refusal::Started)
                } else if known.is_none() && guests.len() + 1 >= MAX_FIGHTERS {
                    Some(Refusal::Full)
                } else {
                    None
                };
                if let Some(reason) = refusal {
                    link.send(&Packet::Refuse { nonce, reason }, from);
                } else if given != *token {
                    link.send(&Packet::Challenge { nonce, token: *token }, from);
                } else if exists(&player, &self.identity) {
                    // Same address with another nonce: that game was restarted.
                    let known = known.filter(|i| guests[*i].nonce == nonce).or_else(|| {
                        guests.retain(|g| g.address != from);
                        guests.push(Guest { address: from, nonce, player, heard: now, ping: Ping::default() });
                        guests.len().checked_sub(1)
                    });
                    if let Some(guest) = known.and_then(|i| guests.get_mut(i)) {
                        guest.heard = now;
                        guest.player = player;
                        guest.ping.read(stamp, now);
                    }
                }
            }
            Packet::Bye { secret, .. } if secret == *token => guests.retain(|g| g.address != from),
            _ => return,
        }
        self.seat_everyone();
    }

    fn on_host_packet(&mut self, packet: &Packet<'_>, now: Duration) -> Result<(), Error> {
        let Role::Guest { nonce, token, seat, heard, ping, host } = &mut self.role else { return Ok(()) };
        match *packet {
            Packet::Challenge { nonce: n, token: given } if n == *nonce => {
                *token = given;
                self.next_send = now;
            }
            Packet::Refuse { nonce: n, reason } if n == *nonce && self.meeting.is_none() => {
                return Err(Error::Refused(reason));
            }
            Packet::Seats { nonce: n, seat: mine, players, stamp } if n == *nonce => {
                let seated = mine != 0 && players[usize::from(mine)].is_some();
                if !seated || !are_seated(&players, &self.identity) {
                    return Err(Error::BadSetup);
                }
                *heard = now;
                *seat = Some(mine);
                self.players = players;
                ping.read(stamp, now);
            }
            Packet::Start { nonce: n, token, seat: me, setup, mut addresses } if n == *nonce => {
                *heard = now;
                if self.meeting.is_some() {
                    return Ok(());
                }
                addresses[0] = Some(*host);
                let expected = |p: usize| setup.players[p].is_some() && p != usize::from(me);
                let complete = (0..MAX_FIGHTERS).all(|p| addresses[p].is_some() == expected(p));
                let seated = me != 0 && setup.players[usize::from(me)].is_some();
                if !complete || !seated || !is_playable(&setup, &self.identity) {
                    return Err(Error::BadSetup);
                }
                *seat = Some(me);
                self.players = setup.players;
                let agreement = Agreement { token, me, setup, addresses };
                self.meeting = Some(Meeting { agreement, since: now, heard: 0, ready: 0 });
                self.next_send = now;
            }
            Packet::Bye { secret, .. } if secret == *nonce => return Err(Error::HostLost),
            _ => {}
        }
        Ok(())
    }

    fn watch_silence(&mut self, now: Duration) -> Result<(), Error> {
        if let Some(meeting) = &self.meeting {
            let missing = meeting.others() & !(meeting.heard & meeting.ready);
            if now.saturating_sub(meeting.since) > MEET_WITHIN && missing != 0 {
                return Err(Error::Unreachable { player: missing.trailing_zeros() as u8 });
            }
            return Ok(());
        }
        match &mut self.role {
            Role::Host { guests, .. } => {
                guests.retain(|g| now.saturating_sub(g.heard) <= SILENT_AFTER);
                self.seat_everyone();
                Ok(())
            }
            Role::Guest { seat: None, heard, .. } if now.saturating_sub(*heard) > NO_ANSWER_AFTER => {
                Err(Error::NoAnswer)
            }
            Role::Guest { seat: Some(_), heard, .. } if now.saturating_sub(*heard) > SILENT_AFTER => {
                Err(Error::HostLost)
            }
            Role::Guest { .. } | Role::Resolving(_) => Ok(()),
        }
    }

    fn send(&mut self, now: Duration) {
        let Some(link) = &mut self.link else { return };
        if let Some(Meeting { agreement, heard, .. }) = &self.meeting {
            let meet = Packet::Meet { token: agreement.token, from: agreement.me, heard: *heard };
            for address in agreement.addresses.iter().flatten() {
                link.send(&meet, *address);
            }
        }
        match (&self.role, &self.meeting) {
            (Role::Host { guests, .. }, Some(Meeting { agreement, heard, .. })) => {
                for (i, guest) in guests.iter().enumerate().filter(|(i, _)| heard & (2 << i) == 0) {
                    let seat = i as u8 + 1;
                    let mut addresses = agreement.addresses;
                    addresses[usize::from(seat)] = None;
                    let Agreement { token, setup, .. } = *agreement;
                    link.send(&Packet::Start { nonce: guest.nonce, token, seat, setup, addresses }, guest.address);
                }
            }
            (Role::Host { guests, .. }, None) => {
                for (seat, guest) in (1..).zip(guests) {
                    let (nonce, players, stamp) = (guest.nonce, self.players, guest.ping.stamp(now));
                    link.send(&Packet::Seats { nonce, seat, players, stamp }, guest.address);
                }
            }
            (&Role::Guest { host, nonce, token, ping, .. }, None) => {
                let Identity { build, content, .. } = self.identity;
                link.send(
                    &Packet::Join { nonce, token, build, content, player: self.me, stamp: ping.stamp(now) },
                    host,
                );
            }
            (Role::Guest { .. } | Role::Resolving(_), _) => {}
        }
    }
}

impl Drop for Lobby {
    /// Tells the others at once, unless the match has taken over.
    fn drop(&mut self) {
        let Some(link) = &mut self.link else { return };
        if let Some(Meeting { agreement, .. }) = &self.meeting {
            for address in agreement.addresses.iter().flatten() {
                link.send(&Packet::Bye { secret: agreement.token, dropped: false }, *address);
            }
        }
        match &self.role {
            Role::Host { guests, .. } => {
                for guest in guests {
                    link.send(&Packet::Bye { secret: guest.nonce, dropped: false }, guest.address);
                }
            }
            Role::Guest { host, token, .. } => link.send(&Packet::Bye { secret: *token, dropped: false }, *host),
            Role::Resolving(_) => {}
        }
    }
}

fn parse_ip(text: &str) -> Option<SocketAddr> {
    text.parse().ok().or_else(|| Some(SocketAddr::new(text.parse().ok()?, DEFAULT_PORT)))
}

/// Whether the game has what this player chose. The choice may come from another machine, as may what follows.
fn exists(player: &Player, identity: &Identity) -> bool {
    player.fighter < identity.fighters && player.palette < PALETTES
}

/// Whether these are at least two players, on the first seats.
fn are_seated(players: &[Option<Player>; MAX_FIGHTERS], identity: &Identity) -> bool {
    let count = players.iter().flatten().count();
    count >= 2 && players[..count].iter().all(Option::is_some) && players.iter().flatten().all(|p| exists(p, identity))
}

/// Whether the simulation can run this match.
fn is_playable(setup: &Setup, identity: &Identity) -> bool {
    let Setup { stage, rules, players, seed: _ } = setup;
    are_seated(players, identity)
        && *stage < identity.stages
        && (1..=99).contains(&rules.stocks)
        && rules.time <= 99 * 60
        && (0.1..=10.0).contains(&rules.launch_rate)
}
