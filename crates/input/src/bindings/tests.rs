use sim::input::{Command, InputBuffer};

use super::*;
use crate::device::PadAxis;

const STYLES: [PadStyle; 3] = [PadStyle::Xbox, PadStyle::PlayStation, PadStyle::Switch];
const SEATS: [KeyboardSeat; 3] = [KeyboardSeat::Alone, KeyboardSeat::Left, KeyboardSeat::Right];

fn press(keys: &mut KeyState, held: &[Key]) {
    for key in held {
        keys.set(*key, true);
    }
    keys.tick();
}

/// Reads solo keyboard bindings with these keys pressed in order.
fn solo(held: &[Key]) -> Input {
    let mut keys = KeyState::default();
    press(&mut keys, held);
    Bindings::keyboard(KeyboardSeat::Alone).read(&PadState::default(), &keys)
}

#[test]
fn every_default_is_valid_and_survives_a_round_trip() {
    let all = STYLES.map(Bindings::pad).into_iter().chain(SEATS.map(Bindings::keyboard));
    for bindings in all {
        bindings.validate().unwrap();
        assert_eq!(Bindings::from_ron(&bindings.to_ron().unwrap()).unwrap(), bindings);
    }
}

#[test]
fn each_pad_attacks_with_its_confirm_button() {
    for (style, button) in STYLES.into_iter().zip([PadButton::South, PadButton::South, PadButton::East]) {
        let mut pad = PadState::default();
        pad.set_button(button, true);
        pad.tick();
        assert_eq!(Bindings::pad(style).read(&pad, &KeyState::default()).buttons, button::ATTACK);
    }
}

#[test]
fn two_players_share_a_keyboard() {
    let (left, right) = (Bindings::keyboard(KeyboardSeat::Left), Bindings::keyboard(KeyboardSeat::Right));
    assert!(!left.shares_keys_with(&right));
    let mut keys = KeyState::default();
    press(&mut keys, &[Key::D, Key::F, Key::Left, Key::I]);
    let pad = PadState::default();
    assert_eq!(left.read(&pad, &keys), Input { stick: [120, 0], cstick: [0, 0], buttons: button::ATTACK });
    assert_eq!(right.read(&pad, &keys), Input { stick: [-120, 0], cstick: [0, 0], buttons: button::SHIELD });
}

#[test]
fn the_last_of_two_opposite_directions_wins() {
    assert_eq!(solo(&[Key::A, Key::D]).stick, [120, 0]);
    assert_eq!(solo(&[Key::D, Key::A]).stick, [-120, 0]);

    let mut keys = KeyState::default();
    let mut bindings = Bindings::keyboard(KeyboardSeat::Alone);
    press(&mut keys, &[Key::A]);
    press(&mut keys, &[Key::D]);
    assert_eq!(bindings.read(&PadState::default(), &keys).stick, [120, 0]);
    keys.set(Key::D, false);
    keys.tick();
    assert_eq!(bindings.read(&PadState::default(), &keys).stick, [-120, 0]);

    bindings.opposite = Opposite::Neutral;
    press(&mut keys, &[Key::D]);
    assert_eq!(bindings.read(&PadState::default(), &keys).stick, [0, 0]);
}

#[test]
fn keyboard_diagonals_stay_on_the_circle() {
    assert_eq!(solo(&[Key::D, Key::W]).stick, [85, 85]);
}

#[test]
fn the_modifier_walks_and_tilts_where_a_plain_key_dashes_and_smashes() {
    for (held, dashes, smashes) in
        [(vec![Key::D, Key::J], true, true), (vec![Key::LeftShift, Key::D, Key::J], false, false)]
    {
        let mut buffer = InputBuffer::default();
        buffer.read(solo(&held), &Controls::default(), false);
        assert_eq!(buffer.wants(Command::Dash), dashes);
        let attack = buffer.take(Command::Attack).unwrap();
        assert_eq!(attack.smash, smashes);
        assert!(attack.stick.x >= sim::consts::TILT_STICK);
    }
}

#[test]
fn modifier_and_up_does_not_jump_even_with_tap_jump() {
    let mut buffer = InputBuffer::default();
    buffer.read(solo(&[Key::LeftShift, Key::W]), &Controls::default(), false);
    assert!(!buffer.wants(Command::Jump));
}

#[test]
fn c_stick_works_from_a_stick_and_from_keys() {
    assert_eq!(solo(&[Key::Up]).cstick, [0, 120]);
    let mut pad = PadState::default();
    pad.set_axis(PadAxis::RightY, i16::MAX);
    pad.tick();
    let mut bindings = Bindings::pad(PadStyle::Xbox);
    assert_eq!(bindings.read(&pad, &KeyState::default()).cstick, [0, -120]);
    bindings.swap_sticks = true;
    let swapped = bindings.read(&pad, &KeyState::default());
    assert_eq!((swapped.stick, swapped.cstick), ([0, -120], [0, 0]));
}

