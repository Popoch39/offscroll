//! Controller state for one tick, and the buffer that turns it into commands.

use crate::consts::*;
use crate::digest::{digest_enum, state};
use crate::math::{Vec2, vec2};

pub mod button {
    pub const ATTACK: u16 = 1 << 0;
    pub const SPECIAL: u16 = 1 << 1;
    pub const JUMP: u16 = 1 << 2;
    pub const SHIELD: u16 = 1 << 3;
    pub const GRAB: u16 = 1 << 4;
    pub const TAUNT: u16 = 1 << 5;
    /// Second jump button. Pressed together with JUMP, it forces a short hop.
    pub const JUMP_ALT: u16 = 1 << 6;
    pub const ALL: u16 = (1 << 7) - 1;
}

/// What one player holds during one tick. Eight bytes on the wire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub stick: [i8; 2],
    pub cstick: [i8; 2],
    pub buttons: u16,
}

impl Input {
    pub fn to_bits(self) -> u64 {
        let [a, b] = self.stick.map(|v| u64::from(v as u8));
        let [c, d] = self.cstick.map(|v| u64::from(v as u8));
        a | b << 8 | c << 16 | d << 24 | u64::from(self.buttons) << 32
    }

    pub fn from_bits(bits: u64) -> Input {
        let byte = |shift: u32| (bits >> shift) as u8 as i8;
        Input { stick: [byte(0), byte(8)], cstick: [byte(16), byte(24)], buttons: (bits >> 32) as u16 }
    }

    /// Builds an input from a stick in -1..1.
    pub fn new(stick: Vec2, buttons: u16) -> Input {
        Input { stick: quantize(stick), cstick: [0, 0], buttons }
    }

    pub fn with_cstick(mut self, stick: Vec2) -> Input {
        self.cstick = quantize(stick);
        self
    }

    pub fn holds(self, button: u16) -> bool {
        self.buttons & button != 0
    }

    /// What a real controller could have sent. A peer can put anything on the wire.
    fn honest(self) -> Input {
        Input {
            stick: within_circle(self.stick),
            cstick: within_circle(self.cstick),
            buttons: self.buttons & button::ALL,
        }
    }
}

/// Brings a stick back to the unit circle. One that is already there keeps its exact bits, even when `quantize`
/// rounded it out by up to half a step on each axis.
fn within_circle(raw: [i8; 2]) -> [i8; 2] {
    let full = STICK_SATURATION as i32;
    // Twice the distance on this axis from the center to the closest value that rounds to `v`.
    let near = |v: i8| (2 * i32::from(v.unsigned_abs()) - 1).max(0);
    if near(raw[0]).pow(2) + near(raw[1]).pow(2) <= (2 * full).pow(2) {
        return raw;
    }
    quantize(vec2(raw[0].into(), raw[1].into()).normalized())
}

fn quantize(v: Vec2) -> [i8; 2] {
    let q = |x: f32| (x.clamp(-1.0, 1.0) * STICK_SATURATION).round() as i8;
    [q(v.x), q(v.y)]
}

fn dequantize(raw: [i8; 2]) -> Vec2 {
    let f = |v: i8| {
        if v.unsigned_abs() < STICK_DEADZONE as u8 { 0.0 } else { (f32::from(v) / STICK_SATURATION).clamp(-1.0, 1.0) }
    };
    vec2(f(raw[0]), f(raw[1]))
}

/// What the right stick does. Chosen per player before the match, so it is part of the deterministic setup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CStick {
    #[default]
    Smash,
    Tilt,
    Special,
}
digest_enum!(CStick);

state! {
    /// Per-player options that change how inputs are read.
    pub struct Controls {
        pub tap_jump: bool = true,
        pub cstick: CStick = CStick::Smash,
        /// Attack and special pressed together give a smash attack.
        pub smash_shortcut: bool = true,
    }
}

