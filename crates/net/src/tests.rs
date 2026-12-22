//! Whole matches between several sessions in this process, over real UDP sockets.
//!
//! Each player talks to the others through a relay that delays, shuffles and loses packets. Time is simulated, so the
//! tests run as fast as they can and always see the same weather.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use ggrs::{SessionBuilder, SyncTestSession};
use sim::input::button;
use sim::rng::Rng;
use sim::{Entrant, Event, GameData, Input, MAX_FIGHTERS, MatchSetup, MatchState, Phase, Rules, new_match, step};

use crate::bridge::Config;
use crate::fixture::{Masher, game};
use crate::rollback::{Rollback, Runner};
use crate::wire::{self, MAX_PACKET, PackedInputs, Packet, Play, Setup};
use crate::{Error, Identity, Lobby, MAX_ROLLBACK, Notice, PALETTES, Player, Refusal, Session, Stage, Status};

const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);
const LOCAL: Ipv4Addr = Ipv4Addr::LOCALHOST;

fn endless() -> Rules {
    Rules { stocks: 99, time: 0, ..Rules::default() }
}

fn ready(fighter: u8) -> Player {
    Player { fighter, palette: fighter + 3, ready: true, ..Player::default() }
}

// ---------------------------------------------------------------- the network between the players

#[derive(Clone, Copy, Debug, Default)]
struct Weather {
    /// One way, in milliseconds.
    latency: u32,
    jitter: u32,
    /// Percent of packets.
    loss: u32,
    twice: u32,
}

const CALM: Weather = Weather { latency: 0, jitter: 0, loss: 0, twice: 0 };
const STORM: Weather = Weather { latency: 45, jitter: 35, loss: 12, twice: 5 };

/// One socket stands for each player, like a home router.
struct Relay {
    sockets: Vec<UdpSocket>,
    players: Vec<SocketAddr>,
    flying: Vec<(Duration, usize, usize, Vec<u8>)>,
    weather: Weather,
    /// Links that carry nothing, from and to.
    cut: [[bool; MAX_FIGHTERS]; MAX_FIGHTERS],
    rng: Rng,
}

impl Relay {
    fn new(players: usize, weather: Weather, seed: u64) -> Relay {
        let socket = || {
            let socket = UdpSocket::bind((LOCAL, 0)).unwrap();
            socket.set_nonblocking(true).unwrap();
            socket
        };
        Relay {
            sockets: (0..players).map(|_| socket()).collect(),
            players: Vec::new(),
            flying: Vec::new(),
            weather,
            cut: [[false; MAX_FIGHTERS]; MAX_FIGHTERS],
            rng: Rng::new(seed),
        }
    }

    fn address(&self, player: usize) -> SocketAddr {
        self.sockets[player].local_addr().unwrap()
    }

    fn pump(&mut self, now: Duration) {
        let mut buffer = [0; 2048];
        for to in 0..self.sockets.len() {
            while let Ok((length, source)) = self.sockets[to].recv_from(&mut buffer) {
                let Some(from) = self.players.iter().position(|p| *p == source) else { continue };
                if self.cut[from][to] || self.rng.chance(self.weather.loss) {
                    continue;
                }
                let copies = 1 + usize::from(self.rng.chance(self.weather.twice));
                for _ in 0..copies {
                    let delay = self.weather.latency + self.rng.below(self.weather.jitter + 1);
                    let due = now + Duration::from_millis(u64::from(delay));
                    self.flying.push((due, from, to, buffer[..length].to_vec()));
                }
            }
        }
        self.flying.sort_by_key(|p| p.0);
        let landed = self.flying.partition_point(|p| p.0 <= now);
        for (_, from, to, bytes) in self.flying.drain(..landed) {
            self.sockets[from].send_to(&bytes, self.players[to]).unwrap();
        }
    }
}

// ---------------------------------------------------------------- the players

struct Seat {
    session: Option<Session>,
    /// The match simulated again from what the session says is settled, and its number of ticks.
    replay: (MatchState, u32),
    masher: Masher,
    /// Events given to the caller, counted by kind and fighters.
    heard: HashMap<String, usize>,
    notices: Vec<Notice>,
    status: Option<Status>,
}

/// The match as it should be, simulated once from the inputs that everyone agreed on.
struct Truth {
    state: MatchState,
    frame: u32,
    hashes: HashMap<u32, u64>,
    events: HashMap<String, usize>,
    /// How many hashes the sessions had right.
    checked: usize,
}

struct Table {
    data: GameData,
    relay: Relay,
    seats: Vec<Seat>,
    truth: Truth,
    now: Duration,
}

/// What an event is about, without the numbers that a correction may change.
fn name(event: &Event) -> Option<String> {
    match event {
        Event::Hit { attacker, victim, .. } => Some(format!("hit {attacker} {victim}")),
        Event::MoveStarted { fighter, mv } => Some(format!("move {fighter} {mv}")),
        Event::Knockout { fighter, .. } => Some(format!("knockout {fighter}")),
        Event::Jumped { fighter, .. } => Some(format!("jump {fighter}")),
        _ => None,
    }
}

/// Takes players from an open lobby to their sessions.
fn sit(players: usize, weather: Weather, delay: u8, seed: u64) -> Table {
    sit_for(endless(), players, weather, delay, seed)
}

