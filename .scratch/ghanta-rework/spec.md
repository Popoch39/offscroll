# Ghanta rework

Status: ready-for-agent
Branch: `feat/ghanta-rework`, from `feat/brame`. Merge it after Brame.

## Goal

Ghanta becomes a hook grappler: her bell controls mid range, her hook brings the opponent in, and her weight punishes up close. Her look, paint, palettes and existing sounds stay. The inspiration is how Thresh and Blitzcrank play in 2XKO, never how they look, sound or are named.

## Why she loses today

Raw power is not the problem. Her smashes already KO earliest in the cast. She cannot land them.

| Measured on `feat/brame` (6463058) | Ghanta | Zibel | Brame |
|---|---|---|---|
| Wins against the other two, CPU level 9, 200 matches each | 39% Zibel, 41% Brame | 51% Ghanta, 63% Brame | 34% Zibel, 61% Ghanta |
| Forward smash: startup, KO at the ledge | 24, 59% | 16, 83% | 13, 72% |
| Down smash: startup, KO at the ledge | 15, 74% | 8, 117% | 6 behind and 21 in front, 115% |
| Forward air: startup, KO at the ledge | 13, 98% | 8, 167% | 7, 149% |
| Down throw combos | none | 0 to 60% | 0 to 60% |

- After 0%, only down tilt still links, and past 20% only into neutral air.
- The hook throws its victim away, so a catch never becomes a combo.
- The echo comes 30 frames after the hit and pushes away: the victim has usually left.
- Back air only hits with the bell at the end of the rope. A close opponent stands inside it untouched. Forward air has a hitbox along the arm, back air does not.

## Decisions

All frames and percents below are starting points. The acceptance criteria decide the final numbers.

### Echo
- Bell hits only, as today. Rings about 16 frames after the victim leaves hitlag, with a larger radius.
- Sends its victim toward Ghanta's current position. On a shield, it slides the shield toward her.
- **It must never save a victim from a KO.** See the trap in step 2.

### Hook (side special)
- Startup 18 to 15, total 66 to 58, same reach. Still a grab: goes through shields, loses to a jump or a dodge, and a miss stays punishable.
- On the ground it goes straight. In the air, the stick can aim it diagonally down to catch someone on the floor.
- Neutral or forward: **slam**. Leads to a combo at low and mid percent, and to a read for a KO at high percent.
- Back: sends far, KOs near the edge. Up: KOs at high percent. Down: her normal down throw.

### Other specials
- **Toll**: startup 16 to about 13. Keeps its reflector. The wave draws its victim toward her instead of pushing.
- **Maelstrom**: armor from about frame 3 instead of 6, stronger and wider pull. Still slow and punishable.
- **High Water**: much better recovery, see below.

### Normals
| Move | Startup now | Target | Also |
|---|---|---|---|
| Jab | 6 | 5 | |
| Down tilt, up tilt | 9, 9 | 7, 7 | safer on shield, combo starters |
| Forward tilt | 12 | 10 | stays a big hit |
| Forward smash | 24 | 20 | the huge, slow one |
| Up smash | 14 | 10 | combo finisher, KOs near 80% instead of 101% |
| Down smash | 15 | 11 | covers rolls on both sides |
| Neutral air | 8 | 6 or 7 | combo starter |
| Back air | 11 | 9 | **arm hitbox down to her body, larger bell**, KOs near 90% instead of 104% |
| Forward air, up air | 13, 10 | 12, 9 | |
| Down air | 17 | 14 | stronger spike with its own sound, landing lag 26 to about 20 |
| Dash attack | 11 | 11 | about 4 frames less recovery |
| Down throw | | | links at low and mid percent |

Standing grab, getup and ledge attacks, and Final Smash do not change.

### Recovery and weaknesses
- The recovery gets much better, to make up for her large hurtbox. This replaces the earlier decision to keep the worst recovery of the cast nearly as is.
- High Water aims further sideways and drifts more. Target reach from the ledge at heights 0, -30, -50 and -70: `[155, 135, 115, 80]`, from `[130, 105, 90, 80]` measured today. Brame has `[165, 145, 125, 85]`.
- She stays just behind Brame because `everyone_recovers_and_the_heavy_less` states that heavier fighters recover from less far. Going past him means dropping that rule: the user's call.
- Remaining weaknesses: large body, slow movement, easy to juggle, a missed hook. Weight and ground speed do not change.

## Steps

Each step leaves the game playable, the tests green, and is one commit or more.

