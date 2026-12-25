# Architecture

A Blood workspace, in `blood/`. The simulation knows nothing about the rest. The renderer knows nothing about the game.

```
sim ──────────┬─> input, ai, net, audio
draw ─> rig ──┴─> content ─> view ─┐
draw ─> render ─> platform ────────┴─> game
```

| Package | Owns | Must not contain |
|---|---|---|
| `sim` | Match rules, physics, combat. `step(data, mut state, inputs, mut events)` | I/O, clocks, allocation in `step`, std trigonometry |
| `draw` | Atlas metadata, `DrawList` of quads in painter's order, brush state, text layout | GPU calls, game rules |
| `rig` | Clips, pose sampling, spring chains, each fighter's puppet (joints and paint order) | Match state |
| `content` | Reads `data/` and `assets/`, validates, bakes capsules per tick into `sim.GameData` | Rendering |
| `input` | Bindings, dead zones, device state to `sim.Input`, menu navigation | SDL |
| `ai` | CPU players that read the state and return an `Input` | Cheating: it sees the state with a reaction delay |
| `net` | Lobby, who can join it, rollback (a port of GGRS), save, load, advance | Rendering, SDL |
| `audio` | Synthesised sounds and music, one sound set per fighter, mixer, event to sound mapping | SDL |
| `render` | wgpu-native device, pipelines, post effects, offscreen capture | Game rules, SDL |
| `view` | Interpolation, camera, particles, trails, HUD, debug overlays | GPU calls, writes to the match state |
| `platform` | SDL3: window, events, gamepads, sound device | Game rules, decisions |
| `num` | Bit-exact maths | |
| `ron` | RON reader and writer | |
| `game` | Main loop, menus, training mode, benchmark | Rules |

`data/` holds text written by hand or generated (RON). `assets/` holds baked binaries. `tools/bake` turns
`design/living-ink/src` into both and can be run again at any time. Nothing at runtime reads `design/`.

## Conventions

- **Simulation space**: Ultimate units, Y up, origin at the centre of the main floor. Angles in degrees, counter-clockwise.
- **Paint space**: the art's units, Y down, X along the facing, feet at (0, 0). Degrees, clockwise on screen.
  `rig.PAINT_PER_UNIT = 48.0`: `sim = (x / 48, -y / 48)`. The view draws everything, stage included, in paint space.
- **Frames**: the first tick of an action is frame 1. A clip is sampled at `frame - 1` ticks from its start.
- `sim.pose(fighter, def)` is the only link from a state to an animation, for hurtboxes and for drawing.
  Hitboxes come from the same clips, so the picture and the hitbox cannot drift apart.
- **Throws**: `MoveDef.carry` holds the victim's place, grip and turn for each frame until the release, built from the
  `holds` of the data file. The `carried` clip has one pose per direction: its frame is the turn, 5 degrees a frame.
- **Ink**: atlas texels store R = alpha * ink transmittance, G = alpha * pigment transmittance, B = alpha. Colour is
  resolved in the shader, so palettes cost nothing.

- **Effects**: `tools/fx/film.sh` films each effect on a staged scene, and `tools/fx/index.html` (served by
  `tools/clips/serve.mjs`) plays the videos and reloads them. What a hit throws hangs while its fighters are frozen, then
  flies off with the victim: `view.Beat`.
- **Contacts**: what touches without hurting has a direction of its own, in `view/contacts.blood`: a grab shuts, a broken grab
  parts, a ledge pulls down, a tech lies flat, a guard stands up, an armor splits the blow. No ring and no even burst.
  `game/feel.blood` holds the rumble of every event, from the weakest to the strongest. A controller plays one thing at a
  time: only the strongest of a tick is kept, and a contact never cuts a stronger rumble short. Tests hold the order.
- **Meteor smashes**: `sim.Event.Hit` says whether a hit is one, and whether its victim stood on the ground, as the launch alone does
  not tell. In the air or on the ground, a spike then has the same signature for every fighter: a dry crack and a drop in the bass
  (`Sound.Meteor`, `Sound.MeteorGround`) under a sound of its own (`Kit.spike`), strokes that all go down (`view/meteors.blood`), a
  straight shake, and a rumble between the same blow and a KO. Tests hold that order, and a KO keeps its own signal on top.
  `tools/spikes/film.sh` films them with their sound, next to the same move where it does not spike.