fn sit_for(rules: Rules, players: usize, weather: Weather, delay: u8, seed: u64) -> Table {
    let data = game();
    let identity = Identity::new("test", 1, &data);
    let mut relay = Relay::new(players, weather, seed);
    let mut lobbies = vec![Lobby::host(0, identity, ready(0)).unwrap()];
    let mut sessions: Vec<Option<Session>> = (0..players).map(|_| None).collect();
    let mut start = None;
    let mut now = Duration::ZERO;
    while sessions.iter().any(Option::is_none) {
        now += TICK;
        assert!(now < Duration::from_secs(20), "the players never met");
        let seated = lobbies[0].players().iter().flatten().count();
        if seated == lobbies.len() && lobbies[0].stage() == Stage::Open {
            if seated == players {
                lobbies[0].start_at(now, 0, rules).unwrap();
            } else {
                // One by one, so that everyone's seat is their number in the relay.
                let host = relay.address(0).to_string();
                lobbies.push(Lobby::join(&host, identity, ready(seated as u8 % 2)).unwrap());
            }
        }
        relay.players = lobbies
            .iter_mut()
            .zip(&sessions)
            .enumerate()
            .map(|(i, (lobby, session))| {
                lobby.delay = delay;
                if session.is_some() { relay.players[i] } else { (LOCAL, lobby.port().unwrap()).into() }
            })
            .collect();
        relay.pump(now);
        for (lobby, session) in lobbies.iter_mut().zip(&mut sessions) {
            match session {
                Some(session) => {
                    session.advance_at(now, &data, Input::default(), |_, _| {}).unwrap();
                }
                None => {
                    *session = lobby.poll_at(now, &data).unwrap();
                    start = start.or(session.as_ref().map(|s| *s.state()));
                }
            }
        }
    }
    let seat = |(i, session): (usize, Option<Session>)| Seat {
        replay: (new_match(&data, &session.as_ref().unwrap().setup()), 0),
        session,
        masher: Masher::new(seed + i as u64),
        heard: HashMap::new(),
        notices: Vec::new(),
        status: None,
    };
    let seats = sessions.into_iter().enumerate().map(seat).collect();
    let truth = Truth { state: start.unwrap(), frame: 0, hashes: HashMap::new(), events: HashMap::new(), checked: 0 };
    Table { data, relay, seats, truth, now }
}

impl Table {
    fn advance(&mut self, player: usize, input: Input) -> Result<Status, Error> {
        // A test waiting for something that never comes has to fail, not to run forever.
        assert!(self.now < Duration::from_secs(180), "this match takes too long");
        let seat = &mut self.seats[player];
        let session = seat.session.as_mut().unwrap();
        let mut calls = 0;
        let status = session.advance_at(self.now, &self.data, input, |_, events| {
            calls += 1;
            for name in events.as_slice().iter().filter_map(name) {
                *seat.heard.entry(name).or_default() += 1;
            }
        })?;
        assert_eq!(calls, u32::from(status.ticked));
        let (state, ticks) = &mut seat.replay;
        session.settled(|tick, inputs| {
            assert_eq!(tick, *ticks);
            step(&self.data, state, inputs, &mut sim::Events::default());
            *ticks += 1;
        });
        assert!(status.rolled_back <= MAX_ROLLBACK);
        seat.notices.extend(session.notices());
        seat.status = Some(status);
        Ok(status)
    }

    /// One tick for everyone.
    fn tick(&mut self, mash: bool) {
        self.now += TICK;
        self.relay.pump(self.now);
        for player in 0..self.seats.len() {
            if self.seats[player].session.is_some() {
                let input = if mash { self.seats[player].masher.play() } else { Input::default() };
                self.advance(player, input).unwrap();
            }
        }
        self.check();
    }

    fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.tick(true);
        }
    }

    /// Follows the match from the inputs of the first player still there, and compares every session with it.
    fn check(&mut self) {
        let Some(witness) = self.seats.iter().find_map(|s| s.session.as_ref()) else { return };
        while self.truth.frame < witness.rollback().settled {
            let input = |p| Input::from_bits(witness.rollback().history(p, self.truth.frame).next().unwrap_or(0));
            let inputs = std::array::from_fn(input);
            let mut events = sim::Events::default();
            step(&self.data, &mut self.truth.state, &inputs, &mut events);
            self.truth.frame += 1;
            self.truth.hashes.insert(self.truth.frame, self.truth.state.hash());
            for name in events.as_slice().iter().filter_map(name) {
                *self.truth.events.entry(name).or_default() += 1;
            }
        }
        for session in self.seats.iter().filter_map(|s| s.session.as_ref()) {
            let (frame, hash) = session.rollback().check();
            if let Some(expected) = self.truth.hashes.get(&frame) {
                assert_eq!(hash, *expected, "player {} is wrong at tick {frame}", session.me());
                self.truth.checked += 1;
            }
        }
        // Not those who left: they played their very last inputs, which may never have reached the others.
        for (player, seat) in self.seats.iter().enumerate().filter(|(_, s)| s.session.is_some()) {
            let (state, ticks) = &seat.replay;
            if let Some(expected) = self.truth.hashes.get(ticks) {
                assert_eq!(state.hash(), *expected, "the replay of player {player} is wrong at tick {ticks}");
            }
        }
    }

    /// Lets everything arrive, then checks that all sessions ended up in the very same state.
    fn settle(&mut self) {
        self.relay.weather = CALM;
        for _ in 0..90 {
            self.tick(false);
        }
        let checks: Vec<_> = self.seats.iter().filter_map(|s| Some(s.session.as_ref()?.rollback().check())).collect();
        assert!(checks[0].0 + 60 > self.truth.frame);
        for seat in self.seats.iter().filter(|s| s.session.is_some()) {
            assert!(seat.replay.1 + 30 > self.truth.frame, "the replay stopped at tick {}", seat.replay.1);
        }
        // Players may be a few ticks apart, on either side of a check.
        for check in &checks {
            assert_eq!(self.truth.hashes.get(&check.0).copied().unwrap_or(check.1), check.1);
        }
        assert!(self.truth.checked > 0);
    }

    fn frame(&self, player: usize) -> u32 {
        self.seats[player].session.as_ref().unwrap().rollback().runner.frame
    }
}

// ---------------------------------------------------------------- tests

#[test]
fn saving_and_loading_never_changes_the_match() {
    let data = game();
    let entrants = std::array::from_fn(|i| Some(Entrant { fighter: i as u8 % 2, ..Entrant::default() }));
    for seed in 0..3 {
        let state = new_match(&data, &MatchSetup { stage: 0, rules: endless(), entrants, seed });
        let mut session: SyncTestSession<Config> = SessionBuilder::new()
            .with_num_players(MAX_FIGHTERS)
            .unwrap()
            .with_max_prediction_window(MAX_ROLLBACK as usize)
            .with_check_distance(MAX_ROLLBACK as usize - 1)
            .start_synctest_session()
            .unwrap();
        let mut runner = Runner::new(state);
        runner.hash_all = true;
        let mut mashers: [Masher; MAX_FIGHTERS] = std::array::from_fn(|i| Masher::new(seed * 10 + i as u64));
        for _ in 0..4000 {
            for (player, masher) in mashers.iter_mut().enumerate() {
                session.add_local_input(player, masher.play().to_bits()).unwrap();
            }
            let requests = session.advance_frame().unwrap();
            runner.fulfil(&data, requests, |_, _| {}).unwrap();
        }
        let falls: u32 = runner.state.fighters.iter().map(|f| u32::from(f.stats.falls)).sum();
        assert!(falls > 5, "a match where nothing happens proves nothing: {falls} falls");
    }
}

