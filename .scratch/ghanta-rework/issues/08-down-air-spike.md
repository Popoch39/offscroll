# 08: Down air is a real spike, with its own sound

**What to build:** Down air comes out on frame 14 and lands with about 20 frames of lag instead of 26. Its first frames spike much harder. The rest of the fall stays weaker.

When the spike connects on an airborne victim, a new sound plays: a deep bell pulled under water, over a heavy body. The great bell stays reserved for KOs.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [x] Startup, active and total frames of every changed move are asserted to the exact frame
- [x] The percent at which the spike KOs an airborne middleweight off stage, before and after, is measured by a test and is clearly lower
- [x] Only the first active frames spike; the late hit sends upward
- [x] The new sound plays once when the spike connects in the air, and not on the late hit, on a grounded victim or on a shield
- [x] A spike that KOs still tolls the great bell
- [x] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
