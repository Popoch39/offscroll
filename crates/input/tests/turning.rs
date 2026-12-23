//! From the keys and the raw stick to the fighter: turning back and forth, and the reverse aerial rush.

#[path = "../../sim/tests/fixture/mod.rs"]
mod fixture;

use ::input::{Bindings, Key, KeyState, KeyboardSeat, PadAxis, PadButton, PadState, PadStyle};
use sim::data::Slot;
use sim::*;

struct Player {
    data: GameData,
    state: MatchState,
    events: Events,
    bindings: Bindings,
    pad: PadState,
    keys: KeyState,
}

impl Player {
    fn new(bindings: Bindings) -> Player {
        let data = fixture::data();
        let entrant = Some(Entrant { fighter: 0, controls: bindings.controls });
        let entrants = [entrant, Some(Entrant { fighter: 0, ..Entrant::default() }), None, None];
        let rules = Rules { time: 0, ..Rules::default() };
        let state = new_match(&data, &MatchSetup { stage: 0, rules, entrants, seed: 7 });
        let (pad, keys) = (PadState::default(), KeyState::default());
        let mut player = Player { data, state, events: Events::default(), bindings, pad, keys };
        player.run(180);
        player
    }

    fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.pad.tick();
            self.keys.tick();
            let mut inputs = [Input::default(); MAX_FIGHTERS];
            inputs[0] = self.bindings.read(&self.pad, &self.keys);
            step(&self.data, &mut self.state, &inputs, &mut self.events);
        }
    }

    fn fighter(&self) -> &Fighter {
        &self.state.fighters[0]
    }

    /// Back to the middle, so nobody runs off the stage.
    fn center(&mut self) {
        self.state.fighters[0].pos.x = 0.0;
    }
}

/// A way to push left and right, and to press jump and attack.
trait Hands {
    fn player() -> Player;
    /// Goes from the other side to this one.
    fn push(p: &mut Player, side: f32);
    fn jump(p: &mut Player);
    fn attack(p: &mut Player);
}

/// Lets go of one key, then presses the other two ticks later.
struct Keyboard;

impl Hands for Keyboard {
    fn player() -> Player {
        Player::new(Bindings::keyboard(KeyboardSeat::Alone))
    }

    fn push(p: &mut Player, side: f32) {
        let (from, to) = if side > 0.0 { (Key::A, Key::D) } else { (Key::D, Key::A) };
        p.keys.set(from, false);
        p.run(2);
        p.keys.set(to, true);
        p.run(1);
    }

    fn jump(p: &mut Player) {
        p.keys.set(Key::Space, true);
        p.run(1);
        p.keys.set(Key::Space, false);
    }

    fn attack(p: &mut Player) {
        p.keys.set(Key::J, true);
        p.run(1);
        p.keys.set(Key::J, false);
    }
}

/// Sweeps the stick across in four ticks, a little off its axis like a real thumb.
struct Pad;

impl Hands for Pad {
    fn player() -> Player {
        Player::new(Bindings::pad(PadStyle::Xbox))
    }

    fn push(p: &mut Player, side: f32) {
        for x in [-0.5, 0.05, 0.55, 0.97] {
            p.pad.set_axis(PadAxis::LeftX, (x * side * 32767.0) as i16);
            p.pad.set_axis(PadAxis::LeftY, 2500);
            p.run(1);
        }
    }

    fn jump(p: &mut Player) {
        p.pad.set_button(PadButton::West, true);
        p.run(1);
        p.pad.set_button(PadButton::West, false);
    }

    fn attack(p: &mut Player) {
        p.pad.set_button(PadButton::South, true);
        p.run(1);
        p.pad.set_button(PadButton::South, false);
    }
}

fn back_and_forth<H: Hands>() {
    for rest in 6..=30 {
        let mut p = H::player();
        let mut side = 1.0;
        for flick in 0..12 {
            p.center();
            H::push(&mut p, side);
            p.run(rest);
            assert_eq!(p.fighter().facing, side, "flick {flick}, {rest} ticks on each side: {:?}", p.fighter().action);
            side = -side;
        }
    }
}

