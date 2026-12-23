//! What each event of the simulation looks like.

use crate::View;
use crate::effects::{Force, Impact, Slam, Spray};
use crate::math::*;
use content::{Content, ProjectileLook};
use sim::data::Grip;
use sim::events::Knockout;
use sim::math::sign;
use sim::{Action, Event, MAX_FIGHTERS, TICKS_PER_SECOND};

/// 0 for a jab, 1 for a finishing smash.
fn power(knockback: f32) -> f32 {
    ((knockback - 30.0) / 170.0).clamp(0.0, 1.0)
}

/// The least a hit of this damage shows, up to half strength: a smash that launches nobody yet is still a smash.
fn heft(damage: f32) -> f32 {
    ((damage - 5.0) / 28.0).clamp(0.0, 0.5)
}

/// What a launch adds past full strength. `calm` and `wild` are the speeds where it starts and stops growing.
fn force(speed: f32, (calm, wild): (f32, f32), percent: f32) -> Force {
    Force { surge: ((speed - calm) / (wild - calm)).clamp(0.0, 1.0), heat: (percent / 150.0).clamp(0.0, 1.0) }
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
                let power = if held.is_some() { (damage / 12.0).min(1.0) } else { power(knockback).max(heft(damage)) };
                let angle = -angle;
                let freeze = f32::from(hitlag) / TICKS_PER_SECOND as f32;
                let by = slot(attacker, victim);
                let struck = self.now.fighters[usize::from(victim)];
                // A throw that keeps its hold launches nobody.
                let force =
                    if held.is_some() { Force::default() } else { force(knockback, (200.0, 400.0), struck.percent) };
                self.effects.impact(Impact { at, angle, power, slot: by, effect, freeze, force });
                self.camera.shake(angle, 900.0 + power * 5200.0 + force.surge * 2400.0);
                // Spiked while standing: the floor takes the blow first.
                if struck.untechable && held.is_none() && sim::knockback::causes_tumble(knockback) {
                    let (at, strength) = (paint(struck.pos), 0.5 + 0.7 * power);
                    self.effects.slam(Slam { at, away: -90.0, lean: 0.0, strength, slot: victim, freeze, force });
                }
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
                    self.effects.slam(Slam {
                        at: floor,
                        away: -90.0,
                        lean: 0.0,
                        strength: 0.5 + power,
                        slot: victim,
                        freeze,
                        force: Force::default(),
                    });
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
                    self.effects.kick(paint(at), 0.8, 0.0);
                }
                self.actors[usize::from(fighter)].squash(-0.05);
            }
            Event::WallJumped { fighter, at } => {
                let lean = self.now.fighters[usize::from(fighter)].facing;
                self.effects.kick(paint(at), 0.8, lean);
            }
            Event::Footstooled { fighter, victim, at } => {
                self.effects.puddle(paint(at), fighter);
                self.actors[usize::from(victim)].squash(0.14);
            }
            Event::Landed { fighter, at, hard } => {
                let bulk = self.bulk_of(content, fighter);
                if hard {
                    self.effects.thud(paint(at), 1.1 * bulk);
                } else {
                    self.effects.kick(paint(at), 0.6, 0.0);
                }
                self.actors[usize::from(fighter)].squash(if hard { 0.11 } else { 0.05 });
                if hard && bulk > 1.4 {
                    self.camera.shake(90.0, 1500.0);
                }
            }
            Event::Dashed { fighter, at } => {
                let lean = -self.now.fighters[usize::from(fighter)].facing;
                self.effects.dash(paint(at), 0.8, lean);
            }
            Event::Skidded { fighter, at } => {
                let f = &self.now.fighters[usize::from(fighter)];
                // A wavedash slides either way, whichever side the fighter faces.
                let lean = if f.action == Action::Land { sign(f.vel.x) } else { f.facing };
                self.effects.kick(paint(at), 1.0, lean);
            }
            Event::Dodged { at, .. } => self.effects.kick(paint(at), 0.6, 0.0),
            Event::Teched { fighter, at } => {
                self.effects.glint(paint(at), fighter);
                self.effects.dust(paint(at), 1.0, 0.0);
            }
            Event::Bounced { fighter, at, speed } => {
                let strength = (speed / 4.5).clamp(0.35, 1.0);
                let bulk = self.bulk_of(content, fighter);
                let i = usize::from(fighter);
                let force = force(speed, (3.0, 6.5), self.now.fighters[i].percent);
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
                    let along = polar(away + 90.0, 1.0);
                    let slide = (before.x * along[0] - before.y * along[1]) / before.length().max(0.01);
                    self.effects.slam(Slam {
                        at: paint(at),
                        away,
                        lean: slide * 40.0,
                        strength: strength * bulk.min(1.4),
                        slot: fighter,
                        freeze: f32::from(self.now.fighters[i].hitlag) / TICKS_PER_SECOND as f32,
                        force,
                    });
                }
                if away == -90.0 {
                    self.effects.dust(paint(at), 0.7 * strength * bulk, 0.0);
                }
                self.camera.shake(away, 2600.0 * strength + 4200.0 * force.surge);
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
                self.effects.arrive(paint(at), fighter);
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
        // As it was before the blast line took it.
        let lost = &self.before.fighters[usize::from(fighter)];
        let force = force(lost.launch.length(), (2.0, 7.0), lost.percent);
        self.effects.blast(from, straight, size, fighter, force);
        self.camera.shake(straight, 8000.0 + 3000.0 * force.surge);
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
    fn force_starts_where_the_marks_stop_growing() {
        assert_eq!(force(3.0, (3.0, 7.0), 0.0).surge, 0.0);
        assert_eq!(force(5.0, (3.0, 7.0), 75.0).surge, 0.5);
        assert_eq!(force(5.0, (3.0, 7.0), 75.0).heat, 0.5);
        assert_eq!(force(20.0, (3.0, 7.0), 999.0).surge, 1.0);
    }

    #[test]
    fn what_no_fighter_did_takes_the_other_colour() {
        assert_eq!(slot(sim::NONE, 2), 2);
        assert_eq!(slot(1, 2), 1);
    }
}