- **Written strokes**: some of Zibel's moves cue a stroke of their own from their clip, in `view/writing.blood`: ink that spills one
  way, a stroke that climbs from the tail, a line under a low kick, a tall letter. `Paint.is_written` then leaves out the usual slash.
- **Motion**: hitboxes and hurtboxes come from the clips alone. What makes a body supple is added when it is drawn, and never
  reaches the simulation: `rig.Supple` gives a weight to each part of a fighter its player controls, `rig.Limp` to those of a
  thrown one, `rig.Bow` bends limbs behind their swing, and `Pose.blend` joins two animations from the hips outward. All of
  it firms up on active frames, so that the limb covers its hitbox. `view.Life` is what a fighter does on its own: it watches
  the nearest opponent, blinks, slumps with its percent, and plays the clips of `data/clips/<fighter>_life.ron` (two gestures
  for a long wait, one reaction to a stock taken, one to a return from far away, and the entrance while the match counts down,
  which any input ends). Only in the actions of `view.watches`: it is gone on the first frame of any other. The same file
  has the clips of the menus, which `game.Portrait` plays: `versus` before a match, and the victories `win_a` and `win_b`, each
  followed by its loop, `win_a_on` or `win_b_on`. `rig.Neck` and `rig.Sag` say how each skeleton turns its head and gives in to
  fatigue, and a test keeps the drawn head and trunk close to their hurtboxes. `lo: 1` in a clip of Brame says
  that he barely holds his sword: it hangs and drags under its own weight, and never goes under the floor.
  `tools/motion/film.sh` films the same inputs before and after a change, and `tools/motion/index.html` plays both side by side.
- **Reactions**: `sim.Reaction` keeps where the last blow landed, which side it came from and where it sends its victim, and
  `sim.pose` turns it into one of the 28 clips of `data/clips/<fighter>_hurt.ron`: 6 for light blows and 8 for strong ones, each
  in two versions that take turns. Hurtboxes follow the clip, so a pose decides whether the next blow of a combo lands: keep the
  body where the fighter stands, and run the tests of `content` and `game` after a change. The whole body leans away from the
  blow, and a strong one takes it off its feet. `tools/blows/film.sh` films every blow.
- **Combo trials**: `data/routes/<fighter>.ron`. Write the name, the level, the tip, the start, `ko` and the steps by hand, then
  `blood run tool_combo_lab.main --release -- solve <fighter>`, from `blood/`, finds the demonstration and the damage. `plant`
  is how many quills Istra throws behind her before the first attack, and all the quills of one pull count as one attack. Run it
  again after a change of frame data: a test replays every demonstration. `explore <fighter index> <length>` searches for new
  combos in real matches. `view.Attempt` judges a try. Routes are not in `sim.GameData`, so they do not change its fingerprint.
- **Training lab**: the dummy is `ai.Dummy`. `ai/take.blood` holds what it was taught, always as if it faced right, in buffers
  made once. `ai/reply.blood` holds what it answers: on each tick it tries its reply on a copy of itself with the real rules
  (`ai.Lab`), and only presses when the reply comes out, so it needs no table of frames and a change of frame data costs
  nothing. `game.Situation` is a copy of the match state and of `ai.DummyMind`, all but its luck: otherwise a random
  recording would be the same one after every reload. A new state that lives outside `sim.MatchState` would be missing from it.
  `game/lab_tests.blood` proves the first frames against the rules, and prints them with `--show-output`.
- **Move lists**: `game/move_list.blood` reads names, damage and startup in `sim.GameData`, and buttons in the player's bindings.
  Only the prose is written by hand, in `data/fighters/<fighter>.ron`: `style` for the mechanic and the weakness, `about` for
  each special. It goes to `content.FighterLook`, outside the fingerprint, and never quotes a number of the frame data.
- **Music**: `music` in a stage file names its battle music (`audio.Track.named`), the same in every form. A piece is a
  `Style`: tempo, metre, key, scale, players, phrases and form, in `audio/score*.blood`. From `blood/`,
  `blood run tool_sounds.main --release -- <folder> 2 music` writes two minutes of each, from the beginning and around the
  return of the form. After a change, `audio/track_tests.blood` checks that all are equally loud.
