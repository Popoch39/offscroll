//! Pure damage and knockback formulas. See the matching sections of `docs/mechanics.md`.

use crate::consts::*;
use crate::math::{Vec2, angle_of, lerp, polar, sign, vec2};

/// `1.05` for a move absent from the queue, otherwise 1 minus the reduction of every slot it fills.
/// `slots` holds `(newest first)` whether each slot matches the move, and whether it hit a shield.
pub fn stale_multiplier(slots: impl Iterator<Item = (bool, bool)>) -> f32 {
    let mut sum = 0.0;
    for ((matches, on_shield), reduction) in slots.zip(STALE_REDUCTION) {
        if matches {
            sum += if on_shield { reduction * STALE_ON_SHIELD } else { reduction };
        }
    }
    if sum == 0.0 { FRESH_BONUS } else { 1.0 - sum }
}

pub fn rage(attacker_percent: f32) -> f32 {
    1.0 + 0.1 * (attacker_percent.clamp(35.0, 150.0) - 35.0) / 115.0
}

#[derive(Clone, Copy, Debug)]
pub struct KnockbackInput {
    /// Target percent once this hit's damage is added, without the 1v1 multiplier for this hit.
    pub percent: f32,
    /// Hitbox damage, smash charge included.
    pub base_damage: f32,
    pub stale: f32,
    pub weight: f32,
    pub growth: f32,
    pub base: f32,
    /// Fixed knockback value. Replaces the percent formula when above zero.
    pub set: f32,
    /// Rage, crouch and launch rate, already multiplied together.
    pub modifiers: f32,
}

pub fn knockback(k: KnockbackInput) -> f32 {
    let scale = k.growth / 100.0;
    let weight = 200.0 / (k.weight + 100.0) * 1.4;
    let kb = if k.set > 0.0 {
        ((1.0 + k.set / 2.0) * weight + 18.0) * scale + k.base
    } else {
        let d = k.base_damage * (1.0 - (1.0 - k.stale) * 0.3);
        ((((k.percent / 10.0 + k.percent * d / 20.0) * weight) + 18.0) * scale + k.base) * k.modifiers
    };
    kb.clamp(0.0, KNOCKBACK_CAP)
}

/// Tumble starts at KB 80.
pub fn causes_tumble(kb: f32) -> bool {
    (kb * 0.4).floor() >= TUMBLE_HITSTUN
}

/// Launch physics runs faster than real time during tumble hitstun. This tracks how far along it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitstunClock {
    pub total: f32,
    pub left: f32,
}

impl HitstunClock {
    pub fn tumble(kb: f32, bonus: f32) -> HitstunClock {
        let total = (kb * 0.4).floor() + bonus;
        HitstunClock { total, left: total }
    }

    /// One physics step per frame.
    pub fn steady() -> HitstunClock {
        HitstunClock { total: 0.0, left: 0.0 }
    }

    /// Physics steps to run on this real frame, then moves on by that much. Never below 1.
    pub fn advance(&mut self) -> f32 {
        let f = self.total;
        let max = lerp(1.0, 6.0, ((f - 30.0) / 50.0).clamp(0.0, 1.0));
        let progress = if f > 0.0 { ((0.3 * f - self.left) / (0.3 * f - f)).clamp(0.0, 1.0) } else { 0.0 };
        let steps = (max * progress).max(1.0);
        self.left -= steps;
        steps
    }
}

/// Frames before the victim can act. The victim acts on the next one.
pub fn hitstun(kb: f32, bonus: f32, is_set: bool) -> u16 {
    if !causes_tumble(kb) || is_set {
        return (((kb * 0.4).max(5.0).floor() + bonus - 1.0).max(4.0)) as u16;
    }
    let mut clock = HitstunClock::tumble(kb, bonus);
    let mut frames = 0;
    // The published formula always runs one accelerated pass, then stops once the speed is back to 1.
    loop {
        let steps = clock.advance();
        frames += 1;
        if steps <= 1.0 {
            break;
        }
    }
    (frames + clock.left.ceil().max(0.0) as i32 - 1).max(4) as u16
}

/// `players` counts fighters in the match. `multiplier` is the hitbox's own.
pub fn hitlag(damage: f32, multiplier: f32, electric: bool, on_shield: bool, crouching: bool, players: usize) -> u16 {
    if multiplier <= 0.0 || damage <= 0.0 {
        return 0;
    }
    let h = if on_shield { multiplier.max(1.0) } else { multiplier };
    let e = if electric { HITLAG_ELECTRIC } else { 1.0 };
    let s = if on_shield { HITLAG_SHIELD } else { 1.0 };
    let frames = ((damage * 0.65 + 6.0) * h * e * s).floor().min(f32::from(HITLAG_CAP));
    let crowd = match players {
        0..=2 => 1.0,
        3 => 0.925,
        _ => 0.862,
    };
    let p = if frames > 10.0 { 1.0 - (frames - 10.0) / 20.0 * (1.0 - crowd) } else { 1.0 };
    let c = if crouching { CROUCH_HITLAG } else { 1.0 };
    ((frames * p).floor() * c).floor() as u16
}

