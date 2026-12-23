# Offscroll

An original platform fighter that plays like Super Smash Bros. Ultimate. Ultimate is the reference for rules, mechanics and feel: when a behaviour is unspecified, do what Ultimate does. Characters, stages, names, sounds and UI are our own creations, with no resemblance to Nintendo's or any other existing roster.

**Art direction: Living ink**, 2D, brush-painted. Sources and mock-ups are in `design/`. The game is called **Offscroll**: logo, font, colours and marketing art are in `design/brand/`.

**The language is Blood, not Rust.** All the game code is in `blood/`, as `.blood` files, with thin C layers for SDL3 and the GPU. The Rust version was replaced in December 2026 and only lives in the git history: do not add Rust code, crates or `cargo` commands, and port to Blood anything that comes from an older Rust branch. Blood is young and unlike Rust in many places: do not guess its syntax, check it with `blood guide`, `blood map --sig 'std.x.*'` and `blood check`.

**Engine: our own, in [Blood](https://github.com/anomalyco/blood) 0.0.19**, with wgpu-native for rendering, SDL3 for the window, audio device and gamepads, and our own port of GGRS for rollback. It targets PC first: development is on Linux x86-64, and releases also cover macOS (Apple silicon) and Windows x86-64. Only `platform` touches SDL3, and only `render` touches the GPU. `docs/architecture.md` describes the packages and their boundaries: read it before adding a file or a dependency between packages. `blood/CONVENTIONS.md` has the traps of the language: read it before writing Blood.

```
cd blood                                    # every command runs from here
blood build game.main -o out/game           # then out/game: run the game, check a change
blood check && blood lint
blood test sim --release --timeout 400      # tests of one package; without a name, all of them
out/game --bench 20                         # only to measure frame times
```

- **`blood build` optimises by default** and rebuilds in about two seconds, so there is one build for playing, checking and measuring. `--dev` does not optimise: never report frame times from it.
- **Test with `--release`**: in a dev build, the tests that play whole matches exceed the 30 s limit of `blood test`.
- Once per clone: `tools/fetch_wgpu.sh` and `blood pkg fetch`.

## Commits and releases

- **Conventional Commits**: `type(scope): what changes`, imperative, lower case, no final full stop. The title becomes a changelog line, so write what a player notices. The scope is optional: a package or a fighter (`sim`, `net`, `zibel`).
- In the changelog: `feat`, `fix`, `balance` (tuning of existing moves), `art`, `perf`. Left out: `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `revert`. Mark a breaking change with `!`.
- `.githooks/commit-msg` enforces it. Enable it once per clone: `git config core.hooksPath .githooks`.
- **There is no CI**: run `blood check`, `blood lint` and the tests before committing. `tools/release.sh` runs them again.
  `.github/workflows/release.yml` only builds and packages: on a version tag, and on a pull request that touches C, a
  `package.blood` or the packaging.
- `tools/release.sh` makes a release: version, `CHANGELOG.md`, commit and tag. `--dry-run` previews it. It pushes nothing: publishing is the user's call. Pushing the tag publishes: GitHub builds the three archives and creates the release.

## Performance: 144 fps is the floor

- Hold 144 fps in **1% lows**, at 2560x1440, with 4 fighters and full effects, on the dev machine's integrated GPU (Intel Arc 140V). That is **6.9 ms per frame**, CPU and GPU. Averages hide stutter, so report 1% lows.
- Rendering is uncapped and works at any refresh rate, with VRR support.
- One simulation tick costs at most 0.5 ms, so an 8-tick rollback still fits in a frame.
- During a match: zero heap allocation in the tick, zero asset loading, zero shader compilation. Pool, preload and prewarm during the loading screen.
- A change that breaks the budget is unfinished, however good it looks.

## Simulation and rendering are separate

- **The simulation runs at a fixed 60 ticks per second.** One tick is one "frame" of frame data, so Ultimate's frame data carries over unchanged.
- **Rendering interpolates** between the last two ticks at the display's rate. Camera, particles, screen shake and UI animate at render rate.
- **The simulation is deterministic**: `next_state = step(state, inputs)`. It never reads the clock, the renderer or an unseeded RNG, and its state is cheap to copy and serialise. Rollback netcode, replays, training mode and tests all rely on this.
- Sample input as late as possible before each tick. A press acts on the next tick.
- Snap interpolation on teleports, respawns and ledge grabs, otherwise fighters smear across the screen.

## Mechanics

`docs/mechanics.md` holds the formulas, constants and frame windows. Read it before implementing, tuning or testing any mechanic below, and change values there first.

- **Damage and KOs**: percent instead of health, knockback that grows with percent and falls with weight, blast zones on four sides, stocks and timer, star and screen KOs, respawn platform with invincibility.
- **Movement**: walk, initial dash, run, dash dance, run turnaround, crouch, short hop and full hop, double jump, fast fall, air drift, soft and hard landing, platform drop-through, wall jump for some fighters.
- **Attacks**: jab, tilts, dash attack, chargeable **smash attacks**, five aerials with landing lag and autocancel windows, four specials, Final Smash. Sweetspots, sourspots, multi-hits, disjoints, projectiles, armor, reflectors, counters, clanking and priority.
- **Meteor smashes (spikes)**: downward launch angles, stronger against airborne targets, bouncing grounded ones.
- **Defence**: shrinking shield, shield stun and pushback, shield break, shield poke, **parry** (releasing shield as the hit lands), spot dodge, rolls, neutral and directional air dodge, dodge staling.
- **Out of shield**: jump, grab, up smash and up special, straight from shield.
- **Grabs**: standing, dash and pivot grabs, pummel, four throws, mash-out that scales with percent.
- **Being hit**: hitlag, hitstun, tumble, directional influence (DI), launch speed influence (LSI), smash DI, techs on floor, wall and ceiling, missed techs, getup options, jab locks.
- **Ledge**: snap, invincibility that depends on airtime and percent, regrab limit, trumping, two-framing, five getup options.
- **Balance systems**: stale-move negation, rage, 1v1 damage multiplier, short-hop aerial damage reduction.
- **Input**: buffer, tap jump toggle, C-stick for smashes or tilts, full remapping, controller first and keyboard supported.

## Feel

- **Controls answer immediately.** Startup comes from a move's frame data, never from an animation blending in.
- **Hits have weight**: hitlag scales with damage, and the victim shakes while the attacker freezes. Strong hits add screen shake, launch trails and a distinct sound. A hit that will KO gets its own finishing cue.
- **The animation shows the hitbox.** A limb or weapon covers the hitbox on every active frame.
- **Readability beats spectacle.** At full camera zoom-out, both fighters, their facing and their current move stay recognisable. Effects never hide a fighter.
- The camera frames every fighter smoothly, and never cuts during play.

## Fighters

- **Every fighter is an animal**, anthropomorphic, one species each and never a human. The user's decision: it applies to every proposal, concept and final design. Pick a species whose own anatomy gives the silhouette or the weapon, and that no other fighter already uses.
- Moves are **data files** (frames, hitboxes, damage, angle, base knockback, knockback growth, landing lag). Engine code holds behaviour shared by all fighters. A fighter gets custom code only for a mechanic that data cannot express.
- A complete fighter has: jab, dash attack, 3 tilts, 3 smashes, 5 aerials, grab, pummel, 4 throws, 4 specials, Final Smash, getup and ledge attacks, all movement and hit-reaction states, 8 palettes, and a unique silhouette.
- Every fighter has a recovery, a KO move, a combo starter and a clear weakness.

## Verification

- Test mechanics in the simulation without a window: feed inputs for N ticks, then assert the exact state. Frame data is tested to the exact frame.
- Determinism test: the same inputs replayed, and replayed through save and restore, give identical state hashes.
- Any change to the tick or the renderer needs a benchmark run, with 1% lows before and after.
- Training mode shows hitboxes, hurtboxes, frame advance, and startup, active and recovery frames. Build it early: tuning depends on it.

## Agent skills

### Issue tracker

Issues and specs are local markdown files under `.scratch/<feature-slug>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default roles, recorded on each ticket's `Status:` line: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
