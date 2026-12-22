use crate::harness::*;
use sim::data::*;
use sim::knockback::{HitstunClock, launch_decay};
use sim::*;

impl Game {
    /// Puts a fighter in tumble hitstun, for 60 frames, with this launch.
    fn launch(&mut self, i: usize, at: Vec2, launch: Vec2) {
        self.float(i, at.x, at.y, 1.0);
        let f = self.f_mut(i);
        f.start_late(Action::Hitstun, 60);
        f.launch = launch;
        f.launch_decay = launch_decay(launch);
        f.launch_speed = launch.length();
        f.tumble = true;
        f.clock = HitstunClock::steady();
    }

    /// First and last intangible frame of an action that has just started, and its length.
    fn protection(&mut self, i: usize) -> (u16, u16, u16) {
        let (serial, length) = (self.f(i).action_serial, self.f(i).length);
        let (mut first, mut last) = (0, 0);
        while self.f(i).action_serial == serial {
            let f = self.f(i);
            if f.intangible > 0 && f.frame > 0 {
                first = if first == 0 { f.frame } else { first };
                last = f.frame;
            }
            self.step();
        }
        (first, last, length)
    }
}

#[test]
fn techs_on_the_floor() {
    for (stick, action, frames) in [
        (NEUTRAL, Action::TechPlace, (1, 20, 26)),
        (LEFT, Action::TechRoll, (1, 20, 40)),
        (RIGHT, Action::TechRoll, (1, 20, 40)),
    ] {
        let mut g = Game::new();
        g.launch(1, vec2(0.0, 8.0), vec2(0.5, -2.0));
        g.tap(1, with(stick, SHIELD));
        g.held[1] = stick;
        g.until("the ground", |g| g.f(1).grounded());
        assert!(g.saw(|e| matches!(e, Event::Teched { fighter: 1, .. })));
        assert_eq!(g.f(1).action, action);
        let x = g.f(1).pos.x;
        g.held[1] = NEUTRAL;
        assert_eq!(g.protection(1), frames);
        let side = f32::from(stick.stick[0]).signum() * f32::from(u8::from(stick.stick[0] != 0));
        close((g.f(1).pos.x - x) * side, 32.0 * 0.9 * side.abs(), 0.05);
    }
}

#[test]
fn the_tech_window_is_eleven_frames_and_locks_for_forty() {
    let contact_after = |press: &[u32], contact: u32| {
        let mut g = Game::new();
        g.launch(1, vec2(0.0, 150.0), vec2(0.0, 0.0));
        // No early escape: an air dodge can become a tech too.
        g.f_mut(1).air_dodged = true;
        for tick in 0..=contact {
            if tick == contact {
                g.f_mut(1).pos.y = 0.5;
                g.f_mut(1).vel.y = -1.0;
            }
            g.held[1] = if press.contains(&tick) { SHIELD } else { NEUTRAL };
            g.step();
        }
        assert!(g.f(1).grounded());
        g.f(1).action == Action::TechPlace
    };
    assert!(contact_after(&[0], 11));
    assert!(!contact_after(&[0], 12));
    assert!(!contact_after(&[0, 39], 41), "a press during the lockout does nothing");
    assert!(contact_after(&[0, 40], 42));
}

#[test]
fn a_launch_too_fast_bounces_off_the_floor() {
    let mut g = Game::new();
    g.launch(1, vec2(0.0, 3.0), vec2(1.0, -4.0));
    g.tap(1, SHIELD);
    assert!(g.saw(|e| matches!(e, Event::Bounced { fighter: 1, .. })));
    let f = *g.f(1);
    assert_eq!(f.action, Action::Hitstun);
    close(f.launch.y, 4.0 * 0.9, 1e-4);
    close(f.launch.x, 0.9, 1e-4);
    // 59 frames were left.
    assert_eq!(f.length, 1 + (59.0f32 * 0.8) as u16);
    assert!((2..=20).contains(&f.hitlag));
}

