//! Pigments of the ink set. A fighter's palette picks one, so recolouring costs nothing.

/// How strongly a pigment absorbs red, green and blue: the shader computes `paper * transmittance ^ pigment`.
pub type Pigment = [f32; 3];

pub const CINNABAR: Pigment = [0.052, 0.688, 1.0];
pub const MALACHITE: Pigment = [0.92, 0.208, 0.264];
pub const INDIGO: Pigment = [1.0, 0.54, 0.168];
pub const OCHRE: Pigment = [0.088, 0.328, 1.0];
pub const PLUM: Pigment = [0.38, 0.92, 0.42];
pub const MOSS: Pigment = [0.6, 0.288, 0.92];
pub const RUST: Pigment = [0.22, 0.6, 0.96];
pub const SLATE: Pigment = [0.68, 0.5, 0.38];

pub const ALL: [(&str, Pigment); 8] = [
    ("cinnabar", CINNABAR),
    ("malachite", MALACHITE),
    ("indigo", INDIGO),
    ("ochre", OCHRE),
    ("plum", PLUM),
    ("moss", MOSS),
    ("rust", RUST),
    ("slate", SLATE),
];

/// Finds a pigment by the name used in data files.
pub fn named(name: &str) -> Option<Pigment> {
    ALL.iter().find(|(n, _)| *n == name).map(|&(_, p)| p)
}
