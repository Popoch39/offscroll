# 05: Fast ground normals that start combos

**What to build:** Up close, Ghanta can answer. Jab comes out on frame 5, down tilt and up tilt on frame 7 and safer on shield. Forward tilt stays a big hit, on frame 10. Dash attack recovers about 4 frames sooner. Down throw leaves its victim within reach at low and mid percent.

Standing grab, getup attack and ledge attack do not change.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Startup, active and total frames of every changed move are asserted to the exact frame
- [ ] Down throw links into at least one move at 0, 20, 40 and 60% on every fighter, in the combo search
- [ ] Down tilt and up tilt link at more percents than today
- [ ] Down tilt and up tilt are safer on shield than today's -12 and -16
- [ ] Jab, down tilt and down throw do not KO before 150%, forward tilt not before 75%
- [ ] No move repeats itself into an endless combo
- [ ] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