#[test]
fn wall_tech_and_wall_tech_jump() {
    let start = || {
        let mut g = Game::new();
        g.launch(1, vec2(-90.0, -40.0), vec2(3.0, 0.0));
        g.tap(1, SHIELD);
        g.until_action(1, Action::TechWall);
        g
    };
    let mut g = start();
    assert_eq!(g.f(1).facing, -1.0);
    let at = g.f(1).pos;
    g.run(6);
    assert_eq!((g.f(1).action, g.f(1).pos), (Action::TechWall, at));
    assert!(g.f(1).intangible > 0);
    g.step();
    assert_eq!(g.f(1).action, Action::Air);
    g.run(13);
    assert!(g.f(1).intangible > 0, "frame 20");
    g.step();
    assert_eq!(g.f(1).intangible, 0);

    let mut g = start();
    g.def_mut().attributes.wall_jump = false;
    g.held[1] = JUMP;
    g.step();
    assert!(g.saw(|e| matches!(e, Event::WallJumped { fighter: 1, .. })), "every fighter can do it");
    assert_eq!((g.f(1).action, g.f(1).intangible), (Action::Air, 0));
    assert!(g.f(1).vel.x < -1.2 && g.f(1).vel.y > 2.0);
}

impl Game {
    fn def_mut(&mut self) -> &mut FighterDef {
        &mut self.data.fighters[0]
    }
}

#[test]
fn a_missed_wall_tech_bounces() {
    for (speed, press) in [(3.0, NEUTRAL), (7.0, SHIELD)] {
        let mut g = Game::new();
        g.launch(1, vec2(-88.0, -40.0), vec2(speed, 0.0));
        g.tap(1, press);
        g.until_bounce();
        let f = *g.f(1);
        assert_eq!(f.action, Action::Hitstun);
        assert!(f.launch.x < 0.0 && f.launch.x.abs() > (speed - 0.3) * 0.95 && f.launch.x.abs() <= speed * 0.95);
    }
    // Too slow to bounce: stops against the wall.
    let mut g = Game::new();
    g.launch(1, vec2(-84.0, -40.0), vec2(0.9, 0.0));
    g.run(5);
    assert_eq!((g.f(1).launch.x, g.f(1).action), (0.0, Action::Hitstun));
}

impl Game {
    fn until_bounce(&mut self) {
        if !self.saw(|e| matches!(e, Event::Bounced { .. })) {
            self.until("the bounce", |g| g.saw(|e| matches!(e, Event::Bounced { .. })));
        }
    }
}

#[test]
fn ceiling_tech_and_ceiling_bounce() {
    let mut g = Game::new();
    g.launch(1, vec2(0.0, -80.0), vec2(0.0, 3.0));
    g.tap(1, SHIELD);
    g.until_action(1, Action::TechCeiling);
    assert_eq!(g.protection(1), (1, 17, 26));

    let mut g = Game::new();
    g.launch(1, vec2(0.0, -80.0), vec2(0.0, 3.0));
    g.held[1] = RIGHT;
    g.until_bounce();
    assert!(g.f(1).launch.y < 0.0);
    close(g.f(1).pos.x, 3.0, 1e-4);
}

#[test]
fn a_missed_tech_ends_lying_down_with_every_option() {
    let down = || {
        let mut g = Game::new();
        g.launch(1, vec2(0.0, 4.0), vec2(0.0, -0.5));
        g.until_action(1, Action::Bounce);
        assert_eq!(g.f(1).length, 25);
        g
    };
    let options: [(Input, Action, (u16, u16, u16)); 6] = [
        (UP, Action::GetupStand, (1, 22, 29)),
        (SHIELD, Action::GetupStand, (1, 22, 29)),
        (LEFT, Action::GetupRoll, (1, 23, 35)),
        (RIGHT, Action::GetupRoll, (1, 23, 35)),
        (ATTACK, Action::Move, (1, 16, 45)),
        (NEUTRAL, Action::GetupStand, (1, 22, 29)),
    ];
    for (input, action, frames) in options {
        let mut g = down();
        g.held[1] = input;
        g.run(25);
        assert_eq!(g.f(1).action, Action::Bounce);
        g.step();
        if input == NEUTRAL {
            assert_eq!(g.f(1).action, Action::Lying);
            g.run(219);
            assert_eq!(g.f(1).action, Action::Lying);
            g.step();
        }
        assert_eq!((g.f(1).action, g.f(1).frame), (action, 1), "{input:?}");
        g.held[1] = NEUTRAL;
        assert_eq!(g.protection(1), frames, "{input:?}");
    }
}

