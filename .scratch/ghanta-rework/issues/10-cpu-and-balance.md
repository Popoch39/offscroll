# 10: The CPU plays the hook, and the matchups are even

**What to build:** With every change in, computer players use the new Ghanta and she wins about half of her matches. If the CPU ignores what follows a slam, teach it before touching the numbers.

Before starting, rebase on the Brame branch once his sword animation work is committed: his hitboxes come from his animations. Measure the matchups again from there. Before the rework, at CPU level 9 over 200 matches, she won 39% against Zibel and 41% against Brame.

Frames and percents are starting points from the spec (`../spec.md`); the criteria below decide.

**Blocked by:** 01, 02, 03, 04, 05, 06, 07, 08, 09, and Brame's sword animations committed on his branch

**Status:** ready-for-agent

- [ ] At CPU level 9 over at least 200 matches, Ghanta wins 45 to 55% against Zibel and against Brame
- [ ] The CPU throws the hook, and follows a slam with another hit
- [ ] A usual combo is 2 or 3 hits for 25 to 40%
- [ ] No combo repeats itself forever, echo included
- [ ] An echo never prevents a KO, with the final numbers
- [ ] Zibel and Brame are unchanged
- [ ] Tick cost and 1% lows, before the rework and after: tick under 0.5 ms, 144 fps held at 2560x1440 with 4 fighters
- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass; an existing test changes only where the spec changes a decision
