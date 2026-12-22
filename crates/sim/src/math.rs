//! Vector and shape math. Only exact IEEE operations and software trigonometry, so every machine agrees.

use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A point or a vector in game units. Y is up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl Vec2 {
    pub const ZERO: Vec2 = vec2(0.0, 0.0);

    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }

    /// Z component of the cross product. Positive when `o` is counter-clockwise from `self`.
    pub fn cross(self, o: Vec2) -> f32 {
        self.x * o.y - self.y * o.x
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// Unit vector, or zero when the vector is too short to have a direction.
    pub fn normalized(self) -> Vec2 {
        let l = self.length();
        if l > 1e-6 { self * (1.0 / l) } else { Vec2::ZERO }
    }

    pub fn lerp(self, o: Vec2, t: f32) -> Vec2 {
        self + (o - self) * t
    }

    /// Mirrors X when `facing` is -1.
    pub fn faced(self, facing: f32) -> Vec2 {
        vec2(self.x * facing, self.y)
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        vec2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        vec2(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        vec2(self.x * k, self.y * k)
    }
}
impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        vec2(-self.x, -self.y)
    }
}
impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        *self = *self + o;
    }
}
impl SubAssign for Vec2 {
    fn sub_assign(&mut self, o: Vec2) {
        *self = *self - o;
    }
}
impl MulAssign<f32> for Vec2 {
    fn mul_assign(&mut self, k: f32) {
        *self = *self * k;
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// -1, 0 or 1. Unlike `f32::signum`, zero has no sign.
pub fn sign(x: f32) -> f32 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Moves `x` toward `target` by at most `step`.
pub fn approach(x: f32, target: f32, step: f32) -> f32 {
    if x < target { (x + step).min(target) } else { (x - step).max(target) }
}

pub fn sin(degrees: f32) -> f32 {
    exact_zero(libm::sinf(degrees * (core::f32::consts::PI / 180.0)))
}

pub fn cos(degrees: f32) -> f32 {
    exact_zero(libm::cosf(degrees * (core::f32::consts::PI / 180.0)))
}

/// Pi is rounded, so the cosine of 90 degrees comes out as -4e-8: enough to give a vertical launch a side.
fn exact_zero(x: f32) -> f32 {
    if x.abs() < 1e-6 { 0.0 } else { x }
}

/// Vector of the given length at an angle in degrees. 0 is +X, 90 is up.
pub fn polar(degrees: f32, length: f32) -> Vec2 {
    vec2(cos(degrees) * length, sin(degrees) * length)
}

/// Angle of a vector in degrees, 0 to 360.
pub fn angle_of(v: Vec2) -> f32 {
    let a = libm::atan2f(v.y, v.x) * (180.0 / core::f32::consts::PI);
    wrap_degrees(a)
}

/// Brings an angle at most one turn out back to 0 to 360, 360 excluded.
pub(crate) fn wrap_degrees(a: f32) -> f32 {
    let a = if a < 0.0 { a + 360.0 } else { a };
    // Adding a turn to a tiny negative angle rounds up to a full turn.
    if a >= 360.0 { a - 360.0 } else { a }
}

/// A segment with a radius: every hitbox, hurtbox and shield is one. A circle has `a == b`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Capsule {
    pub a: Vec2,
    pub b: Vec2,
    pub r: f32,
}

impl Capsule {
    pub const fn circle(center: Vec2, r: f32) -> Capsule {
        Capsule { a: center, b: center, r }
    }

    /// From the fighter's local space (facing right, origin at the feet) to the world.
    pub fn placed(self, at: Vec2, facing: f32) -> Capsule {
        Capsule { a: at + self.a.faced(facing), b: at + self.b.faced(facing), r: self.r }
    }

    pub fn center(self) -> Vec2 {
        self.a.lerp(self.b, 0.5)
    }

    pub fn overlaps(self, o: Capsule) -> bool {
        let r = self.r + o.r;
        segment_distance_squared(self.a, self.b, o.a, o.b) <= r * r
    }

    /// Where two overlapping capsules touch, used to place effects.
    pub fn contact(self, o: Capsule) -> Vec2 {
        let p = closest_on_segment(o.center(), self.a, self.b);
        let q = closest_on_segment(p, o.a, o.b);
        let gap = q - p;
        let l = gap.length();
        if l < 1e-4 {
            return p;
        }
        // Middle of the overlap along the line joining both axes.
        p + gap * (((self.r + l - o.r) * 0.5).clamp(0.0, l) / l)
    }
}

pub fn closest_on_segment(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let d = b - a;
    let l2 = d.length_squared();
    if l2 < 1e-9 {
        return a;
    }
    a + d * ((p - a).dot(d) / l2).clamp(0.0, 1.0)
}

fn segment_distance_squared(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    let (r, s) = (b - a, d - c);
    let denominator = r.cross(s);
    if denominator.abs() > 1e-9 {
        let (t, u) = ((c - a).cross(s) / denominator, (c - a).cross(r) / denominator);
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            return 0.0;
        }
    }
    let to = |p: Vec2, a: Vec2, b: Vec2| (p - closest_on_segment(p, a, b)).length_squared();
    to(a, c, d).min(to(b, c, d)).min(to(c, a, b)).min(to(d, a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_capsules_overlap_even_without_radius() {
        let a = Capsule { a: vec2(-1.0, 0.0), b: vec2(1.0, 0.0), r: 0.0 };
        let b = Capsule { a: vec2(0.0, -1.0), b: vec2(0.0, 1.0), r: 0.0 };
        assert!(a.overlaps(b));
    }

    #[test]
    fn capsules_touch_exactly_at_the_sum_of_radii() {
        let a = Capsule::circle(vec2(0.0, 0.0), 1.0);
        assert!(a.overlaps(Capsule::circle(vec2(3.0, 0.0), 2.0)));
        assert!(!a.overlaps(Capsule::circle(vec2(3.01, 0.0), 2.0)));
        assert_eq!(a.contact(Capsule::circle(vec2(3.0, 0.0), 2.0)), vec2(1.0, 0.0));
    }

    #[test]
    fn angles_run_counter_clockwise_from_the_right() {
        assert!((angle_of(polar(230.0, 3.0)) - 230.0).abs() < 1e-3);
        assert_eq!(angle_of(vec2(0.0, 1.0)), 90.0);
        // Rounding must not give a full turn.
        assert_eq!(angle_of(vec2(1.0, -1e-9)), 0.0);
    }
}
