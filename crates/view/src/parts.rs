//! Every drawing the view asks the atlas for by name. Looked up once, when the match loads.

use draw::{Atlas, PartId};

#[derive(Clone, Debug, Default)]
pub struct Parts {
    pub spikes: [Option<PartId>; 4],
    pub blots: [Option<PartId>; 4],
    pub dust: [Option<PartId>; 4],
    pub plate: Option<PartId>,
    pub platform: Option<PartId>,
}

impl Parts {
    pub fn find(atlas: &Atlas) -> Parts {
        let four = |name: &str| std::array::from_fn(|i| atlas.part(&format!("{name}{i}")));
        Parts {
            spikes: four("f.spike"),
            blots: four("f.blot"),
            dust: four("f.dust"),
            plate: atlas.part("w.plate"),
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
        assert!(parts.plate.is_some() && parts.platform.is_some());
        let missing: String = TEXT.chars().filter(|c| atlas.glyph(*c).is_none()).collect();
        assert_eq!(missing, "");
    }
}
