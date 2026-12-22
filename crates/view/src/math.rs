//! Small numeric helpers shared by the whole view. Paint space: Y down, degrees clockwise.

use rig::PAINT_PER_UNIT;
use sim::Vec2;

pub type P2 = [f32; 2];

/// Simulation space to paint space.
pub fn paint(p: Vec2) -> P2 {
    [p.x * PAINT_PER_UNIT, -p.y * PAINT_PER_UNIT]
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mix(a: P2, b: P2, t: f32) -> P2 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}

pub fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn length(a: P2) -> f32 {
    a[0].hypot(a[1])
}

/// Unit vector of an angle in degrees, times `r`.
pub fn polar(degrees: f32, r: f32) -> P2 {
    let (s, c) = degrees.to_radians().sin_cos();
    [c * r, s * r]
}

pub fn angle_of(v: P2) -> f32 {
    v[1].atan2(v[0]).to_degrees()
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn ease_out(u: f32) -> f32 {
    1.0 - (1.0 - u).powi(3)
}

pub fn ease_in(u: f32) -> f32 {
    u * u * u
}

/// Fast start, long settle: how a spike of ink leaves the point of impact.
pub fn ease_snap(u: f32) -> f32 {
    1.0 - (1.0 - u).powi(5)
}

/// Overshoots a little before settling.
pub fn ease_back(u: f32) -> f32 {
    let v = u - 1.0;
    1.0 + 2.4 * v * v * v + 1.4 * v * v
}

/// Critically damped spring, solved exactly, so the result does not depend on the frame rate.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub at: f32,
    pub speed: f32,
}

impl Spring {
    pub fn resting(at: f32) -> Spring {
        Spring { at, speed: 0.0 }
    }

    /// `rate` in 1/s: the spring covers about 90% of the way in 4 / rate seconds.
    pub fn follow(&mut self, target: f32, rate: f32, dt: f32) {
        let gap = self.at - target;
        let push = self.speed + rate * gap;
        let fade = (-rate * dt).exp();
        self.at = target + (gap + push * dt) * fade;
        self.speed = (self.speed - rate * push * dt) * fade;
    }
}

/// Underdamped oscillator around zero, solved exactly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wobble {
    pub at: f32,
    pub speed: f32,
}

impl Wobble {
    /// `omega` in rad/s, `decay` in 1/s.
    pub fn step(&mut self, omega: f32, decay: f32, dt: f32) {
        let (s, c) = (omega * dt).sin_cos();
        let fade = (-decay * dt).exp();
        let slope = (self.speed + decay * self.at) / omega;
        let at = fade * (self.at * c + slope * s);
        self.speed = fade * (slope * omega * c - self.at * omega * s) - decay * at;
        self.at = at;
    }
}

/// Random numbers for looks only. The simulation has its own generator, which the view never touches.
#[derive(Clone, Copy, Debug)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Dice {
        Dice(seed | 1)
    }

    /// 0 to 1, 1 excluded.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        lerp(a, b, self.unit())
    }

    /// Triangular spread around zero, -1 to 1.
    pub fn spread(&mut self) -> f32 {
        self.unit() + self.unit() - 1.0
    }

    pub fn pick(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_gives_the_same_path_at_any_frame_rate() {
        let (mut coarse, mut fine) = (Spring { at: 10.0, speed: -40.0 }, Spring { at: 10.0, speed: -40.0 });
        coarse.follow(3.0, 6.0, 0.1);
        for _ in 0..100 {
            fine.follow(3.0, 6.0, 0.001);
        }
        assert!((coarse.at - fine.at).abs() < 1e-3, "{} {}", coarse.at, fine.at);
        assert!((coarse.speed - fine.speed).abs() < 1e-2);
    }

    #[test]
    fn spring_from_rest_never_overshoots() {
        let mut s = Spring::resting(0.0);
        for _ in 0..600 {
            let before = s.at;
            s.follow(1.0, 8.0, 1.0 / 144.0);
            assert!(s.at >= before - 1e-6 && s.at <= 1.0 + 1e-5);
        }
        assert!((s.at - 1.0).abs() < 1e-3);
    }

    #[test]
    fn wobble_gives_the_same_path_at_any_frame_rate() {
        let (mut coarse, mut fine) = (Wobble { at: 0.0, speed: 900.0 }, Wobble { at: 0.0, speed: 900.0 });
        coarse.step(70.0, 17.0, 0.05);
        for _ in 0..500 {
            fine.step(70.0, 17.0, 0.0001);
        }
        assert!((coarse.at - fine.at).abs() < 1e-2, "{} {}", coarse.at, fine.at);
    }

    #[test]
    fn dice_stay_in_range() {
        let mut d = Dice::new(7);
        for _ in 0..10_000 {
            let u = d.unit();
            assert!((0.0..1.0).contains(&u));
            assert!(d.pick(4) < 4);
        }
    }
}