#[test]
fn two_players_agree_through_latency_jitter_and_loss() {
    for (seed, delay) in [(1, 0), (2, 2), (3, 5)] {
        let mut table = sit(2, STORM, delay, seed);
        table.run(3000);
        table.settle();
        assert!(table.truth.frame > 2500, "too slow: {}", table.truth.frame);
        assert!(table.truth.checked > 1000);
    }
}

#[test]
fn four_players_agree_through_latency_jitter_and_loss() {
    let mut table = sit(4, STORM, 1, 7);
    table.run(2000);
    table.settle();
    assert!(table.truth.frame > 1500);
}

#[test]
fn a_quiet_network_never_waits() {
    let mut table = sit(3, Weather { latency: 25, ..CALM }, 2, 5);
    for _ in 0..600 {
        table.tick(true);
        assert!(table.seats.iter().all(|s| s.status.unwrap().ticked));
    }
}

#[test]
fn every_event_is_given_once() {
    let (mut hits, mut real, mut given) = (0, 0, 0);
    for seed in 0..4 {
        let mut table = sit(4, STORM, 1, 30 + seed);
        table.run(2000);
        table.settle();
        let truth = &table.truth.events;
        for seat in &table.seats {
            for (name, count) in truth {
                let heard = seat.heard.get(name).copied().unwrap_or(0);
                assert!(heard >= *count, "{name}: happened {count} times, heard {heard}");
                hits += usize::from(name.starts_with("hit")) * count;
            }
            real += truth.values().sum::<usize>();
            given += seat.heard.values().sum::<usize>();
        }
    }
    assert!(hits > 100 && real > 2000, "too quiet to prove anything: {hits} hits, {real} events");
    // Predictions that never happened cannot be taken back, but they have to stay rare.
    assert!(given < real * 5 / 4, "gave {given} events for {real} real ones");
}

#[test]
fn a_press_during_a_wait_is_not_lost() {
    let mut table = sit(2, CALM, 0, 3);
    for _ in 0..60 {
        table.tick(false);
    }
    table.relay.cut = [[true; MAX_FIGHTERS]; MAX_FIGHTERS];
    while table.seats[0].status.unwrap().ticked {
        table.tick(false);
    }
    assert_eq!(table.seats[0].status.unwrap().waiting_for, Some(1));
    let waiting = table.frame(0);
    let attack = Input { buttons: button::ATTACK, ..Input::default() };
    assert!(!table.advance(0, attack).unwrap().ticked);
    assert!(!table.advance(0, Input::default()).unwrap().ticked);
    table.relay.cut = [[false; MAX_FIGHTERS]; MAX_FIGHTERS];
    for _ in 0..10 {
        table.tick(false);
    }
    let history: Vec<u64> = table.seats[0].session.as_ref().unwrap().rollback().history(0, waiting).collect();
    assert_eq!(history[0], attack.to_bits());
    assert!(history[1..].iter().all(|input| *input == 0));
}

#[test]
fn the_player_ahead_slows_down_until_both_are_level() {
    let mut table = sit(2, Weather { latency: 30, ..CALM }, 2, 4);
    // The second player starts six ticks late, then each runs on their own clock.
    let mut due = [table.now, table.now + TICK * 6];
    let mut apart = 0;
    for _ in 0..20_000 {
        table.now += Duration::from_millis(1);
        table.relay.pump(table.now);
        for (player, due) in due.iter_mut().enumerate() {
            if table.now >= *due {
                let status = table.advance(player, Input::default()).unwrap();
                assert!((1.0..=1.05).contains(&status.pace));
                *due += TICK.mul_f32(status.pace);
            }
        }
        apart = table.frame(0).abs_diff(table.frame(1));
    }
    assert!(apart <= 1, "{apart} ticks apart");
    assert!(table.seats[0].status.unwrap().ahead.abs() < 1.0);
}

#[test]
fn everyone_sees_the_same_end_and_can_then_leave() {
    let rules = Rules { stocks: 1, time: 5, ..Rules::default() };
    for seed in 0..12 {
        let players = 2 + seed as usize % 3;
        let mut table = sit_for(rules, players, STORM, (seed % 4) as u8, 300 + seed);
        let mut ticks = 0;
        while table.seats.iter().any(|s| s.session.is_some()) {
            table.tick(true);
            for seat in &mut table.seats {
                if seat.session.as_ref().is_some_and(Session::finished) {
                    seat.session.take().unwrap().leave();
                }
            }
            ticks += 1;
            assert!(ticks < 5000, "seed {seed}: the match never ended");
        }
        let (end, length) = table.seats[0].replay;
        assert_eq!(end.phase, Phase::Over);
        for seat in &table.seats {
            assert_eq!((seat.replay.0.hash(), seat.replay.1), (end.hash(), length), "seed {seed}");
        }
    }
}

#[test]
fn losing_the_last_packets_does_not_change_the_end() {
    for seed in 0..8 {
        let mut table = sit_for(Rules { stocks: 1, time: 5, ..Rules::default() }, 2, CALM, 0, 320 + seed);
        let mut since_cut = 0;
        while table.seats.iter().any(|s| s.session.is_some()) {
            // From just before the end, and for half a second, player 1 hears nothing.
            let state = table.seats[1].session.as_ref().map(|s| *s.state());
            let ending = state.is_some_and(|s| s.phase == Phase::Finish && s.phase_ticks >= sim::consts::FINISH - 4);
            since_cut += u32::from(ending || since_cut > 0);
            table.relay.cut[0][1] = (1..30).contains(&since_cut);
            table.tick(true);
            for seat in &mut table.seats {
                if seat.session.as_ref().is_some_and(Session::finished) {
                    seat.session = None;
                }
            }
        }
        let [a, b] = [0, 1].map(|player| &table.seats[player].replay);
        assert_eq!((a.0.phase, a.0.hash(), a.1), (b.0.phase, b.0.hash(), b.1), "seed {seed}");
        assert_eq!(a.0.phase, Phase::Over);
    }
}

