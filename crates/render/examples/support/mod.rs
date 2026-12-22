//! Shared by the examples: device setup, and running the renderer's futures.

pub mod block_on;
pub mod scene;

use std::path::Path;

pub use block_on::block_on;
use draw::Atlas;
use render::{AtlasImage, Renderer};

pub fn open(assets: &Path, size: [u32; 2]) -> Result<(Atlas, Renderer), Box<dyn std::error::Error>> {
    let file = assets.join("atlas.ron");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let atlas = Atlas::parse(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let image = AtlasImage::load(&atlas, assets)?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let renderer = block_on(Renderer::new(&instance, None, size, &image))?;
    Ok((atlas, renderer))
}
