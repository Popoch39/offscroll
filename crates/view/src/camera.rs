//! Keeps every fighter in frame. One continuous motion: the camera never cuts during play.

use crate::math::{P2, Spring, Wobble, lerp, smoothstep};
use rig::PAINT_PER_UNIT;
use sim::data::Bounds;

/// Screen height the zoom refers to: at zoom 1, one paint unit is one pixel on a 1440-line screen.
pub const LINES: f32 = 1440.0;

/// Smallest part of the world shown, top to bottom.
const NEAREST: f32 = 96.0 * PAINT_PER_UNIT;
/// Room kept around a fighter's feet.
const SIDE: f32 = 54.0 * PAINT_PER_UNIT;
const ABOVE: f32 = 40.0 * PAINT_PER_UNIT;
const BELOW: f32 = 22.0 * PAINT_PER_UNIT;
/// Shares of the screen height that belong to the timer and the damage plates.
const TOP_BAR: f32 = 0.05;
const BOTTOM_BAR: f32 = 0.16;
/// Seconds of motion the camera looks ahead.
const LEAD: f32 = 0.2;

const PAN_RATE: f32 = 6.5;
/// Pulling back is urgent, closing in is not.
const WIDEN_RATE: f32 = 7.5;
const NARROW_RATE: f32 = 2.6;

/// The springs are slower than a strong launch. Past them, whoever would leave the screen drags the camera along, at
/// this rate, up to a speed that still reads as a glide.
const DRAG_RATE: f32 = 40.0;
const DRAG_SPEED: f32 = 700.0 * PAINT_PER_UNIT;
const DRAG_WIDEN: f32 = 4.0;
/// Room the drag keeps around a body, for poses that reach further than standing: all around, and under the feet of a
/// fighter that hangs, dives or tumbles.
const MARGIN: f32 = 9.0 * PAINT_PER_UNIT;
const UNDER: f32 = 14.0 * PAINT_PER_UNIT;

/// Fastest the push toward a finishing hit lets go when it would crop someone, per second.
const LEAN_DROP: f32 = 1.5;

/// A fighter the camera has to show.
#[derive(Clone, Copy, Debug, Default)]
pub struct Subject {
    /// Feet, in paint space.
    pub at: P2,
    /// Paint units per second.
    pub velocity: P2,
    /// Size of the body: to each side of the feet, and above.
    pub reach: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub center: P2,
    /// Pixels per paint unit on a screen `LINES` high.
    pub zoom: f32,
}

impl Shot {
    pub fn view(&self, size: P2, time: f32) -> draw::View {
        let unit = draw::View { center: self.center, zoom: 1.0, size, time };
        draw::View { zoom: self.zoom * size[1] / LINES / unit.scale(), ..unit }
    }
}

/// Pixels per paint unit on a screen `LINES` high. `draw::View::zoom` differs from it on narrow windows.
pub fn line_zoom(view: &draw::View) -> f32 {
    view.scale() * LINES / view.size[1]
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    bounds: Bounds,
    x: Spring,
    y: Spring,
    /// Logarithm of the visible height, so zooming feels even at every distance.
    height: Spring,
    settled: bool,
    /// Subjects on the last frame, and seconds since one appeared: a newcomer is met gently.
    count: usize,
    since_new: f32,
    shake: [Wobble; 2],
    push: Spring,
    push_goal: f32,
    push_left: f32,
    push_at: P2,
    /// Share of the way to `push_at`, 0 to 1.
    lean: f32,
}

impl Camera {
    pub fn new(bounds: Bounds) -> Camera {
        Camera {
            bounds,
            x: Spring::default(),
            y: Spring::default(),
            height: Spring::resting(NEAREST.ln()),
            settled: false,
            count: 0,
            since_new: 0.0,
            shake: [Wobble::default(); 2],
            push: Spring::default(),
            push_goal: 0.0,
            push_left: 0.0,
            push_at: [0.0, 0.0],
            lean: 0.0,
        }
    }