#[test]
fn nobody_can_keep_the_others_after_the_end() {
    let mut table = sit_for(Rules { stocks: 1, time: 5, ..Rules::default() }, 2, CALM, 1, 35);
    let finished = |table: &Table| table.seats[0].session.as_ref().unwrap().finished();
    while table.seats[0].replay.0.phase != Phase::Finish {
        table.tick(true);
    }
    // Player 1 goes on playing, but claims that our last inputs never came.
    table.relay.cut[1][0] = true;
    let stuck = table.frame(0) - 20;
    let mut waited = 0;
    while !finished(&table) {
        table.now += TICK;
        table.relay.pump(table.now);
        table.advance(1, Input::default()).unwrap();
        let session = table.seats[1].session.as_ref().unwrap();
        let first = session.rollback().have()[1].saturating_sub(32);
        let packed = PackedInputs::new(session.rollback().history(1, first));
        let play = plausible(&table);
        let have = [stuck, play.have[1], 0, 0];
        table.forge(Play { have, inputs: [packed.section(1, first), None, None, None], ..play });
        table.advance(0, Input::default()).unwrap();
        waited += u32::from(table.seats[0].replay.0.phase == Phase::Over);
        assert!(waited < 320, "player 0 cannot leave");
    }
    assert!(waited > 280, "waited {waited} ticks");
    assert_eq!(table.seats[0].notices, []);
}

#[test]
fn a_player_who_quits_is_replaced_by_nobody() {
    let mut table = sit(2, CALM, 1, 8);
    table.run(200);
    table.seats[1].session.take().unwrap().leave();
    table.run(300);
    assert_eq!(table.seats[0].notices, [Notice::Left { player: 1 }]);
    assert_eq!(table.seats[0].session.as_ref().unwrap().opponents(), 0);
    table.settle();
    assert!(table.truth.frame > 500);
}

#[test]
fn survivors_agree_on_the_last_input_of_a_lost_player() {
    // The connection breaks at a different moment for each survivor, at every phase of the exchange.
    for case in 0..24_u32 {
        let weather = if case % 2 == 0 { CALM } else { Weather { latency: 20, jitter: 20, loss: 5, twice: 0 } };
        let mut table = sit(4, weather, (case % 4) as u8, 100 + u64::from(case));
        table.run(100);
        for (tick, to) in [(0, case % 3), (case % 7, (case + 1) % 3), (case % 11, (case + 2) % 3)] {
            table.run(tick as usize);
            table.relay.cut[3][to as usize] = true;
        }
        table.seats[3].session = None;
        table.relay.cut[3] = [true; MAX_FIGHTERS];
        table.run(700);
        for survivor in 0..3 {
            let seat = &table.seats[survivor];
            assert!(seat.notices.contains(&Notice::Lost { player: 3 }), "case {case}: {:?}", seat.notices);
            assert_eq!(seat.session.as_ref().unwrap().opponents(), 2);
        }
        table.settle();
        assert!(table.truth.frame > 300, "case {case}: stuck at {}", table.truth.frame);
    }
}

#[test]
fn players_who_leave_together_stop_at_their_own_last_input() {
    let data = game();
    let entrants = std::array::from_fn(|i| Some(Entrant { fighter: i as u8 % 2, ..Entrant::default() }));
    let start =
        new_match(&data, &MatchSetup { stage: 0, rules: Rules { training: true, ..endless() }, entrants, seed: 1 });
    // Player 0 is us. The others run until they leave, except that player 1 may stay.
    let held = [0, 60, 120, -120].map(|x| Input { stick: [x, 0], ..Input::default() });
    let (first, last) = (30, 56);
    let mut ends = Vec::new();
    for case in 0..64 {
        let nth = |n: usize| [first, first + 1, first + 4, first + 7][n % 4];
        let counts = [last, if case < 16 { last } else { nth(case / 16) }, nth(case / 4), nth(case)];
        let mut truth = start;
        for tick in 0..last {
            let inputs = std::array::from_fn(|p| if tick < counts[p] { held[p] } else { Input::default() });
            step(&data, &mut truth, &inputs, &mut sim::Events::default());
        }
        let expected = truth.hash();
        assert!(!ends.contains(&expected), "the last inputs change nothing");
        ends.push(expected);

        // Whatever tick we are at when we learn it, whoever is retired first, and however long before the other.
        for at in first..counts.into_iter().min().unwrap() + MAX_ROLLBACK {
            for (nth, order) in [[1, 2, 3], [3, 2, 1], [2, 3, 1], [3, 1, 2]].into_iter().cycle().take(12).enumerate() {
                let gap = [0, 1, 4][nth / 4];
                let mut rollback = Rollback::new(start, 0, 0).unwrap();
                for player in 1..MAX_FIGHTERS {
                    rollback.receive(player, 0, (0..counts[player]).map(|_| held[player].to_bits()));
                }
                let mut since = 0;
                for _ in 0..100 {
                    if rollback.runner.frame >= at {
                        for (player, when) in order.into_iter().zip([0, gap, 2 * gap]) {
                            if since == when && counts[player] < last {
                                rollback.retire(player);
                            }
                        }
                        since += 1;
                    }
                    if rollback.runner.frame < last {
                        rollback.advance(&data, held[0].to_bits(), |_, _| {}).unwrap();
                    }
                }
                let about = format!("last inputs {counts:?}, at tick {at}, {order:?} {gap} calls apart");
                assert_eq!(rollback.runner.frame, last, "stuck: {about}");
                assert_eq!(rollback.runner.state.hash(), expected, "{about}");
            }
        }
    }
}

#[test]
fn survivors_apart_agree_when_two_players_leave_together() {
    let run = Input { stick: [120, 0], ..Input::default() };
    let tick = |table: &mut Table| {
        table.now += TICK;
        table.relay.pump(table.now);
        for player in 0..4 {
            if table.seats[player].session.is_some() {
                table.advance(player, if player >= 2 { run } else { Input::default() }).unwrap();
            }
        }
        table.check();
    };
    for case in 0..10 {
        let (apart, early) = (case % 5, 2 + case / 5);
        let mut table = sit(4, CALM, 0, 360 + case as u64);
        while table.frame(0) < 190 {
            tick(&mut table);
        }
        for _ in 0..apart {
            table.advance(0, Input::default()).unwrap();
        }
        // The last three ticks of one of them never arrive.
        table.relay.pump(table.now);
        table.relay.cut[early] = [true; MAX_FIGHTERS];
        for _ in 0..3 {
            tick(&mut table);
        }
        table.relay.pump(table.now);
        table.relay.cut[early] = [false; MAX_FIGHTERS];
        table.seats[2].session = None;
        table.seats[3].session = None;
        for _ in 0..60 {
            tick(&mut table);
        }
        let have = table.seats[0].session.as_ref().unwrap().rollback().have();
        assert_eq!(have[early] + 3, have[5 - early], "case {case}");
        table.settle();
        assert!(table.truth.frame > 300, "case {case}: stuck at {}", table.truth.frame);
    }
}

