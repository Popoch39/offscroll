/// A 2D affine map: `x' = a x + c y + e`, `y' = b x + d y + f`, stored as `[a, b, c, d, e, f]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(pub [f32; 6]);

impl Transform {
    pub const IDENTITY: Transform = Transform([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// Scales, then rotates (degrees, clockwise on screen), then moves to `at`.
    /// A negative horizontal scale mirrors a fighter to face left.
    pub fn new(at: [f32; 2], angle: f32, scale: [f32; 2]) -> Transform {
        let (s, c) = angle.to_radians().sin_cos();
        Transform([c * scale[0], s * scale[0], -s * scale[1], c * scale[1], at[0], at[1]])
    }

    /// The map that applies `inner` first, then `self`.
    pub fn then_inner(&self, inner: &Transform) -> Transform {
        let [a, b, c, d, _, _] = self.0;
        let i = &inner.0;
        let [e, f] = self.apply([i[4], i[5]]);
        Transform([
            a * i[0] + c * i[1],
            b * i[0] + d * i[1],
            a * i[2] + c * i[3],
            b * i[2] + d * i[3],
            e,
            f,
        ])
    }

    #[inline]
    pub fn apply(&self, p: [f32; 2]) -> [f32; 2] {
        let [a, b, c, d, e, f] = self.0;
        [a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f]
    }

    /// Length of the image of a unit vector along X and along Y.
    #[inline]
    pub fn axis_scales(&self) -> [f32; 2] {
        let [a, b, c, d, _, _] = self.0;
        [(a * a + b * b).sqrt(), (c * c + d * d).sqrt()]
    }
}

impl Default for Transform {
    fn default() -> Self {
        Transform::IDENTITY
    }
}