    /// `degrees` in paint space. `strength` in 1440-line pixels per second: 1000 is a light hit, 6000 a heavy one.
    pub fn shake(&mut self, degrees: f32, strength: f32) {
        let (s, c) = degrees.to_radians().sin_cos();
        for (axis, amount) in self.shake.iter_mut().zip([c, s]) {
            axis.speed = (axis.speed + amount * strength).clamp(-9000.0, 9000.0);
        }
    }

    /// Leans in toward `at` for `seconds`, then lets go.
    pub fn push_in(&mut self, at: P2, amount: f32, seconds: f32) {
        self.push_goal = amount;
        self.push_left = seconds;
        self.push_at = at;
    }

    pub fn step(&mut self, subjects: &[Subject], size: P2, dt: f32) {
        let (goal, height) = self.frame_all(subjects, size[0] / size[1]);
        let height = height.ln();
        if !self.settled {
            (self.x, self.y) = (Spring::resting(goal[0]), Spring::resting(goal[1]));
            self.height = Spring::resting(height);
            self.settled = !subjects.is_empty();
        }
        self.x.follow(goal[0], PAN_RATE, dt);
        self.y.follow(goal[1], PAN_RATE, dt);
        let rate = if height > self.height.at { WIDEN_RATE } else { NARROW_RATE };
        self.height.follow(height, rate, dt);
        self.drag(subjects, size[0] / size[1], dt);
        for axis in &mut self.shake {
            axis.step(70.0, 17.0, dt);
        }
        self.push_left -= dt;
        let (goal, rate) = if self.push_left > 0.0 { (self.push_goal, 26.0) } else { (0.0, 7.0) };
        self.push.follow(goal, rate, dt);
        let wanted = self.push.at / (1.0 + self.push.at);
        // Gives way fast, but not in one frame.
        self.lean = wanted.min(self.room(subjects, size[0] / size[1])).max(self.lean - LEAN_DROP * dt).min(wanted);
    }

    /// How far the camera can lean in before someone it shows entirely gets cropped.
    fn room(&self, subjects: &[Subject], aspect: f32) -> f32 {
        let half = self.height.at.exp() * 0.5;
        let mut room = 1.0_f32;
        for s in subjects {
            let lo = [s.at[0] - s.reach - MARGIN, s.at[1] - s.height - MARGIN];
            let hi = [s.at[0] + s.reach + MARGIN, s.at[1] + UNDER];
            for (c, half, center) in [(0, half * aspect, self.x.at), (1, half, self.y.at)] {
                // Each edge of the screen moves in a straight line toward the point leaned at.
                for (edge, body) in [(center - half, lo[c]), (center + half, hi[c])] {
                    let way = self.push_at[c] - edge;
                    if way.abs() > 1.0 {
                        room = room.min(((body - edge) / way).max(0.0));
                    }
                }
            }
        }
        room
    }

    /// Keeps whole bodies on screen, as far as the camera bounds allow.
    fn drag(&mut self, subjects: &[Subject], aspect: f32, dt: f32) {
        if subjects.is_empty() {
            return;
        }
        let b = self.bounds;
        let (lo, hi) = ([b.left, -b.top].map(|v| v * PAINT_PER_UNIT), [b.right, -b.bottom].map(|v| v * PAINT_PER_UNIT));
        let (mut from, mut to) = ([f32::MAX; 2], [f32::MIN; 2]);
        for s in subjects {
            // Following at a rate lags behind by speed / rate, which this makes up for.
            let at = [0, 1].map(|c| s.at[c] + s.velocity[c] / DRAG_RATE);
            let body = [[at[0] - s.reach, at[1] - s.height], [at[0] + s.reach, at[1] + UNDER - MARGIN]];
            for c in 0..2 {
                from[c] = from[c].min((body[0][c] - MARGIN).clamp(lo[c], hi[c]));
                to[c] = to[c].max((body[1][c] + MARGIN).clamp(lo[c], hi[c]));
            }
        }
        self.since_new = if subjects.len() > self.count { 0.0 } else { self.since_new + dt };
        self.count = subjects.len();
        let hurry = lerp(0.15, 1.0, smoothstep(0.1, 0.6, self.since_new)) * dt;
        let share = 1.0 - (-DRAG_RATE * dt).exp();
        let needed = ((to[0] - from[0]) / aspect).max(to[1] - from[1]).max(1.0).ln();
        self.height.at += ((needed - self.height.at).max(0.0) * share).min(DRAG_WIDEN * hurry);
        let half = self.height.at.exp() * 0.5;
        for (spring, (c, half)) in [&mut self.x, &mut self.y].into_iter().zip([(0, half * aspect), (1, half)]) {
            let goal = keep(spring.at, to[c] - half, from[c] + half);
            spring.at += ((goal - spring.at) * share).clamp(-DRAG_SPEED * hurry, DRAG_SPEED * hurry);
        }
    }