#[test]
fn a_short_cut_is_only_an_interruption() {
    let mut table = sit(2, CALM, 1, 9);
    table.run(100);
    table.relay.cut = [[true; MAX_FIGHTERS]; MAX_FIGHTERS];
    table.run(120);
    table.relay.cut = [[false; MAX_FIGHTERS]; MAX_FIGHTERS];
    table.run(200);
    for (player, seat) in table.seats.iter().enumerate() {
        let player = 1 - player as u8;
        assert_eq!(seat.notices, [Notice::Interrupted { player }, Notice::Resumed { player }]);
    }
    table.settle();
}

#[test]
fn a_player_the_others_gave_up_on_is_told() {
    let mut table = sit(3, CALM, 1, 10);
    table.run(100);
    // Player 2 still hears the others, who do not hear them.
    let mut told = false;
    for tick in 0..500 {
        table.relay.cut[2] = [tick < 400; MAX_FIGHTERS];
        table.now += TICK;
        table.relay.pump(table.now);
        for player in 0..3 {
            match table.advance(player, Input::default()) {
                Ok(_) => {}
                Err(Error::Dropped) if player == 2 => told = true,
                Err(e) => panic!("player {player}: {e}"),
            }
        }
    }
    assert!(told);
}

#[test]
fn different_matches_are_noticed() {
    let mut table = sit(2, CALM, 1, 12);
    table.run(50);
    // A machine with other rules: gravity is not the same there.
    let mut other = game();
    for fighter in &mut other.fighters {
        fighter.attributes.gravity *= 1.01;
    }
    let mut caught = [false; 2];
    for _ in 0..600 {
        table.now += TICK;
        table.relay.pump(table.now);
        for (player, caught) in caught.iter_mut().enumerate() {
            let input = table.seats[player].masher.play();
            let data = if player == 1 { &other } else { &table.data };
            let session = table.seats[player].session.as_mut().unwrap();
            if let Err(e) = session.advance_at(table.now, data, input, |_, _| {}) {
                assert!(matches!(e, Error::Desync { .. }), "{e}");
                *caught = true;
            }
        }
    }
    assert_eq!(caught, [true; 2]);
}

// ---------------------------------------------------------------- hostile packets

fn random_play<'a>(rng: &mut Rng, token: u64, packed: &'a [PackedInputs; 4]) -> Play<'a> {
    let extremes = [0, 1, 100, 255, 1 << 20, i32::MAX as u32, i32::MAX as u32 + 1, u32::MAX - 1, u32::MAX];
    let mut number = || if rng.chance(50) { extremes[rng.below(9) as usize] } else { rng.below(400) };
    Play {
        token,
        from: 1,
        stamp: (number(), Some((number(), number()))),
        frame: number(),
        lead: f32::from_bits(number()).clamp(-1e30, 1e30),
        // Never claims that player 0 is gone, which would rightly end the match at once.
        gone: number() as u8 & !1,
        have: std::array::from_fn(|_| number()),
        check: (0, 0),
        inputs: std::array::from_fn(|i| packed[i].section(number() as u8 % 4, number())),
    }
}

#[test]
fn a_hostile_player_cannot_crash_the_others() {
    let packed: [PackedInputs; 4] =
        std::array::from_fn(|i| PackedInputs::new((0..[1, 5, 32, 0][i]).map(|n| n * 0x0101)));
    for seed in 0..30 {
        let mut table = sit(3, CALM, (seed % 3) as u8, 200 + seed);
        table.run(40);
        let token = table.seats[0].session.as_ref().unwrap().token();
        // Player 1 turns hostile towards player 0, and may have told player 2 the truth before.
        table.relay.cut[1][0] = true;
        let mut rng = Rng::new(seed);
        let mut bytes = Vec::new();
        for _ in 0..500 {
            table.now += TICK;
            table.relay.pump(table.now);
            for _ in 0..3 {
                Packet::Play(random_play(&mut rng, token, &packed)).write(&mut bytes);
                table.relay.sockets[1].send_to(&bytes, table.relay.players[0]).unwrap();
            }
            for player in [0, 2] {
                let input = table.seats[player].masher.play();
                match table.advance(player, input) {
                    // Lying about one's inputs does put the matches out of sync, and that is noticed.
                    Ok(_) | Err(Error::Desync { .. } | Error::Dropped) => {}
                    Err(e) => panic!("{e}"),
                }
            }
        }
    }
}

/// A packet from player 1 that is well-formed and in step, for the caller to twist.
fn plausible(table: &Table) -> Play<'static> {
    let session = table.seats[0].session.as_ref().unwrap();
    let have = session.rollback().have();
    let stamp = (table.now.as_micros() as u32, None);
    let frame = table.frame(0);
    Play { token: session.token(), from: 1, stamp, frame, lead: 0.0, gone: 0, have, check: (0, 0), inputs: [None; 4] }
}

impl Table {
    /// Speaks to player 0 in the name of player 1.
    fn forge(&self, play: Play<'_>) {
        let mut bytes = Vec::new();
        Packet::Play(play).write(&mut bytes);
        self.relay.sockets[1].send_to(&bytes, self.relay.players[0]).unwrap();
    }
}

#[test]
fn inputs_from_the_far_future_are_ignored() {
    let mut table = sit(2, CALM, 1, 31);
    table.run(50);
    table.relay.cut[1][0] = true;
    let packed = PackedInputs::new([0; 32].into_iter());
    for _ in 0..100 {
        table.now += TICK;
        table.relay.pump(table.now);
        for _ in 0..10 {
            let have = table.seats[0].session.as_ref().unwrap().rollback().have()[1];
            table.forge(Play { inputs: [packed.section(1, have), None, None, None], ..plausible(&table) });
            table.advance(0, Input::default()).unwrap();
        }
    }
}