/// Everything the buffer can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Command {
    Attack,
    Special,
    Jump,
    Shield,
    Grab,
    Taunt,
    /// Stick flicked sideways.
    Dash,
}
const COMMANDS: usize = 7;
const BUTTONS: [(Command, u16); 6] = [
    (Command::Attack, button::ATTACK),
    (Command::Special, button::SPECIAL),
    (Command::Jump, button::JUMP | button::JUMP_ALT),
    (Command::Shield, button::SHIELD),
    (Command::Grab, button::GRAB),
    (Command::Taunt, button::TAUNT),
];
const NEVER: u8 = u8::MAX;

/// A command taken from the buffer, with the stick as it was when the button went down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub stick: Vec2,
    /// Flicked stick, C-stick set to smash, or attack + special.
    pub smash: bool,
    /// Ticks since the press.
    pub age: u8,
}

state! {
    pub struct InputBuffer {
        pub now: [u64; 1] = [0],
        pub stick: Vec2 = Vec2::ZERO,
        pub cstick: Vec2 = Vec2::ZERO,
        /// Ticks since the stick left the dead zone on each axis, in its current direction.
        pub tilt_age: [u8; 2] = [NEVER, NEVER],
        /// Ticks since the stick was flicked past the dodge threshold on each axis. Reset when a dodge uses it.
        pub flick_age: [u8; 2] = [NEVER, NEVER],
        /// Ticks since each command was pressed.
        pub age: [u8; COMMANDS] = [NEVER; COMMANDS],
        /// Bit per command: still held, and not used by an action yet.
        pub fresh: u8 = 0,
        pub press_stick: [Vec2; 2] = [Vec2::ZERO; 2],
        pub press_smash: bool = false,
        /// The last attack or special came from the C-stick, which holds it like a button.
        pub press_cstick: bool = false,
        /// Buttons that went down on this tick.
        pub pressed: u16 = 0,
        /// Ticks since attack, special and shield went down, whatever has used them since.
        pub down_age: [u8; 3] = [NEVER; 3],
        /// The stick was pushed in a new direction on this tick. Going back from a diagonal does not count.
        pub stick_moved: bool = false,
        /// The stick has just gone down far enough to drop through a platform, in one tap.
        pub drop_tap: bool = false,
        pub double_jump_press: bool = false,
        /// The last jump came from the stick, so up + attack is still an up smash.
        pub tap_jumped: bool = false,
        /// Last side the stick was pushed to, and how long ago.
        pub last_side: f32 = 0.0,
        pub last_side_age: u8 = NEVER,
        /// Ticks since the stick was last pushed far enough to dash, to the left and to the right. Forgotten when a
        /// turn or a dash begins, but counted again from zero while the stick stays there.
        pub push_age: [u8; 2] = [NEVER; 2],
        /// Side of the last dash flick, kept once the stick is let go, and ticks since. See `flicked_dash`.
        pub dash_side: f32 = 0.0,
        pub dash_age: u8 = NEVER,
        /// Stick of the last dodge asked, shield and flick together, kept once both are let go, and ticks since.
        pub dodge_stick: Vec2 = Vec2::ZERO,
        pub dodge_age: u8 = NEVER,
    }
}

impl InputBuffer {
    pub fn raw(&self) -> Input {
        Input::from_bits(self.now[0])
    }

    pub fn holds(&self, button: u16) -> bool {
        self.raw().holds(button)
    }

    pub fn holds_jump(&self) -> bool {
        self.holds(button::JUMP | button::JUMP_ALT)
    }

    pub fn holds_attack(&self) -> bool {
        self.holds(button::ATTACK) || self.cstick != Vec2::ZERO
    }

