//! The two slow KOs: into the sky until only a twinkle is left, or flat against the screen.
//!
//! The simulation only counts their time. The path is made here, in screen space.

use crate::View;
use crate::hud::Screen;
use crate::math::*;
use crate::paint::Brush;
use content::Content;
use draw::{DrawList, Mode, Transform};
use sim::Action;
use sim::consts::STAR_KO_FRAMES;
use sim::events::Knockout;

/// Share of the time after which the star is gone and twinkles.
const TWINKLE: f32 = 0.72;
/// Share of the time at which the fighter hits the screen.
const SPLAT: f32 = 0.2;
/// From the feet to the middle of the body, in paint units.
const MIDDLE: f32 = 300.0;
/// Runs of ink under a splash on the screen, and cross-sections of each.
const DRIPS: usize = 9;
const DRIP_ROWS: usize = 24;
/// Droplets around it.
const SPECKS: usize = 34;

#[derive(Clone, Copy, Debug)]
pub struct Fall {
    kind: Knockout,
    /// Where it left the stage, in paint space.
    x: f32,
    /// 0 to 1.
    done: f32,
}

impl Fall {
    /// Middle of the body in layout pixels, scale and turn in degrees. `None` when there is nothing to see.
    fn place(&self, x: f32) -> Option<(P2, f32, f32)> {
        let u = self.done;
        if self.kind == Knockout::Star {
            let v = u / TWINKLE;
            // Rises past the top edge first, then drops far behind the stage.
            return (v < 1.0).then(|| {
                let y = lerp(-900.0, -400.0, ease_out(v)) + 60.0 * v * v;
                ([x * (1.0 - 0.25 * v), y], lerp(0.42, 0.02, ease_out(v)), v * 1300.0)
            });
        }
        if u < SPLAT * 0.45 {
            return None;
        }
        let x = x * 0.7;
        if u < SPLAT {
            let v = (u / SPLAT - 0.45) / 0.55;
            return Some(([x, lerp(-500.0, 40.0, v)], lerp(0.1, 0.85, v * v), 540.0 * (1.0 - v)));
        }
        let slide = ((u - 0.5) / 0.5).max(0.0);
        let jolt = 26.0 * (-(u - SPLAT) * 40.0).exp() * (u * 900.0).sin();
        let y = 40.0 + 1500.0 * slide * slide;
        (slide < 1.0).then_some(([x + jolt, y], 0.85, 12.0 + 8.0 * slide))
    }
}

impl View {
    pub(crate) fn step_falls(&mut self, content: &Content, alpha: f32, dt: f32) {
        let screen = Screen::new(&self.seen);
        for i in 0..self.falls.len() {
            let f = &self.now.fighters[i];
            // Read from the action, not from the event: online, a correction can turn one kind of KO into another.
            let kind = match f.action {
                Action::StarKo => Knockout::Star,
                Action::ScreenKo => Knockout::Screen,
                _ => {
                    self.falls[i] = None;
                    continue;
                }
            };
            let last = self.falls[i].filter(|fall| fall.kind == kind).map_or(0.0, |fall| fall.done);
            let frame = f32::from(f.frame) - 1.0 + alpha;
            // Never backward, when a frame comes just before the next tick.
            let done = (frame / f32::from(STAR_KO_FRAMES)).clamp(last, 1.0);
            let fall = Fall { kind, x: paint(f.pos)[0], done };
            self.falls[i] = Some(fall);
            if fall.kind == Knockout::Star
                && let Some((middle, scale, _)) = fall.place(layout_x(&screen, fall.x))
            {
                self.effects.stardust(screen.at(middle), (scale * 4.0).min(1.4) * screen.unit(), dt, i as u8);
            }
            let passed = |at: f32| last < at && fall.done >= at;
            if fall.kind == Knockout::Star && passed(TWINKLE) {
                let x = layout_x(&screen, fall.x) * 0.75;
                let size = screen.unit();
                self.effects.twinkle(screen.at([x, -340.0]), size, i as u8);
            }
            if fall.kind == Knockout::Screen && passed(SPLAT) {
                self.camera.shake(90.0, 7000.0);
            }
            self.actors[i].tumble(content, f, frame, dt);
        }
    }

    /// What a body thrown against the screen leaves on it: a splash that runs down the glass.
    pub(crate) fn draw_screen_splashes(&mut self, list: &mut DrawList) {
        let screen = Screen::new(list.view());
        for (slot, fall) in self.falls.iter().enumerate() {
            let Some(fall) = fall.filter(|f| f.kind == Knockout::Screen && f.done >= SPLAT) else {
                continue;
            };
            let since = (fall.done - SPLAT) * f32::from(STAR_KO_FRAMES) / sim::TICKS_PER_SECOND as f32;
            let middle = [layout_x(&screen, fall.x) * 0.7, 20.0];
            splash_on_glass(list, &mut self.brush, &screen, middle, since, fall.done, slot as u8);
        }
        list.reset();
    }

    pub(crate) fn draw_star_falls(&self, content: &Content, list: &mut DrawList) {
        self.draw_falls(Knockout::Star, content, list);
    }