#[test]
fn a_tap_shorter_than_a_tick_reaches_the_simulation() {
    let mut keys = KeyState::default();
    keys.set(Key::J, true);
    keys.set(Key::J, false);
    keys.tick();
    let bindings = Bindings::keyboard(KeyboardSeat::Alone);
    assert!(bindings.read(&PadState::default(), &keys).holds(button::ATTACK));
}

#[test]
fn rebinding_moves_a_key_between_actions() {
    let mut bindings = Bindings::keyboard(KeyboardSeat::Alone);
    bindings.bind_key(Action::Grab, Key::T);
    assert_eq!(bindings.keys[&Action::Grab], [Key::U, Key::T]);
    assert!(!bindings.keys.contains_key(&Action::Taunt));
    bindings.validate().unwrap();
    bindings.bind_key(Action::Grab, Key::J);
    let error = bindings.validate().unwrap_err().to_string();
    assert!(error.contains("Attack is not bound"), "{error}");
}

#[test]
fn the_second_jump_is_a_jump() {
    let mut bindings = Bindings::pad(PadStyle::Xbox);
    bindings.bind_button(Action::Attack, PadButton::West);
    bindings.controls.tap_jump = false;
    bindings.validate().unwrap();
    bindings.bind_button(Action::Attack, PadButton::North);
    assert!(matches!(bindings.validate(), Err(Error::Unbound { action: Action::Jump, .. })));
}

#[test]
fn a_repair_keeps_everything_that_works() {
    let default = Bindings::pad(PadStyle::Xbox);
    let mut mine = default.clone();
    mine.bind_button(Action::Grab, PadButton::North);
    mine.controls.smash_shortcut = false;
    assert_eq!(mine.clone().repaired(&default), mine, "nothing to repair");

    let mut broken = mine.clone();
    broken.pad.remove(&Action::Attack);
    broken.modifier = f32::NAN;
    broken.stick.dead_zone = 9.0;
    assert_eq!(broken.repaired(&default), mine);

    // The usual button does something else now: another one is found.
    let mut taken = mine.clone();
    taken.bind_button(Action::Shield, PadButton::South);
    taken.pad.entry(Action::Taunt).or_default().push(PadButton::LeftTrigger);
    let repaired = taken.clone().repaired(&default);
    repaired.validate().unwrap();
    assert!(repaired.pad[&Action::Shield].contains(&PadButton::South));
    assert_eq!(repaired.pad[&Action::Grab], taken.pad[&Action::Grab]);

    let keys = Bindings::keyboard(KeyboardSeat::Alone);
    let mut lost = keys.clone();
    lost.keys.remove(&Action::Up);
    lost.bind_key(Action::Taunt, Key::W);
    let repaired = lost.repaired(&keys);
    repaired.validate().unwrap();
    assert!(repaired.keys[&Action::Taunt].contains(&Key::W));
    assert_eq!(Bindings { pad: Default::default(), ..mine }.repaired(&default).pad, default.pad);
}

#[test]
fn bad_files_are_refused_with_a_reason() {
    let good = Bindings::keyboard(KeyboardSeat::Alone).to_ron().unwrap();
    let cases = [
        (good.replace("modifier: 0.6", "modifier: 7.0"), "modifier"),
        (good.replace("modifier: 0.6", "modifier: NaN"), "modifier"),
        (good.replace("dead_zone: 0.2", "dead_zone: 0.9"), "dead_zone"),
        (good.replace("modifier: 0.6", "unknown: 0.6"), "unknown"),
        (good.replace("Attack: [J]", "Attack: [K]"), "K is bound twice"),
        (good.replace("Attack: [J]", "Attack: []"), "Attack is not bound"),
        (good.replace("Attack: [J]", "Attack: [Nope]"), "Nope"),
        ("()".into(), "nothing is bound"),
        (String::new(), "syntax"),
        (good[..good.len() / 2].into(), "syntax"),
    ];
    for (text, reason) in cases {
        assert_ne!(text, good, "case for {reason} changed nothing");
        let error = Bindings::from_ron(&text).unwrap_err().to_string();
        assert!(error.contains(reason), "expected {reason:?} in {error:?}");
    }
}

#[test]
fn saves_and_loads_a_file() {
    let path = std::env::temp_dir().join(format!("fighter-bindings-{}.ron", std::process::id()));
    let bindings = Bindings::pad(PadStyle::Switch);
    bindings.save(&path).unwrap();
    let loaded = Bindings::load(&path);
    fs::remove_file(&path).unwrap();
    assert_eq!(loaded.unwrap(), bindings);
    assert!(matches!(Bindings::load(&path), Err(Error::Io(_))));
}
