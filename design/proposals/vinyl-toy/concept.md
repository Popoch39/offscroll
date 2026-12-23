# Vinyl Toy: "Grand Bassin"

**World.** The Grand Bassin is a seaside spa sold as a fold-out playset, where every figure was moulded for exactly one job. When the lid closes for the night, the staff fight on top of it to decide who runs the place tomorrow.

## Fighter A: Madame Plouf (light rushdown)

- **Pitch:** a 74-year-old synchronised swimmer who swims through the air on one held breath.
- **Silhouette:** huge round head under a bathing cap of rubber flowers, thin legs, oversized flippers. Lines and arcs.
- **Palette:** cap `#FFC21A`, flippers `#FF5A1F`, swimsuit `#0AA9A2`, cream `#FFF3DA`, skin `#E39F72`.
- **Signature, Held Breath:** hold special in the air to puff her cheeks and swim freely in eight directions for up to 1.5 s, once per airtime. Aerials do not end the swim; being hit does. The cheeks show the state.
- **Specials:** neutral *Spit Take* (short water jet, pushes without hitstun); side *Front Crawl* (multi-hit dash, passes ledges); up *Geyser* (corkscrew leap, then she can still use her breath); down *Duck Dive* (dives into the floor and surfaces up to two body-lengths away).
- **Smashes:** forward *Barracuda* (full-extension kick, sweetspot on the flipper sole); up *Ballet Leg* (vertical flipper); down *Scissor Split* (both sides).
- **Spike:** down air *Pencil Dive*, at the flipper tips only.
- **Weakness:** second-lightest weight class, short arms, and no breath left means no way back.

## Fighter B: Lumbar (heavy bruiser)

- **Pitch:** a giant velvet mole, the spa's masseur, serenely certain that all of this is good for you.
- **Silhouette:** one gumdrop mass with no neck, colossal hands, a folded towel balanced on the head. Domes and blocks.
- **Palette:** flock `#5B3FA0`, belly `#B9A0E6`, hands `#FF6F96`, towel `#F7EBD3`, stripes `#3E7BD6`.
- **Signature, Deep Tissue:** open-hand hits leave a glossy pink handprint on the victim for 6 s. A smash on a printed victim "cracks" it: extra hitlag and knockback, and the print is spent.
- **Specials:** neutral *Hot Stone* (slow, heavy lob that stays on the floor); side *Knead* (command grab, always prints); up *Hot Towel* (rises slowly under his steam-filled towel, which any hit can pop); down *Warm-Up* (brief armour, then a clap that pushes).
- **Smashes:** forward *The Adjustment* (palm thrust); up *Loosen Up* (two-handed clap overhead); down *Percussion Roll* (alternating fists).
- **Spikes:** down air *Percussion* (both fists), and the last hit of Knead when used off stage.
- **Weakness:** slow startup, a huge target, and a recovery that is slow and poppable.

## Production

- **3D, real time.** Fixed side camera and baked studio light. Hit effects are moulded parts (stars, water, smoke), so they fit the style and avoid most overdraw.
- **Animation:** one skeleton per fighter, keyed by hand in Blender on stepped poses with short blends. Limbs bend as smooth tubes, faces swap lids and mouths like toy parts. No motion capture.
- **Cost per fighter (estimate, one experienced artist):** model, materials and rig 3 weeks; about 120 animations 7 to 9 weeks; effects and palettes 1 week. Roughly **11 to 13 weeks**. Palettes are nearly free, and a new angle or camera zoom costs nothing. The pictures here come from code-built figures: they are a design reference, not game-ready meshes.
- **144 fps risk: medium.** These pictures are offline path-traced renders. In game, soft shadows, subsurface glow and refraction must be faked: baked stage lighting, one shadow-casting light, matcap or probe reflections, a cheap sheen term for flock, no real refraction. Untested targets: 25k triangles per fighter, 2 materials, under 150 draw calls. Expect some loss of softness. Prove it first with 4 fighters at 1440p on the Arc 140V, before producing the roster.
