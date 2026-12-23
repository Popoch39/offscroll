# Assets

Everything here is generated. Do not edit it by hand: change the source, then run the bake.

| File | What it is | Source |
| --- | --- | --- |
| `atlas-0.png`, `atlas-1.png`, `atlas-2.png` | Every painted part of the game, as ink masks | `design/living-ink/src/bake/*.js`, `tools/bake/glyphs.js`, `tools/bake/logo.js` |
| `atlas.ron` | Where each part is, its scale, origin and, for a glyph, its advance | the same |

## Bake

    node tools/bake/bake.mjs          everything
    node tools/bake/bake.mjs atlas    this folder
    node tools/bake/bake.mjs clips    data/clips/zibel.ron, data/clips/ghanta.ron and the reference poses of blood/rig

It needs Node and Chromium, and no package. `CHROME=/path/to/browser` picks another browser. It takes about 20 seconds,
and the same sources give the same bytes on the same browser. It never touches `data/clips/*_extra.ron`, which are
written by hand.

Names start with the owner of the part: `z.` Zibel, `g.` Ghanta, `w.` world, `f.` blots and dust, `h.` heavy
numerals of the damage plates and the timer, `t.` text. `logo` is the Offscroll logo, from `design/brand`. `SCALES` in `bake.mjs` sets the texels per unit of each family, so
that it stays sharp at 2560x1440 with the camera close.

## Origin and licence

All parts are painted by our own brush engine from our own drawings. No picture, font or other third-party material is
used. The glyphs (`t.<character>`) are brush strokes defined in `tools/bake/glyphs.js` and in the design's lettering:
printable ASCII, arrows, and `× · – ’ … ✓ Ù ²`. Lowercase letters are small capitals.
