use bytemuck::{Pod, Zeroable};

/// How the shader paints a quad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mode {
    /// A part of the atlas.
    Atlas = 0,
    /// A live brush stroke that dries along its length.
    Stroke = 1,
    /// A flying drop or a stain. `extra[0]` (0..1) tapers its tail, which points to -X.
    Drop = 2,
    /// A wash spreading in wet paper. `extra`: spread (0..1), density, seed.
    Bloom = 3,
    /// Bands of bare paper drifting over the screen. Extra: seed.
    Mist = 4,
    /// The bare sheet behind everything.
    Paper = 5,
    /// Debug: a capsule with an outline and a light fill, in a plain colour.
    Outline = 6,
    /// A solid capsule in a plain colour, used for lines and fades.
    Solid = 7,
    /// A star of bare paper with a pigment rim that opens and closes. `extra[0]`: its age (0..1).
    Glint = 8,
}

/// One corner of a quad. Corners come in the order top left, top right, bottom left, bottom right.
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    /// Paint space, already transformed.
    pub pos: [f32; 2],
    /// Atlas: texture coordinates. Other modes: coordinates inside the shape.
    pub uv: [f32; 2],
    /// Atlas: alpha, to_pigment, far, dissolve. Stroke: alpha, to_pigment, dryness, tone.
    /// Drop: alpha, to_pigment, taper. Bloom: alpha, to_pigment, spread, density. Glint: alpha, unused, age.
    /// Outline and Solid: alpha, r, g, b.
    pub params: [f32; 4],
    /// Seed of the noise. Outline and Solid: half length of the capsule's axis, in radii.
    pub seed: f32,
    /// [`Mode`], pigment index, atlas page, unused.
    pub tag: [u8; 4],
}
