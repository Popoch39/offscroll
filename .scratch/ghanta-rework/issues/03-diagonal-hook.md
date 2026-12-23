# 03: The hook can be aimed down from the air

**What to build:** In the air, holding the stick diagonally down during the startup throws the hook down and forward, to catch someone on the floor. On the ground it always goes straight. A catch reels the victim in from below and ends like any other airborne hook.

Hitboxes come from the animation, so the diagonal hook is its own move with its own animation and reel. A reel joins its throw by horizontal distance only: this one must also match the height, or the victim jumps. Write the aiming rule in the mechanics document first.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** 02 (The hook ends in a slam that starts combos)

**Status:** ready-for-agent

- [x] Startup, active and total frames of every changed move are asserted to the exact frame
- [x] From the air, the aimed hook catches a standing fighter of every size, on either side
- [x] Without the stick, or on the ground, the hook goes straight
- [x] The victim moves smoothly through the whole reel, with the same limit per tick as the straight hook
- [x] Back, up and down endings work after a diagonal catch
- [x] A missed diagonal hook is punishable
- [ ] Tick cost and 1% lows are reported before and after
- [x] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [x] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
