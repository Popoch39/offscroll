# Pixel-art proposal: Pell and Bourdon

**World.** The Stair is a mountain so tall that weather lives below the houses, and every village on it is linked by message lines strung with paper pennants. Kites carry the news and bells wake the wind, but the oldest belfry has just collapsed.

## Pell, the kite runner (fast, light rushdown)
*A nineteen-year-old courier who fights with the kite she delivers by.*
- **Silhouette**: long legs, sharp folded collar, a braid tied with bows like a kite tail, and one big diamond. Shape language: triangles and streaming lines.
- **Palette**: teal `#159aa8` `#3fcfb8` `#a6f5cf`, coral pink `#e0306f` `#ff6a80`, paper white `#e4f0f7`, indigo hair `#3b3480`, brown skin `#b0533f`.
- **Signature mechanic, Parked Line**: she can leave the kite hanging in the air and zip to it once per airtime. While it is parked she has only short kicks, so every edgeguard is a bet.
- **Specials**: neutral *Park the Line* (place the kite, press again to zip); side *Tailwind Cut* (dashing slash, jump-cancels on hit); up *Updraft* (rises hanging from the kite, then glides); down *Reel In* (yanks the kite back, dragging foes toward her: combo starter).
- **Smashes**: forward *Leading Edge* (overhead arc, strongest at the nose); up *Loop* (full circle above); down *Low Pass* (skims both sides).
- **Spike**: down air *Nosedive*. She stands on the folded kite, and only the nose spikes.
- **Weakness**: lightest in the cast, KOs only with the kite's nose, almost no range once the kite is parked.

## Bourdon, the bell-bearer (slow, heavy bruiser)
*An old yak matriarch: the belfry fell, and she never put the bell down.*
- **Silhouette**: a shaggy hump, wide lyre horns, one huge bell. Shape language: domes and slabs.
- **Palette**: bronze `#a54a26` `#dd8a26` `#ffc84a`, plum-brown fur `#3b1a38` `#602c42` `#b8745a`, woven red `#a8202f` `#dc4530`, verdigris `#3a9280`.
- **Signature mechanic, Toll**: hits she lands, or takes on armor, make the bell hum. The crack glows brighter over three levels, and the next smash or spike spends them all on a wider, stronger shockwave.
- **Specials**: neutral *Brace* (armored stance, stores one hit as a hum level); side *Drag the Tower* (bell-first charge, armor late); up *Last Heave* (hurls the bell up and is dragged after it); down *Under the Bell* (command grab: traps a grounded foe inside and rings it).
- **Smashes**: forward *Tollgate* (bell-mouth ram); up *Carillon* (overhead swing); down *Groundswell* (slam that hits both sides).
- **Spike**: down air *Dead Weight*. The whole bell mouth spikes, but she cannot stop falling.
- **Weakness**: huge target, slow startup, and a short, predictable recovery with no hitbox below.

## Production
- **2D at runtime, 3D in the workshop.** Fighters are posed volume rigs, lit and quantised to fixed palette ramps on the native grid, then cleaned by hand. Each material has at most 6 tones, but the many materials add up to about 75 colours on Pell and 95 on Bourdon, to be trimmed in production. These pictures are raw rig output with code-drawn effects: **no frame has had that manual pass**, so expect crisper faces and hands in production.
- **Animation**: key poses on the rig, 3 to 6 drawings per attack plus one smear, held to match frame data. Startup, active and recovery each get their own drawing. Hand cleanup covers faces, hands and smears.
- **Cost per fighter (estimate, not measured)**: 350 to 500 unique frames. About 250 to 350 hours with the rig, against 500 to 1,000 fully hand-drawn. A new costume shape means re-rendering and re-cleaning everything; the 8 palettes are almost free (lookup swap).
- **144 fps risk: low.** Fighters are textured quads and the scene can render at 1280x720. The real load is texture memory (tens of MB per fighter uncompressed), so atlases must be loaded before the match. Nothing has been benchmarked yet.
- **Main style risk: the camera.** A smooth zoom puts sprites at non-integer scales, which makes pixels shimmer. It needs a sharp-bilinear upscale and probably a second sprite size for close zoom. Poses also step at drawing rate while positions interpolate at 144 Hz, which some players read as choppy. Flipping a sprite swaps Bourdon's bell arm.

Regenerate every picture with `node src/build.mjs` (Node only, no dependencies, about one minute).
