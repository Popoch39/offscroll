use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use crate::Error;

/// A picture in memory, 4 bytes per pixel, sRGB.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

impl Image {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.size[0] as usize + x as usize) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    pub fn read_png(path: &Path) -> Result<Image, Error> {
        let fail = |e: String| Error::Image(format!("{}: {e}", path.display()));
        let file = File::open(path).map_err(|e| fail(e.to_string()))?;
        let mut decoder = png::Decoder::new(BufReader::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(|e| fail(e.to_string()))?;
        let bytes = reader.output_buffer_size().ok_or_else(|| fail("too large".into()))?;
        let mut data = vec![0; bytes];
        let info = reader.next_frame(&mut data).map_err(|e| fail(e.to_string()))?;
        data.truncate(info.buffer_size());
        let rgba = match info.color_type {
            png::ColorType::Rgba => data,
            png::ColorType::Rgb => data.as_chunks().0.iter().flat_map(|&[r, g, b]| [r, g, b, 255]).collect(),
            other => return Err(fail(format!("expected an RGB image, found {other:?}"))),
        };
        Ok(Image { size: [info.width, info.height], rgba })
    }

    pub fn write_png(&self, path: &Path) -> Result<(), Error> {
        let fail = |e: String| Error::Image(format!("{}: {e}", path.display()));
        let file = File::create(path).map_err(|e| fail(e.to_string()))?;
        let mut encoder = png::Encoder::new(BufWriter::new(file), self.size[0], self.size[1]);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| fail(e.to_string()))?;
        writer.write_image_data(&self.rgba).map_err(|e| fail(e.to_string()))?;
        writer.finish().map_err(|e| fail(e.to_string()))
    }
}
