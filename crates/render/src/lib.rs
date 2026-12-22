//! Turns draw lists into pixels with wgpu.
//!
//! Colours are blended as sRGB-encoded values, not in linear light: the art was painted and tuned that way. So the
//! target must be a view in a plain `Unorm` format ([`Renderer::format`]), never an `UnormSrgb` one.

mod atlas_image;
mod image;
mod paper;
mod renderer;
mod screen;
mod timer;

pub use atlas_image::AtlasImage;
pub use image::Image;
pub use renderer::Renderer;
pub use screen::{Acquired, PresentMode, Screen};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// No usable graphics adapter or device.
    NoDevice(String),
    /// An image could not be read or written.
    Image(String),
    /// The device is gone, after a driver reset for example: build a new [`Renderer`].
    DeviceLost,
    /// The driver or wgpu refused a command.
    Gpu(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoDevice(why) => write!(f, "no usable graphics device: {why}"),
            Error::Image(why) => write!(f, "{why}"),
            Error::DeviceLost => write!(f, "the graphics device was lost"),
            Error::Gpu(why) => write!(f, "graphics error: {why}"),
        }
    }
}

impl std::error::Error for Error {}