    /// Reads one tick of input. While `frozen` (hitlag), buffered presses do not get older.
    pub fn read(&mut self, input: Input, controls: &Controls, frozen: bool) {
        let input = input.honest();
        let before = self.raw();
        let (old_stick, old_c) = (self.stick, self.cstick);
        self.now = [input.to_bits()];
        self.stick = dequantize(input.stick);
        self.cstick = dequantize(input.cstick);
        self.pressed = input.buttons & !before.buttons;
        let (new, old) = (direction(self.stick), direction(old_stick));
        self.stick_moved = (new.0 != 0 && new.0 != old.0) || (new.1 != 0 && new.1 != old.1);

        for (axis, (new, old)) in [(self.stick.x, old_stick.x), (self.stick.y, old_stick.y)].into_iter().enumerate() {
            let left_center = new.abs() >= TILT_STICK && (old.abs() < TILT_STICK || (new > 0.0) != (old > 0.0));
            self.tilt_age[axis] = if new.abs() < TILT_STICK {
                NEVER
            } else if left_center {
                1
            } else {
                self.tilt_age[axis].saturating_add(1)
            };
            let pushed = new.abs() >= DODGE_STICK;
            let arrived = pushed && (old.abs() < DODGE_STICK || (new > 0.0) != (old > 0.0));
            self.flick_age[axis] = if arrived && self.tilt_age[axis] <= SMASH_FLICK_Y {
                0
            } else if arrived || !pushed {
                NEVER
            } else {
                self.flick_age[axis].saturating_add(u8::from(!frozen))
            };
        }

        if !frozen {
            for age in &mut self.age {
                *age = age.saturating_add(1);
            }
            self.dash_age = self.dash_age.saturating_add(1);
            self.dodge_age = self.dodge_age.saturating_add(1);
        }
        let shield_pressed = self.pressed & button::SHIELD != 0;
        if shield_pressed {
            self.dodge_age = NEVER;
        }
        let flicked_now = self.flick_age.contains(&0);
        if input.holds(button::SHIELD) && (shield_pressed || flicked_now) && self.points_to_dodge(self.stick) {
            (self.dodge_stick, self.dodge_age) = (self.stick, 0);
        }

        let old_y = old_stick.y;
        self.drop_tap = old_y > PLATFORM_DROP_STICK && self.tapped_down(PLATFORM_DROP_STICK, PLATFORM_DROP_FLICK);

        let aims = |c: Vec2| c.length_squared() >= 0.25;
        let by_cstick = if controls.cstick == CStick::Special { Command::Special } else { Command::Attack };
        for (command, mask) in BUTTONS {
            if self.pressed & mask != 0 {
                self.press(command);
                self.press_cstick &= command != by_cstick;
            } else if input.buttons & mask == 0 {
                let held = command == by_cstick && self.press_cstick && aims(self.cstick);
                self.fresh &= !(u8::from(!held) << command as u8);
            }
        }
        if self.pressed & (button::JUMP | button::JUMP_ALT) != 0 {
            self.double_jump_press = input.holds(button::JUMP) && input.holds(button::JUMP_ALT);
            self.tap_jumped = false;
        }
        if self.stick.x.abs() >= SPECIAL_STICK {
            (self.last_side, self.last_side_age) = (self.stick.x.signum(), 0);
        } else {
            self.last_side_age = self.last_side_age.saturating_add(1);
        }
        for (age, side) in self.push_age.iter_mut().zip([-1.0, 1.0]) {
            *age = if self.stick.x * side >= DASH_STICK { 0 } else { age.saturating_add(u8::from(!frozen)) };
        }

        let smash_flick = (self.stick.x.abs() >= SMASH_STICK && self.tilt_age[0] <= SMASH_FLICK_X)
            || (self.stick.y.abs() >= SMASH_STICK && self.tilt_age[1] <= SMASH_FLICK_Y);
        if self.pressed & button::ATTACK != 0 {
            self.press_stick[0] = self.stick;
            self.press_smash = smash_flick;
        }
        if self.pressed & button::SPECIAL != 0 {
            self.press_stick[1] = self.stick;
        }
        for (age, mask) in self.down_age.iter_mut().zip([button::ATTACK, button::SPECIAL, button::SHIELD]) {
            *age = if self.pressed & mask != 0 { 0 } else { age.saturating_add(1) };
        }
        let both = button::ATTACK | button::SPECIAL;
        let together = input.buttons & both == both && self.down_age[0].abs_diff(self.down_age[1]) <= SMASH_SHORTCUT;
        if controls.smash_shortcut && self.pressed & both != 0 && together {
            self.press(Command::Attack);
            self.press_stick[0] = self.stick;
            self.press_smash = true;
            self.consume(Command::Special);
        }

        let c = self.cstick;
        if aims(c) && !aims(old_c) {
            let main = if c.x.abs() >= c.y.abs() { vec2(c.x.signum(), 0.0) } else { vec2(0.0, c.y.signum()) };
            self.press_cstick = true;
            match controls.cstick {
                CStick::Special => {
                    self.press(Command::Special);
                    self.press_stick[1] = main;
                }
                mode => {
                    self.press(Command::Attack);
                    self.press_stick[0] = main;
                    self.press_smash = mode == CStick::Smash;
                }
            }
        }

        if self.stick.x.abs() >= DASH_STICK && self.tilt_age[0] <= DASH_FLICK && old_stick.x.abs() < DASH_STICK
            || (self.stick.x.abs() >= DASH_STICK && old_stick.x * self.stick.x < 0.0)
        {
            self.press(Command::Dash);
            (self.dash_side, self.dash_age) = (self.stick.x.signum(), 0);
        } else if self.stick.x.abs() < DASH_STICK {
            self.age[Command::Dash as usize] = NEVER;
            self.fresh &= !(1 << Command::Dash as u8);
        }
        if controls.tap_jump
            && self.stick.y >= TAP_JUMP_STICK
            && old_stick.y < TAP_JUMP_STICK
            && self.tilt_age[1] <= TAP_JUMP_FLICK
            // A jump button still waiting keeps its place: this is the up of the attack that follows it.
            && (self.tap_jumped || !self.wants(Command::Jump))
        {
            self.press(Command::Jump);
            self.double_jump_press = false;
            self.tap_jumped = true;
        }
    }

