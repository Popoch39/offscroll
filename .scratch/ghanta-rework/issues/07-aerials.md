# 07: Faster aerials, and a back air that hits up close

**What to build:** Neutral air comes out on frame 6 or 7 and starts combos. Forward air on 12, up air on 9, back air on 9.

Back air only hits with the bell at the end of the rope today, so a close opponent stands inside it untouched. It gets a weaker hit all along the arm, as forward air has, and a larger bell. It KOs near 90% at the ledge instead of 104%.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [x] Startup, active and total frames of every changed move are asserted to the exact frame
- [x] Back air hits every fighter at every distance from her body to the bell, and hardest at the bell
- [x] Neutral air links into at least one move at 0, 20 and 40%
- [x] Back air KOs a middleweight near 90% at the ledge
- [x] No aerial repeats itself into an endless combo
- [x] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [x] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
