//! Recoveries carried along the sloped underside of a stage, and what must not change with it.

use crate::harness::*;
use sim::data::Slot;
use sim::*;

/// The underside of the real stages: a hull, flat in the middle.
pub fn underside() -> Vec<Vec2> {
    let corners = [(-80, 0), (-78, -3), (-55, -11), (-12, -17), (12, -17), (55, -11), (78, -3), (80, 0)];
    corners.map(|(x, y)| vec2(x as f32, y as f32)).to_vec()
}

fn hull() -> Game {
    let mut g = Game::new();
    g.data.stages[0].solids = vec![underside()];
    g.stand(1, 0.0, 47.2, 1.0);
    g
}

/// The same flight on both sides of the stage, down to the last bit.
fn on_both_sides(name: &str, start: impl Fn(&mut Game, f32, f32)) {
    for step in 0..180 {
        let from = step as f32 / 2.0;
        let [mut left, mut right] = [-1.0, 1.0].map(|side| {
            let mut g = hull();
            start(&mut g, from * side, side);
            g
        });
        for tick in 0..50 {
            left.step();
            right.step();
            let (a, b) = (left.f(0), right.f(0));
            let seen = |f: &Fighter, side: f32| {
                (f.pos.faced(side), f.vel.faced(side), f.launch.faced(side), f.action, f.hitlag)
            };
            assert_eq!(seen(a, -1.0), seen(b, 1.0), "{name} from {from}, tick {tick}");
        }
    }
}

#[test]
fn both_sides_of_an_underside_are_the_same_to_the_last_bit() {
    for lean in [-1.0, 0.0, 1.0] {
        on_both_sides("a recovery", |g, x, side| {
            g.float(0, x, -40.0, -side);
            g.held[0] = Input::new(vec2(lean * side, 0.0), 0);
            g.start_move(0, Slot::SpecialUp);
        });
    }
    for (across, up) in [(0.0, 3.0), (1.5, 2.5), (-1.5, 2.5), (-3.0, 0.5)] {
        on_both_sides("a launched body", |g, x, side| launch(g, vec2(x, -36.0), vec2(across * side, up)));
    }
}

fn launch(g: &mut Game, at: Vec2, speed: Vec2) {
    g.float(0, at.x, at.y, 1.0);
    let f = g.f_mut(0);
    f.start_late(Action::Hitstun, 60);
    (f.launch, f.launch_speed, f.tumble) = (speed, speed.length(), true);
}

#[test]
fn a_launched_body_bounces_off_a_slope() {
    // As off the flat part in the middle.
    for x in [0.0, 30.0, 50.0, 65.0] {
        let mut g = hull();
        launch(&mut g, vec2(x, -40.0), vec2(0.0, 3.0));
        g.until("the underside", |g| g.saw(|e| matches!(e, Event::Bounced { fighter: 0, .. })));
        assert!(g.f(0).launch.y < 0.0 && g.f(0).hitlag > 0, "from {x}");
    }
}

#[test]
fn a_slide_that_hits_several_times_goes_on_after_each_freeze() {
    // The same recovery alone, then through a fighter that it hits again and again.
    let slide = |hits: bool| {
        let mut g = hull();
        let mut hitbox = g.mv(Slot::AirDown).hitboxes[0].clone();
        (hitbox.frames, hitbox.rehit) = ((5, 28), 4);
        hitbox.shapes = vec![math::Capsule::circle(vec2(0.0, 7.0), 30.0)];
        g.mv(Slot::SpecialUp).hitboxes = vec![hitbox];
        g.float(0, 45.0, -40.0, 1.0);
        g.start_move(0, Slot::SpecialUp);
        let (mut path, mut struck) = (Vec::new(), 0);
        while g.f(0).action == Action::Move {
            if hits {
                let at = g.f(0).pos + vec2(12.0, -4.0);
                g.float(1, at.x, at.y, -1.0);
            }
            g.step();
            struck += u32::from(g.saw(|e| matches!(e, Event::Hit { attacker: 0, .. })));
            if !g.f(0).frozen {
                path.push(g.f(0).pos);
            }
        }
        (path, struck, g.f(0).action)
    };
    let (alone, none, end) = slide(false);
    let (through, several, same_end) = slide(true);
    assert!(none == 0 && several >= 3, "{several} hits");
    assert_eq!((through, same_end), (alone, end));
}

#[test]
fn an_autolink_follows_the_slide_and_not_the_speed_it_had_in_mind() {
    for side in [-1.0, 1.0] {
        let mut g = hull();
        let mut hitbox = g.mv(Slot::AirDown).hitboxes[0].clone();
        hitbox.frames = (12, 12);
        hitbox.shapes = vec![math::Capsule::circle(vec2(0.0, 7.5), 30.0)];
        g.mv(Slot::SpecialUp).hitboxes = vec![hitbox];
        g.float(0, 30.0 * side, -38.0, side);
        g.start_move(0, Slot::SpecialUp);
        g.run(10);
        // Body on body, so nothing pulls toward the center of the hitbox.
        let from = g.f(0).pos;
        g.float(1, from.x, from.y, -side);
        g.until_hit();
        let slid = g.f(0).pos - g.f(0).last_pos;
        assert!(slid.x * side > slid.y && slid.y > 0.0, "sliding: {slid:?}");
        close(g.f(1).launch.x / g.f(1).launch.length(), slid.x / slid.length(), 0.1);
    }
}

#[test]
fn a_slide_gains_nothing_over_a_free_rise_however_often_it_is_repeated() {
    let rise = |x: f32, times: u32| {
        let mut g = hull();
        // Nothing to grab: only the slide counts.
        g.data.stages[0].ledges.clear();
        g.mv(Slot::SpecialUp).once_per_air = false;
        g.float(0, x, -40.0, 1.0);
        let (mut heights, mut covered) = (Vec::new(), 0.0);
        for _ in 0..times {
            g.start_move(0, Slot::SpecialUp);
            for _ in 0..12 {
                let before = g.f(0).pos;
                g.step();
                heights.push(g.f(0).pos.y);
                covered += (g.f(0).pos - before).length();
            }
        }
        (heights, covered)
    };
    let (free, distance) = rise(-150.0, 4);
    for x in 0..80 {
        let (slid, covered) = rise(x as f32, 4);
        // The tip of the stage pushes a body aside on its way past.
        assert!(covered < distance * 1.01, "{covered} for {distance}, from {x}");
        assert!(slid.iter().zip(&free).all(|(a, b)| *a <= b + 1e-3), "higher than in the open, from {x}");
    }
}