    fn press(&mut self, command: Command) {
        self.age[command as usize] = 0;
        self.fresh |= 1 << command as u8;
    }

    /// Shield went down just before a jump that has taken `jumpsquat` ticks, and the stick now points down: a
    /// wavedash whose shield came first and was used up by the shield itself.
    pub fn recall_early_shield(&mut self, jumpsquat: u8) {
        if self.stick.y <= -TILT_STICK && self.down_age[2] <= WAVEDASH_EARLY_SHIELD + jumpsquat {
            self.press(Command::Shield);
        }
    }

    fn is_fresh(&self, command: Command) -> bool {
        self.fresh & (1 << command as u8) != 0
    }

    /// Pressed within the buffer window, or pressed earlier and still held.
    pub fn wants(&self, command: Command) -> bool {
        match command {
            // A stick held long ago is a walk, not a dash.
            Command::Dash => self.age[command as usize] <= BUFFER,
            _ => self.age[command as usize] <= BUFFER || self.is_fresh(command),
        }
    }

    pub fn peek(&self, command: Command) -> Press {
        let age = self.age[command as usize];
        match command {
            Command::Attack | Command::Grab => {
                Press { stick: self.press_stick[0], smash: self.press_smash && command == Command::Attack, age }
            }
            Command::Special => Press { stick: self.press_stick[1], smash: false, age },
            _ => Press { stick: self.stick, smash: false, age },
        }
    }

    /// Takes a command so it cannot trigger twice.
    pub fn take(&mut self, command: Command) -> Option<Press> {
        if !self.wants(command) {
            return None;
        }
        let press = self.peek(command);
        self.consume(command);
        Some(press)
    }

    /// Jump and attack both wait, and the button of the jump came first or at most `JUMP_ATTACK_TOGETHER` frames
    /// after the attack: the jump comes out first, then the attack in the air. A tap jump is only the up of the attack.
    pub fn jumps_into_attack(&self) -> bool {
        let [attack, jump] = [Command::Attack, Command::Jump].map(|c| self.age[c as usize]);
        self.wants(Command::Attack)
            && self.wants(Command::Jump)
            && !self.tap_jumped
            && jump.saturating_add(JUMP_ATTACK_TOGETHER) >= attack
    }

    /// The attack was pressed after the crouch of the jump before it would have ended: too late for an up smash.
    pub fn attack_missed_jumpsquat(&self) -> bool {
        let [attack, jump] = [Command::Attack, Command::Jump].map(|c| self.age[c as usize]);
        u16::from(jump.saturating_sub(attack)) > JUMPSQUAT
    }

