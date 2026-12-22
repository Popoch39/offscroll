//! A peer can put any byte on the wire. A stick outside the unit circle must be worth no more than one on it.

use crate::harness::*;
use sim::data::Slot;
use sim::input::{CStick, Controls, InputBuffer};
use sim::*;
use std::f32::consts::FRAC_1_SQRT_2 as DIAGONAL;

const HONEST: Vec2 = vec2(DIAGONAL, DIAGONAL);

/// Plays a situation with an honest diagonal, then with sticks no controller can send.
fn no_better_than_a_diagonal(name: &str, play: impl Fn(Input) -> Game) {
    let honest = play(Input::new(HONEST, 0));
    let still = play(NEUTRAL);
    assert_ne!(honest.f(1).pos, still.f(1).pos, "{name}: the stick does nothing here");
    for reach in [100, 120, 127] {
        let forged = play(tilt(reach, reach));
        assert_eq!(forged.f(1), honest.f(1), "{name}: {reach}");
        assert_eq!(forged.state.hash(), honest.state.hash(), "{name}: {reach}");
    }
}

#[test]
fn an_impossible_stick_walks_no_faster() {
    no_better_than_a_diagonal("walk", |stick| {
        let mut g = Game::new();
        g.f_mut(1).controls.tap_jump = false;
        // Pushed slowly, for a walk and not a dash.
        for part in 1..=8 {
            g.tap(1, tilt(6 * part, 6 * part));
        }
        g.held[1] = stick;
        g.run(30);
        g
    });
}

/// A strong hit, with this stick held from the hit to well after the launch.
fn hit_holding(stick: Input, during_hitlag: bool) -> Game {
    let mut g = Game::new();
    g.face_off();
    g.f_mut(1).percent = 80.0;
    g.f_mut(1).trip_lock = 100;
    g.start_move(0, Slot::SmashForward);
    g.until_hit();
    let hitlag = u32::from(g.f(1).hitlag);
    if during_hitlag {
        // Pushed again and again, for smash DI.
        for tick in 0..hitlag - 1 {
            g.held[1] = if tick % 6 < 3 { stick } else { NEUTRAL };
            g.step();
        }
        g.held[1] = NEUTRAL;
        g.step();
    } else {
        g.run(hitlag - 1);
        g.held[1] = stick;
        g.step();
        g.held[1] = NEUTRAL;
    }
    g.run(10);
    g
}

#[test]
fn an_impossible_stick_gets_no_more_di_or_lsi() {
    no_better_than_a_diagonal("DI and LSI", |stick| hit_holding(stick, false));
}

#[test]
fn an_impossible_stick_gets_no_more_smash_di() {
    no_better_than_a_diagonal("smash DI", |stick| hit_holding(stick, true));
}

#[test]
fn an_impossible_stick_dodges_no_further() {
    no_better_than_a_diagonal("air dodge", |stick| {
        let mut g = Game::new();
        g.float(1, 0.0, 100.0, 1.0);
        g.tap(1, with(stick, SHIELD));
        g.held[1] = NEUTRAL;
        g.run(25);
        g
    });
}

#[test]
fn an_impossible_stick_drifts_no_faster() {
    no_better_than_a_diagonal("air drift", |stick| {
        let mut g = Game::new();
        g.float(1, 0.0, 150.0, 1.0);
        g.f_mut(1).jumps_left = 0;
        g.held[1] = stick;
        g.run(30);
        g
    });
}

/// Forward, up, down and back, for a fighter facing this way.
fn four_ways(facing: f32) -> [Vec2; 4] {
    [vec2(facing, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0), vec2(-facing, 0.0)]
}

/// The moves that the four ways of the C-stick give on the very next tick, each from the situation set up by `ready`.
fn cstick_moves(mode: CStick, facing: f32, ready: impl Fn(&mut Game)) -> [(u8, u16, f32); 4] {
    four_ways(facing).map(|way| {
        let mut g = Game::new();
        g.stand(0, 0.0, 0.0, facing);
        g.stand(1, 60.0, 0.0, -1.0);
        g.f_mut(0).controls.cstick = mode;
        ready(&mut g);
        assert_eq!(g.f(0).facing, facing);
        let main = g.held[0];
        g.tap(0, main.with_cstick(way));
        (g.f(0).mv, g.f(0).frame, g.f(0).facing)
    })
}

