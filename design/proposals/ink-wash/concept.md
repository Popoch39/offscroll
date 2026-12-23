# Ink Wash: The Unfinished Scroll

**World.** A master painter died in the middle of a brushstroke, and everything already on the scroll woke up: a river valley, its courts, its drowned temples. The blank paper is now swallowing the valley from the downstream end, and fighters duel for the last wet ink.

**Style rule.** Paper, black ink, and one mineral pigment per fighter. Most of the pigment sits on what hurts (talons, bell, their trails), so colour helps read the attack.

## A. Sabet, the Last Clerk (fast, light rushdown)
*A secretary-bird court clerk who signs death sentences with her feet.*
- **Silhouette**: tall and thin; quill crest, wing sleeves, very long legs, open talons. Lines and spikes.
- **Palette**: paper `#F0E8D6`, wash grey `#8C8782`, ink `#141214`, cinnabar `#CC2A13`.
- **Mechanic, Signature**: each *different* move that lands paints one stroke of her seal on the victim. At four strokes, her next smash or special stamps it for bonus damage and knockback. Repeating a move adds nothing; losing a stock clears it.
- **Specials**: Neutral *Quill Volley*, three feather darts, angled. Side *Underline*, a sliding kick that crosses through the target. Up *Flourish*, a rising S-shaped spin she can bend once. Down *Blot*, an ink puddle that slows and extends low combos.
- **Smashes**: Forward *Final Signature*, a full-leg thrust, sweetspot on the talons. Up *Exclamation*, a vertical split kick. Down *Strike-Through*, a low sweep on both sides.
- **Spike**: down air *Full Stop*, a one-legged stomp; only the talons spike.
- **Weakness**: second-lightest class, thin shield pressure, poor reach above her crest. Two clean hits undo a long lead.

## B. Ghanta, the Ferrywoman (slow, heavy bruiser)
*An old water buffalo who hauled a drowned temple's bell off the riverbed and swings it on her mooring rope.*
- **Silhouette**: low and wide; crescent-moon horns, straw raincape, bell. Mass and curves.
- **Palette**: ink `#141214`, straw grey `#A8A29A`, paper `#F0E8D6`, malachite `#25947A`.
- **Mechanic, Aftertoll**: every bell hit rings twice. 30 ticks after the blow, a ring expands from the point of impact and hits again, lightly. Opponents must dodge the echo as well as the bell; she can chase into it.
- **Specials**: Neutral *Toll*, a chargeable shockwave that also reflects. Side *Mooring Line*, throws the bell on its rope and reels the target in. Up *High Water*, hurls the bell up and is dragged after it. Down *Anchor*, plants the bell for armour; the next hit taken rings it.
- **Smashes**: Forward *Temple Gate*, an overhead arc into a full-extension slam. Up *Moonrise*, a horn toss. Down *Undertow*, a bell drop that shakes both sides.
- **Spikes**: down air *Drowning*, she rides the bell down; also the last hit of Mooring Line in the air.
- **Weakness**: huge hurtbox, slow startup, and a recovery that is short, vertical and easy to edgeguard.

## Production
- **2D.** The images here come from one parametric rig per fighter (`src/`), posed by IK and painted by a procedural brush. That proves consistency across poses, **not** animation: no motion has been tested.
- **Animation**: 2D skeletal rig built from painted brush parts, with parts swapped for turns and extreme angles, cloth and feathers on secondary bones, and hand-drawn smears and strokes on attack frames. Ink texture must be locked to each part, or it will shimmer.
- **Cost per fighter (rough estimate, not measured)**: about 60 to 80 animations, 40 to 60 painted parts, 30 or more hand-drawn smears; 8 to 12 artist-weeks once the pipeline exists. Turnarounds and grabs are the expensive part. The 8 palettes are cheap: swap the pigment and paper tint.
- **144 fps risk: moderate, and controllable.** These stills are painted on the CPU in seconds, so the brush cannot run live as is. In game, parts are baked to textures and drawn as skinned meshes; only trails and hits use a stroke shader. The real cost is overdraw from large translucent washes at 2560x1440: cap full-screen layers, bake the background, pool strokes. Needs a benchmark on the Arc 140V before committing.
- **Readability risk**: both fighters are mostly black. Mirror matches and 4-player games will lean on pigment, paper outlines and a pale background; stages must stay light.