#[test]
fn landing_in_light_hitstun_lasts_as_long_as_the_hitstun() {
    let mut g = Game::new();
    g.launch(1, vec2(0.0, 3.0), vec2(1.0, -1.5));
    g.f_mut(1).tumble = false;
    g.f_mut(1).length = 20;
    g.until_action(1, Action::Land);
    let frame = g.f(1).frame;
    assert_eq!(frame, 0);
    // Lands on frame 2 or 3 of 20: what is left, plus one.
    let landed_on = 20 + 1 - g.f(1).length;
    assert!((2..=3).contains(&landed_on), "{landed_on}");
}

#[test]
fn a_lying_fighter_can_be_locked_twice() {
    let mut g = Game::new();
    for lock in 1..=3 {
        g.face_off();
        g.f_mut(0).hitlag = 0;
        let f = g.f_mut(1);
        f.hitlag = 0;
        f.intangible = 0;
        f.percent = 0.0;
        f.trip_lock = 100;
        f.start_late(Action::Lying, 220);
        g.start_move(0, Slot::TiltDown);
        let Event::Hit { knockback, .. } = g.until_hit() else { panic!("not hit") };
        assert!((7.0..15.0).contains(&knockback), "{knockback}");
        if lock <= 2 {
            assert_eq!((g.f(1).action, g.f(1).length, g.f(1).jab_locks), (Action::JabLock, 24, lock));
            let freeze = u32::from(g.f(1).hitlag);
            g.held[1] = UP;
            assert_eq!(g.until_action(1, Action::GetupStand), freeze + 25, "then every option is back");
            g.f_mut(1).jab_locks = lock;
            g.held[1] = NEUTRAL;
        } else {
            assert_eq!(g.f(1).action, Action::Hitstun);
        }
    }
}

/// Fighter 1 has just been tripped, and its hitlag is over.
fn trip() -> Game {
    let mut g = Game::new();
    g.hit(Slot::TiltForward).trip = 100;
    g.face_off();
    g.start_move(0, Slot::TiltForward);
    g.until_hit();
    assert_eq!((g.f(1).action, g.f(1).launch), (Action::Trip, Vec2::ZERO));
    let freeze = u32::from(g.f(1).hitlag);
    g.run(freeze);
    assert_eq!(g.f(1).frame, 0);
    g
}

#[test]
fn a_tripped_fighter_sits_then_picks_a_getup_option() {
    // Input, action, last intangible frame, total.
    for (input, action, last, total) in [
        (UP, Action::GetupStand, 16, 21),
        (SHIELD, Action::GetupStand, 16, 21),
        (LEFT, Action::GetupRoll, 9, 28),
        (RIGHT, Action::GetupRoll, 9, 28),
        (ATTACK, Action::Move, 7, 49),
    ] {
        let mut g = trip();
        g.held[1] = input;
        let ticks = g.until("a way up", |g| g.f(1).action != Action::Trip);
        assert_eq!((ticks, g.f(1).action), (40, action), "{input:?}");
        g.held[1] = NEUTRAL;
        assert_eq!(g.protection(1), (1, last, total), "{input:?}");
        assert_eq!((g.f(1).action, g.f(1).tripped), (Action::Idle, false));
    }
    let mut g = trip();
    g.run(5);
    assert!(g.f(1).intangible > 0, "while falling");
    g.step();
    assert_eq!(g.f(1).intangible, 0);
    assert_eq!(6 + g.until_action(1, Action::GetupStand), 100, "on its own");
}