    /// `shake` scales the shake, 0 to turn it off.
    pub fn shot(&self, shake: f32) -> Shot {
        let lean = self.lean;
        let height = self.height.at.exp() * (1.0 - lean);
        let zoom = LINES / height;
        let pixel = shake / zoom;
        Shot {
            center: [
                lerp(self.x.at, self.push_at[0], lean) + self.shake[0].at * pixel,
                lerp(self.y.at, self.push_at[1], lean) + self.shake[1].at * pixel,
            ],
            zoom,
        }
    }

    /// Centre and visible height that show every subject, inside the stage's camera bounds.
    fn frame_all(&self, subjects: &[Subject], aspect: f32) -> (P2, f32) {
        let b = self.bounds;
        let (left, right) = (b.left * PAINT_PER_UNIT, b.right * PAINT_PER_UNIT);
        let (top, bottom) = (-b.top * PAINT_PER_UNIT, -b.bottom * PAINT_PER_UNIT);
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for s in subjects {
            let x = s.at[0] + s.velocity[0] * LEAD;
            let y = s.at[1] + s.velocity[1] * LEAD;
            x0 = x0.min(x.min(s.at[0]) - SIDE);
            x1 = x1.max(x.max(s.at[0]) + SIDE);
            y0 = y0.min(y.min(s.at[1]) - ABOVE);
            y1 = y1.max(y.max(s.at[1]) + BELOW);
        }
        if subjects.is_empty() {
            (x0, x1, y0, y1) = (self.x.at, self.x.at, self.y.at, self.y.at);
        }
        let (x0, x1) = (x0.clamp(left, right), x1.clamp(left, right));
        let (y0, y1) = (y0.clamp(top, bottom), y1.clamp(top, bottom));

        let clear = 1.0 - TOP_BAR - BOTTOM_BAR;
        let widest = ((right - left) / aspect).max((bottom - top) / clear);
        let height = ((x1 - x0) / aspect).max((y1 - y0) / clear).clamp(NEAREST.min(widest), widest);
        // The clear area sits above the middle of the screen, so the subjects do too.
        let middle = (y0 + y1) * 0.5 + (BOTTOM_BAR - TOP_BAR) * 0.5 * height;
        let half = [height * aspect * 0.5, height * 0.5];
        let below = bottom + BOTTOM_BAR * height;
        let above = top - TOP_BAR * height;
        (
            [keep((x0 + x1) * 0.5, left + half[0], right - half[0]), keep(middle, above + half[1], below - half[1])],
            height,
        )
    }
}

