# Architecture

Rust workspace. The simulation knows nothing about the rest. The renderer knows nothing about the game.

```
sim ──────────┬─> input, ai, net, audio
draw ─> rig ──┴─> content ─> view ─┐
draw ─> render ────────────────────┴─> game
```

| Crate | Owns | Must not contain |
|---|---|---|
| `sim` | Match rules, physics, combat. `step(&GameData, &mut MatchState, &[Input; 4], &mut Events)` | I/O, clocks, allocation in `step`, std trigonometry |
| `draw` | Atlas metadata, `DrawList` of quads in painter's order, brush state, text layout | GPU calls, game rules |
| `rig` | Clips, pose sampling, spring chains, each fighter's puppet (joints and paint order) | Match state |
| `content` | Reads `data/` and `assets/`, validates, bakes capsules per tick into `sim::GameData` | Rendering |
| `input` | Bindings, dead zones, device state to `sim::Input`, menu navigation | SDL |
| `ai` | CPU players that read the state and return an `Input` | Cheating: it sees the state with a reaction delay |
| `net` | GGRS session, save, load, advance | Rendering, SDL |
| `audio` | Synthesised sounds and music, one sound set per fighter, mixer, event to sound mapping | SDL |
| `render` | wgpu device, pipelines, post effects, offscreen capture | Game rules, SDL |
| `view` | Interpolation, camera, particles, trails, HUD, debug overlays | GPU calls, writes to the match state |
| `game` | SDL3 window, audio device, gamepads, main loop, menus, training mode, benchmark | Rules |

`data/` holds text written by hand or generated (RON). `assets/` holds baked binaries. `tools/bake` turns
`design/living-ink/src` into both and can be run again at any time. Nothing at runtime reads `design/`.

## Conventions

- **Simulation space**: Ultimate units, Y up, origin at the centre of the main floor. Angles in degrees, counter-clockwise.
- **Paint space**: the art's units, Y down, X along the facing, feet at (0, 0). Degrees, clockwise on screen.
  `rig::PAINT_PER_UNIT = 36.0`: `sim = (x / 36, -y / 36)`. The view draws everything, stage included, in paint space.
- **Frames**: the first tick of an action is frame 1. A clip is sampled at `frame - 1` ticks from its start.
- `sim::pose::pose(fighter, def)` is the only link from a state to an animation, for hurtboxes and for drawing.
  Hitboxes come from the same clips, so the picture and the hitbox cannot drift apart.
- **Throws**: `MoveDef::carry` holds the victim's place, grip and turn for each frame until the release, built from the
  `holds` of the data file. The `carried` clip has one pose per direction: its frame is the turn, 5 degrees a frame.
- **Ink**: atlas texels store R = alpha * ink transmittance, G = alpha * pigment transmittance, B = alpha. Colour is
  resolved in the shader, so palettes cost nothing.

- **Effects**: `tools/fx/film.sh` films each effect on a staged scene, and `tools/fx/index.html` (served by
  `tools/clips/serve.mjs`) plays the videos and reloads them. What a hit throws hangs while its fighters are frozen, then
  flies off with the victim: `view::particles::Beat`.
- **HUD**: `cargo run -p view --example hud_sheet -- <folder>` draws the damage plates and the timer at every stage of a match.

## Contracts between crates

