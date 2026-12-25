# Offscroll in Blood

The whole game, in [Blood](https://github.com/anomalyco/blood) 0.0.23. It reads `../data` and `../assets`.
`CONVENTIONS.md` has the rules and the traps of the language, and `../docs/architecture.md` describes the packages.

## Prerequisites

Developed on Linux x86-64. A Mac with Apple silicon and macOS 15 works too. Windows only gets releases, because
the compiler of Blood is still experimental there: see [Releases](#releases).

- `blood` 0.0.23 and Clang 19 or later on the `PATH` (Xcode 16.4 on a Mac)
- on Linux, SDL 3 with its development files (`pkg-config --modversion sdl3`) and a Vulkan driver
- `curl`, `unzip` and `sha256sum` for the next step

Once per clone, download wgpu-native, the C library of the renderer. It is checked against a known hash, goes into
`vendor/`, which git ignores, and is linked into the executable.

```
tools/fetch_wgpu.sh
tools/fetch_sdl.sh      # on a Mac only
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

The game looks for `data/` and `assets/` in the folders above the executable, then above the current directory.

## Who can play together online

Two games meet when they speak the same protocol, hold the same data and simulate the same matches. The executable does
not matter: a normal build and a `--dev` one can play together. A game prints what it compares:

```
out/game --identity
```

The [architecture](../docs/architecture.md#who-can-play-together-online) says what each number covers, and when to raise
the protocol.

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
../tools/test_changed.sh                      # only the tests that have not passed yet with this code and data
blood test game --release --timeout 400       # one package
blood test --release --timeout 400            # everything
```

Without `--release`, the tests that play whole matches exceed the default limit of 30 seconds. The online tests use UDP
ports of the loopback address that the system gives them, so several test suites can run at once.

## Releases

`.github/workflows/release.yml` runs on every version tag, and publishes three archives that need nothing installed:

| System | Built | Holds |
|---|---|---|
| Linux x86-64, glibc 2.39 or later | on Ubuntu 24.04, with an SDL3 built from its sources | `offscroll`, `lib/libSDL3.so.0` |
| macOS 15, Apple silicon | on a Mac | `Offscroll.app`, signed without an identity |
| Windows 10 or 11, x86-64 | LLVM IR written by Blood on Linux, then Clang on Windows (`tools/build_windows.sh`) | `offscroll.exe` and its DLLs |

Each job then starts the packaged game to take a picture, and keeps it with the run. It also plays the reference matches
with `--identity`, and `same-simulation` compares the three systems: if they differ, nothing is published.
`tools/package.sh` makes the archives. The Windows game has no console: redirect its output to a file to read it.

So players on different systems can meet online. That rests on `same-simulation`, which no run of the workflow has
confirmed yet: only builds for Linux have been compared so far. If a system computed something else, its players would be
refused in the lobby, not thrown out of a match.

## Known gap

When the graphics device is lost (driver reset, GPU unplugged), wgpu-native 29 usually aborts the process before the game
hears about it. The game has the code to start the GPU again, but seldom gets to run it.