/// Player 1 only sends twisted packets without inputs. Returns how many ticks player 0 waited.
fn withhold(table: &mut Table, twist: impl Fn(Play<'static>) -> Play<'static>) -> u32 {
    table.relay.cut[1][0] = true;
    let mut waited = 0;
    for _ in 0..1000 {
        table.now += TICK;
        table.relay.pump(table.now);
        table.forge(twist(plausible(table)));
        waited += u32::from(!table.advance(0, Input::default()).unwrap().ticked);
    }
    waited
}

#[test]
fn a_player_who_talks_but_sends_no_input_is_given_up_on() {
    // Player 2 leaves, and player 1 claims to know more about it than it will ever tell.
    let mut table = sit(3, CALM, 1, 32);
    table.run(50);
    table.seats[2].session = None;
    let waited = withhold(&mut table, |play| Play { gone: 0b100, have: [play.have[0], 0, u32::MAX, 0], ..play });
    assert_eq!(table.seats[0].notices, [Notice::Left { player: 2 }, Notice::Lost { player: 1 }]);
    assert!((290..330).contains(&waited), "waited {waited} ticks");

    // Player 1 claims that our inputs do not arrive.
    let mut table = sit(2, CALM, 1, 34);
    table.run(50);
    let waited = withhold(&mut table, |play| Play { have: [0; MAX_FIGHTERS], ..play });
    assert_eq!(table.seats[0].notices, [Notice::Lost { player: 1 }]);
    assert!(waited < 630, "waited {waited} ticks");
}

#[test]
fn the_right_player_is_blamed_when_everyone_waits() {
    // Player 2 answers player 1 but not player 0, who then waits, so player 1 waits for player 0. The network gets
    // slower meanwhile, so everyone has to decide before hearing what the others decided.
    let mut table = sit(3, Weather { latency: 20, ..CALM }, 0, 33);
    table.run(50);
    let session = table.seats[2].session.as_ref().unwrap();
    let token = session.token();
    table.relay.cut[2][0] = true;
    for tick in 0..500 {
        if tick == 60 {
            table.relay.weather.latency = 400;
        }
        let mut bytes = Vec::new();
        let stamp = (table.now.as_micros() as u32, None);
        let (from, frame) = (2, table.frame(2));
        let have = table.seats[2].session.as_ref().unwrap().rollback().have();
        let silent = Play { token, from, stamp, frame, lead: 0.0, gone: 0, have, check: (0, 0), inputs: [None; 4] };
        Packet::Play(silent).write(&mut bytes);
        table.relay.sockets[2].send_to(&bytes, table.relay.players[0]).unwrap();
        table.now += TICK;
        table.relay.pump(table.now);
        for player in 0..3 {
            match table.advance(player, Input::default()) {
                Err(Error::Dropped) if player == 2 => {}
                Ok(_) => {}
                Err(e) => panic!("player {player}: {e}"),
            }
        }
    }
    for player in 0..2 {
        assert_eq!(table.seats[player].notices, [Notice::Lost { player: 2 }], "seen by player {player}");
    }
}

#[test]
fn a_player_who_is_not_heard_does_not_blame_the_one_who_waits_for_them() {
    // Player 2 no longer hears player 0, stops, and so makes player 0 wait. Player 0 has to decide before learning why.
    let mut table = sit(3, Weather { latency: 20, ..CALM }, 0, 34);
    table.run(50);
    table.relay.cut[0][2] = true;
    let mut dropped = false;
    for tick in 0..700 {
        if tick == 60 {
            table.relay.weather.latency = 400;
        }
        table.now += TICK;
        table.relay.pump(table.now);
        for player in 0..3 {
            match table.advance(player, Input::default()) {
                Err(Error::Dropped) if player == 0 => dropped = true,
                Ok(_) => {}
                Err(e) => panic!("player {player}: {e}"),
            }
        }
    }
    assert!(dropped);
    for player in 0..3 {
        let lost = table.seats[player].notices.iter().filter(|n| matches!(n, Notice::Lost { .. }));
        let expected: &[Notice] = if player == 0 { &[] } else { &[Notice::Lost { player: 0 }] };
        assert!(lost.eq(expected), "seen by player {player}: {:?}", table.seats[player].notices);
    }
}

#[test]
fn noise_does_not_disturb_a_match() {
    let mut table = sit(2, CALM, 1, 21);
    let stranger = UdpSocket::bind((LOCAL, 0)).unwrap();
    let mut rng = Rng::new(5);
    for _ in 0..600 {
        for _ in 0..20 {
            let length = rng.below(MAX_PACKET as u32 + 300) as usize;
            let bytes: Vec<u8> = (0..length).map(|_| rng.below(256) as u8).collect();
            stranger.send_to(&bytes, table.relay.players[0]).unwrap();
            table.relay.sockets[1].send_to(&bytes, table.relay.players[0]).unwrap();
        }
        table.tick(true);
    }
    table.settle();
    assert!(table.truth.frame > 550);
}

fn one_of_each<'a>(packed: &'a PackedInputs) -> Vec<Packet<'a>> {
    let players = [Some(ready(1)), Some(ready(0)), None, None];
    let rules = Rules { players: 2, stocks: 4, time: 300, launch_rate: 1.5, final_smash: true, ..Rules::default() };
    let v6: SocketAddr = "[2001:db8::1]:7000".parse().unwrap();
    let stamp = (u32::MAX, Some((3, 4)));
    vec![
        Packet::Join { nonce: 1, token: 2, build: 3, content: u64::MAX, player: ready(1), stamp },
        Packet::Challenge { nonce: 5, token: 6 },
        Packet::Refuse { nonce: 7, reason: Refusal::Started },
        Packet::Seats { nonce: 8, seat: 3, players, stamp: (9, None) },
        Packet::Start {
            nonce: 10,
            token: 11,
            seat: 1,
            setup: Setup { stage: 2, rules, seed: 12, players },
            addresses: [None, Some((LOCAL, 80).into()), Some(v6), None],
        },
        Packet::Meet { token: 13, from: 2, heard: 7 },
        Packet::Play(Play {
            token: 14,
            from: 3,
            stamp,
            frame: 15,
            lead: -2.5,
            gone: 4,
            have: [1, 2, 3, u32::MAX],
            check: (30, 16),
            inputs: [packed.section(3, 17), packed.section(2, u32::MAX), None, None],
        }),
        Packet::Bye { secret: 18, dropped: true },
    ]
}