fn reverse_aerial_rush<H: Hands>() {
    for run in 12..=40 {
        for wait in 0..=5 {
            let mut p = H::player();
            H::push(&mut p, 1.0);
            p.run(run);
            p.center();
            H::push(&mut p, -1.0);
            p.run(wait);
            H::jump(&mut p);
            H::push(&mut p, 1.0);
            H::attack(&mut p);
            let f = p.fighter();
            let got = (f.action, f.mv, f.facing);
            assert_eq!(got, (Action::Move, Slot::AirBack as u8, -1.0), "ran {run}, jumped {wait} after the turn");
        }
    }
}

/// Plays key changes at their tick, from a standstill on the left, and stops after `ticks`.
fn keyboard_plays(events: &[(u32, Key, bool)], ticks: u32) -> Player {
    let mut p = Keyboard::player();
    p.state.fighters[0].pos.x = -40.0;
    for tick in 0..ticks {
        for (_, key, down) in events.iter().filter(|(at, ..)| *at == tick) {
            p.keys.set(*key, *down);
        }
        p.run(1);
    }
    p
}

#[test]
fn attack_just_after_a_direction_is_a_forward_smash_and_later_a_dash_attack() {
    for (key, facing) in [(Key::D, 1.0), (Key::A, -1.0)] {
        for late in 0..=9 {
            let p = keyboard_plays(&[(0, key, true), (late, Key::J, true)], late + 1);
            let slot = if late <= 5 { Slot::SmashForward } else { Slot::DashAttack };
            assert_eq!((p.fighter().mv, p.fighter().facing), (slot as u8, facing), "attack {late} ticks later");
        }
    }
}

#[test]
fn a_wavedash_slides_whatever_the_order_of_shield_and_jump() {
    for shield in 2..=7 {
        let keys = [
            (0, Key::D, true),
            (0, Key::S, true),
            (3, Key::Space, true),
            (shield, Key::L, true),
            (6, Key::Space, false),
            (shield + 4, Key::L, false),
        ];
        let mut p = keyboard_plays(&keys, 8);
        // The earliest dodges are already sliding on the ground.
        assert!(matches!(p.fighter().action, Action::AirDodge | Action::Land), "shield at {shield}");
        while p.fighter().action == Action::AirDodge {
            p.run(1);
        }
        assert_eq!((p.fighter().action, p.fighter().length), (Action::Land, 10), "shield at {shield}");
        let from = p.fighter().pos.x;
        p.run(10);
        assert!(p.fighter().pos.x > from + 5.0, "shield at {shield}: slides {}", p.fighter().pos.x - from);
    }
}

#[test]
fn a_reverse_aerial_rush_survives_a_late_jump() {
    // Run right, tap left without letting go of right, jump, back aerial.
    for tap in [3, 5, 7] {
        for jump in 7..=16 {
            let keys = [
                (0, Key::D, true),
                (25, Key::A, true),
                (25 + tap, Key::A, false),
                (25 + jump, Key::Space, true),
                (28 + jump, Key::Space, false),
                (29 + jump, Key::J, true),
            ];
            let p = keyboard_plays(&keys, 30 + jump);
            let f = p.fighter();
            assert_eq!((f.mv, f.facing), (Slot::AirBack as u8, -1.0), "tapped for {tap}, jumped after {jump}");
            assert!(f.vel.x > 0.0, "keeps going");
        }
    }
}

#[test]
fn the_keyboard_turns_back_and_forth() {
    back_and_forth::<Keyboard>();
}

#[test]
fn a_pad_turns_back_and_forth() {
    back_and_forth::<Pad>();
}

#[test]
fn the_keyboard_does_a_reverse_aerial_rush() {
    reverse_aerial_rush::<Keyboard>();
}

#[test]
fn a_pad_does_a_reverse_aerial_rush() {
    reverse_aerial_rush::<Pad>();
}