```rust
// draw
pub struct Atlas;                         // parsed from assets/atlas.ron
impl Atlas { fn parse(&str) -> Result<Atlas, String>; fn part(&self, name: &str) -> Option<PartId>; fn get(&self, PartId) -> &Part; }
pub struct DrawList;                      // reused every frame, keeps its capacity
impl DrawList {
    fn begin(&mut self, view: View);      // View { center: [f32; 2], zoom, size: [f32; 2] (pixels), time }
    // public brush state: transform, alpha, to_pigment, far, dissolve, pigment (0..8), negative, pigments
    fn sprite(&mut self, &Atlas, PartId, at: [f32; 2], angle, scale: [f32; 2]);
    fn ribbon(&mut self, &Atlas, PartId, points: &[[f32; 2]], u: [f32; 2], width: impl Fn(f32) -> f32);
    fn patch(&mut self, &Atlas, PartId, grid: [usize; 2], area: [f32; 4], f: impl Fn(f32, f32) -> [f32; 2]);
    fn stroke(&mut self, rows: &[StrokeRow], seed, tone);
    fn shape(&mut self, Mode, at, half: [f32; 2], angle, extra: [f32; 3]);   // drop, bloom, glint, smoke, splat, shock
    fn ribbon_cut(...);                   // same as ribbon, for ropes cut to length
    fn screen(&mut self, Mode, height: [f32; 2], repeat, seed);   // paper, mist
    fn fill(&mut self, color: [f32; 3]);
    fn circle / capsule / line            // debug shapes
    fn text(&mut self, &Atlas, &str, at, size, Align) -> f32;                // glyph parts are named "t.<char>"
    fn vertices(&self) -> &[Vertex];      // 4 per quad, bytemuck Pod
}

// rig
pub const PAINT_PER_UNIT: f32 = 36.0;
pub struct Rig;                           // a fighter's clips and base pose
impl Rig { fn parse(ron: &str) -> Result<Rig, String>; fn clip(&self, name: &str) -> Option<ClipId>;
           fn clip_info(&self, ClipId) -> &ClipInfo;              // len, looping, trails, active frames
           fn sample(&self, ClipId, tick: f32, out: &mut Pose);
           fn hurtboxes(&self, &Pose, out: &mut Vec<([f32; 2], [f32; 2], f32)>);   // paint space, constant count
           fn point(&self, &Pose, name: &str) -> Option<[f32; 2]>; }               // "near", "far", "tail", "foot", "body", "head"...
pub struct Puppet;                        // springs of one fighter on screen
impl Rig { fn extend(&mut self, ron: &str) -> Result<(), String>;   // hand-written clips on top of the generated ones
           fn trace(&self, ClipId, name) -> Option<Vec<[f32; 2]>>;  // a swinging point on each frame, springs included
           fn check(&self, &Atlas) -> ..;  fn flaws(&self, ..) -> ..;     // missing parts, broken poses
           fn keep_above(&self, &mut Pose, ground: f32); }        // drawing only: no part of a thrown body sinks into the floor
pub struct Limp;                          // drawing only: limbs that lag behind a thrown body. The hurtboxes follow the clip
impl Limp { fn step(&mut self, &mut Pose, velocity, slack, dt); fn stiffen(&mut self); }
impl Puppet { fn new(&Rig, &Atlas) -> Puppet; fn step(&mut self, &Rig, &Pose, &Motion, dt); fn snap(&mut self);
              fn draw(&self, &Rig, &Atlas, &Pose, &mut DrawList); }   // opacity and position come from the draw list
// Pose::blend, Pose::blend_thrown and Pose::turn_around are for drawing only. Whatever feeds the baked capsules uses libm, never std
// trigonometry, so that every machine gets the same bits.

// content
pub struct Content { pub game: sim::GameData, pub atlas: draw::Atlas, pub fighters: Vec<FighterLook>, pub stages: Vec<StageLook> }
pub struct FighterLook { pub rig: rig::Rig, pub clips: Vec<rig::ClipId>, /* indexed like FighterDef::animations */
                         pub palettes: Vec<Palette>, pub title: String, pub cues: Vec<String> }
impl FighterLook { fn sample(&self, sim::state::Pose, &mut rig::Pose); }   // the picture the hitboxes were baked from. Also: timelines, portrait
pub enum ProjectileLook;  pub struct StageLook;                          // how to draw projectiles and stages
impl Content { fn hash(&self) -> u64; }   // bits of the whole GameData, pinned by a test: update the value on purpose after a data change
// The order of fighters and stages comes from data/roster.ron.
pub fn load(root: &Path) -> Result<Content, Error>;   // Error names the file and the field

// input
pub struct Bindings;  pub struct PadState;  pub struct KeyState;
impl Bindings { fn read(&self, &PadState, &KeyState) -> sim::Input; }

// ai
impl Cpu { fn new(level: u8 /* 1..=9 */, seed: u64) -> Cpu; fn think(&mut self, &GameData, &MatchState, me: u8) -> Input; }

// audio
pub fn mixer(sample_rate: u32) -> (Control, Mixer);   // Control: main thread. Mixer: audio thread, no lock, no allocation
impl Control { fn cues(&mut self, def, names: &[String]);         // names behind Event::Cue
               fn events(&mut self, &GameData, &MatchState, &[Event]);   // after every tick, even with no events
               fn silence(&mut self);                             // when leaving a match
               fn pick(&mut self, fighter: &str);                 // fighter confirmed on the select screen
               fn cheer(&mut self, fighter: &str);                // winner's animation starts on the results screen
               fn play(&mut self, Sound); fn music(&mut self, Option<Track>); fn volumes(..); }
impl Mixer { fn fill(&mut self, stereo: &mut [f32]); }

// render
impl Renderer { async fn new(&wgpu::Instance, Option<&wgpu::Surface>, size, &AtlasImage) -> Result<Renderer, Error>;
                fn resize(..); fn render(&mut self, &DrawList, target: &wgpu::TextureView); async fn capture(&mut self, &DrawList) -> Image; }
pub struct Screen;                        // the window surface. Order of a frame: acquire (may block), read inputs, tick, draw, present
impl Screen { fn acquire(&mut self, &mut Renderer) -> Result<Acquired, Error>;   // may say to skip this frame
              fn present(&mut self, &mut Renderer, &DrawList); fn set_present_mode(..) -> PresentMode; /* the one really used */ }

// view
pub struct PlayerLook { palette, tag }    pub struct Options { shake, flash }    // set from the options menu
impl View { fn new(&Content, &MatchState, &[PlayerLook; 4]) -> View;
            fn reset(&mut self, &MatchState);  fn meter(&self) -> &Meter;    // replay seek or training reset; frame data
            fn tick(&mut self, &Content, &MatchState, &[Event]);              // after each simulation tick
            fn frame(&mut self, &Content, alpha: f32, dt: f32, size: [f32; 2], &Overlay, &mut DrawList); }

// net
impl Identity { fn new(build: &str, &GameData) -> Identity; }     // build = version + hash of the sources that decide a match: same data, other code must not connect
impl Lobby { fn host(port, Identity, Player); fn join(..); fn poll(&mut self, &GameData) -> Result<Option<Session>, Error>; }
impl Session { fn advance(&mut self, &GameData, local: Input, on_tick: impl FnMut(&MatchState, &Events)) -> Result<Status, Error>;
               fn setup(&self) -> MatchSetup;
               fn settled(&mut self, each: impl FnMut(u32, &[Input; MAX_FIGHTERS]));   // final inputs of each tick, once, for replays
               fn finished(&self) -> bool; }                                           // safe to leave: everyone saw the end
```

Signatures may gain parameters. A change that breaks another crate is announced to its owner.
