# Rubber Hose: hand-inked cartoon

**World.** Elbow Street is a market street that never closes, in a city printed on cheap paper with too few inks. Queue-jumping, noise and the last loaf are settled by public brawl, and everybody stretches.

## A: Nettie Twang (fast, light rushdown)
*An 81-year-old power-walker who turns her resistance band into a slingshot, and herself into the stone.*

- **Silhouette:** cloud of permed hair, long visor that points where she faces, wire-thin limbs, enormous sneakers.
- **Palette:** tracksuit `#12b3a8`, visor and shoes `#ff4d8d`, band `#ffd31c`, hair `#fffaf0`, skin `#ffc79e`, ink `#1d1330`.
- **Signature, Snapback:** she pins the band to a spot for 4 seconds. Pressing again yanks her back to it with a hit that grows with the stretch. She can chase far offstage and still come home, but the opponent can stand on the pin and wait.
- **Specials:** neutral *Ping* (flicks the band, short range, stuns briefly); side *Brisk Walk* (elbows-out dash that goes under high attacks); up *Hang On* (clips the band above and reels herself up; tethers to ledges); down *Snapback* (pin, then return).
- **Smashes:** forward *Slingshot Kick*; up *Star Jump* (both feet overhead); down *Skipping Rope* (band sweeps both sides).
- **Spike:** down air *Heel Press*, one giant sneaker driven down through the band.
- **Weakness:** very light, short reach without the band, dies early to any clean hit.

## B: Big Dozen (slow, heavy bruiser)
*A night baker who has not seen the sun in years. The dough moved into his fists, and he is half asleep until he hits you.*

- **Silhouette:** muffin-shaped body in a pleated paper case, domed hairnet, tiny legs, fists as large as his torso.
- **Palette:** T-shirt `#f2432f`, dough `#ffe3ae`, night-shift skin `#a3a5ee`, paper case `#fff4df`, clogs `#ff8b2b`, hairnet `#3c2456`.
- **Signature, Proofing:** his fists rise through three visible sizes while he does not attack. Bigger fists give smashes more reach and damage. A smash that connects or whiffs knocks them flat again, so patience is his combo.
- **Specials:** neutral *Knead* (hold to raise the fists faster, with armor on the last stage); side *Sticky Batch* (dough grab that drags the target in); up *Overproofed* (inflates both hands and floats up slowly; popped by any hit); down *Flour Bomb* (cloud that slows whoever stands in it).
- **Smashes:** forward *Punch Down*; up *Oven Door* (rising double uppercut); down *Rolling Pin* (both forearms sweep the floor).
- **Spike:** down air *Dead Drop*, both fists slammed straight down.
- **Weakness:** slow startup, huge target, and a recovery with no hitbox that is easy to intercept.

## Production
- **2D.** The fighters here are already rigs: limbs are splines, contours are generated, a pose is about ten lines of data. In game, the same splines become a small deforming mesh per limb with baked ink width. Key poses, faces, hands and smear frames are drawn by hand; the rig fills between them.
- **Animation:** pose to pose, snappy holds, one or two smear drawings per attack. A rigged fighter can interpolate between ticks at 144 Hz, which frame-by-frame sprites cannot do.
- **Cost per fighter (estimate, one experienced 2D animator):** 8 to 12 weeks for a full move set, of which about 2 for design and rig. Pure frame-by-frame would be roughly double. Faces and hands are the expensive part. Palettes are cheap: about ten flat colours.
- **144 fps risk: low, not measured yet.** Geometry is tiny and there is no lighting. The real cost is fill rate at 2560x1440: layered backgrounds, large flat effects and the full-screen paper grain. Grain must be one cheap texture pass. The edge wobble and masks in these pictures are offline filters and must be baked.
- **Main art risk:** a rig left on its own looks like cut-out animation. The style only holds if key poses are redrawn.
