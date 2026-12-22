//! A fingerprint of the game data, so two machines can check that they would play the same match.

use std::fmt::{self, Write};

/// 64-bit FNV-1a.
struct Fnv(u64);

impl Write for Fnv {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }
}

/// Covers every field, bit for bit: the derived `Debug` cannot forget one, and prints each `f32` with enough digits
/// to tell it from any other, -0 included.
pub(crate) fn hash(data: &sim::GameData) -> u64 {
    let mut h = Fnv(0xcbf2_9ce4_8422_2325);
    write!(h, "{data:?}").expect("hashing cannot fail");
    h.0
}

#[cfg(test)]
mod tests {
    use super::hash;
    use sim::GameData;
    use sim::data::{FighterDef, StageDef};

    #[test]
    fn one_changed_bit_changes_the_hash() {
        let data = |weight: f32| {
            let mut fighter = FighterDef::default();
            fighter.attributes.weight = weight;
            GameData { fighters: vec![fighter], stages: vec![StageDef::default()] }
        };
        let near = f32::from_bits(98.0_f32.to_bits() + 1);
        assert_eq!(hash(&data(98.0)), hash(&data(98.0)));
        assert_ne!(hash(&data(98.0)), hash(&data(near)));
        assert_ne!(hash(&data(0.0)), hash(&data(-0.0)));
    }
}
