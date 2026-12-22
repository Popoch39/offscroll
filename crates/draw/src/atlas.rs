use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AtlasFile {
    size: (u32, u32),
    padding: u32,
    #[serde(default = "default_em")]
    em: f32,
    pages: Vec<String>,
    parts: BTreeMap<String, PartFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartFile {
    #[serde(default)]
    page: u32,
    #[serde(default)]
    at: (u32, u32),
    #[serde(default = "one")]
    scale: f32,
    #[serde(default)]
    bounds: (f32, f32, f32, f32),
    #[serde(default)]
    advance: f32,
}

fn default_em() -> f32 {
    100.0
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartId(u16);

/// One painted part. Its coordinates are its own units, around its own origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// x0, y0, x1, y1.
    pub bounds: [f32; 4],
    /// Pen movement after this glyph, 0 for parts that are not text.
    pub advance: f32,
    /// Texels per unit.
    pub scale: f32,
    pub page: u8,
    /// Empty units around the bounds that are safe to draw.
    pub(crate) margin: f32,
    uv_origin: [f32; 2],
    uv_scale: [f32; 2],
}

impl Part {
    /// Texture coordinates of a point of the part.
    #[inline]
    pub fn uv(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.uv_origin[0] + x * self.uv_scale[0],
            self.uv_origin[1] + y * self.uv_scale[1],
        ]
    }

    pub fn width(&self) -> f32 {
        self.bounds[2] - self.bounds[0]
    }

    pub fn height(&self) -> f32 {
        self.bounds[3] - self.bounds[1]
    }

    pub fn is_empty(&self) -> bool {
        self.width() <= 0.0 || self.height() <= 0.0
    }
}

/// Where every painted part sits in the atlas pages.
///
/// Parsed from the file written by `tools/bake`:
///
/// ```ron
/// (
///     size: (4096, 4096),       // texels of a page, the same for every page
///     padding: 16,              // empty texels kept around every part, so neighbours are 2 * padding apart
///     em: 100.0,                // text size, in part units, at which the "t.<char>" glyphs were painted
///     pages: ["atlas-0.png"],   // files next to this one, in page order
///     parts: {
///         "body.head": (page: 0, at: (16, 16), scale: 1.5, bounds: (-90.0, -110.0, 84.0, 60.0)),
///         "t.A": (page: 0, at: (310, 16), scale: 2.0, bounds: (-4.0, -80.0, 66.0, 6.0), advance: 61.0),
///         "t. ": (advance: 30.0),
///     },
/// )
/// ```
///
/// `at` is the texel of the top left corner of `bounds`, padding excluded. `bounds` is (x0, y0, x1, y1) in part units
/// around the part's own origin, and `scale` is texels per unit. A glyph's origin is the pen position on the baseline.
/// Texels: R = alpha * ink transmittance, G = alpha * pigment transmittance, B = alpha. Padding texels are all zero.
#[derive(Clone, Debug)]
pub struct Atlas {
    size: [u32; 2],
    padding: u32,
    em: f32,
    pages: Vec<String>,
    names: HashMap<String, PartId>,
    parts: Vec<Part>,
    ascii: [Option<PartId>; 128],
    glyphs: HashMap<char, PartId>,
}

impl Atlas {
    pub fn parse(text: &str) -> Result<Atlas, String> {
        let file: AtlasFile = ron::from_str(text).map_err(|e| e.to_string())?;
        let (w, h) = file.size;
        if w == 0 || h == 0 {
            return Err("size: a page needs at least one texel".into());
        }
        if !(file.em.is_finite() && file.em > 0.0) {
            return Err(format!("em: {} is not a positive number", file.em));
        }
        if file.parts.len() > usize::from(u16::MAX) || file.pages.len() > usize::from(u8::MAX) {
            return Err("parts, pages: too many".into());
        }
        let mut atlas = Atlas {
            size: [w, h],
            padding: file.padding,
            em: file.em,
            pages: file.pages,
            names: HashMap::with_capacity(file.parts.len()),
            parts: Vec::with_capacity(file.parts.len()),
            ascii: [None; 128],
            glyphs: HashMap::new(),
        };
        for (name, p) in file.parts {
            let part = atlas.place(&p).map_err(|e| format!("parts.{name}: {e}"))?;
            let id = PartId(atlas.parts.len() as u16);
            atlas.parts.push(part);
            let mut glyph = name.strip_prefix("t.").unwrap_or_default().chars();
            if let (Some(c), None) = (glyph.next(), glyph.next()) {
                match atlas.ascii.get_mut(c as usize) {
                    Some(slot) => *slot = Some(id),
                    None => {
                        atlas.glyphs.insert(c, id);
                    }
                }
            }
            atlas.names.insert(name, id);
        }
        Ok(atlas)
    }

    fn place(&self, p: &PartFile) -> Result<Part, String> {
        let (x0, y0, x1, y1) = p.bounds;
        if ![x0, y0, x1, y1, p.scale, p.advance].iter().all(|v| v.is_finite()) || p.scale <= 0.0 {
            return Err("bounds, scale and advance must be finite, and scale positive".into());
        }
        if x1 < x0 || y1 < y0 {
            return Err(format!("bounds: {:?} is upside down", p.bounds));
        }
        let [w, h] = self.size.map(|v| v as f32);
        let (ax, ay) = (p.at.0 as f32, p.at.1 as f32);
        if x1 > x0 && y1 > y0 {
            if p.page as usize >= self.pages.len() {
                return Err(format!("page: {} of {}", p.page, self.pages.len()));
            }
            let pad = self.padding as f32;
            let (right, bottom) = (ax + (x1 - x0) * p.scale + pad, ay + (y1 - y0) * p.scale + pad);
            if ax < pad || ay < pad || right > w || bottom > h {
                return Err(format!(
                    "at: texels {:?} with {pad} of padding leave the page",
                    [ax, ay, right - pad, bottom - pad]
                ));
            }
        }
        let uv_scale = [p.scale / w, p.scale / h];
        Ok(Part {
            bounds: [x0, y0, x1, y1],
            advance: p.advance,
            scale: p.scale,
            page: p.page as u8,
            margin: self.padding as f32 / p.scale,
            uv_origin: [ax / w - x0 * uv_scale[0], ay / h - y0 * uv_scale[1]],
            uv_scale,
        })
    }

    /// Looks a part up by name. Do it once at load time and keep the id.
    pub fn part(&self, name: &str) -> Option<PartId> {
        self.names.get(name).copied()
    }

    pub fn get(&self, id: PartId) -> &Part {
        &self.parts[usize::from(id.0)]
    }

    /// The part "t.<char>".
    #[inline]
    pub fn glyph(&self, c: char) -> Option<PartId> {
        match self.ascii.get(c as usize) {
            Some(id) => *id,
            None => self.glyphs.get(&c).copied(),
        }
    }

    /// Text size, in part units, at which the glyphs were painted.
    pub fn em(&self) -> f32 {
        self.em
    }

    /// Texels of a page.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn padding(&self) -> u32 {
        self.padding
    }

    /// Image files, next to the atlas file, in page order.
    pub fn pages(&self) -> &[String] {
        &self.pages
    }

    /// Names in no particular order, for validation and tools.
    pub fn names(&self) -> impl Iterator<Item = (&str, PartId)> {
        self.names.iter().map(|(n, &id)| (n.as_str(), id))
    }
}