- **Music that follows the match**: on every tick `audio/mood.blood` reads a `Mood` in the match state, and one atomic takes
  it to the audio thread. The band turns to it only when a phrase of two bars begins. Level 1 is the score as written; the
  `layers` of a `Style` say who joins or leaves at the others, with a `gain` that keeps them all equally loud, `last_form` is
  the variation of the last stock and `cadence` the end. A change waits 8 ticks, the longest rollback, before it is sent. Only
  the hush does not wait. `audio/places.blood` holds what each stage answers to a KO, a long combo and a return from very far.
  From `blood/`, `blood run tool_sounds.main --release -- <folder> 0 reactive` writes a short match per stage with the times
  of what to listen for. After a change of score, `audio/reactive_tests.blood` checks the bars, the loudness and the cadence.
- **HUD**: `blood run tool_hud_sheet.main --release -- <folder>`, from `blood/`, draws the damage plates and the timer at every stage of a match.

## Startup and what is kept

The game is on screen in about 130 ms. What makes it so, in `game.run_window`:

- Side by side: the data files with one task per fighter, the graphics card (`render.Studio`, which needs no atlas), and on
  Linux the search for controllers. `Renderer.open` then brings the atlas into the studio. While the atlas is read, the
  workers measure how far the two fighters of the title page reach (`game.Reaches`), which frames their portraits.
- Behind the first page: the sounds, the fingerprint that replays carry, then the numbers that online play compares
  (0.15 s), then the reach of everything else that the menus show (0.2 s). A page that opens before its turn measures what it
  shows by itself. An animation that a page starts to show goes in `game/reach.blood`: a test finds the ones left out. The sound is silent until `audio.deliver`.
- `atlas.bin` (47 MB) holds the pages compressed to BC7, without their empty tiles. A release carries it in `assets/`
  instead of the PNG files: `tools/package.sh` makes it with `game --pack-atlas`, and it only suits the `atlas.ron` of the
  same archive. In a checkout, which must not have one there, the first launch with new pictures makes
  `atlas-<key>.bin` in `cache_dir()`. The key follows what the PNG files hold, so all the copies of the source with the
  same pictures share one file, and the picture tools read it too (`tool_render_scene.pages`). The last three written are
  kept.
- `cache_dir()` also keeps `sounds.bin` (90 MB), which holds every sound, is mapped rather than read, and follows the
  executable. The first launch of a build makes it behind the first page, and plays no sound until then. The game can
  always make again what is in this folder.
- A change to `render/bc7.blood` or `render/atlas_image.blood` that gives other bytes needs another `VERSION` there.

The graphics card must read BC7, as every desktop one does. Vulkan is tried alone first, except on macOS: loading OpenGL
beside it takes 30 MB. `WGPU_BACKEND` still decides when it is set.

Each quad is drawn by one of three pipelines (`render.brush_of`), in painter's order. A list that switches between them
often costs the processor more, so draw effects of one kind together.

## How often a frame is drawn

`App.frame_limit` decides, before each turn of `game.loop_window`. A match that moves, online or not, is drawn as often as the
player's own limit allows, and by default there is none. Anything else (menus, results, a local pause, a frozen training) is
drawn no more often than the display shows, unless the player asks for less: 60 times a second at least, and 240 when the
display does not tell its rate. The rate is read again on each of these turns, because the window can move to another display.

## Who can play together online

Not only identical executables: a guest joins when its `net.Identity` agrees with the host's on three numbers. The host
checks them in this order, and the guest reads why it was refused.

| Number | Covers | Changes |
|---|---|---|
| `net.PROTOCOL` | Packets, what they mean, the lobby, the rollback | By hand: raise it with any of these |
| `content.data_hash()` | Every number of `sim.GameData` | By itself, with `data/` or the baking |
| `net.simulation_print()` | What the code does with these numbers, on this machine | By itself, with the rules, the compiler or the processor |

The simulation print is the state hash of reference matches, taken every 20 ticks: on each stage, four players driven by
a fixed seed fight for a minute, and all the fighters take turns. A test checks that they go through most moves and
states, but not all: what they miss is caught during a match, when the sessions compare their states (`Error.Desync`).
A build that only changes the pictures, the sounds, the menus or the CPU players keeps its three numbers.

Every packet starts with the protocol of its sender. The first bytes of `Join` and the whole of `Refuse` are the same in
every protocol, so a host can answer any version in its own format: see `net/wire.blood`. The games up to 0.2.0 speak
protocol 2 and do not know this: as guests they read that the host runs another version, but as hosts they do not answer
newer guests at all.

`game --identity` prints the three numbers without a window. The release workflow compares those of the three systems
before it publishes.

## Contracts between packages

The main functions of each package, all public. `blood map --sig 'view.*'` lists the rest.

