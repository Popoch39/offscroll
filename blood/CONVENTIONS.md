# Writing Blood here

One package per directory, listed in `workspace.blood`; `../docs/architecture.md` says what each one owns. The game was ported
from Rust, so types and functions keep the names of the former crates: `sim::state::Fighter::grounded` is
`sim.Fighter.grounded`. Comments that compare with Rust refer to the last Rust version, in the git history before the port.

## Rules

- No heap allocation in a tick or a frame: reuse buffers (`.clear()`), and prove it with `std.perf.heap_allocs()` in a test.
- Whatever feeds the simulation or the baked capsules takes its trigonometry from `num`, never from `std`: the same bits on
  every machine.
- C stays in `render/shim_gpu.c`, `platform/shim_sdl.c` and `net/shim_names.c`. The first two only flatten descriptors,
  callbacks and unions, the last one runs the system's resolver in a thread.
- Everything builds for Linux, macOS and Windows: no `/proc`, no glibc extension, and a `Link` for each system in
  `package.blood`. `blood build game.main --emit ir --target x86_64-pc-windows-msvc -o <folder>` (or
  `aarch64-apple-darwin`) checks the Blood side from Linux. Only the release workflow compiles the C side.
- A package that uses one with C sources needs `allow_ffi: true` on its `Dep`, otherwise the C is not linked.
- An executable must be the `entry` of its own package, otherwise `blood build` answers `unsupported generics`. Tools live in
  `tools/<name>/` (package `tool_<name>`, function `tool_<name>.main`) and run from this directory.
- Only `main` and tests can provide host services. Library functions declare `needs { .. }`.
- Split files over about 800 lines by topic. Comments say why.

## Traps

- **Silent copies**: `let x = list[i]` clones a value that holds a `Vec`, and so does indexing through a call that returns a
  view, as in `current_move(..).hitboxes[i]`. Bind a view first: `let mv: view MoveDef = ..`.
- What `if x is .Some(y)` binds is a copy that cannot be changed. To edit it: `let z = y`, change `z`, write it back.
- One file that does not parse blocks the check and the tests of the whole workspace.
- Test files share the namespace of their package, so private names collide.
- A type that owns a C handle, a thread or a socket is a `linear struct`, like `Window`, `Renderer` or `Lobby`: `blood check`
  then refuses every path that forgets to close it, also after an error. Write `defer (move x).close()` right after opening
  it, or `errdefer` when the function returns it.

## From Rust to Blood

| Rust | Blood |
|---|---|
| `x.saturating_sub(y)` on u8/u16 | `num.sat_sub_u8(x, y)`, `num.sat_sub_u16` (u32/u64/i32 have it in std) |
| `a.min(b)` on integers | `std.num.min(a, b)`, `std.num.max` (floats have the methods) |
| `f32::signum`, `to_degrees`, `to_radians`, `libm::*` | `num.*`: bit-exact ports. Add the missing ones to `num/` as bit-exact ports |
| `u128` | `[u8; 16]` or two `u64` |
| labelled `break` / `continue` | a flag, or a helper function that returns |
| `(a..b).rev()` | `while`, or `let i = b - 1 - k` |
| local closure `let f = |x| ..` | a private function. Closures are only allowed as call arguments: `xs.any { x => .. }` |
| `let f = &mut state.fighters[i]` | a `mut` parameter of a helper, or write `state.fighters[i].x = ..` each time. For Copy types: copy, edit, write back only if nothing else writes it meanwhile |
| two `&mut` into one array | copy one out, or pass the whole array and two indices |
| slice patterns, const generics, `const fn` | indexing, one function per size, plain `const` |
| `option.map(|x| ..)` | `.map({ move x => .. })`, or `if o is .Some(x)` / `let .Some(x) = o else { .. }` |
| tuple as a field default | a call: `span(3, 17)` |
| `x as f32`, `x as u8` | `x.to_f32()`, `x.to_u8()`: floats saturate like Rust, integers keep the low bits |
| `1e-6` in an f32 slot | write `0.000001` if the checker refuses the exponent |
| calling a function pointer field | `let g = t.f` then `g(x)` |
| integer overflow | traps in every build, like Rust's dev profile. Use `wrapping_*` where Rust does |