    pub(crate) fn draw_screen_falls(&self, content: &Content, list: &mut DrawList) {
        self.draw_falls(Knockout::Screen, content, list);
    }

    fn draw_falls(&self, kind: Knockout, content: &Content, list: &mut DrawList) {
        let screen = Screen::new(list.view());
        for (i, fall) in self.falls.iter().enumerate() {
            let Some(fall) = fall.filter(|f| f.kind == kind) else {
                continue;
            };
            let Some((middle, scale, turn)) = fall.place(layout_x(&screen, fall.x)) else {
                continue;
            };
            let s = scale * screen.unit();
            let around = Transform::new(screen.at(middle), turn, [s * self.actors[i].facing, s]);
            let place = around.then_inner(&Transform::new([0.0, MIDDLE], 0.0, [1.0, 1.0]));
            self.actors[i].draw_at(list, content, &self.now.fighters[i], place);
        }
    }
}

fn splash_on_glass(
    list: &mut DrawList,
    brush: &mut Brush,
    screen: &Screen,
    middle: P2,
    since: f32,
    done: f32,
    slot: u8,
) {
    let unit = screen.unit();
    let dried = smoothstep(0.72, 1.0, done);
    list.pigment = slot;
    let wave = (since / 0.45).min(1.0);
    if wave < 1.0 {
        list.to_pigment = 0.0;
        let r = lerp(200.0, 900.0, ease_out(wave)) * unit;
        for toward in [0.0, 180.0] {
            list.shape(Mode::Shock, screen.at(middle), [r; 2], toward, [wave, 0.1, 0.4]);
        }
    }
    let open = ease_snap((since / 0.12).min(1.0));
    list.to_pigment = 1.0;
    // The runs start under the splash and slow down as they thin out.
    for i in 0..DRIPS {
        let u = i as f32 / (DRIPS - 1) as f32;
        let chance = |k: f32| 0.5 + 0.5 * (i as f32 * 12.9 + f32::from(slot) * 3.7 + k).sin();
        let from = [middle[0] + (u - 0.5) * 470.0 + 30.0 * (chance(1.0) - 0.5), middle[1] + 60.0];
        let long = (170.0 + 420.0 * chance(4.0)) * (1.0 - (-(since - 0.05).max(0.0) * 2.6).exp());
        let width = 8.0 + 11.0 * chance(8.0);
        brush.clear();
        for k in 0..=DRIP_ROWS {
            let v = k as f32 / DRIP_ROWS as f32;
            let left = (1.0 - v) * long;
            // A thin neck, and the round drop that pulls it down.
            let head = (1.0 - (1.0 - (left / (width * 2.6)).min(1.0)).powi(2)).max(0.0).sqrt();
            let neck = 0.5 + 0.5 * smoothstep(width * 6.0, width * 2.0, left) + 0.5 * smoothstep(0.3, 0.0, v);
            let sway = 5.0 * (v * 5.0 + chance(2.0) * 6.0).sin();
            brush.row(screen.at([from[0] + sway, from[1] + v * long]), width * neck * head * unit, dried * 1.1 - 0.4);
        }
        brush.paint(list, u * 4.0, 1.0);
    }
    list.shape(Mode::Splat, screen.at(middle), [640.0 * unit; 2], 20.0, [open, dried, 0.3 + f32::from(slot)]);
    for i in 0..SPECKS {
        let chance = |k: f32| (0.5 + 0.5 * (i as f32 * 78.2 + k + f32::from(slot)).sin()).fract();
        let toward = i as f32 * 137.5;
        let far = (300.0 + 330.0 * chance(1.0)) * open;
        let r = (4.0 + 17.0 * chance(5.0).powi(3)) * (1.0 - dried);
        let at = screen.at(add(middle, polar(toward, far)));
        list.to_pigment = if i % 3 == 0 { 0.0 } else { 1.0 };
        list.shape(Mode::Drop, at, [r * 1.5 * unit, r * unit], toward, [0.5, 0.6, 0.0]);
    }
    list.to_pigment = 0.0;
    let ink = screen.at([middle[0] + 40.0, middle[1] - 30.0]);
    list.shape(Mode::Splat, ink, [450.0 * unit; 2], 75.0, [open, dried, 2.1 + f32::from(slot)]);
}

/// Keeps the fall on screen even when the fighter left from a corner.
fn layout_x(screen: &Screen, x: f32) -> f32 {
    let reach = screen.half_width * 0.75;
    screen.layout_of([x, 0.0])[0].clamp(-reach, reach)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_moves_without_jumps_until_it_leaves() {
        for kind in [Knockout::Star, Knockout::Screen] {
            let mut last: Option<P2> = None;
            for i in 0..=1000 {
                let fall = Fall { kind, x: 0.0, done: i as f32 / 1000.0 };
                let Some((at, scale, _)) = fall.place(300.0) else {
                    continue;
                };
                assert!(scale > 0.0 && scale < 1.3);
                if let Some(last) = last {
                    assert!(length(sub(at, last)) < 45.0, "{kind:?} jumps at {}", fall.done);
                }
                last = Some(at);
            }
        }
    }
}
