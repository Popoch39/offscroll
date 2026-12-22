use crate::harness::*;
use sim::data::*;
use sim::events::Knockout;
use sim::*;

impl Game {
    /// Sends a fighter off after a hit from the other one, with this launch speed.
    fn blast(&mut self, i: usize, at: Vec2, launch: Vec2) {
        let tick = self.state.tick;
        self.float(i, at.x, at.y, 1.0);
        let f = self.f_mut(i);
        f.start_late(Action::Hitstun, 60);
        f.launch = launch;
        f.launch_decay = sim::knockback::launch_decay(launch);
        f.launch_speed = launch.length();
        f.tumble = true;
        f.last_hit_by = i as u8 ^ 1;
        f.last_hit_tick = tick;
    }

    fn knockout(&self) -> Option<(u8, u8, Knockout)> {
        self.events.as_slice().iter().find_map(|e| match e {
            Event::Knockout { fighter, by, kind, .. } => Some((*fighter, *by, *kind)),
            _ => None,
        })
    }
}

#[test]
fn blast_lines_on_four_sides() {
    let cases = [
        (vec2(-239.0, 50.0), vec2(-3.0, 0.0), Some(Knockout::Side)),
        (vec2(239.0, 50.0), vec2(3.0, 0.0), Some(Knockout::Side)),
        (vec2(150.0, -139.5), vec2(0.0, -1.0), Some(Knockout::Bottom)),
        (vec2(0.0, 191.0), vec2(0.0, 5.0), Some(Knockout::Top)),
        // Too slow for the top line.
        (vec2(0.0, 191.0), vec2(0.0, 2.3), None),
    ];
    for (at, launch, expected) in cases {
        let mut g = Game::new();
        g.step();
        g.f_mut(1).percent = 80.0;
        g.blast(1, at, launch);
        g.step();
        assert_eq!(g.knockout().map(|k| k.2), expected, "{at:?}");
        if expected.is_some() {
            assert_eq!(g.knockout().map(|k| k.1), Some(0));
            let f = g.f(1);
            assert_eq!((f.action, f.stocks, f.percent, f.stats.falls), (Action::Dead, 2, 0.0, 1));
            assert_eq!((f.stats.self_destructs, g.f(0).stats.kos), (0, 1));
        }
    }
}

#[test]
fn flying_above_the_top_line_unhurt_is_safe() {
    let mut g = Game::new();
    g.float(1, 0.0, 191.0, 1.0);
    g.f_mut(1).vel.y = 5.0;
    g.run(3);
    assert!(g.f(1).pos.y > 192.0 && g.f(1).stocks == 3);
}

#[test]
fn slow_top_knockouts_are_star_or_screen() {
    let (mut stars, mut screens) = (0, 0);
    for seed in 0..60 {
        let mut g = Game::new();
        g.state.rng = sim::rng::Rng::new(seed);
        g.step();
        g.blast(1, vec2(0.0, 191.0), vec2(0.0, 4.0));
        g.step();
        match g.knockout() {
            Some((1, 0, Knockout::Star)) => stars += 1,
            Some((1, 0, Knockout::Screen)) => screens += 1,
            other => panic!("{other:?}"),
        }
        assert_eq!(g.f(1).length, 140);
        assert_eq!(g.until_action(1, Action::Dead), 141);
    }
    assert!(stars > screens && screens > 0, "{stars} stars, {screens} screens");
}

#[test]
fn a_meteor_kills_before_the_bottom_line() {
    for (meteor, dies) in [(true, true), (false, false)] {
        let mut g = Game::new();
        g.step();
        g.blast(1, vec2(150.0, -104.0), vec2(0.0, -3.5));
        g.f_mut(1).meteor = meteor;
        g.step();
        assert_eq!(g.knockout().is_some(), dies);
    }
}

#[test]
fn a_fall_long_after_a_hit_is_a_self_destruct() {
    for (age, credited) in [(10_800, true), (10_802, false)] {
        let mut g = Game::new();
        g.state.tick = 20_000;
        g.blast(1, vec2(150.0, -139.9), vec2(0.0, -1.0));
        g.f_mut(1).last_hit_tick = 20_001 - age;
        g.step();
        assert_eq!(g.knockout(), Some((1, if credited { 0 } else { NONE }, Knockout::Bottom)));
        assert_eq!(g.f(1).stats.self_destructs, u8::from(!credited));
    }
}