### 1. Baseline
- Brame's sword animations are still being reworked on `feat/brame`, and his hitboxes come from his clips. Rebase on it once that work is committed, then measure the matchups again.
- Record 1% lows with `cargo run --release -p game -- --bench 20` and the tick cost with the `bench_tick` example: steps 2 and 3 change the tick.
- Write the new values in `docs/mechanics.md` first, as the project asks: echo rules, hook aiming and slam.

### 2. Echo that draws in
- `sim`: a projectile hit cannot aim at its owner today. `Direction::Away` is relative to the projectile, and `Backward` to where Ghanta faced. Add a direction toward the owner, in `crates/sim/src/data.rs` and `gather_projectile_hits` in `combat.rs`. Shield push already follows a hit's direction. The wave uses it too.
- **Trap**: a strong hit freezes its victim for about 20 frames. An echo at 16 frames, counted from the hit as today, would strike a victim still frozen in place and replace a KO launch with a small pull. The wait must start when that hitlag ends. Any new field goes into the digest and into save and restore.
- `audio`: `FerryEcho` has its swell written for a 29-tick wait. Shorten it to the new delay, same character, and start it with the wait. The ring that closes in, in `crates/view/src/props.rs`, follows the delay by itself but must also wait.
- Tests in `crates/sim/tests/mechanics`: pulls from both sides, and when Ghanta has moved past the victim; tugs a shield; no echo of an echo; a hit that KOs without an echo still KOs with it.

### 3. Hook and slam
- Frame data in `data/fighters/ghanta.ron`, then the slam: a new throw clip in `data/clips/ghanta_extra.ron`, with `FerrySlam` and strong hitlag on the crush. The victim bounces up in front of her and she acts first.
- In the air there is no floor to slam on: neutral and forward keep today's forward throw.
- `sim`: hitbox shapes are baked from the clip, so the diagonal hook is its own move with its own clip and reel. During startup in the air, a stick held diagonally down switches to it. The reel joins its throw by horizontal distance only (`reeled_from`), so this one must also match the height or the victim jumps.
- Retune back and up endings for their KO roles without changing her normal back and up throws beyond that need.
- Extend `crates/content/tests/content/ghanta.rs`: existing reel, shield, stick and jump tests still pass with the new endings, plus the diagonal hook on every fighter.

### 4. Normals and the other specials
- Mostly data: clips are retimed to a move's active frames, so faster startups need no new drawing. Move `charge` and event frames with them. Look at each retimed clip, and redraw where the wind-up no longer reads.
- Back air: add the arm hitbox like forward air's, enlarge the bell, and check that the drawing covers it. Extend the forward air arm test to back air.
- Toll, Maelstrom and High Water as decided. Update the `REACHES` row and the comment at the top of `ghanta.ron`, which still says that she goes straight up.

### 5. Down air spike
- Stronger launch on the spike frames only. The late hit stays weaker.
- `audio`: a new sound in `ferry.rs` when the spike connects on an airborne victim: a deep bell pulled under water, over a heavy body. The great bell stays reserved for KOs.

### 6. Balance and feel
- Run `cargo run --profile play -p ai --example soak -- matchups 200 9 real`. Check in the per-move table that the CPU uses the hook and follows it up. If it ignores the slam, teach it in `crates/ai` before touching the numbers.
- Tune, then the user plays with `cargo run --profile play -p game` and has the last word on feel and sounds.

## Acceptance criteria

- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass. Tests change only where this spec changes a decision.
- [ ] Startup, active and total frames of every changed move are asserted to the exact frame.
- [ ] Slam and down throw link into at least one move at 0, 20, 40 and 60% on every fighter, in the combo search of `combos.rs`. A usual combo is 2 or 3 hits for 25 to 40%.
- [ ] No combo repeats itself forever, echo included.
- [ ] At 90 to 110%, a slam leads to a KO on a correct read, never for certain: with the right DI, the victim escapes.
- [ ] Back air hits at every distance from her body to the bell, and most at the bell.
- [ ] An echo never prevents a KO.
- [ ] A missed hook is still punishable by every fighter after a jump.
- [ ] CPU level 9: 45 to 55% against Zibel and against Brame.
- [ ] Determinism tests pass, the tick stays under 0.5 ms, and 1% lows hold 144 fps, with before and after numbers.

## Out of scope

New object on stage (a planted buoy), a charge meter, free aim upward, changes to Zibel or Brame, new palettes.