#[test]
fn packets_survive_the_trip_and_nothing_else_does() {
    let packed =
        PackedInputs::new([Input { stick: [-120, 120], cstick: [1, -1], buttons: 0x7f }.to_bits(); 9].into_iter());
    let mut rng = Rng::new(1);
    let mut bytes = Vec::new();
    for packet in one_of_each(&packed) {
        packet.write(&mut bytes);
        assert_eq!(wire::read(&bytes), Some(packet));
        for length in 0..bytes.len() {
            // A list of inputs may end anywhere between two sections, never inside one.
            let cut = wire::read(&bytes[..length]);
            assert!(cut.is_none() || matches!(cut, Some(Packet::Play(_))));
        }
        for _ in 0..20_000 {
            let mut broken = bytes.clone();
            for _ in 0..=rng.below(4) {
                let at = 4 + rng.below(broken.len() as u32 - 4) as usize;
                broken[at] = rng.below(256) as u8;
            }
            // Anything goes, as long as it can be read twice the same way.
            if let Some(packet) = wire::read(&broken) {
                let mut again = Vec::new();
                packet.write(&mut again);
                assert_eq!(again.len(), broken.len());
            }
        }
    }
}

// ---------------------------------------------------------------- lobby

struct Hall {
    lobbies: Vec<Lobby>,
    data: GameData,
    now: Duration,
}

impl Hall {
    fn new() -> Hall {
        let data = game();
        let host = Lobby::host(0, Identity::new("test", 1, &data), ready(0)).unwrap();
        Hall { lobbies: vec![host], data, now: Duration::ZERO }
    }

    fn join(&mut self, build: &str, content: u64) {
        let address = format!("127.0.0.1:{}", self.lobbies[0].port().unwrap());
        self.lobbies.push(Lobby::join(&address, Identity::new(build, content, &self.data), ready(1)).unwrap());
    }

    /// Runs for a while, and returns the first error of each lobby.
    fn run(&mut self, time: Duration) -> Vec<Option<Error>> {
        let mut errors: Vec<Option<Error>> = self.lobbies.iter().map(|_| None).collect();
        let end = self.now + time;
        while self.now < end {
            self.now += TICK;
            for (lobby, error) in self.lobbies.iter_mut().zip(&mut errors) {
                if error.is_none() {
                    *error = lobby.poll_at(self.now, &self.data).err();
                }
            }
        }
        errors
    }

    fn seated(&self) -> usize {
        self.lobbies[0].players().iter().flatten().count()
    }
}

const SHORT: Duration = Duration::from_millis(500);

#[test]
fn a_guest_must_run_the_same_game() {
    let mut hall = Hall::new();
    hall.join("older", 1);
    hall.join("test", 2);
    let errors = hall.run(SHORT);
    assert!(errors[0].is_none());
    assert!(matches!(errors[1], Some(Error::Refused(Refusal::Build))));
    assert!(matches!(errors[2], Some(Error::Refused(Refusal::Content))));
    assert_eq!(hall.seated(), 1);
}

#[test]
fn a_full_or_started_lobby_refuses_guests() {
    let mut hall = Hall::new();
    for _ in 0..3 {
        hall.join("test", 1);
    }
    assert!(hall.run(SHORT).iter().all(Option::is_none));
    assert_eq!(hall.seated(), 4);
    hall.join("test", 1);
    assert!(matches!(hall.run(SHORT)[4], Some(Error::Refused(Refusal::Full))));

    let mut hall = Hall::new();
    hall.join("test", 1);
    hall.run(SHORT);
    hall.lobbies[0].start_at(hall.now, 0, endless()).unwrap();
    hall.join("test", 1);
    hall.lobbies.remove(1);
    let errors = hall.run(SHORT);
    assert!(matches!(errors[1], Some(Error::Refused(Refusal::Started))), "{errors:?}");
}

#[test]
fn choices_and_departures_reach_everyone() {
    let mut hall = Hall::new();
    hall.join("test", 1);
    hall.join("test", 1);
    hall.run(SHORT);
    let choice = Player { palette: 7, ready: false, ..ready(0) };
    hall.lobbies[2].choose(choice);
    hall.run(SHORT);
    let seat = usize::from(hall.lobbies[2].seat().unwrap());
    assert!(hall.lobbies.iter().all(|l| l.players()[seat] == Some(choice)));
    assert!(hall.lobbies[1].ping().is_some());
    assert!(matches!(hall.lobbies[0].start_at(hall.now, 0, endless()), Err(Error::CannotStart)));

    hall.lobbies.remove(1);
    hall.run(SHORT);
    assert_eq!(hall.seated(), 2);
    assert_eq!(hall.lobbies[1].seat(), Some(1));

    hall.lobbies.remove(0);
    let errors = hall.run(SHORT);
    assert!(matches!(errors[0], Some(Error::HostLost)));
}

/// The next packet that arrives here.
fn hear(socket: &UdpSocket, buffer: &mut [u8; 2048]) -> usize {
    socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    socket.recv(buffer).unwrap()
}

fn tell(socket: &UdpSocket, packet: Packet<'_>, to: u16) {
    let mut bytes = Vec::new();
    packet.write(&mut bytes);
    socket.send_to(&bytes, (LOCAL, to)).unwrap();
}

/// Choices that no game offers.
fn impossible() -> [Player; 3] {
    [Player { fighter: 2, ..ready(0) }, Player { fighter: 255, ..ready(0) }, Player { palette: PALETTES, ..ready(0) }]
}

