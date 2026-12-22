# Living Ink: characters and animation

The chosen art direction, taken further than the still proposal in `../proposals/ink-wash/`: two fully detailed fighters, animated in real time. This is an art and motion prototype, not game code.

Open `index.html` in a browser. It works from disk, with no build and no server.

| Page | What it shows |
| --- | --- |
| `index.html` | The duel and every move, with speed, frame step, hitboxes, palettes and sound |
| `sheet.html?who=z`, `?who=g` | Character sheets, drawn by the same rig (PNG copies in `sheets/`) |
| `dev.html?scene=z.fsmash&t=20,30,31,36` | Review strips: one scene at a list of ticks |
| `src/bake/index.html?only=z.` | Contact sheet of the painted parts |
| `index.html?bench=1&fighters=4` | Benchmark at 2560x1440, result in the console |

Keys: Space play or pause, arrows step one frame, 1 to 4 speed, H hitboxes, M sound.

## Fighters

- **Zibel**, an ermine scribe. Light rushdown. Her tail is her brush, so every tail attack leaves its stroke in the air. She replaces the bird of the first proposal.
- **Ghanta**, a buffalo ferrywoman with a temple bell on a rope. Superheavy, long reach. Same character as the proposal, repainted in separate parts so everything on her can swing.

Both still need: tilts, the other aerials, grab and throws, shield, dodges, ledge moves, the remaining specials and a Final Smash.

## How the motion works

1. **Poses are data.** `src/clips/*.js` lists keys as `[tick, { parameter: value }, ease]`. One tick is one frame of frame data. `active`, `trail`, `boxes` and `fx` sit next to the keys.
2. **Startup is never blended away.** A clip starts from the current pose and reaches its own keys within a few ticks. The timing of a hit comes only from the clip.
3. **Everything loose is a spring.** Tail, scarf, hair, sash, 124 straws, beard, tags, skirt and bell rope are damped springs stepped at 240 Hz, driven by the pose and by the fighter's own speed.
4. **Strokes are recorded, not drawn.** A trail stores where the tail tip or the bell really went, and the shader dries it out from its oldest end.
5. **Hits stop the fighters, not the ink.** Hitlag freezes both bodies while drops, spikes and blooms keep moving. A KO also turns the picture into its negative.

Launch speed, decay and hitlag follow `docs/mechanics.md`. Distances are compressed to 30 paint units per Ultimate unit so launches fit the demo stage. Damage, knockback and frame data are placeholders chosen for the animation.

## Rendering

Parts are painted once by the ink engine at load, then packed in one 4096 px atlas. Each frame is one shader and one draw call. The atlas stores ink and pigment separately, so palettes and the KO negative cost nothing.

Measured on the Intel Arc 140V at 2560x1440, uncapped, waiting for the GPU after each frame, duel scene with full effects, 2400 frames:

| Fighters | Average | 1% low |
| --- | --- | --- |
| 4 | 305 fps | 200 fps |
| 2 | 423 fps | 283 fps |

The four-fighter run draws two copies of the duel on one stage. It covers animation, springs and drawing. There is no game simulation in it.