#[test]
fn a_getup_attack_from_a_trip_is_weaker() {
    let mut g = trip();
    // The fall slides.
    g.run(39);
    g.stand(0, g.f(1).pos.x - 9.0, 0.0, 1.0);
    g.f_mut(0).hitlag = 0;
    g.held[1] = ATTACK;
    let Event::Hit { attacker: 1, damage, .. } = g.until_hit() else { panic!("not hit") };
    close(damage, 5.0 * 1.05, 1e-3);
}

#[test]
fn a_tripped_fighter_can_be_grabbed_but_not_locked_or_tripped_again() {
    let mut g = trip();
    g.run(20);
    g.stand(0, g.f(1).pos.x - 10.0, 0.0, 1.0);
    g.start_move(0, Slot::Grab);
    g.until_action(1, Action::Grabbed);

    for slot in [Slot::TiltDown, Slot::TiltForward] {
        let mut g = trip();
        g.run(20);
        g.f_mut(1).trip_lock = 0;
        g.stand(0, g.f(1).pos.x - 10.0, 0.0, 1.0);
        g.start_move(0, slot);
        g.until_hit();
        assert_eq!(g.f(1).action, Action::Hitstun, "{slot:?}");
    }
}

#[test]
fn a_tumble_hit_or_an_upward_one_does_not_lock() {
    for slot in [Slot::SmashForward, Slot::TiltUp] {
        let mut g = Game::new();
        g.face_off();
        g.f_mut(1).percent = 60.0;
        g.f_mut(1).start_late(Action::Lying, 220);
        // Low enough to reach a body on the floor.
        g.mv(slot).hitboxes[0].shapes[0].a.y = 4.0;
        g.start_move(0, slot);
        g.until_hit();
        assert_eq!(g.f(1).action, Action::Hitstun, "{slot:?}");
    }
}

#[test]
fn long_hitstun_is_escaped_early_once_slow_enough() {
    for (input, frame, action) in [(SHIELD, 41, Action::AirDodge), (ATTACK, 46, Action::Move)] {
        let mut g = Game::new();
        g.launch(1, vec2(0.0, 100.0), vec2(0.0, 1.0));
        g.held[1] = input;
        assert_eq!(g.until_action(1, action), frame, "{input:?}");
        // Too fast.
        let mut g = Game::new();
        g.launch(1, vec2(-150.0, 100.0), vec2(6.0, 0.0));
        g.held[1] = input;
        g.run(50);
        assert_eq!(g.f(1).action, Action::Hitstun);
    }
    let mut g = Game::new();
    g.launch(1, vec2(70.0, 100.0), vec2(0.0, 1.0));
    g.held[1] = with(UP, with(JUMP, SPECIAL));
    g.run(60);
    assert_eq!(g.f(1).action, Action::Hitstun, "never with a jump or a special");
}

#[test]
fn a_tumble_can_act_but_not_fast_fall() {
    let mut g = Game::new();
    g.float(1, 0.0, 120.0, 1.0);
    g.f_mut(1).start_late(Action::Tumble, 0);
    g.f_mut(1).jumps_left = 1;
    g.run(5);
    g.tap(1, DOWN);
    assert!(!g.f(1).fast_fall);
    g.tap(1, JUMP);
    assert_eq!((g.f(1).action, g.f(1).tumble), (Action::AirJump, false));
}

#[test]
fn tumbling_fighters_land_on_platforms_even_holding_down() {
    let mut g = Game::new();
    g.launch(1, vec2(40.0, 28.0), vec2(0.0, -1.0));
    g.held[1] = DOWN;
    g.until_action(1, Action::Bounce);
    assert_eq!(g.f(1).floor, 2);
}
