# Offscroll in Blood

The whole game, in [Blood](https://github.com/anomalyco/blood) 0.0.19. It reads `../data` and `../assets`.
`CONVENTIONS.md` has the rules and the traps of the language, and `../docs/architecture.md` describes the packages.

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
blood pkg fetch         # the PNG reader, an official package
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

The game looks for `data/` and `assets/` in the folders above the executable, then above the current directory. Two
different builds cannot meet online: the identity of a build is a hash of its executable.

## Pictures without a window

```
out/game --list-scenes
out/game --screenshot /tmp/match.png --scene match --size 1280x720 --tick 900
```

## Benchmark

```
out/game --bench 20                           # in a window
out/game --bench-offscreen --bench 20         # without one
```

A window gets the size the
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
hears about it. The game has the code to start the GPU again, but seldom gets to run it.
