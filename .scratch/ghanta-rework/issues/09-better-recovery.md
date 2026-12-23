# 09: A much better recovery

**What to build:** High Water can be steered well to the side and drifts more, to make up for Ghanta's large body. It still leaves her helpless, and keeps its armor.

Decided by the user: just behind Brame, so the rule that heavier fighters recover from less far stays. Weight, ground speed and air speed do not change. The description of her weaknesses no longer says that she goes straight up.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [x] She gets back from about 155, 135, 115 and 80 units away at heights 0, -30, -50 and -70, from 130, 105, 90 and 80 today
- [x] The test that heavier fighters recover from less far passes unchanged, apart from her expected reach
- [x] The stick chooses the side: neutral still goes almost straight up
- [x] High Water out of shield is no faster than today
- [x] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