/// Clamps to a range, or takes its middle when the range is inside out.
fn keep(x: f32, lo: f32, hi: f32) -> f32 {
    if lo > hi { (lo + hi) * 0.5 } else { x.clamp(lo, hi) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BATTLEFIELD: Bounds = Bounds { left: -170.0, right: 170.0, top: 130.0, bottom: -80.0 };
    const WIDE: P2 = [2560.0, 1440.0];

    fn at(x: f32, y: f32) -> Subject {
        Subject {
            at: [x * PAINT_PER_UNIT, -y * PAINT_PER_UNIT],
            velocity: [0.0, 0.0],
            reach: 12.0 * PAINT_PER_UNIT,
            height: 20.0 * PAINT_PER_UNIT,
        }
    }

    fn settle(subjects: &[Subject], size: P2) -> (Camera, Shot) {
        let mut camera = Camera::new(BATTLEFIELD);
        for _ in 0..1000 {
            camera.step(subjects, size, 1.0 / 144.0);
        }
        (camera, camera.shot(1.0))
    }

    fn on_screen(shot: Shot, p: P2, size: P2) -> P2 {
        [
            (p[0] - shot.center[0]) * shot.zoom / LINES * size[1] / size[0] + 0.5,
            (p[1] - shot.center[1]) * shot.zoom / LINES + 0.5,
        ]
    }

    #[test]
    fn every_fighter_is_framed_above_the_plates() {
        let cases = [
            vec![at(0.0, 0.0), at(10.0, 0.0)],
            vec![at(-75.0, 0.0), at(75.0, 0.0)],
            vec![at(-130.0, 60.0), at(120.0, -45.0), at(0.0, 95.0), at(40.0, 47.0)],
        ];
        for size in [WIDE, [3440.0, 1440.0], [1280.0, 960.0], [1920.0, 1200.0]] {
            for subjects in &cases {
                let (_, shot) = settle(subjects, size);
                for s in subjects {
                    let feet = on_screen(shot, s.at, size);
                    let head = on_screen(shot, [s.at[0], s.at[1] - 18.0 * PAINT_PER_UNIT], size);
                    assert!((0.02..0.98).contains(&feet[0]), "{size:?} {feet:?}");
                    assert!(head[1] > 0.0 && feet[1] < 1.0 - BOTTOM_BAR + 0.02, "{size:?} {head:?} {feet:?}");
                }
            }
        }
    }

    #[test]
    fn frames_the_same_on_narrow_and_wide_windows() {
        for size in [WIDE, [1280.0, 960.0], [3440.0, 1440.0]] {
            let shot = Shot { center: [40.0, -300.0], zoom: 0.4 };
            let view = shot.view(size, 0.0);
            assert!((line_zoom(&view) - shot.zoom).abs() < 1e-5, "{size:?}");
            assert!((view.half_extent()[1] - LINES * 0.5 / shot.zoom).abs() < 0.1, "{size:?}");
        }
    }

    #[test]
    fn stops_zooming_in_when_fighters_are_close() {
        let (_, near) = settle(&[at(0.0, 0.0), at(5.0, 0.0)], WIDE);
        let visible = LINES / near.zoom / PAINT_PER_UNIT;
        assert!((visible - 96.0).abs() < 0.5, "{visible}");
    }

    #[test]
    fn never_shows_past_the_camera_bounds() {
        let (_, shot) = settle(&[at(-239.0, 0.0), at(-230.0, 10.0)], WIDE);
        let left = shot.center[0] - WIDE[0] * 0.5 / shot.zoom;
        assert!(left >= -170.5 * PAINT_PER_UNIT, "{left}");
    }

    #[test]
    fn moves_without_a_cut_when_a_fighter_appears_or_vanishes() {
        let two = [at(-60.0, 0.0), at(110.0, 70.0)];
        let (mut camera, mut last) = settle(&two, WIDE);
        for subjects in [&two[..1], &two[..], &[][..]] {
            for _ in 0..400 {
                camera.step(subjects, WIDE, 1.0 / 144.0);
                let shot = camera.shot(1.0);
                let moved = (shot.center[0] - last.center[0]).hypot(shot.center[1] - last.center[1]) * shot.zoom;
                assert!(moved < 40.0, "jumped {moved} pixels in one frame");
                assert!((shot.zoom / last.zoom - 1.0).abs() < 0.03);
                last = shot;
            }
        }
    }

    #[test]
    fn shake_and_push_fade_out() {
        let subjects = [at(0.0, 0.0)];
        let (mut camera, rest) = settle(&subjects, WIDE);
        camera.shake(0.0, 6000.0);
        camera.push_in([500.0, -300.0], 0.2, 0.2);
        let mut furthest: f32 = 0.0;
        for i in 0..400 {
            camera.step(&subjects, WIDE, 1.0 / 144.0);
            let moved = (camera.shot(1.0).center[0] - rest.center[0]).abs() * rest.zoom;
            furthest = furthest.max(moved);
            if i == 399 {
                assert!(moved < 0.5, "{moved}");
            }
        }
        assert!(furthest > 20.0 && furthest < 200.0, "{furthest}");
    }
}