/// Resolves the special angle 361 and the horizontal override.
pub fn launch_angle(angle: u16, kb: f32, grounded: bool) -> f32 {
    match angle {
        361 if !grounded => 38.0,
        361 if kb < 60.0 => 0.0,
        361 if kb < 88.0 => ((kb - 60.0) / 28.0 * 38.0 + 1.0).min(38.0),
        361 => 38.0,
        0 if kb >= 120.0 => 32.0,
        180 if kb >= 120.0 => 148.0,
        a => f32::from(a),
    }
}

/// Initial launch velocity, for a target facing the given gravity.
pub fn launch_velocity(kb: f32, angle: f32, grounded: bool, gravity: f32, weight_independent: bool) -> Vec2 {
    let mut speed = kb * LAUNCH_SPEED;
    let lifts = angle > 0.0 && angle < 180.0;
    if grounded && !lifts {
        speed = speed.min(GROUNDED_LAUNCH_CAP);
        if angle == 0.0 || angle == 180.0 {
            speed *= FLAT_LAUNCH;
        }
    }
    let mut v = polar(angle, speed);
    if causes_tumble(kb) && !weight_independent && !is_vertical(angle) && !(grounded && !lifts) {
        v.y += 5.0 * (gravity - 0.075);
    }
    v
}

/// Launches between 70 and 110 degrees use a common gravity so vertical KOs depend on weight.
pub fn is_vertical(angle: f32) -> bool {
    (70.0..=110.0).contains(&angle)
}

pub fn is_meteor(angle: f32) -> bool {
    (METEOR_ANGLES.0..=METEOR_ANGLES.1).contains(&angle)
}

/// Rotates and scales a launch with the stick held on the last frame of hitlag (DI, then LSI).
pub fn influence(v: Vec2, stick: Vec2) -> Vec2 {
    if v.x < 0.0 || (v.x == 0.0 && stick.x < 0.0) {
        // Same arithmetic on both sides, so mirrored fights stay identical to the last bit.
        return influence(v.faced(-1.0), stick.faced(-1.0)).faced(-1.0);
    }
    let speed = v.length();
    if speed < 1e-4 {
        return v;
    }
    let turn = v.cross(stick) / speed;
    let before = angle_of(v);
    let flat = DI_RADIANS.to_degrees();
    let nearly_flat = before <= flat || before >= 360.0 - flat || (before - 180.0).abs() <= flat;
    let mut angle = if nearly_flat { before } else { before + flat * turn.clamp(-1.0, 1.0) };
    if angle < 0.0 {
        angle += 360.0;
    }
    let locked = (65.0..=115.0).contains(&angle) || (245.0..=295.0).contains(&angle);
    let scale = if locked {
        1.0
    } else if stick.y > 0.0 {
        1.0 + LSI_UP * stick.y
    } else {
        1.0 + LSI_DOWN * stick.y
    };
    polar(angle, speed * scale)
}

/// Speed lost per physics step, along the launch direction.
pub fn launch_decay(v: Vec2) -> Vec2 {
    let n = v.normalized();
    vec2(n.x.abs(), n.y.abs()) * LAUNCH_DECAY
}

