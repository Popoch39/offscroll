# 04: Toll and Maelstrom bring the opponent in

**What to build:** Toll strikes at about frame 13 instead of 16, and still sends projectiles back. Its wave draws whoever it hits toward Ghanta instead of pushing, which sets up the hook.

Maelstrom gets its armor from about frame 3 instead of 6, and pulls harder and from further away before the final blow. It stays slow and punishable when avoided.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** 01 (The echo draws its victim toward Ghanta)

**Status:** ready-for-agent

- [ ] Startup, active and total frames of every changed move are asserted to the exact frame
- [ ] The wave moves its victim toward Ghanta, on a body and on a shield
- [ ] Toll still hits hard up close, and still reflects
- [ ] A reflected wave draws toward the fighter who reflected it
- [ ] Maelstrom gathers from further than today, and whoever is gathered takes the final blow at 0, 60 and 120%
- [ ] Maelstrom goes through a weak hit from its new armor frame
- [ ] Both moves remain punishable when avoided
- [ ] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
