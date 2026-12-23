# 01: The echo draws its victim toward Ghanta

**What to build:** A bell hit leaves an echo that rings about 16 frames after the victim leaves hitlag, over a larger area than today, and draws whoever is still there toward Ghanta's current position. On a shield, it slides the shield toward her. The echo's sound and its closing ring follow the new timing.

The trap: a strong hit freezes its victim for about 20 frames. A wait counted from the hit, as today, would make the echo strike a victim still frozen in place and replace a KO launch with a small pull. The wait starts when that hitlag ends.

No projectile can aim at its owner today: the existing directions are relative to the projectile or to the facing at launch. This needs a new direction, which ticket 04 reuses. Write the echo's rules in the mechanics document first.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The echo draws in from both sides, and when Ghanta has moved past her victim
- [ ] The echo slides a shield toward her
- [ ] An echo never leaves another echo
- [ ] Every hit that KOs without an echo still KOs with it
- [ ] The echo's sound starts with the wait and peaks when the echo rings; the ring closes in over the same time
- [ ] Replays through save and restore give identical state hashes, new state included
- [ ] Tick cost and 1% lows are reported before and after: tick under 0.5 ms, 144 fps held
- [ ] The tick still allocates nothing
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
