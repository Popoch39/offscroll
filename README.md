<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="design/brand/logo/offscroll-stacked-on-ink.svg">
  <img src="design/brand/logo/offscroll-stacked-on-paper.svg" alt="Offscroll" width="440">
</picture>

### Stay on the page.

A platform fighter painted in living ink, on an engine written from scratch in [Blood](https://github.com/anomalyco/blood).

![Blood 0.0.23](https://img.shields.io/badge/Blood-0.0.23-CC2A13)
![Rendering: wgpu](https://img.shields.io/badge/rendering-wgpu-141214)
![Netcode: rollback](https://img.shields.io/badge/netcode-rollback-1C7A64)

[Play](#play) · [Fighters](#fighters) · [Controls](#controls) · [Under the hood](#under-the-hood) · [Art](#art)

</div>

[![Trailer: Ghanta rings Brame off the page, Zibel lands a combo of 23 hits with its frame data, and Brame's sword turns the world to its negative](docs/images/trailer.webp)](docs/video/trailer.mp4)

<div align="center"><sub><a href="docs/video/trailer.mp4">Watch it with sound</a>. Every picture and every sound comes from the game.</sub></div>

![Zibel the ermine and Ghanta the buffalo fight across a torn scroll](docs/images/key-art.webp)

Every fighter is a brush, and every hit leaves a mark. Damage makes you easier to launch. Get launched far enough and
you leave the scroll: past the edge of the paper, the world turns to its negative, and you are out of the picture.

![A real match: Ghanta juggles Zibel with her bell, then knocks her off the scroll in negative](docs/images/match.webp)

<div align="center"><sub>Captured from the game: two level 9 CPUs on Unfinished Scroll.</sub></div>

## What is in the game

- **Three complete fighters**, each with a full moveset, four throws, a Final Smash and eight palettes.
- **Versus for two to four**, players or CPUs from level 1 to 9, on three stages, each with its original layout and
  three competitive forms: flat, 2 platforms, 3 platforms.
- **Online with rollback**: host a match, or join one by address.
- **A real training mode**: hitboxes and hurtboxes, startup, active and recovery frames, true combo counter, slow
  motion, frame advance, and a dummy that can crouch, shield, DI and tech. Teach it up to five recordings, choose what it
  does on the first frame after hitstun, shieldstun, a knockdown or a ledge, and save a situation to come back to it with
  one button.
- **Combo trials**: twelve combos each for Zibel, Ghanta, Brame and Istra, from the first link to the wildest, with a
  demonstration to watch and every step on screen.
- **Move lists** in the pause menu: every move with your own buttons, its damage and its startup, and what makes each
  fighter different.
- **Replays** that check themselves, tick by tick, against the original match.
- **Deep movement and defence**: dash dancing, short hops, fast falls, wavedashes, parries, directional influence, techs,
  ledge options and edgeguarding.
- **Controller first**, with a full keyboard layout, a shared keyboard for two, and every button remappable.

| ![Title screen](docs/images/title.webp) | ![A finishing hit turns the world to its negative](docs/images/knockout.webp) |
|:---:|:---:|
| **Title screen** | **The hit that will KO** |
| ![Four fighters on Drifting Raft](docs/images/four-players.webp) | ![Training mode with hurtboxes and a frame meter](docs/images/training.webp) |
| **Four players on Drifting Raft** | **Training mode** |

## Fighters

<table>
<tr>
<td width="33%"><img src="docs/images/zibel.webp" alt="Zibel, an ermine whose tail is a brush"></td>
<td width="33%"><img src="docs/images/ghanta.webp" alt="Ghanta, a buffalo with a temple bell on a rope"></td>
<td width="33%"><img src="docs/images/brame.webp" alt="Brame, a stag king with a greatsword mended with gold"></td>
</tr>
<tr>
<td valign="top">

**Zibel, the Ermine Scribe**

Light, quick, and always in your face. Her tail is her brush, so every tail attack leaves its stroke in the air.

*Signature*: each different move that lands paints one stroke of her seal. After four, a smash or a special stamps it
for extra damage.

*Weakness*: anything that catches her.

</td>
<td valign="top">

**Ghanta, the Ferrywoman**

Huge, heavy, and dangerous from far away. She swings a temple bell on a rope.

*Echo*: every bell hit rings again where it landed.

*Weakness*: a large body that is easy to juggle, slow movement, and a hook that leaves her open when it misses.

</td>
<td valign="top">

**Brame, the Mended King**

A stag with a greatsword, neither light nor heavy. Quick, clean cuts lead into each other, and his blade comes apart along its golden seams for
the smashes.

*The Bellow*: a roar that shrugs off light hits and sends projectiles back.

*Weakness*: no projectile, and smashes that lose their strength at the tip.

</td>
</tr>
</table>

## Play

From the version after 0.1.0, each [release](https://github.com/Popoch39/offscroll/releases) has a download for Linux
x86-64, for Macs with Apple silicon (macOS 15 or later) and for Windows 10 or 11. Unpack it and start `offscroll`. The
game is not signed by a known publisher, so the first start needs your permission: on a Mac, *System Settings > Privacy &
Security > Open Anyway*; on Windows, *More info > Run anyway*.

To build it from source on Linux, you need [Blood](https://github.com/anomalyco/blood) 0.0.23, Clang 19 or later, the
[SDL3](https://github.com/libsdl-org/SDL) library, and a GPU with up-to-date Vulkan drivers.

```sh
git clone https://github.com/Popoch39/offscroll.git
cd offscroll/blood
tools/fetch_wgpu.sh                 # once per clone: the graphics library
blood pkg fetch                     # once per clone: the PNG reader
blood build game.main -o out/game
out/game
```

On Arch Linux, `sudo pacman -S sdl3` installs SDL3. [`blood/README.md`](blood/README.md) covers the Mac.

Skip the menus and watch two CPUs fight:

```sh
out/game --match zibel:cpu9,ghanta:cpu9,stage=raft
```

`--help` lists everything else: replays, screenshots and benchmarks.

## Controls

Defaults, all of which can be changed in **Options**. Keys are given for QWERTY; the game shows the right letters on AZERTY.

| Action | Controller (Xbox names) | Keyboard |
|---|---|---|
| Move | Left stick | `W` `A` `S` `D` |
| Attack | `A` | `J` |
| Special | `B` | `K` |
| Jump | `X` or `Y` | `Space`, `I` or `O` |
| Shield, dodge | `LT` or `RT` | `L` |
| Grab | `LB` or `RB` | `U` |
| Smash attack | Right stick | Arrow keys |
| Tilt instead of dash | Tilt the stick | Hold `Left Shift` |

## Under the hood

No engine, no imported art, no recorded sound. The fighters are painted by our own brush engine, and the
music and effects are synthesised by the game.

- **Deterministic simulation** at a fixed 60 ticks per second. The same inputs always give the same match, which is what
  rollback, replays and tests stand on.
- **Uncapped rendering** of matches, which interpolates between ticks. The budget is 144 fps in 1% lows at 2560x1440, with four
  fighters, on integrated graphics.
- **Ink in the shader**: textures store how much light ink and pigment let through, so a new palette costs nothing.
- **Hitboxes from the animation**: the picture and the hitbox come from the same clip and cannot drift apart.
- **Moves are data**: frames, hitboxes and knockback live in [`data/fighters`](data/fighters).

```mermaid
flowchart LR
    sim[sim<br>rules and physics] --> input & ai & net & audio & content
    draw[draw<br>quads and brushes] --> rig[rig<br>animation] --> content
    content --> view[view<br>camera, effects, HUD]
    draw --> render[render<br>wgpu]
    input & ai & net & audio & view & render --> game[game<br>window and menus]
```

| Read | For |
|---|---|
| [`docs/architecture.md`](docs/architecture.md) | The packages, their boundaries and their contracts |
| [`docs/mechanics.md`](docs/mechanics.md) | Every formula, constant and frame window |
| [`docs/benchmarks/rust-vs-blood.md`](docs/benchmarks/rust-vs-blood.md) | How this version compares with the former Rust one |
| [`assets/README.md`](assets/README.md) | How the art is baked into the game |
| [`design/living-ink`](design/living-ink) | The art direction and its sources |

```sh
cd blood
blood check && blood lint
blood test --release --timeout 400            # mechanics to the exact frame, determinism, rendering
blood build game.main -o out/game             # optimised, and rebuilt in about two seconds
out/game --bench 20                           # frame times, with 1% lows
```

## Art

<table>
<tr>
<td width="33%"><img src="docs/images/poster.webp" alt="Offscroll poster"></td>
<td width="33%"><img src="docs/images/slogan-page.webp" alt="Stay on the page"></td>
<td width="33%"><img src="docs/images/slogan-picture.webp" alt="Hit them out of the picture"></td>
</tr>
</table>

Everything is in the [brand kit](design/brand), in full resolution: [key art and poster](design/brand/key-art),
[logos](design/brand/logo), [store capsules](design/brand/steam), [social pictures](design/brand/social) and the
Offscroll Brush [font](design/brand/fonts).

## Status

Offscroll is in early development, and the balance, the art and the roster are still moving. The
[changelog](CHANGELOG.md) lists what each version brings. Found a bug?
[Open an issue](https://github.com/Popoch39/offscroll/issues).
