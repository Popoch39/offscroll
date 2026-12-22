//! What each event of the simulation looks like.

use crate::View;
use crate::effects::{Impact, Spray, Tint};
use crate::fall::Fall;
use crate::math::*;
use content::{Content, ProjectileLook};
use sim::data::Grip;
use sim::events::Knockout;
use sim::{Event, MAX_FIGHTERS, TICKS_PER_SECOND};

/// 0 for a jab, 1 for a finishing smash.
fn power(knockback: f32) -> f32 {
    ((knockback - 30.0) / 170.0).clamp(0.0, 1.0)
}

/// How much dust a fighter of this weight moves, 1 for a light one.
pub fn bulk(weight: f32) -> f32 {
    (weight / 90.0).powf(1.6).clamp(0.8, 1.9)
}

/// Pigment of a fighter, or of `other` for what no fighter did.
fn slot(by: u8, other: u8) -> u8 {
    if usize::from(by) < MAX_FIGHTERS { by } else { other }
}

impl View {
    fn bulk_of(&self, content: &Content, fighter: u8) -> f32 {
        let def = self.now.fighters[usize::from(fighter)].def;
        bulk(content.game.fighters[usize::from(def)].attributes.weight)
    }

    pub(crate) fn react(&mut self, content: &Content, event: &Event) {
        match *event {
            Event::Hit { attacker, victim, at, damage, knockback, angle, effect, hitlag, lethal, signed } => {
                let at = paint(at);
                let held = self.now.fighters[usize::from(victim)];
                let held = (held.action == sim::Action::Grabbed).then_some(held);
                // A blow that keeps hold of its victim shows its damage, as it launches nobody.
                let power = if held.is_some() { (damage / 12.0).min(1.0) } else { power(knockback) };
                let angle = -angle;
                let freeze = f32::from(hitlag) / TICKS_PER_SECOND as f32;
                let by = slot(attacker, victim);
                self.effects.impact(Impact { at, angle, power, slot: by, effect, freeze });
                self.camera.shake(angle, 900.0 + power * 5200.0);
                let hurt = &mut self.actors[usize::from(victim)];
                hurt.hit(10.0 + power * 26.0);
                hurt.ring(power);
                if sim::knockback::causes_tumble(knockback) {
                    let bulk = self.bulk_of(content, victim);
                    self.actors[usize::from(victim)].launched_by(by, bulk, &mut self.effects);
                }
                // Thrown to the floor: the ink splashes along it.
                if let Some(v) = held.filter(|v| v.grip == Grip::Crushed) {
                    let floor = paint(v.pos);
                    self.effects.slam(floor, -90.0, 0.5 + power, victim);
                    self.effects.dust(floor, 1.0 + 1.6 * power, 0.0);
                    self.actors[usize::from(victim)].squash(0.12 + 0.2 * power);
                    self.camera.shake(90.0, 1400.0 + power * 3600.0);
                }
                if signed {
                    self.effects.stamp(at, by);
                }
                if lethal {
                    self.negative = freeze + 0.05;
                    self.camera.push_in(at, 0.16, freeze + 0.1);
                } else if power > 0.3 {
                    self.camera.push_in(at, power * 0.055, freeze);
                }
            }
            Event::Shielded { attacker, victim, at, damage } => {
                let power = (damage / 24.0).min(1.0);
                self.effects.blocked(paint(at), power, victim);
                let side = self.now.fighters[usize::from(slot(attacker, victim))].facing;
                self.camera.shake(90.0 - 90.0 * side, 500.0 + power * 1600.0);
            }
            Event::Parried { victim, at, .. } => {
                self.effects.parry(paint(at), victim);
                self.camera.shake(90.0, 1500.0);
                self.camera.push_in(paint(at), 0.05, 0.18);
            }
            Event::Armored { victim, at } => self.effects.armor(paint(at), victim),
            Event::Countered { fighter, at } => {
                self.effects.counter(paint(at), fighter);
                self.camera.push_in(paint(at), 0.07, 0.2);
            }
            Event::Reflected { fighter, at } => self.effects.parry(paint(at), fighter),
            Event::Clanked { at, damage } => {
                let power = (damage / 20.0).min(1.0);
                self.effects.clank(paint(at), power);
                self.camera.shake(0.0, 900.0 + power * 1200.0);
            }
            Event::ShieldBroken { fighter, at } => {
                self.effects.shield_break(paint(at), fighter);
                self.camera.shake(90.0, 5200.0);
            }
            Event::Jumped { fighter, at, in_air } => {
                if in_air {
                    self.effects.puddle(paint(at), fighter);
                } else {
                    self.effects.dust(paint(at), 0.9 * self.bulk_of(content, fighter), 0.0);
                }
                self.actors[usize::from(fighter)].squash(-0.05);
            }
            Event::WallJumped { fighter, at } => {
                let lean = self.now.fighters[usize::from(fighter)].facing;
                self.effects.dust(paint(at), 0.9, lean);
            }
            Event::Footstooled { fighter, victim, at } => {
                self.effects.puddle(paint(at), fighter);
                self.actors[usize::from(victim)].squash(0.14);
            }
            Event::Landed { fighter, at, hard } => {
                let bulk = self.bulk_of(content, fighter);
                self.effects.dust(paint(at), if hard { 1.1 } else { 0.6 } * bulk, 0.0);
                self.actors[usize::from(fighter)].squash(if hard { 0.11 } else { 0.05 });
                if hard && bulk > 1.4 {
                    self.camera.shake(90.0, 1500.0);
                }
            }
            Event::Dashed { fighter, at } => {
                let lean = -self.now.fighters[usize::from(fighter)].facing;
                self.effects.dust(paint(at), 0.9 * self.bulk_of(content, fighter), lean);
            }
            Event::Skidded { fighter, at } => {
                let lean = self.now.fighters[usize::from(fighter)].facing;
                self.effects.dust(paint(at), 1.1 * self.bulk_of(content, fighter), lean);
            }
            Event::Dodged { fighter, at } => self.effects.dust(paint(at), 0.5 * self.bulk_of(content, fighter), 0.0),
            Event::Teched { fighter, at } => {
                self.effects.glint(paint(at), fighter);
                self.effects.dust(paint(at), 1.0, 0.0);
            }
            Event::Bounced { fighter, at, speed } => {
                let strength = (speed / 3.0).clamp(0.4, 1.0);
                let bulk = self.bulk_of(content, fighter);
                let i = usize::from(fighter);
                let (before, now) = (self.before.fighters[i].launch, self.now.fighters[i].launch);
                // The launch goes the other way after a wall or a ceiling. The angle points out of the surface.
                let wall = before.x * now.x < 0.0;
                let away = if wall {
                    90.0 - 90.0 * now.x.signum()
                } else if before.y > 0.0 && now.y < 0.0 {
                    90.0
                } else {
                    -90.0
                };
                self.actors[i].squash(if wall { -0.14 } else { 0.24 } * strength);
                self.actors[i].ring(strength);
                if self.now.fighters[i].action == sim::Action::Hitstun {
                    self.actors[i].hit(12.0 * strength);
                    self.effects.slam(paint(at), away, strength * bulk.min(1.4), fighter);
                }
                if away == -90.0 {
                    self.effects.dust(paint(at), 1.6 * strength * bulk, 0.0);
                }
                self.camera.shake(away, 2600.0 * strength);
            }
            Event::LedgeGrabbed { fighter, at } => self.effects.glint(paint(at), fighter),
            Event::Grabbed { attacker, at, .. } => self.effects.glint(paint(at), attacker),
            Event::GrabBroken { fighter, at } => self.effects.blocked(paint(at), 0.3, fighter),
            Event::Fired { fighter, at, .. } => {
                let angle = 90.0 - 90.0 * self.now.fighters[usize::from(fighter)].facing;
                self.effects.spray(
                    paint(at),
                    angle,
                    Spray { count: 6, speed: 1100.0, spread: 40.0, radius: 7.0, tint: None, slot: fighter },
                );
            }
            Event::ProjectileEnded { owner, look, at } => {
                let by = slot(owner, 0);
                // An echo fades by itself, the others burst.
                if ProjectileLook::from_id(look) != Some(ProjectileLook::Echo) {
                    self.effects.spray(
                        paint(at),
                        -90.0,
                        Spray { count: 12, speed: 900.0, spread: 120.0, radius: 10.0, tint: None, slot: by },
                    );
                }
            }
            Event::Knockout { fighter, at, kind, .. } => self.knock_out(fighter, paint(at), kind),
            Event::Respawned { fighter, at } => {
                self.effects.ring(paint(at), (40.0, 260.0), 12.0, 0.5, Tint::pigment(fighter));
            }
            // Announced by the plates and the titles, drawn from the clip, or only heard.
            Event::MoveStarted { .. }
            | Event::ChargeStarted { .. }
            | Event::Cue { .. }
            | Event::Countdown(_)
            | Event::SuddenDeath
            | Event::MatchEnded { .. } => {}
        }
    }

