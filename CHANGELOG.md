# Changelog

Every released version of Offscroll, newest first. Versions follow [Semantic Versioning](https://semver.org): before
1.0, a breaking change raises the minor number. `tools/release.sh` writes the entries from the commits.

## [0.2.0](https://github.com/Popoch39/offscroll/compare/v0.1.0...v0.2.0) - 2026-12-23

### Breaking changes

- Replace Rust with Blood (#1) ([8a1a856](https://github.com/Popoch39/offscroll/commit/8a1a856))

### Added

- **ghanta**: Rebuild her specials around the bell and speed up her moves ([f8b2c85](https://github.com/Popoch39/offscroll/commit/f8b2c85))
- **ghanta**: Keep the ringing bell for the hit that KOs ([dbb24cc](https://github.com/Popoch39/offscroll/commit/dbb24cc))
- **ghanta**: Aim the throw of her side special with the stick ([cb238a1](https://github.com/Popoch39/offscroll/commit/cb238a1))
- Add Brame, the Mended King, a stag with a greatsword ([6463058](https://github.com/Popoch39/offscroll/commit/6463058))
- **brame**: Hold the sword up in guard and spin it around him in neutral air ([f66a28c](https://github.com/Popoch39/offscroll/commit/f66a28c))
- **ghanta**: Make the echo of the bell draw its victim toward her ([cf4c7a8](https://github.com/Popoch39/offscroll/commit/cf4c7a8))
- **ghanta**: Quicker Toll whose wave draws in, and a wider, sooner armored Maelstrom ([fa24e69](https://github.com/Popoch39/offscroll/commit/fa24e69))
- **ghanta**: End the hook with a slam that starts combos ([cd69e16](https://github.com/Popoch39/offscroll/commit/cd69e16))
- **ghanta**: Steer High Water well to either side to recover from much further away ([3ce0d62](https://github.com/Popoch39/offscroll/commit/3ce0d62))
- **sim**: Instant wavedash, dash slide, pivot smash, skid dash, and smoother changes of pose ([08b56d5](https://github.com/Popoch39/offscroll/commit/08b56d5))
- Backflip on a midair jump made backward, animated for each fighter ([fcbd40f](https://github.com/Popoch39/offscroll/commit/fcbd40f))
- **ghanta**: Aim the hook down from the air to catch someone on the floor ([28c8ab4](https://github.com/Popoch39/offscroll/commit/28c8ab4))
- Combos build up in ink and sound, and hits land harder (#2) ([8d02951](https://github.com/Popoch39/offscroll/commit/8d02951))
- **brame**: Sweetspots land with a deep, burning blow ([33d3791](https://github.com/Popoch39/offscroll/commit/33d3791))
- **game**: Reset training positions with L + R + A on a controller ([ba4469b](https://github.com/Popoch39/offscroll/commit/ba4469b))
- **sim**: Up specials turn around when the stick leans back ([52b4101](https://github.com/Popoch39/offscroll/commit/52b4101))
- **ghanta**: The bell swings on its rope and covers more space ([9755833](https://github.com/Popoch39/offscroll/commit/9755833))
- Lantern Gorge, a stage that lives through the evening, and competitive forms for every stage (#3) ([f1fdb8f](https://github.com/Popoch39/offscroll/commit/f1fdb8f))
- **ghanta**: The bell hits for as long as it flies ([8173614](https://github.com/Popoch39/offscroll/commit/8173614))
- Releases come with a download for Linux, macOS and Windows (#4) ([52b1d19](https://github.com/Popoch39/offscroll/commit/52b1d19))

### Fixed

- **view**: Clear the black smoke behind a running fighter ([bb04504](https://github.com/Popoch39/offscroll/commit/bb04504))
- **sim**: Buffer dashes, rolls and spot dodges let go before a recovery ends ([ad5b81e](https://github.com/Popoch39/offscroll/commit/ad5b81e))
- **sim**: A meteor smash that KOs below the camera now gets the finishing cue ([74b33b8](https://github.com/Popoch39/offscroll/commit/74b33b8))
- **ghanta**: Let High Water still reach the ledge from under the stage ([12ff5e3](https://github.com/Popoch39/offscroll/commit/12ff5e3))

### Balance

- **ghanta**: Let the arm of her forward air hit too, weaker than the bell ([5665679](https://github.com/Popoch39/offscroll/commit/5665679))
- **brame**: Longer sword, bigger hits, special again for a second blow, and sharper hit sounds ([53b3540](https://github.com/Popoch39/offscroll/commit/53b3540))
- Shrink fighters and widen the camera to match Ultimate's scale ([4e01d21](https://github.com/Popoch39/offscroll/commit/4e01d21))
- **ghanta**: Faster jab and tilts, quicker dash attack recovery, and a down throw that starts combos ([b34dbdb](https://github.com/Popoch39/offscroll/commit/b34dbdb))
- **ghanta**: Faster aerials, a neutral air that starts combos and a back air that hits up close ([ac32a31](https://github.com/Popoch39/offscroll/commit/ac32a31))
- **ghanta**: Faster smashes, an up smash that KOs from 80%, and a down smash that reaches further behind her ([35cfb6a](https://github.com/Popoch39/offscroll/commit/35cfb6a))
- **brame**: Replace the three-hit jab with one lunging cut that lifts, strongest near the guard ([2dacf0d](https://github.com/Popoch39/offscroll/commit/2dacf0d))
- **ghanta**: Faster down air that spikes much harder, lands quicker and has its own sound ([5d77848](https://github.com/Popoch39/offscroll/commit/5d77848))

### Art

- **view**: Make hits, KOs and movement burst into living ink ([c146a5b](https://github.com/Popoch39/offscroll/commit/c146a5b))
- **ghanta**: Repaint her with straw sandals, a real grip and a cast bell ([b9fc591](https://github.com/Popoch39/offscroll/commit/b9fc591))
- **view**: Throw more ink, further, the faster a fighter is launched ([b3fabd7](https://github.com/Popoch39/offscroll/commit/b3fabd7))
- **view**: Repaint the damage plates and timer so percents read at a glance ([e9be078](https://github.com/Popoch39/offscroll/commit/e9be078))
- **brame**: Swing the greatsword with both hands, hips first and the blade whipping through ([dce2e92](https://github.com/Popoch39/offscroll/commit/dce2e92))
- **brame**: Move like a swordsman, with a living body, blade and mantle ([04771cc](https://github.com/Popoch39/offscroll/commit/04771cc))
- **brame**: Scoop with the free hand in the up smash, keep the antlers clear in the up air ([c093223](https://github.com/Popoch39/offscroll/commit/c093223))

## 0.1.0 - 2026-12-22

First version.

### Added

- Two fighters painted in living ink: Zibel, and Ghanta, the Ferrywoman
- Local matches against players or CPUs, and online matches with rollback netcode
- Training mode with hitboxes, frame advance and a combo counter
- Replays
- Controller and keyboard play, with full remapping
- Music and sound effects synthesised by the game
