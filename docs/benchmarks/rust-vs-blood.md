# Rust and Blood compared

The same game, before and after its port from Rust to Blood 0.0.19, measured on 2026-12-23. Both versions held the same
features and the same data when they were measured.

**In short**: same frame rate on screen, release builds 3 to 11 times faster, dev builds 2 to 8 times faster, about 9% more
memory, and 11% more time on the game thread, up to 80% more for the CPU players.

## Conditions

- Intel Core Ultra 7 258V (8 cores), integrated Arc 140V, 30 GB of memory, Linux 7.3, on mains power, `performance` profile.
- Rust in `release` (thin LTO, one codegen unit), wgpu 31. Blood with its default build, wgpu-native 29.
- Bench: four level 9 CPUs with every effect, 20 seconds, three runs of each in turn. The tables give the median run. Every
  run was reported valid: other programs used 1% to 4% of the processor.
- The Blood version was compared with the Rust one before measuring: 648,000 ticks and 108 CPU matches with identical state
  hashes, 26 of 30 screenshots identical to the pixel and the others within 2/255.

## Frames

In a window, 2880x1800, uncapped (Mailbox):

| | Rust | Blood |
|---|---:|---:|
| Average | 639 fps | 636 fps |
| 1% low | 331 fps | 335 fps |
| Frame, average / 1% low | 1.56 / 3.02 ms | 1.57 / 2.98 ms |
| GPU, average / 1% low | 1.30 / 2.20 ms | 1.31 / 2.21 ms |
| Game thread, average / 1% low | 0.58 / 1.22 ms | 0.65 / 1.49 ms |
| · draw list | 0.41 / 0.74 ms | 0.52 / 1.03 ms |
| · submit | 0.16 / 0.48 ms | 0.11 / 0.43 ms |
| · CPU players, per tick | 0.05 / 0.28 ms | 0.09 / 0.48 ms |
| · simulation, per tick | 0.008 / 0.028 ms | 0.009 / 0.040 ms |

The GPU takes most of the frame in both, so the extra processor time does not show in the frame rate. Both are far under the budget of 6.9 ms.

Offscreen, 2560x1440, waiting for the GPU after each frame:

| | Rust | Blood |
|---|---:|---:|
| Frame, average / 1% low | 2.59 / 4.73 ms | 3.19 / 5.86 ms |
| 1% low, three runs | 189, 211, 216 fps | 171, 181, 161 fps |
| GPU, average | 1.55 ms | 1.92 ms |

Here Blood is slower, by about 19% on 1% lows. Part of it is GPU time, which varied by up to 14% between runs of one
version. The cause was not looked into. `--opt 3 --lto thin` made no clear difference to Blood.

## Parts of the game

| | Rust | Blood |
|---|---:|---:|
| One tick, random play, median | 0.53 µs | 0.61 µs |
| One tick, worst case, median | 2.55 µs | 3.6 µs |
| Rollback of 8 ticks, median / 99% | 21 / 31 µs | 20 / 35 µs |
| Preparing the picture of a match, median / 99% | 288 / 425 µs | 432 / 607 µs |
| Mixing music and 64 voices | 1.3% of real time | 1.2% |
| Synthesising every sound at launch | 0.42 s | 0.50 s |
| Launch to ready | 1.26 s | 1.20 s |

## Memory and processor

| | Rust | Blood |
|---|---:|---:|
| Peak memory, match in a window | 418 MB | 458 MB |
| Memory at the title screen | 427 MB | 467 MB |
| GPU memory, match in a window | 616 MB | 726 MB |
| Processor, match in a window | 0.45 core | 0.51 core |
| Processor, title screen | 0.30 core | 0.51 core |
| Threads | 12 | 20 |
| Match state | 2608 bytes | 2600 bytes |

Offscreen, the Rust version peaks higher (405 MB against 257 MB) but then settles at 68 MB, against 254 MB for Blood.

## Builds

Wall time. "Cold" starts without any cache, but with the sources of the dependencies already downloaded.

| | Rust | Blood |
|---|---:|---:|
| Dev, cold | 53.5 s | 6.8 s |
| Dev, after a change in `sim` | 4.5 s | 1.7 s |
| Dev, after a change in `game` | 3.0 s | 1.7 s |
| Release, cold | 42.7 s | 13.0 s |
| Release, only our own code | 23.4 s | 13.0 s |
| Release, after a change in `sim` | 23.1 s | 2.2 s |
| Release, after a change in `game` | 17.1 s | 2.0 s |
| Nothing to do | 0.1 s | 0.5 s |
| Type check only, after a change in `sim` | 1.4 s | 3.1 s |
| Processor time, release, cold | 179 s | 60 s |
| Peak memory, release, cold | 1.8 GB | 0.9 GB |
| Size of the caches, dev / release | 1621 / 716 MB | 184 / 165 MB |
| Executable, without debug symbols | 8.9 MB | 10.5 MB |

- Cold builds are not quite like for like: Rust compiles wgpu and its shader compiler, while Blood links a ready-made
  wgpu-native. "Only our own code" is the fairer line.
- Rust also had an incremental optimised profile, `play`: 1.8 to 5.5 s after a change in `sim`, about 1 s in `game`. For
  day-to-day work, the gain is therefore smaller than the release lines suggest.

## Code

62,944 lines of Rust, tests included, became 71,303 lines of Blood and C. Blood has no equivalent of several libraries, so the port
also holds the rollback of GGRS, a RON reader and writer, exact trigonometry, and thin C layers over SDL3 and wgpu-native.

## What Blood does worse

- When the graphics device is lost, wgpu-native 29 usually aborts the game, where the Rust version started the GPU again.
- Six takes of voices have a different noise, from last-bit differences in the maths library.
- The game only builds on Linux x86-64 for now, and Blood is an early pre-alpha.
