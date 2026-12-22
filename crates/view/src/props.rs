//! What surrounds the fighters: shields, respawn platforms, projectiles, name tags and off-screen bubbles.

use crate::View;
use crate::actor::feet;
use crate::hud::Screen;
use crate::math::*;
use crate::paint::Load;
use content::{Content, ProjectileLook};
use draw::{Align, DrawList, Mode, Transform};
use rig::PAINT_PER_UNIT;
use sim::combat::shield_shape;
use sim::consts::SHIELD_MAX;
use sim::{Action, projectile};

/// Radius of an off-screen bubble, in 1440-line pixels.
const BUBBLE: f32 = 92.0;
/// Room left to the damage plates at the bottom.
const PLATES: f32 = 270.0;

impl View {
    pub(crate) fn draw_respawn_platforms(&self, content: &Content, list: &mut DrawList) {
        let Some(part) = self.parts.platform else {
            return;
        };
        for (actor, f) in self.actors.iter().zip(&self.now.fighters) {
            if !f.action.is_respawning() {
                continue;
            }
            list.pigment = actor.slot;
            list.sprite(&content.atlas, part, actor.at, 0.0, [1.8, 1.4]);
            list.to_pigment = 1.0;
            list.shape(Mode::Drop, [actor.at[0], actor.at[1] + 34.0], [170.0, 9.0], 0.0, [0.0; 3]);
            list.reset();
        }
    }

    /// A wash of the fighter's pigment that shrinks and dries as the shield wears out.
    pub(crate) fn draw_shields(&mut self, content: &Content, list: &mut DrawList) {
        for (actor, f) in self.actors.iter().zip(&self.now.fighters) {
            let Some(shape) = shield_shape(&content.game, f) else {
                continue;
            };
            let health = (f.shield / SHIELD_MAX).clamp(0.0, 1.0);
            let stunned = f.action == Action::ShieldStun;
            let jolt = if stunned { (self.time * 210.0).sin() * 7.0 } else { 0.0 };
            let at = add(add(paint(shape.b), sub(actor.at, paint(f.pos))), [jolt, 0.0]);
            let radius = shape.r * PAINT_PER_UNIT;
            list.pigment = actor.slot;
            list.to_pigment = 1.0;
            let density = if stunned { 0.62 } else { 0.46 };
            // The bloom shape fades before its edge, so it is drawn wider than the shield.
            list.shape(Mode::Bloom, at, [radius * 1.12; 2], 0.0, [0.78, density, f32::from(actor.slot)]);
            let dry = 0.06 + 0.6 * (1.0 - health);
            let turn = f32::from(actor.slot) + self.time * 0.6;
            self.brush.enso(
                list,
                at,
                radius,
                Load { half_width: 9.0 + 7.0 * health, dryness: dry, done: 1.0, seed: turn },
            );
            list.reset();
        }
    }

    pub(crate) fn draw_shots(&mut self, content: &Content, alpha: f32, list: &mut DrawList) {
        for (now, before) in self.now.projectiles.iter().zip(&self.before.projectiles) {
            if !now.active {
                continue;
            }
            let Some(def) = projectile::definition(&content.game, now) else {
                continue;
            };
            let Some(look) = ProjectileLook::from_id(def.look) else {
                continue;
            };
            let known = before.active && before.serial == now.serial;
            let at = if known { mix(paint(before.pos), paint(now.pos), alpha) } else { paint(now.pos) };
            let shape = projectile::shape(def, now);
            let radius = shape.r * PAINT_PER_UNIT;
            list.pigment = now.owner.min(3);
            match look {
                ProjectileLook::Dart => {
                    let angle = angle_of(paint(now.vel));
                    let long = radius + def.length * PAINT_PER_UNIT * 0.5;
                    let middle = add(at, polar(angle, -def.length * PAINT_PER_UNIT * 0.5));
                    list.to_pigment = 1.0;
                    list.shape(Mode::Drop, middle, [long * 1.15, radius * 0.95], angle, [0.8, 0.0, 0.0]);
                    list.to_pigment = 0.0;
                    list.shape(Mode::Drop, middle, [long * 0.8, radius * 0.45], angle, [0.8, 0.0, 0.0]);
                }
                ProjectileLook::Blot if now.resting => {
                    let settle = 1.0 + 0.04 * (self.time * 5.0).sin();
                    list.to_pigment = 1.0;
                    list.shape(Mode::Drop, at, [radius * 1.7 * settle, radius * 0.42], 0.0, [0.0; 3]);
                    list.to_pigment = 0.0;
                    list.shape(Mode::Drop, [at[0], at[1] + 3.0], [radius * 1.2, radius * 0.22], 0.0, [0.0; 3]);
                }
                ProjectileLook::Blot => {
                    let v = paint(now.vel);
                    let stretch = 1.0 + (length(v) * 0.006).min(0.6);
                    list.to_pigment = 1.0;
                    list.shape(Mode::Drop, at, [radius * stretch, radius], angle_of(v), [0.4, 0.0, 0.0]);
                }
                ProjectileLook::Echo => {
                    list.to_pigment = 1.0;
                    if now.age <= def.delay {
                        // A thin ring closes in on the place where the echo will sound.
                        let left = 1.0 - f32::from(now.age) / f32::from(def.delay.max(1));
                        list.alpha = 0.6 * (1.0 - left);
                        self.brush.enso(
                            list,
                            at,
                            radius * (1.0 + left),
                            Load { half_width: 5.0, dryness: 0.3, done: 1.0, seed: 1.0 },
                        );
                    } else {
                        self.brush.enso(
                            list,
                            at,
                            radius,
                            Load { half_width: 20.0, dryness: 0.12, done: 1.0, seed: 1.0 },
                        );
                    }
                }
            }
            list.reset();
        }
    }