fn respawning() -> Game {
    let mut g = Game::new();
    g.step();
    g.f_mut(1).stale[0].mv = 3;
    g.f_mut(1).ledge_grabs = 4;
    g.blast(1, vec2(239.0, 50.0), vec2(5.0, 0.0));
    g.step();
    assert_eq!((g.f(1).action, g.f(1).ledge_grabs, g.f(1).stale[0].mv), (Action::Dead, 0, NONE));
    g
}

#[test]
fn a_respawn_takes_two_seconds_and_waits_four_more() {
    let mut g = respawning();
    assert_eq!(g.until_action(1, Action::RespawnDescent), 61);
    assert_eq!(g.until_action(1, Action::RespawnWait), 60);
    assert_eq!(g.f(1).pos, vec2(30.0, 60.0));
    assert_eq!(g.until_action(1, Action::Air), 240);
    let mut protected = 0;
    while g.f(1).invincible > 1 {
        g.step();
        protected += 1;
    }
    assert_eq!(protected, 60);
}

#[test]
fn leaving_the_platform_early_protects_for_two_seconds() {
    let mut g = respawning();
    g.until_action(1, Action::RespawnWait);
    g.run(20);
    g.tap(1, JUMP);
    assert_eq!(g.f(1).action, Action::Air);
    let mut protected = 0;
    g.step();
    assert_eq!((g.f(1).action, g.f(1).jumps_left), (Action::AirJump, 0), "airborne on the platform");
    while g.f(1).invincible > 0 {
        g.step();
        protected += 1;
    }
    assert_eq!(protected, 120);
}

#[test]
fn a_fighter_on_the_respawn_platform_cannot_be_hit() {
    let mut g = respawning();
    g.until_action(1, Action::RespawnWait);
    let at = g.f(1).pos;
    g.float(0, at.x - 10.0, at.y + 1.0, 1.0);
    g.start_move(0, Slot::AirNeutral);
    g.run(10);
    assert_eq!((g.f(1).percent, g.f(0).hitlag), (0.0, 0));
}

#[test]
fn the_last_stock_ends_the_match() {
    let mut g = Game::new();
    g.step();
    g.f_mut(1).stocks = 1;
    g.blast(1, vec2(239.0, 50.0), vec2(5.0, 0.0));
    g.step();
    assert!(g.saw(|e| *e == Event::MatchEnded { winner: 0 }));
    assert_eq!((g.state.phase, g.state.winner), (Phase::Finish, 0));
    g.run(151);
    assert_eq!(g.state.phase, Phase::Over);
    let hash = g.state.hash();
    g.run(10);
    assert_eq!(g.state.hash(), hash, "nothing moves any more");
}

#[test]
fn the_timer_gives_the_win_to_the_most_stocks() {
    let mut g = Game::with_rules(&[0, 0], Rules { time: 1, ..Rules::default() });
    g.f_mut(0).stocks = 2;
    let ticks = g.until("the end", |g| g.state.phase == Phase::Finish);
    assert_eq!((ticks, g.state.winner), (60, 1));
}

#[test]
fn equal_stocks_at_the_end_lead_to_sudden_death() {
    let mut g = Game::with_rules(&[0, 0, 0], Rules { time: 1, ..Rules::default() });
    g.f_mut(2).stocks = 1;
    g.f_mut(0).percent = 90.0;
    g.until("sudden death", |g| g.saw(|e| *e == Event::SuddenDeath));
    assert!(g.state.sudden_death && g.state.phase == Phase::Countdown);
    for i in 0..2 {
        let f = g.f(i);
        assert_eq!((f.stocks, f.percent, f.action), (1, 300.0, Action::Idle));
    }
    assert_eq!((g.f(2).action, g.f(2).stocks), (Action::Out, 0));
    g.until("the restart", |g| g.state.phase == Phase::Fight);
    g.run(600);
    assert_eq!(g.state.phase, Phase::Fight, "no timer in sudden death");
    g.blast(0, vec2(-239.0, 50.0), vec2(-5.0, 0.0));
    g.step();
    assert_eq!(g.state.winner, 1);
}

/// Fighters from first to last, as the results page ranks them.
fn ranked(g: &Game) -> Vec<usize> {
    let mut order: Vec<usize> = (0..g.state.players()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((usize::from(g.state.winner) == i, g.f(i).ranking())));
    order
}

