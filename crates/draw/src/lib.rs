//! Atlas metadata and CPU draw lists: sprites, ribbons, strokes, text.
//!
//! A [`DrawList`] is a list of quads in painter's order: what is drawn last is on top. Positions are in paint space
//! (Y down, see `docs/architecture.md`). Angles are in degrees, clockwise on screen. The renderer turns the list into
//! pixels and knows nothing else.

mod atlas;
mod list;
pub mod pigment;
mod transform;
mod vertex;

pub use atlas::{Atlas, Part, PartId};
pub use list::{Align, DrawList, StrokeRow, View};
pub use pigment::Pigment;
pub use transform::Transform;
pub use vertex::{Mode, Vertex};