    /// Who is who, above each head.
    pub(crate) fn draw_tags(&self, content: &Content, frames: bool, list: &mut DrawList) {
        let screen = Screen::new(list.view());
        // The frame counts, or the timer in the middle, own the top of the screen.
        let counts = -450.0;
        for actor in &self.actors {
            let tag = &self.tags[usize::from(actor.slot)];
            if !actor.visible || tag.is_empty() {
                continue;
            }
            let at = screen.layout_of([actor.at[0], actor.at[1] - actor.height]);
            // Kept on screen when the head is above it.
            let highest = match at[0].abs() {
                _ if frames => counts,
                x if x < 190.0 => -560.0,
                _ => -690.0,
            };
            screen.place(list, [at[0], (at[1] - 22.0).max(highest)], 1.0);
            list.pigment = actor.slot;
            // An edge of bare paper keeps the name readable over ink.
            list.to_pigment = -1.0;
            for around in [[-3.0, 0.0], [3.0, 0.0], [0.0, -3.0], [0.0, 3.0]] {
                list.text(&content.atlas, tag, around, 32.0, Align::Center);
            }
            list.to_pigment = 1.0;
            list.text(&content.atlas, tag, [0.0, 0.0], 32.0, Align::Center);
            list.shape(Mode::Drop, [0.0, 14.0], [9.0, 5.0], 90.0, [0.6, 0.0, 0.0]);
            list.reset();
        }
        list.transform = Transform::IDENTITY;
    }

    /// A lens at the edge of the screen for a fighter the camera cannot reach.
    pub(crate) fn draw_bubbles(&mut self, content: &Content, list: &mut DrawList) {
        let screen = Screen::new(list.view());
        for (i, actor) in self.actors.iter().enumerate() {
            let f = &self.now.fighters[i];
            if !actor.visible || f.action.is_respawning() {
                continue;
            }
            let height = actor.height;
            let spot = feet(&self.before.fighters[i], f, 1.0);
            let body = screen.layout_of([actor.at[0], (actor.at[1] + spot[1]) * 0.5 - height * 0.5]);
            let Some(at) = bubble_place(body, height * 0.5 / screen.unit(), screen.half_width) else {
                continue;
            };
            list.pigment = actor.slot;
            screen.place(list, at, 1.0);
            let toward = angle_of(sub(body, at));
            list.to_pigment = 1.0;
            list.shape(Mode::Drop, polar(toward, BUBBLE + 16.0), [30.0, 20.0], toward, [0.7, 0.0, 0.0]);
            list.to_pigment = -1.0;
            list.shape(Mode::Drop, [0.0, 0.0], [BUBBLE; 2], 0.0, [0.0; 3]);
            list.to_pigment = 1.0;
            self.brush.enso(
                list,
                [0.0, 0.0],
                BUBBLE,
                Load { half_width: 9.0, dryness: 0.05, done: 1.0, seed: f32::from(actor.slot) },
            );
            list.reset();
            let scale = BUBBLE * 1.35 / height;
            let feet = screen.at([at[0], at[1] + BUBBLE * 0.68]);
            let s = scale * screen.unit();
            actor.draw_at(list, content, f, Transform::new(feet, 0.0, [s * actor.facing, s]));
        }
    }
}

/// Where the bubble goes, or `None` while a good part of the body is on screen. All in layout pixels.
fn bubble_place(body: P2, reach: f32, half_width: f32) -> Option<P2> {
    let hidden = body[0].abs() > half_width + 40.0 || body[1] < -720.0 - reach * 0.5 || body[1] > 720.0 + reach * 0.5;
    let margin = BUBBLE + 40.0;
    hidden.then(|| {
        [
            body[0].clamp(-half_width + margin, half_width - margin),
            body[1].clamp(-720.0 + margin, 720.0 - PLATES - margin),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bubble_shows_only_who_is_off_screen_and_stays_clear_of_the_plates() {
        assert_eq!(bubble_place([1200.0, 0.0], 150.0, 1280.0), None);
        for body in [[1500.0, 0.0], [-1500.0, 900.0], [0.0, -900.0], [0.0, 1000.0]] {
            let at = bubble_place(body, 150.0, 1280.0).expect("off screen");
            assert!(at[0].abs() + BUBBLE <= 1280.0 && at[1] - BUBBLE >= -720.0, "{at:?}");
            assert!(at[1] + BUBBLE <= 720.0 - PLATES, "{at:?}");
        }
    }
}