#[test]
fn a_host_cannot_seat_players_who_cannot_exist() {
    assert_eq!(usize::from(PALETTES), content::PALETTES);
    let data = game();
    let (us, host) = (Some(ready(1)), Some(ready(0)));
    // What a hostile host says, and whether the guest believes it.
    let mut lies = vec![
        (1, [host, us, None, None], true),
        (3, [host, host, host, us], true),
        (0, [host, us, None, None], false),
        (2, [host, us, None, None], false),
        (1, [host, None, None, None], false),
        (1, [None, us, None, None], false),
        (1, [None; MAX_FIGHTERS], false),
        (3, [host, us, None, us], false),
    ];
    for bad in impossible() {
        lies.push((1, [Some(bad), us, None, None], false));
        lies.push((1, [host, us, Some(bad), None], false));
    }
    for (seat, players, believed) in lies {
        let socket = UdpSocket::bind((LOCAL, 0)).unwrap();
        let address = socket.local_addr().unwrap().to_string();
        let mut guest = Lobby::join(&address, Identity::new("test", 1, &data), ready(1)).unwrap();
        guest.poll_at(TICK, &data).unwrap();
        let mut buffer = [0; 2048];
        let length = hear(&socket, &mut buffer);
        let Some(Packet::Join { nonce, .. }) = wire::read(&buffer[..length]) else { panic!("not a guest") };
        tell(&socket, Packet::Seats { nonce, seat, players, stamp: (0, None) }, guest.port().unwrap());
        let answer = guest.poll_at(TICK * 2, &data);
        if believed {
            answer.unwrap();
            assert_eq!((guest.seat(), guest.players()), (Some(seat), &players));
        } else {
            assert!(matches!(answer, Err(Error::BadSetup)), "seat {seat} of {players:?}");
            assert_eq!((guest.seat(), guest.players()), (None, &[None; MAX_FIGHTERS]));
        }
    }
}

#[test]
fn a_guest_cannot_choose_what_does_not_exist() {
    let data = game();
    let identity = Identity::new("test", 1, &data);
    let mut host = Lobby::host(0, identity, ready(0)).unwrap();
    let port = host.port().unwrap();
    let socket = UdpSocket::bind((LOCAL, 0)).unwrap();
    let join = |token, player| {
        let Identity { build, content, .. } = identity;
        Packet::Join { nonce: 9, token, build, content, player, stamp: (0, None) }
    };
    tell(&socket, join(0, ready(1)), port);
    host.poll_at(TICK, &data).unwrap();
    let mut buffer = [0; 2048];
    let length = hear(&socket, &mut buffer);
    let Some(Packet::Challenge { token, .. }) = wire::read(&buffer[..length]) else { panic!("not a challenge") };

    // At the door, then once seated.
    for seated in [None, Some(ready(1))] {
        if let Some(player) = seated {
            tell(&socket, join(token, player), port);
        }
        for bad in impossible() {
            tell(&socket, join(token, bad), port);
            host.poll_at(TICK * 2, &data).unwrap();
            assert_eq!(host.players(), &[Some(ready(0)), seated, None, None]);
        }
    }
}

#[test]
fn rules_that_cannot_be_played_do_not_start() {
    let mut hall = Hall::new();
    assert!(hall.lobbies[0].start(0, endless()).is_err(), "alone");
    hall.join("test", 1);
    hall.run(SHORT);
    let bad = [
        (9, endless()),
        (0, Rules { stocks: 0, ..endless() }),
        (0, Rules { launch_rate: f32::NAN, ..endless() }),
        (0, Rules { launch_rate: 0.0, ..endless() }),
    ];
    for (stage, rules) in bad {
        assert!(matches!(hall.lobbies[0].start(stage, rules), Err(Error::CannotStart)));
    }
    hall.lobbies[0].start_at(hall.now, 0, endless()).unwrap();
}

#[test]
fn a_silent_host_or_guest_is_given_up_on() {
    let silent = UdpSocket::bind((LOCAL, 0)).unwrap();
    let mut hall = Hall::new();
    let identity = Identity::new("test", 1, &hall.data);
    hall.lobbies.push(Lobby::join(&silent.local_addr().unwrap().to_string(), identity, ready(0)).unwrap());
    assert_eq!(hall.lobbies[1].stage(), Stage::Connecting);
    assert!(matches!(hall.run(Duration::from_secs(9))[1], Some(Error::NoAnswer)));
}

#[test]
fn addresses_are_checked_and_names_looked_up() {
    let data = game();
    let identity = Identity::new("test", 1, &data);
    for bad in ["", " ", "a b", "host:", "host:0", "host:99999", "1.2.3.4:0", "http://host", ":7000"] {
        assert!(matches!(Lobby::join(bad, identity, ready(0)), Err(Error::BadAddress(_))), "{bad:?}");
    }
    let mut host = Lobby::host(0, identity, ready(0)).unwrap();
    let mut guest = Lobby::join(&format!("localhost:{}", host.port().unwrap()), identity, ready(1)).unwrap();
    let start = Instant::now();
    while guest.stage() != Stage::Open {
        assert!(start.elapsed() < Duration::from_secs(5), "localhost was not found");
        host.poll(&data).unwrap();
        guest.poll(&data).unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_match_over_the_real_clock_reaches_its_end() {
    let data = game();
    let identity = Identity::new("test", 1, &data);
    let mut lobbies = [Lobby::host(0, identity, ready(0)).unwrap(), Lobby::host(0, identity, ready(1)).unwrap()];
    lobbies[1] = Lobby::join(&format!("127.0.0.1:{}", lobbies[0].port().unwrap()), identity, ready(1)).unwrap();
    let mut sessions = [None, None];
    let start = Instant::now();
    while sessions.iter().any(Option::is_none) {
        assert!(start.elapsed() < Duration::from_secs(10));
        for (lobby, session) in lobbies.iter_mut().zip(&mut sessions) {
            if session.is_none() {
                *session = lobby.poll(&data).unwrap();
            }
        }
        if lobbies[0].players().iter().flatten().count() == 2 {
            // Refused once the match has started.
            let _ = lobbies[0].start(0, Rules { stocks: 1, ..Rules::default() });
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    // Player 0 walks off the edge.
    let walk = Input { stick: [-120, 0], ..Input::default() };
    let mut ended = [false; 2];
    while ended != [true; 2] {
        assert!(start.elapsed() < Duration::from_secs(30));
        for (i, session) in sessions.iter_mut().flatten().enumerate() {
            session.advance(&data, if i == 0 { walk } else { Input::default() }, |_, _| {}).unwrap();
            ended[i] = session.state().phase == Phase::Over;
        }
    }
    let [a, b] = sessions.map(Option::unwrap);
    assert_eq!((a.state().winner, b.state().winner), (1, 1));
    assert_eq!(a.state().hash(), b.state().hash());
}