    /// The jump of `jumps_into_attack` begins: the attack waits for it, however early it was pressed.
    pub fn hold_attack_for_jump(&mut self) {
        if self.attack_missed_jumpsquat() {
            self.press_smash = false;
        }
        self.age[Command::Attack as usize] = 0;
    }

    pub fn consume(&mut self, command: Command) {
        self.age[command as usize] = NEVER;
        self.fresh &= !(1 << command as u8);
        match command {
            Command::Dash => self.dash_age = NEVER,
            Command::Shield => self.dodge_age = NEVER,
            _ => {}
        }
    }

    /// The shield comes up. A dodge asked in time waits for the next tick, when the shield can answer it.
    pub fn raise_shield(&mut self) {
        let dodges = self.dodge_age <= BUFFER;
        self.consume(Command::Shield);
        if dodges {
            self.dodge_age = 0;
        }
    }

    /// Side of a dash flicked within the buffer window, even if the stick has been let go since. A stick now pushed to
    /// the other side has changed its mind.
    pub fn flicked_dash(&self) -> Option<f32> {
        let kept = self.stick.x * self.dash_side > -TILT_STICK || self.springs_back();
        (self.dash_age <= BUFFER && kept).then_some(self.dash_side)
    }

    /// Direction of the dodge asked from a shield, if any: a flick still held, or one let go within the buffer window.
    pub fn dodge_asked(&self) -> Option<Vec2> {
        if self.points_to_dodge(self.stick) {
            Some(self.stick)
        } else {
            (self.dodge_age <= BUFFER).then_some(self.dodge_stick)
        }
    }

    /// Flicked sideways for a roll, or down for a spot dodge.
    fn points_to_dodge(&self, stick: Vec2) -> bool {
        if stick.x.abs() > stick.y.abs() { self.flicked(0) } else { stick.y < 0.0 && self.flicked(1) }
    }

    /// Forgets everything except what is physically held.
    pub fn clear(&mut self) {
        self.age = [NEVER; COMMANDS];
        self.fresh = 0;
        self.down_age = [NEVER; 3];
        (self.dash_side, self.dash_age) = (0.0, NEVER);
        (self.dodge_stick, self.dodge_age) = (Vec2::ZERO, NEVER);
        self.spend_pushes();
    }

    /// Ticks since the stick was fully pushed to this side, or 255 if it was not since the last turn or dash.
    pub fn push_age(&self, side: f32) -> u8 {
        self.push_age[usize::from(side > 0.0)]
    }

    /// A turn has just answered the stick.
    pub fn spend_pushes(&mut self) {
        self.push_age = [NEVER; 2];
    }

    /// Tilted to one side just after a push to the other, and less than a push itself: the spring of a stick let go.
    pub fn springs_back(&self) -> bool {
        self.stick.x * self.last_side < 0.0 && self.last_side_age <= SPRING_BACK
    }

    /// Stick pushed down fast enough to mean "tap".
    pub fn tapped_down(&self, threshold: f32, window: u8) -> bool {
        self.stick.y <= threshold && self.tilt_age[1] <= window
    }

    /// Flicked within the buffer window and still held: a roll or a spot dodge from shield.
    fn flicked(&self, axis: usize) -> bool {
        self.flick_age[axis] <= BUFFER
    }

    /// Forgets a downward flick once a platform drop has used it.
    pub fn spend_down_flick(&mut self) {
        self.tilt_age[1] = NEVER;
        self.flick_age[1] = NEVER;
    }

    /// Buttons that count for mashing out of a grab or a stun.
    pub fn mashed_buttons(&self) -> u16 {
        self.pressed & !button::TAUNT
    }

    pub fn mashed_button(&self) -> bool {
        self.mashed_buttons() != 0
    }
}

/// Which of the eight directions the stick is pushed in, as a sign on each axis. Zero under the SDI threshold.
fn direction(v: Vec2) -> (i8, i8) {
    let length = v.length();
    let d = |x: f32| if length < SDI_THRESHOLD || x.abs() < OCTANT * length { 0 } else { x.signum() as i8 };
    (d(v.x), d(v.y))
}

