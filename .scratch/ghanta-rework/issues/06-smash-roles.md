# 06: One role for each smash

**What to build:** Forward smash is the huge slow one, on frame 20. Up smash finishes combos, on frame 10, and KOs near 80% instead of 101%. Down smash covers rolls on both sides, on frame 11. The charge point moves with each startup.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [x] Startup, active and total frames of every changed move are asserted to the exact frame
- [x] Up smash KOs a middleweight near 80%; forward smash and down smash KO no later than today's 59% and 74% at the ledge
- [x] Every smash stays within the KO ranges the balance tests allow
- [x] Down smash hits a fighter standing on either side
- [x] Charging still works and holds a readable pose
- [x] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [x] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
