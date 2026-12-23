# 02: The hook ends in a slam that starts combos

**What to build:** The hook comes out on frame 15 and lasts 58 frames, with the same reach. Once the victim is reeled in, neutral or forward slams it on the floor with the bell: it bounces up within reach and Ghanta acts first. Back sends it far, for a KO near the edge. Up KOs at high percent. Down stays her normal down throw.

The slam is a new animation, with heavy hitlag on the crush and her existing sounds. In the air there is no floor to slam on: neutral and forward keep today's forward throw. The hook stays a grab: it goes through shields and loses to a jump or a dodge. Write the slam in the mechanics document first.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Startup, active and total frames of every changed move are asserted to the exact frame
- [ ] The slam links into at least one move at 0, 20, 40 and 60% on every fighter, in the combo search
- [ ] At 90 to 110%, a slam leads to a KO on a correct read, and the right DI escapes it
- [ ] Back and up endings KO earlier than today; her normal back and up throws are unchanged
- [ ] The hook still catches at every distance it does today, on a body or a shield, and the victim never jumps from one place to another
- [ ] A missed hook is still punishable by every fighter after a jump
- [ ] Every changed move is looked at in motion: the drawing covers its hitbox on every active frame, and the wind-up still reads
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