/// Direction of the stick once past the SDI threshold, or zero.
pub fn sdi_direction(stick: Vec2) -> Vec2 {
    if stick.length() < SDI_THRESHOLD { Vec2::ZERO } else { stick.normalized() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(buffer: &mut InputBuffer, x: f32, y: f32, buttons: u16) {
        buffer.read(Input::new(vec2(x, y), buttons), &Controls::default(), false);
    }

    #[test]
    fn wire_format_round_trips() {
        let input = Input { stick: [-120, 87], cstick: [127, -128], buttons: 0x5a };
        assert_eq!(Input::from_bits(input.to_bits()), input);
    }

    #[test]
    fn a_press_stays_buffered_for_nine_ticks() {
        let mut b = InputBuffer::default();
        feed(&mut b, 0.0, 0.0, button::ATTACK);
        for _ in 0..9 {
            feed(&mut b, 0.0, 0.0, 0);
        }
        assert!(b.wants(Command::Attack));
        feed(&mut b, 0.0, 0.0, 0);
        assert!(!b.wants(Command::Attack));
    }

    #[test]
    fn a_held_button_stays_buffered_until_used_once() {
        let mut b = InputBuffer::default();
        for _ in 0..40 {
            feed(&mut b, 0.0, 0.0, button::JUMP);
        }
        assert!(b.take(Command::Jump).is_some());
        feed(&mut b, 0.0, 0.0, button::JUMP);
        assert!(!b.wants(Command::Jump));
    }

    #[test]
    fn a_flick_smashes_and_a_slow_tilt_does_not() {
        let mut b = InputBuffer::default();
        feed(&mut b, 0.4, 0.0, 0);
        feed(&mut b, 1.0, 0.0, button::ATTACK);
        assert!(b.peek(Command::Attack).smash);

        let mut b = InputBuffer::default();
        for _ in 0..10 {
            feed(&mut b, 0.5, 0.0, 0);
        }
        feed(&mut b, 1.0, 0.0, button::ATTACK);
        assert!(!b.peek(Command::Attack).smash);
    }

    #[test]
    fn dash_needs_a_fast_push() {
        let mut b = InputBuffer::default();
        feed(&mut b, 0.5, 0.0, 0);
        feed(&mut b, 1.0, 0.0, 0);
        assert!(b.wants(Command::Dash));

        let mut b = InputBuffer::default();
        for x in [0.3, 0.5, 0.7, 0.9] {
            feed(&mut b, x, 0.0, 0);
        }
        assert!(!b.wants(Command::Dash));
    }

    #[test]
    fn attack_and_special_make_a_smash_only_when_pressed_together() {
        let (attack, special) = (button::ATTACK, button::SPECIAL);
        for (first, second, command) in [(attack, special, Command::Special), (special, attack, Command::Attack)] {
            for apart in 0..=8 {
                let mut b = InputBuffer::default();
                if apart > 0 {
                    feed(&mut b, 0.0, 1.0, first);
                    // An action has used the first press.
                    b.consume(Command::Attack);
                    b.consume(Command::Special);
                }
                for _ in 1..apart {
                    feed(&mut b, 0.0, 1.0, first);
                }
                feed(&mut b, 0.0, 1.0, first | second);
                let smash = b.wants(Command::Attack) && b.peek(Command::Attack).smash;
                assert_eq!(smash, apart <= 3, "{apart} ticks apart");
                assert!(apart <= 3 || b.wants(command), "the second press keeps its own meaning");
                assert_eq!(b.wants(Command::Special), apart > 3 && command == Command::Special);
            }
        }
    }

    #[test]
    fn tap_jump_can_be_turned_off() {
        for (tap_jump, jumps) in [(true, true), (false, false)] {
            let mut b = InputBuffer::default();
            b.read(Input::new(vec2(0.0, 1.0), 0), &Controls { tap_jump, ..Controls::default() }, false);
            assert_eq!(b.wants(Command::Jump), jumps);
        }
    }
}
