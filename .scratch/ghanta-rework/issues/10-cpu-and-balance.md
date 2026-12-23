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

## Comments

Not tuned: the user asked to merge first. Measured with main's new movement at CPU level 9, 200 matches per direction: Ghanta wins 47% and 42% against Brame, 84% against Zibel. Brame also beats Zibel 70% of the time, so Zibel is the weak one. Before that merge, the CPU threw about 2.2 hooks and 1.1 slams per match. It never aims the hook down. The down air KOs off stage from 13%: judge it. Tick cost and 1% lows after the rework are not measured, for tickets 01 and 03 too.
