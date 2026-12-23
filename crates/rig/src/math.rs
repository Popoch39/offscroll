//! Angles in degrees, clockwise on screen, on points with Y down.
//!
//! Hitboxes are baked from these results when the game loads, so two machines playing online must get the same bits.
//! The standard library's trigonometry differs between platforms, libm's does not.

pub type Vec2 = [f32; 2];

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mix(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}

pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn hypot(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

pub fn distance(a: Vec2, b: Vec2) -> f32 {
    hypot(b[0] - a[0], b[1] - a[1])
}

/// Sine and cosine of an angle in degrees.
pub fn sin_cos(degrees: f32) -> (f32, f32) {
    let (s, c) = libm::sincos(f64::from(degrees).to_radians());
    (s as f32, c as f32)
}

/// Sine of an angle in radians, for sways and flutters.
pub fn wave(radians: f32) -> f32 {
    libm::sinf(radians)
}

/// Direction of a vector in degrees, -180 to 180.
pub fn direction(x: f32, y: f32) -> f32 {
    libm::atan2(f64::from(y), f64::from(x)).to_degrees() as f32
}

pub fn angle_between(a: Vec2, b: Vec2) -> f32 {
    direction(b[0] - a[0], b[1] - a[1])
}

pub fn polar(from: Vec2, degrees: f32, length: f32) -> Vec2 {
    let (s, c) = sin_cos(degrees);
    [from[0] + c * length, from[1] + s * length]
}

/// The same angle within half a turn of zero.
pub fn near_zero(degrees: f32) -> f32 {
    degrees - (degrees / 360.0).round() * 360.0
}

/// From 0 at `from` to 1 at `to`, flat at both ends.
pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The generator of the design, so that what it scatters lands in the same place here.
pub fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_add(0x6D2B_79F5);
    let mut t = (*seed ^ (*seed >> 15)).wrapping_mul(1 | *seed);
    t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
    (f64::from(t ^ (t >> 14)) / 4_294_967_296.0) as f32
}

/// Local frame of a body part: X along its angle, Y on its right-hand side.
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    origin: Vec2,
    sin: f32,
    cos: f32,
}

impl Frame {
    pub fn new(origin: Vec2, degrees: f32) -> Frame {
        Frame::scaled(origin, degrees, 1.0)
    }

    pub fn scaled(origin: Vec2, degrees: f32, scale: f32) -> Frame {
        let (s, c) = sin_cos(degrees);
        Frame { origin, sin: s * scale, cos: c * scale }
    }

    pub fn at(&self, x: f32, y: f32) -> Vec2 {
        [self.origin[0] + x * self.cos - y * self.sin, self.origin[1] + x * self.sin + y * self.cos]
    }
}

/// Turns a point about a pivot.
pub fn turned(pivot: Vec2, p: Vec2, degrees: f32) -> Vec2 {
    if degrees == 0.0 { p } else { Frame::new(pivot, degrees).at(p[0] - pivot[0], p[1] - pivot[1]) }
}

/// Where a straight piece of cloth ends: at `to`, or lying along `floor` at full length when `to` is below it. A piece
/// that starts below the floor, as on a ledge, hangs freely.
pub fn laid(from: Vec2, to: Vec2, floor: f32) -> Vec2 {
    let lowest = floor.max(from[1] + 4.0 * (from[1] - floor).max(0.0));
    let length = distance(from, to);
    if to[1] <= lowest || length == 0.0 {
        return to;
    }
    let [c, s] = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
    let drop = (lowest - from[1]) / length;
    // Lying down takes some depth, so it never snaps to the ground.
    let lying = ((s - drop) * 4.0).min(1.0);
    let side = c / (c * c + 0.006).sqrt();
    [from[0] + lerp(c, (1.0 - drop * drop).max(0.0).sqrt() * side, lying) * length, lowest]
}

/// Two-bone limb with a continuous bend (-1 to 1) and a little stretch past full reach, which reads as a smear.
/// Returns the middle joint and the end.
pub fn limb(from: Vec2, degrees: f32, reach: f32, l1: f32, l2: f32, bend: f32) -> (Vec2, Vec2) {
    let wanted = (l1 + l2) * reach;
    let end = polar(from, degrees, wanted);
    let d = wanted.min((l1 + l2) * 0.999);
    let cos = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d.max(1.0))).clamp(-1.0, 1.0);
    let sin = (1.0 - cos * cos).sqrt();
    let stretch = if wanted > d { wanted / d } else { 1.0 };
    (Frame::new(from, degrees).at(cos * l1 * stretch, sin * l1 * bend), end)
}

pub fn limb_to(from: Vec2, to: Vec2, l1: f32, l2: f32, bend: f32) -> (Vec2, Vec2) {
    limb(from, angle_between(from, to), distance(from, to) / (l1 + l2), l1, l2, bend)
}

/// Rounded two-bone limb as a line of 13 points.
pub fn bent(a: Vec2, joint: Vec2, b: Vec2, soft: f32) -> [Vec2; 13] {
    let (p, q) = (mix(joint, a, soft), mix(joint, b, soft));
    let mut out = [a; 13];
    out[1] = mix(a, p, 0.5);
    for (k, o) in out[2..11].iter_mut().enumerate() {
        let t = k as f32 / 8.0;
        *o = mix(mix(p, joint, t), mix(joint, q, t), t);
    }
    out[11] = mix(q, b, 0.5);
    out[12] = b;
    out
}

/// Smooth line through points, `per` steps for each span. Returns how many points it wrote.
pub fn through(out: &mut [Vec2], points: &[Vec2], per: usize) -> usize {
    let n = points.len();
    let mut count = 0;
    for s in 0..n - 1 {
        let (p0, p1, p2, p3) = (points[s.saturating_sub(1)], points[s], points[s + 1], points[(s + 2).min(n - 1)]);
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            out[count] = std::array::from_fn(|c| {
                0.5 * (2.0 * p1[c]
                    + (p2[c] - p0[c]) * t
                    + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * t2
                    + (3.0 * p1[c] - p0[c] - 3.0 * p2[c] + p3[c]) * t3)
            });
            count += 1;
        }
    }
    out[count] = points[n - 1];
    count + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigonometry_matches_the_standard_library() {
        for i in -7200..7200 {
            let a = i as f32 * 0.317;
            let (s, c) = sin_cos(a);
            let r = f64::from(a).to_radians();
            assert!((f64::from(s) - r.sin()).abs() < 1e-7 && (f64::from(c) - r.cos()).abs() < 1e-7, "at {a}");
            let (x, y) = (c * 37.0, s * 37.0);
            let expected = f64::from(y).atan2(f64::from(x)).to_degrees();
            assert!((f64::from(direction(x, y)) - expected).abs() < 2e-5, "at {a}");
        }
        assert_eq!(direction(0.0, 0.0), 0.0);
        assert_eq!(direction(-1.0, 0.0), 180.0);
        assert_eq!(direction(0.0, -2.0), -90.0);
    }

    #[test]
    fn a_limb_keeps_its_bone_lengths_and_stretches_past_full_reach() {
        for reach in [0.2_f32, 0.6, 0.95] {
            let (joint, end) = limb([10.0, -20.0], 33.0, reach, 124.0, 126.0, 1.0);
            assert!((distance([10.0, -20.0], joint) - 124.0).abs() < 0.01);
            assert!((distance(joint, end) - 126.0).abs() < 0.01);
        }
        let (_, end) = limb([0.0, 0.0], 0.0, 1.2, 124.0, 126.0, 1.0);
        assert!((end[0] - 300.0).abs() < 0.01);
    }
}
