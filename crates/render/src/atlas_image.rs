use std::path::Path;

use draw::Atlas;

use crate::{Error, Image};

/// The pages of an atlas, decoded and ready to upload.
#[derive(Clone, Debug)]
pub struct AtlasImage {
    size: [u32; 2],
    padding: u32,
    pages: Vec<Vec<u8>>,
}

impl AtlasImage {
    /// Reads the pages an atlas file lists, from the directory it sits in.
    pub fn load(atlas: &Atlas, directory: &Path) -> Result<AtlasImage, Error> {
        let read = |name: &String| Image::read_png(&directory.join(name));
        let pages = std::thread::scope(|scope| {
            let jobs: Vec<_> = atlas.pages().iter().map(|name| scope.spawn(move || read(name))).collect();
            jobs.into_iter()
                .map(|job| job.join().unwrap_or_else(|_| Err(Error::Image("a page could not be decoded".into()))))
                .collect::<Result<Vec<Image>, Error>>()
        })?;
        AtlasImage::from_pages(atlas, pages)
    }

    pub fn from_pages(atlas: &Atlas, pages: Vec<Image>) -> Result<AtlasImage, Error> {
        if pages.is_empty() {
            return Err(Error::Image("the atlas has no page".into()));
        }
        let size = atlas.size();
        let wrong = pages.iter().position(|p| p.size != size || p.rgba.len() != texels(size) * 4);
        if let Some(i) = wrong {
            return Err(Error::Image(format!("atlas page {i} is {:?}, the atlas says {size:?}", pages[i].size)));
        }
        Ok(AtlasImage { size, padding: atlas.padding(), pages: pages.into_iter().map(|p| p.rgba).collect() })
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn pages(&self) -> &[Vec<u8>] {
        &self.pages
    }

    /// How many mip levels keep neighbours apart. Parts are 2 * padding texels from each other, a quad may reach one
    /// pixel out of its part, and filtering reads up to one and a half texels further.
    pub fn mip_levels(&self) -> u32 {
        let widest = (self.padding as f32 * 2.0 / 2.5).max(1.0);
        let possible = self.size[0].min(self.size[1]).max(1).ilog2();
        1 + (widest.log2() as u32).min(possible)
    }
}

fn texels(size: [u32; 2]) -> usize {
    size[0] as usize * size[1] as usize
}
