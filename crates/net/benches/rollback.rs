//! Cost of a full rollback with four fighters: a state restored, then eight ticks simulated and saved.
//!
//! It goes through real sessions, so GGRS, the packets and the state hashes are counted too.
//! Run with `cargo bench -p net`.

use std::path::Path;
use std::time::{Duration, Instant};

use net::{Identity, Lobby, MAX_ROLLBACK, Player, Session};
use sim::{GameData, MAX_FIGHTERS, Phase, Rules};

#[path = "../src/fixture.rs"]
mod fixture;

const BUDGET: Duration = Duration::from_millis(4);
const ROUNDS: usize = 1500;

fn sessions(data: &GameData) -> Result<Vec<Session>, net::Error> {
    let identity = Identity::new("bench", 0, data);
    let player = |i: usize| Player { fighter: (i % data.fighters.len()) as u8, ready: true, ..Player::default() };
    let mut lobbies = vec![Lobby::host(0, identity, player(0))?];
    let host = format!("127.0.0.1:{}", lobbies[0].port().unwrap_or_default());
    for i in 1..MAX_FIGHTERS {
        lobbies.push(Lobby::join(&host, identity, player(i))?);
    }
    for lobby in &mut lobbies {
        lobby.delay = 0;
    }
    let mut sessions: Vec<Option<Session>> = lobbies.iter().map(|_| None).collect();
    let mut started = false;
    while sessions.iter().any(Option::is_none) {
        for (lobby, session) in lobbies.iter_mut().zip(&mut sessions) {
            match session {
                Some(session) => {
                    session.advance(data, sim::Input::default(), |_, _| {})?;
                }
                None => *session = lobby.poll(data)?,
            }
        }
        if !started && lobbies[0].players().iter().flatten().count() == MAX_FIGHTERS {
            lobbies[0].start(0, Rules { stocks: 99, time: 0, ..Rules::default() })?;
            started = true;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(sessions.into_iter().flatten().collect())
}

/// Lets one player run ahead until it has to wait, then gives it everyone's inputs at once.
fn measure(name: &str, data: &GameData) -> Result<Duration, net::Error> {
    let mut sessions = sessions(data)?;
    let mut mashers: Vec<fixture::Masher> = (0..4).map(fixture::Masher::new).collect();
    let mut times = Vec::with_capacity(ROUNDS);
    let mut deepest = 0;
    while times.len() < ROUNDS {
        let (first, others) = sessions.split_at_mut(1);
        while first[0].advance(data, mashers[0].play(), |_, _| {})?.ticked {}
        for (session, masher) in others.iter_mut().zip(&mut mashers[1..]) {
            for _ in 0..MAX_ROLLBACK {
                session.advance(data, masher.play(), |_, _| {})?;
            }
        }
        let start = Instant::now();
        let status = first[0].advance(data, mashers[0].play(), |_, _| {})?;
        let time = start.elapsed();
        deepest = deepest.max(status.rolled_back);
        if status.rolled_back + 1 == MAX_ROLLBACK {
            times.push(time);
        }
        assert!(first[0].state().phase != Phase::Over, "the match ended before the measure");
    }
    times.sort_unstable();
    let at = |percent: usize| times[(times.len() * percent / 100).min(times.len() - 1)];
    println!(
        "{name}: {} ticks in one call, median {:?}, 99% {:?}, worst {:?}, state {} bytes",
        deepest + 1,
        at(50),
        at(99),
        at(100),
        size_of::<sim::MatchState>()
    );
    Ok(at(99))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut slowest = measure("test roster", &fixture::game())?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match content::load(&root) {
        Ok(content) => slowest = slowest.max(measure("real roster", &content.game)?),
        Err(e) => println!("real roster not measured: {e}"),
    }
    if slowest > BUDGET {
        return Err(format!("over the budget of {BUDGET:?}").into());
    }
    Ok(())
}