pub fn decay(v: Vec2, d: Vec2, dt: f32) -> Vec2 {
    let shrink = |x: f32, d: f32| sign(x) * (x.abs() - d * dt).max(0.0);
    vec2(shrink(v.x, d.x), shrink(v.y, d.y))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShieldClass {
    Normal,
    Smash,
    Aerial,
    Projectile,
}

fn shield_factor(class: ShieldClass, multiplier: f32) -> f32 {
    multiplier
        * match class {
            ShieldClass::Normal => 1.0,
            ShieldClass::Smash => 0.725,
            ShieldClass::Aerial => 0.33,
            ShieldClass::Projectile if multiplier == 1.0 => PROJECTILE_SHIELDSTUN,
            ShieldClass::Projectile => 1.0,
        }
}

pub fn shieldstun(damage: f32, class: ShieldClass, multiplier: f32) -> u16 {
    ((0.8 * damage * shield_factor(class, multiplier) + 2.0).floor() as u16).min(SHIELDSTUN_CAP)
}

/// Speeds given to the defender and the attacker by a blocked hit.
pub fn shield_pushback(damage: f32, class: ShieldClass, multiplier: f32, parried: bool) -> (f32, f32) {
    let defender = ((0.8 * damage * shield_factor(class, multiplier) + 3.0) * 0.09).min(1.3);
    (if parried { defender * PARRY_PUSHBACK } else { defender }, damage * 0.04 + 0.025)
}

/// Frames both fighters spend recoiling when two attacks clank.
pub fn rebound(damage: f32) -> u16 {
    ((damage.floor() + 4.0) * 15.0 / 8.0).floor().min(CLANK_REBOUND_CAP) as u16
}

/// Intangible frames on the ledge, snap included.
pub fn ledge_intangibility(airtime: u16, percent: f32) -> u16 {
    let hang = 60.0 * f32::from(airtime.min(300)) / 300.0 + 44.0 - 44.0 * percent.min(120.0) / 120.0;
    LEDGE_SNAP + hang.max(4.0) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The vectors listed in `docs/mechanics.md`.
    #[test]
    fn matches_the_reference_test_vectors() {
        #[rustfmt::skip]
        let rows = [
            // percent, base, stale, weight, growth, bkb, attacker, KB, speed, hitstun, hitlag
            (0.0, 10.0, 1.05, 98.0, 100.0, 30.0, 0.0, 57.020, 1.7106, 21, 12),
            (50.0, 10.0, 1.05, 98.0, 100.0, 30.0, 0.0, 99.975, 2.9992, 34, 12),
            (100.0, 14.0, 1.05, 98.0, 95.0, 40.0, 0.0, 181.992, 5.4597, 46, 15),
            (100.0, 14.0, 1.05, 77.0, 95.0, 40.0, 0.0, 196.809, 5.9043, 48, 15),
            (100.0, 14.0, 1.05, 135.0, 95.0, 40.0, 0.0, 162.328, 4.8698, 43, 15),
            (100.0, 14.0, 1.05, 98.0, 95.0, 40.0, 150.0, 200.191, 6.0057, 49, 15),
            (100.0, 14.0, 0.4695, 98.0, 95.0, 40.0, 0.0, 155.689, 4.6707, 43, 10),
        ];
        for (before, base, stale, weight, growth, bkb, attacker, kb, speed, stun, lag) in rows {
            let got = knockback(KnockbackInput {
                percent: before + base * stale,
                base_damage: base,
                stale,
                weight,
                growth,
                base: bkb,
                set: 0.0,
                modifiers: rage(attacker),
            });
            assert!((got - kb).abs() < 0.002, "KB {got} should be {kb}");
            assert!((got * LAUNCH_SPEED - speed).abs() < 1e-3);
            assert_eq!(hitstun(got, 0.0, false), stun, "hitstun at KB {kb}");
            assert_eq!(hitlag(base * stale, 1.0, false, false, false, 2), lag);
        }
    }

    #[test]
    fn hitstun_matches_the_reference_table() {
        for (kb, stun) in [
            (80.0, 31),
            (90.0, 33),
            (100.0, 35),
            (120.0, 38),
            (145.0, 41),
            (160.0, 43),
            (180.0, 46),
            (200.0, 49),
            (250.0, 61),
            (300.0, 74),
        ] {
            assert_eq!(hitstun(kb, 0.0, false), stun, "KB {kb}");
        }
    }

    #[test]
    fn shieldstun_matches_the_reference_table() {
        for (damage, class, stun) in [
            (4.0, ShieldClass::Normal, 5),
            (10.0, ShieldClass::Normal, 10),
            (17.7, ShieldClass::Smash, 12),
            (10.0, ShieldClass::Aerial, 4),
            (10.0, ShieldClass::Projectile, 4),
        ] {
            assert_eq!(shieldstun(damage, class, 1.0), stun, "{damage} {class:?}");
        }
    }

    #[test]
    fn rebound_matches_the_reference_values() {
        for (damage, frames) in [(5.0, 16), (10.0, 26), (15.0, 35), (27.0, 58)] {
            assert_eq!(rebound(damage), frames);
        }
    }

    #[test]
    fn ledge_intangibility_matches_the_reference_table() {
        for (airtime, percent, total) in
            [(0, 0.0, 63), (300, 0.0, 123), (0, 120.0, 23), (300, 120.0, 79), (150, 60.0, 71)]
        {
            assert_eq!(ledge_intangibility(airtime, percent), total);
        }
    }

    #[test]
    fn stale_queue_runs_from_fresh_to_fully_stale() {
        assert_eq!(stale_multiplier([(false, false); 9].into_iter()), 1.05);
        assert!((stale_multiplier([(true, false); 9].into_iter()) - 0.4695).abs() < 1e-4);
        let shielded = stale_multiplier([(true, true)].into_iter());
        assert!((shielded - (1.0 - 0.09 * 0.85)).abs() < 1e-6);
    }

    #[test]
    fn di_turns_a_launch_by_at_most_ten_degrees() {
        let v = polar(45.0, 4.0);
        let turned = angle_of(influence(v, polar(135.0, 1.0)));
        assert!((turned - 45.0 - 9.74).abs() < 0.01, "{turned}");
        assert!((angle_of(influence(v, polar(45.0, 1.0))) - 45.0).abs() < 1e-3);
        assert!((influence(v, Vec2::ZERO).length() - v.length()).abs() < 1e-5);
    }

    #[test]
    fn sakurai_angle_depends_on_knockback_and_height() {
        assert_eq!(launch_angle(361, 50.0, true), 0.0);
        assert_eq!(launch_angle(361, 50.0, false), 38.0);
        assert_eq!(launch_angle(361, 100.0, true), 38.0);
        assert!((launch_angle(361, 74.0, true) - 20.0).abs() < 1e-4);
    }
}
