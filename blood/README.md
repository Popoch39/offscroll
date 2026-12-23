# Offscroll in Blood

A port of the whole game from Rust (`../crates`) to [Blood](https://github.com/anomalyco/blood) 0.0.19, to compare
compile time, memory and frame rate. It reads the same `../data` and `../assets`, takes the same options and writes the
same replays. `PORTING.md` has the rules of the port, and `../docs/architecture.md` describes the packages, which have
the names of the Rust crates. `platform` holds the thin layer over SDL3 that Rust gets from a crate.

## Prerequisites

Developed on Linux x86-64 only.

- `blood` 0.0.19 and Clang 16 or later on the `PATH`
- SDL 3 with its development files (`pkg-config --modversion sdl3`)
- a Vulkan driver
- `curl`, `unzip` and `sha256sum` for the next step

Once per clone, download wgpu-native, the C library of the renderer. It is checked against a known hash, goes into
`vendor/`, which git ignores, and is linked into the executable.

```
tools/fetch_wgpu.sh
```

## Build and run

From this directory:

```
blood build game.main -o out/game
out/game                                      # the menus
out/game --windowed --match zibel,ghanta:cpu7 # straight into a match against a CPU
out/game --help
```

`blood build` optimises by default: `--release` gives the same file. `--dev` builds without
optimising: never measure with it.

The game looks for `data/` and `assets/` in the folders above the executable, then above the current directory. It shares
the settings and replay folders of the Rust game. It cannot meet the Rust game online: the two builds have different
identities.

## Pictures without a window

```
out/game --list-scenes
out/game --screenshot /tmp/match.png --scene match --size 1280x720 --tick 900
```

The Rust game takes the same options, so the same scene of both can be compared.

## Benchmark

```
out/game --bench 20                           # in a window
out/game --bench-offscreen --bench 20         # without one
```

Same match, fighters, effects and report as `cargo run --release -p game -- --bench 20`. A window gets the size the
compositor gives it, and the report prints that size: compare runs of the same size. The report says `NOT VALID`, and the
exit status is 1, when other programs kept the machine busy.

## Test

```
blood check
blood test game --release --timeout 400       # one package
blood test --release --timeout 400            # everything
```

Without `--release`, the tests that play whole matches exceed the default limit of 30 seconds. The online tests use the
UDP ports 41001 to 41014 of the loopback address.

## Known gap

When the graphics device is lost (driver reset, GPU unplugged), wgpu-native 29 usually aborts the process before the game
hears about it. The game has the code to start the GPU again, as the Rust one does, but seldom gets to run it.