    fn knock_out(&mut self, fighter: u8, at: P2, kind: Knockout) {
        if matches!(kind, Knockout::Star | Knockout::Screen) {
            self.falls[usize::from(fighter)] = Some(Fall::new(kind, at[0]));
            return;
        }
        // The blast line can be off screen: the burst starts from the edge of what the camera shows.
        let half = self.seen.half_extent();
        let edge = |axis: usize| {
            let c = self.seen.center[axis];
            at[axis].clamp(c - half[axis], c + half[axis])
        };
        let from = [edge(0), edge(1)];
        let straight = match kind {
            Knockout::Bottom => -90.0,
            Knockout::Top => 90.0,
            _ if at[0] > 0.0 => 180.0,
            _ => 0.0,
        };
        // Sized on the visible height, so it looks as big from afar.
        let size = (half[1] / 1440.0).clamp(0.6, 1.8);
        self.effects.blast(from, straight, size, fighter);
        self.camera.shake(straight, 9000.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_goes_from_jab_to_finisher() {
        assert_eq!(power(10.0), 0.0);
        assert_eq!(power(115.0), 0.5);
        assert_eq!(power(400.0), 1.0);
    }

    #[test]
    fn what_no_fighter_did_takes_the_other_colour() {
        assert_eq!(slot(sim::NONE, 2), 2);
        assert_eq!(slot(1, 2), 1);
    }
}