#[test]
fn the_cstick_gives_tilts_or_smashes_on_the_ground() {
    use Slot::*;
    for facing in [1.0, -1.0] {
        for (mode, [forward, up, down]) in
            [(CStick::Tilt, [TiltForward, TiltUp, TiltDown]), (CStick::Smash, [SmashForward, SmashUp, SmashDown])]
        {
            // Back is a forward attack to the other side.
            let expected = [(forward, facing), (up, facing), (down, facing), (forward, -facing)];
            let expected = expected.map(|(slot, side)| (slot as u8, 1, side));
            assert_eq!(cstick_moves(mode, facing, |_| {}), expected, "{mode:?}, facing {facing}");
        }
    }
}

#[test]
fn the_cstick_gives_the_same_aerials_in_both_modes() {
    use Slot::*;
    for facing in [1.0, -1.0] {
        for mode in [CStick::Tilt, CStick::Smash] {
            let expected = [AirForward, AirUp, AirDown, AirBack].map(|slot| (slot as u8, 1, facing));
            let got = cstick_moves(mode, facing, |g| g.float(0, 0.0, 60.0, facing));
            assert_eq!(got, expected, "{mode:?}, facing {facing}");
        }
    }
}

#[test]
fn the_cstick_gives_a_dash_attack_out_of_a_run_and_an_up_smash_in_smash_mode() {
    use Slot::*;
    for facing in [1.0, -1.0] {
        for (mode, up) in [(CStick::Tilt, DashAttack), (CStick::Smash, SmashUp)] {
            let expected = [DashAttack, up, DashAttack, DashAttack].map(|slot| (slot as u8, 1, facing));
            let got = cstick_moves(mode, facing, |g| {
                g.stand(0, -60.0 * facing, 0.0, facing);
                g.held[0] = if facing > 0.0 { RIGHT } else { LEFT };
                g.until_action(0, Action::Run);
                g.run(5);
            });
            assert_eq!(got, expected, "{mode:?}, facing {facing}");
        }
    }
}

fn read(input: Input) -> InputBuffer {
    let mut buffer = InputBuffer::default();
    buffer.read(input, &Controls::default(), false);
    buffer
}

#[test]
fn honest_sticks_keep_their_exact_bits() {
    for degrees in 0..3600 {
        for strength in 0..=200 {
            let stick = sim::math::polar(degrees as f32 / 10.0, strength as f32 / 200.0);
            let input = Input::new(stick, 0x7f).with_cstick(-stick);
            assert_eq!(read(input).raw(), input, "{stick:?}");
        }
    }
}

#[test]
fn every_stick_ends_on_the_circle_at_most_in_the_same_direction() {
    for x in i8::MIN..=i8::MAX {
        for y in i8::MIN..=i8::MAX {
            let sent = Input { stick: [x, y], cstick: [y, x], buttons: 0 };
            let got = read(sent).raw();
            assert_eq!(got.cstick, [got.stick[1], got.stick[0]]);
            assert_eq!(read(got).raw(), got, "clamping twice changes ({x}, {y})");
            let (sent, kept) = (vec2(x.into(), y.into()), vec2(got.stick[0].into(), got.stick[1].into()));
            // An honest stick is at most half a step out of the circle on each axis.
            assert!(kept.length() < 120.0 + DIAGONAL, "({x}, {y}) became {kept:?}");
            let sideways = (sent.x * kept.y - sent.y * kept.x).abs() / sent.length().max(1.0);
            assert!(sideways <= DIAGONAL, "({x}, {y}) turned into {kept:?}");
        }
    }
}

#[test]
fn unknown_buttons_are_ignored() {
    // Or each of them would count as one more button mashed.
    let buffer = read(Input { buttons: 0xff80, ..NEUTRAL });
    assert_eq!((buffer.raw(), buffer.mashed_buttons()), (NEUTRAL, 0));
}