```blood
// sim
fn new_match(data: GameData, setup: MatchSetup) -> MatchState
fn step(data: GameData, mut state: MatchState, inputs: [Input; 4], mut events: Events)   // one tick, no allocation

// draw
fn DrawList.begin(mut list: DrawList, seen: View)   // reused every frame, keeps its capacity. View { center, zoom, size (pixels), time }
fn DrawList.vertices(list: DrawList) -> [Vertex] from { list }   // 4 per quad, @repr(C), sent to the GPU as they are
fn DrawList.sprite(mut list: DrawList, atlas: Atlas, part: PartId, at: [f32; 2], angle: f32, scale: [f32; 2])
fn DrawList.ribbon(mut list: DrawList, atlas: Atlas, part: PartId, points: [[f32; 2]], u: [f32; 2], width: f32 -> f32)
fn DrawList.ribbon_cut(mut list: DrawList, atlas: Atlas, part: PartId, points: [[f32; 2]], u: [f32; 2], width: f32 -> f32)   // same as ribbon, for ropes cut to length
fn DrawList.patch(mut list: DrawList, atlas: Atlas, part: PartId, grid: [u64; 2], area: [f32; 4], f: (f32, f32) -> [f32; 2])
fn DrawList.stroke(mut list: DrawList, rows: [StrokeRow], seed: f32, tone: f32)
fn DrawList.shape(mut list: DrawList, mode: Mode, at: [f32; 2], half: [f32; 2], angle: f32, extra: [f32; 3])   // drop, bloom, glint, smoke, splat, shock
fn DrawList.screen(mut list: DrawList, mode: Mode, height: [f32; 2], repeat: f32, seed: f32)   // paper, mist
fn DrawList.fill(mut list: DrawList, color: [f32; 3])
fn DrawList.circle(mut list: DrawList, at: [f32; 2], radius: f32, color: [f32; 4])
fn DrawList.capsule(mut list: DrawList, a: [f32; 2], b: [f32; 2], radius: f32, color: [f32; 4])
fn DrawList.line(mut list: DrawList, a: [f32; 2], b: [f32; 2], width: f32, color: [f32; 4])
fn DrawList.text(mut list: DrawList, atlas: Atlas, text: str, at: [f32; 2], size: f32, align: Align) -> f32   // glyph parts are named "t.<char>"
fn Atlas.parse(text: str) -> Atlas fails { Bad }   // from assets/atlas.ron
fn Atlas.part(a: Atlas, name: str) -> Option<PartId>
fn Atlas.get(a: Atlas, id: PartId) -> view Part from { a }
fn Atlas.glyph(a: Atlas, c: u32) -> Option<PartId>

// rig
fn Limp.new() -> Limp
fn Limp.stiffen(mut limp: Limp)
fn Limp.step(mut limp: Limp, mut pose: Pose, velocity: [f32; 2], slack: f32, dt: f32)   // drawing only: limbs that lag behind a thrown body. The hurtboxes follow the clip
fn Rig.flaws(r: Rig, clip: ClipId) -> Vec<str>
fn Rig.parse(text: str) -> Rig fails { Bad }
fn Rig.extend(mut r: Rig, text: str) fails { Bad }   // hand-written clips on top of the generated ones
fn Rig.clip(r: Rig, name: str) -> Option<ClipId>
fn Rig.clip_info(r: Rig, clip: ClipId) -> view ClipInfo from { r }
fn Rig.clips(r: Rig) -> [NamedClip] from { r }
fn Rig.sample(r: Rig, clip: ClipId, tick: f32, mut out: Pose)
fn Rig.keep_above(r: Rig, mut pose: Pose, ground: f32)   // drawing only: no part of a thrown body sinks into the floor
fn Rig.hurtboxes(r: Rig, pose: Pose, mut out: Vec<Hurtbox>)   // paint space, constant count
fn Rig.point(r: Rig, pose: Pose, name: str) -> Option<[f32; 2]>   // "near", "far", "tail", "foot", "body", "head"...
fn Rig.trace(r: Rig, clip: ClipId, name: str) -> Option<Vec<[f32; 2]>>   // a swinging point on each frame, springs included
fn Rig.check(r: Rig, atlas: draw.Atlas) fails { Bad }
fn Puppet.new(r: Rig, atlas: draw.Atlas) -> Puppet
fn Puppet.step(mut p: Puppet, r: Rig, pose: Pose, motion: Motion, dt: f32)
fn Puppet.snap(mut p: Puppet)
fn Puppet.draw(p: Puppet, r: Rig, atlas: draw.Atlas, pose: Pose, mut list: draw.DrawList)   // opacity and position come from the draw list

// content
fn FighterLook.sample(l: FighterLook, pose: sim.Pose, mut out: rig.Pose)   // the picture the hitboxes were baked from
fn load(root: str) -> Content needs { std.sys.Fs } fails { Error }   // the error names the file and the field

// input
fn Bindings.read(b: Bindings, pad: PadState, keys: KeyState) -> sim.Input

// ai
fn Cpu.new(level: u8, seed: u64) -> Cpu   // level 1 to 9
fn Cpu.copy_from(mut c: Cpu, other: Cpu)
fn Cpu.think(mut c: Cpu, data: sim.GameData, state: sim.MatchState, me: u8) -> sim.Input

// audio
fn Mixer.release(move m: Mixer)
fn Mixer.fill(mut m: Mixer, mut stereo: [f32])
fn Mixer.track(m: Mixer) -> Option<Track>   // the music that plays now
fn Mixer.mood(m: Mixer) -> Mood   // how it plays now: what was asked waits for the next phrase
fn mixer(sample_rate: u32) -> (Control, Mixer) needs { std.tasks.Tasks }   // Control: main thread. Mixer: audio thread, no lock, no allocation
fn silent_mixer(sample_rate: u32) -> (Control, Mixer, std.sync.Sink<Bank>)   // plays once `deliver` gives the recordings
fn deliver(move ready: std.sync.Sink<Bank>, move bank: Bank)   // from any thread
fn Control.release(move c: Control)
fn Control.cues(mut c: Control, def: u64, names: [str])   // names behind Event.Cue
fn Control.events(mut c: Control, data: sim.GameData, state: sim.MatchState, events: [sim.Event])   // after every tick, even with no events
fn Control.chains(mut c: Control, hits: [u16; 4])   // before events: each move of a combo plays a higher note
fn Control.play(mut c: Control, sound: Sound)
fn Control.pick(mut c: Control, fighter: str)   // fighter confirmed on the select screen
fn Control.cheer(mut c: Control, fighter: str)   // winner's animation starts on the results screen
fn Control.music(mut c: Control, track: Option<Track>)   // a cadence under way ends first. Then `events` sets the mood
fn Control.mood(mut c: Control, mood: Mood)   // for tools and tests, outside a match
fn Control.volumes(mut c: Control, volumes: Volumes)
fn Control.silence(mut c: Control)   // when leaving a match

// render
fn Screen.destroy(move s: Screen) needs { Gpu }
fn Screen.set_present_mode(mut s: Screen, renderer: Renderer, mode: PresentMode) -> PresentMode needs { Gpu }   // returns the one really used
fn Screen.acquire(mut s: Screen, mut renderer: Renderer) -> Acquired needs { Gpu } fails { Error }   // may block, may say to skip this frame. Then: read inputs, tick, draw, paint, present
fn Screen.paint(s: Screen, mut renderer: Renderer, list: draw.DrawList) needs { Gpu }
fn Screen.present(mut s: Screen) needs { Gpu }   // may block for as long as nobody sees the window: see `Window.wait_shown`
fn Renderer.new(instance: Instance, surface: Option<Surface>, size: [u32; 2], atlas: AtlasImage) -> Renderer needs { Gpu, std.tasks.Tasks } fails { Error }
fn Studio.new(instance: Instance, surface: Option<Surface>) -> Studio needs { Gpu, std.tasks.Tasks } fails { Error }   // everything but the atlas
fn Renderer.open(move studio: Studio, size: [u32; 2], atlas: AtlasImage) -> Renderer needs { Gpu } fails { Error }
fn Renderer.time_frames(mut r: Renderer) needs { Gpu }   // before gpu_time, benchmarks only: it takes 64 MB
fn Renderer.destroy(move r: Renderer) needs { Gpu }
fn Renderer.resize(mut r: Renderer, size: [u32; 2])
fn Renderer.render(mut r: Renderer, list: draw.DrawList, target: u64) needs { Gpu }
fn Renderer.capture(mut r: Renderer, list: draw.DrawList) -> Image needs { Gpu } fails { Error }

// view
fn View.new(content: content.Content, state: sim.MatchState, looks: [PlayerLook; 4]) -> View
fn View.tick(mut v: View, content: content.Content, state: sim.MatchState, events: [sim.Event])   // after each simulation tick
fn View.reset(mut v: View, state: sim.MatchState)   // replay seek or training reset
fn View.meter(v: View) -> view Meter from { v }   // frame data
fn View.chains(v: View) -> [u16; 4]   // hits in a row each fighter has taken with no way out, for the sound
fn View.frame(mut v: View, content: content.Content, alpha: f32, dt: f32, size: [f32; 2], overlay: Overlay, mut list: draw.DrawList)

// net
fn Session.setup(s: Session) -> sim.MatchSetup
fn Session.settled(mut s: Session, each: (u32, [sim.Input; 4]) -> ())   // final inputs of each tick, once, for replays
fn Session.finished(s: Session) -> bool   // safe to leave: everyone saw the end
fn Session.leave(move s: Session) needs { std.sys.Net }
fn Session.advance(mut s: Session, data, local: sim.Input, ..)
fn Lobby.host(port: u16, identity: Identity, me: Player) -> Lobby needs { std.sys.Net, std.sys.Clock, std.sys.Random } fails { Error }
fn Lobby.join(address: str, identity: Identity, me: Player) -> Lobby needs { std.sys.Net, std.sys.Clock, std.sys.Random, Names } fails { Error }
fn Lobby.poll(mut l: Lobby, data: sim.GameData) -> Option<Session> needs { std.sys.Net, std.sys.Clock, std.sys.Random, Names } fails { Error }
fn Lobby.close(move l: Lobby) needs { std.sys.Net, Names }
fn Identity.new(simulation: u64, content: u64, data: sim.GameData) -> Identity   // what two games must share, not the build
fn simulation_print(data: sim.GameData) -> u64   // plays the reference matches: 0.1 s, so off the main thread

// platform
fn start_video() needs { Sdl } fails { Failed }
fn start_audio() needs { Sdl } fails { Failed }
fn start_gamepads() needs { Sdl } fails { Failed }
fn quit() needs { Sdl }
fn show_error(title: str, text: str) needs { Sdl } fails { Failed }
fn Window.open(title: str, size: [u32; 2], fullscreen: bool) -> Window needs { Sdl } fails { Failed }
fn Window.close(move w: Window) needs { Sdl }
fn Window.set_minimum_size(w: Window, size: [u32; 2]) needs { Sdl } fails { Failed }
fn Window.show(w: Window) needs { Sdl }
fn Window.pixels(w: Window) -> [u32; 2] needs { Sdl }
fn Window.is_seen(w: Window) -> bool needs { Sdl }
fn Window.watch_frame(w: Window) needs { Sdl }   // just before Screen.present: Wayland tells when that frame was shown
fn Window.wait_shown(w: Window) -> bool needs { Sdl }   // false after a tenth of a second
fn Window.is_fullscreen(w: Window) -> bool needs { Sdl }
fn Window.refresh_rate(w: Window) -> f32 needs { Sdl }   // of the display that shows it now, 0 when unknown
fn Window.set_fullscreen(w: Window, on: bool) needs { Sdl } fails { Failed }
fn Window.start_text(w: Window) needs { Sdl }
fn Window.stop_text(w: Window) needs { Sdl }
fn Window.surface(w: Window, instance: render.Instance) -> render.Surface needs { Sdl, render.Gpu } fails { render.Error }
fn Gamepad.open(id: u32) -> Gamepad needs { Sdl } fails { Failed }
fn Gamepad.close(move g: Gamepad) needs { Sdl }
fn Gamepad.name(g: Gamepad) -> str needs { Sdl }
fn Gamepad.style(g: Gamepad) -> input.PadStyle needs { Sdl }
fn Gamepad.rumble(g: Gamepad, heavy: u16, sharp: u16, milliseconds: u32) needs { Sdl }
fn Playing.open(device: Option<u32>, rate: u32, fill: std.ffi.CFn<fn(u64, mut [f32]) -> ()>, user: u64) -> Playing needs { Sdl } fails { Failed }
fn Playing.stop(move p: Playing) needs { Sdl }
fn playback_devices() -> Vec<u32> needs { Sdl }
fn poll() -> Option<Event> needs { Sdl }
fn layout() -> input.Layout needs { Sdl }
```

`Pose.blend`, `Pose.blend_thrown` and `Pose.turn_around` are for drawing only. Whatever feeds the baked capsules uses `num`,
never `std` trigonometry, so that every machine gets the same bits. `Content.game` is hashed by a test, one number
per fighter and per stage: update the pinned one on purpose after a data change.

Signatures may gain parameters. A change that breaks another package is announced to its owner.