#[test]
fn sudden_death_does_not_change_the_rank_of_the_others() {
    let mut g = Game::with_rules(&[0; 4], Rules { time: 1, ..Rules::default() });
    g.step();
    // The last to fall is the one with the fewest stocks.
    for (i, stocks, last_fall) in [(2, 3, 5), (3, 2, 30)] {
        g.f_mut(i).stocks = stocks;
        g.run(last_fall);
        g.blast(i, vec2(-239.0, 50.0), vec2(-5.0, 0.0));
        g.step();
        assert!(g.saw(|e| matches!(e, Event::Knockout { .. })));
    }
    g.until("sudden death", |g| g.saw(|e| *e == Event::SuddenDeath));
    g.until("the restart", |g| g.state.phase == Phase::Fight);
    g.blast(0, vec2(-239.0, 50.0), vec2(-5.0, 0.0));
    g.step();
    assert_eq!(g.state.winner, 1);
    // 3 stocks and the win, 3 stocks, 2 stocks, 1 stock.
    assert_eq!(ranked(&g), [1, 0, 2, 3]);
}

#[test]
fn without_sudden_death_the_last_to_fall_ranks_higher() {
    let mut g = Game::with_rules(&[0; 4], Rules { stocks: 1, time: 0, ..Rules::default() });
    g.step();
    for i in [2, 0, 3] {
        g.blast(i, vec2(-239.0, 50.0), vec2(-5.0, 0.0));
        g.run(10);
    }
    assert_eq!(ranked(&g), [1, 3, 0, 2]);
}

#[test]
fn last_stocks_lost_together_are_a_tie_and_sudden_death_always_ends() {
    let mut winners = [0; 2];
    for seed in 0..40 {
        let mut g = Game::new();
        g.state.rng = sim::rng::Rng::new(seed);
        g.step();
        for i in 0..2 {
            g.f_mut(i).stocks = 1;
            g.blast(i, vec2(239.0, 50.0), vec2(5.0, 0.0));
        }
        g.step();
        assert!(g.saw(|e| *e == Event::SuddenDeath));
        assert_eq!((g.f(0).stocks, g.f(1).stocks), (1, 1));
        g.until("the restart", |g| g.state.phase == Phase::Fight);
        for i in 0..2 {
            g.blast(i, vec2(239.0, 50.0), vec2(5.0, 0.0));
        }
        g.step();
        assert_eq!(g.state.phase, Phase::Finish);
        winners[usize::from(g.state.winner)] += 1;
    }
    assert!(winners[0] >= 10 && winners[1] >= 10, "{winners:?}");
}

#[test]
fn camping_outside_the_camera_hurts() {
    let mut g = Game::new();
    for _ in 0..120 {
        g.float(1, 200.0, 20.0, 1.0);
        g.step();
    }
    assert_eq!(g.f(1).percent, 2.0);
    g.f_mut(1).percent = 150.0;
    for _ in 0..60 {
        g.float(1, 200.0, 20.0, 1.0);
        g.step();
    }
    assert_eq!(g.f(1).percent, 150.0);
}

#[test]
fn a_knocked_out_holder_or_target_leaves_no_link() {
    for gone in 0..2 {
        let mut g = Game::new();
        g.face_off();
        g.start_move(0, Slot::Grab);
        g.run(7);
        assert_eq!(g.f(1).action, Action::Grabbed);
        if gone == 0 {
            g.f_mut(0).floor = NONE;
            g.f_mut(0).pos.x = 500.0;
        } else {
            g.data.fighters[0].attributes.hold.x = 500.0;
        }
        g.run(2);
        assert_eq!((g.f(0).partner, g.f(1).partner), (NONE, NONE));
        assert!(g.f(0).action != Action::GrabHold || g.f(0).frame <= 1);
        g.run(2);
        assert!(!matches!(g.f(1 - gone).action, Action::GrabHold | Action::Grabbed));
    }
}

#[test]
fn training_never_ends() {
    let rules = Rules { training: true, stocks: 1, time: 1, ..Rules::default() };
    let data = crate::fixture::data();
    let entrant = Some(Entrant::default());
    let setup = MatchSetup { stage: 0, rules, entrants: [entrant, entrant, None, None], seed: 1 };
    let mut state = new_match(&data, &setup);
    let mut events = Events::default();
    assert_eq!(state.phase, Phase::Fight);
    for _ in 0..800 {
        state.fighters[1].leave_ground();
        state.fighters[1].pos.x = 500.0;
        step(&data, &mut state, &[NEUTRAL; 4], &mut events);
    }
    assert_eq!((state.phase, state.fighters[1].stocks), (Phase::Fight, 1));
    assert!(state.fighters[1].stats.falls > 1);
}
