//! Every drawing the view asks the atlas for by name. Looked up once, when the match loads.

use draw::{Atlas, PartId};

#[derive(Clone, Debug, Default)]
pub struct Parts {
    pub spikes: [Option<PartId>; 4],
    pub blots: [Option<PartId>; 4],
    pub dust: [Option<PartId>; 4],
    /// The slab of ink a damage plate is written on.
    pub card: Option<PartId>,
    /// Heavy glyphs, in the order of [`NUMERALS`].
    numerals: [Option<PartId>; 13],
    pub platform: Option<PartId>,
}

/// Characters painted in the heavy lettering.
const NUMERALS: &str = "0123456789%.:";

impl Parts {
    /// The heavy version of a character, for numbers read at a glance.
    pub fn numeral(&self, c: char) -> Option<PartId> {
        self.numerals[NUMERALS.find(c)?]
    }

    pub fn find(atlas: &Atlas) -> Parts {
        let four = |name: &str| std::array::from_fn(|i| atlas.part(&format!("{name}{i}")));
        Parts {
            spikes: four("f.spike"),
            blots: four("f.blot"),
            dust: four("f.dust"),
            card: atlas.part("w.card"),
            numerals: std::array::from_fn(|i| atlas.part(&format!("h.{}", &NUMERALS[i..=i]))),
            platform: atlas.part("w.plat"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// Every character the view writes, player tags included.
    const TEXT: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789%:!.+-/ ";

    #[test]
    fn the_atlas_has_every_drawing_the_view_uses() {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let atlas = content::load(root).expect("the game data loads").atlas;
        let parts = super::Parts::find(&atlas);
        assert!([parts.spikes, parts.blots, parts.dust].iter().flatten().all(Option::is_some));
        assert!(parts.card.is_some() && parts.platform.is_some());
        assert!(super::NUMERALS.chars().all(|c| parts.numeral(c).is_some()));
        let missing: String = TEXT.chars().filter(|c| atlas.glyph(*c).is_none()).collect();
        assert_eq!(missing, "");
    }
}
