'use strict';
// Ghanta, the ferrywoman. Head, hands, rope and bell come from the proposal's painter; the limbs are repainted
// straight along +x so they can be bent at run time, and the costume gains charms, beads, a nose ring and a wave hem.

const GHANTA_PARTS = (() => {
  const G = { ch: 'G' };

  function torso(P) {
    const b = blob([[-86, 0], [-60, -132], [40, -176], [170, -212], [296, -214], [384, -142], [410, -20], [376, 110], [280, 190], [160, 214], [30, 192], [-62, 120]]);
    P.wash(b, { tone: (x, y) => 1.2 + .25 * noise(x * .012, y * .012), rough: 4, halo: 7, edge: .3, mott: .2, dryF: .1, dry: (x, y) => .55 * sstep(120, 205, y) });
    P.clip(b);
    // belly folds, ribs and old rope scars picked out with a dry brush
    for (const [p, w, k] of [[[[300, 60], [250, 130], [170, 150]], 26, .6], [[[160, 90], [90, 140], [20, 130]], 24, .55], [[[-40, -120], [100, -180], [260, -205]], 22, .5], [[[120, 40], [70, 96], [0, 100]], 13, .5], [[[330, 0], [300, 60], [250, 90]], 13, .5]]) P.stroke(p, [2, w, 2], { erase: k, dry: [.65, .52, .8], bristle: 16 });
    for (let i = 0; i < 4; i++) P.stroke([[196 + i * 17, 150 - i * 5], [206 + i * 17, 176 - i * 4], [201 + i * 17, 198 - i * 4]], [.6, 3, .6], { erase: .7, dry: .25 });
    P.clip(null);
  }

  function arm(P) {
    const el = 215;
    const up = limb([[0, 0], [110, 0], [el + 6, 0]], [[0, 92], [.45, 88], [.8, 68], [1, 64]], [[0, 88], [.45, 78], [.8, 66], [1, 62]]);
    P.wash(up, { tone: (x, y) => lerp(.66, 1.42, sstep(-80, 10, y)) + .15 * noise(x * .02, y * .02), rough: 3, halo: 6, edge: .3, mott: .3, dryF: .12, dry: (x, y) => .3 * sstep(25, 85, y) });
    const fo = limb([[el - 6, 0], [300, 0], [430, 0]], [[0, 62], [.28, 80], [.65, 62], [1, 46]], [[0, 62], [.28, 72], [.65, 58], [1, 44]]);
    P.wash(fo, { tone: (x, y) => lerp(.62, 1.4, sstep(-70, 5, y)) + .15 * noise(x * .02, y * .02), rough: 3, halo: 0, edge: .3, mott: .3, dryF: .12, dry: (x, y) => .5 * sstep(20, 72, y) });
    for (const [x0, x1, y, w, k] of [[40, 190, -46, 10, .7], [228, 350, -44, 9, .7], [60, 170, 20, 6, .4], [250, 330, 24, 6, .4]]) P.stroke([[x0, y + 8], [(x0 + x1) / 2, y - 5], [x1, y + 14]], [1, w, 1], { erase: k, dry: [.62, .5, .75], bristle: 13 });
    P.stroke([[198, -6], [216, 12], [226, 48]], [.6, 3.4, .6], { erase: .45, dry: .3 });
    furEdge(P, [[186, 60], [236, 66]], 7, 52, 7, 64, { seed: 5, curl: 26 });
    for (let i = 0; i < 4; i++) { const u = 335 + i * 23, w = lerp(66, 52, i / 3); rope(P, [[u - 6, -w], [u + 4, -w * .5], [u + 7, 0], [u + 4, w * .5], [u - 4, w]], 9.5, { butt: true }); }
  }

  function leg(P) {
    P.wash(limb([[-10, 0], [90, 0], [190, 0]], [[0, 108], [.5, 102], [1, 74]], [[0, 108], [.5, 98], [1, 74]]), { tone: 1.2, rough: 3, halo: 5, edge: .3, mott: .2 });
    P.wash(limb([[180, 0], [270, 0], [352, 0]], [[0, 70], [.35, 66], [.8, 46], [1, 40]], [[0, 70], [.35, 70], [.8, 46], [1, 40]]), { tone: 1.2, rough: 3, halo: 0, edge: .3, mott: .2, dryF: .13, dry: (x, y) => .5 * sstep(20, 70, y) });
    P.stroke([[176, -40], [226, -44], [288, -26]], [1, 8, 1], { erase: .7, dry: [.62, .5, .75], bristle: 13 }); P.stroke([[190, 6], [204, 20], [196, 40]], [.6, 3, .6], { erase: .45, dry: .3 });
  }

  function hoof(P) {
    // ankle at the origin, sole at y = 32
    P.wash(blob([[-52, -8], [-40, -34], [20, -40], [50, -20], [64, 30, 1], [-58, 30, 1], [-58, 8]]), { tone: 1.45, rough: 1.2, halo: 4, edge: .4 });
    P.wash(blob([[20, -34], [58, -26], [86, 4], [100, 30, 1], [42, 30, 1], [30, 0]]), { tone: 1.5, rough: 1.2, halo: 3.5, edge: .4 });
    P.stroke([[-34, -18], [-40, 4], [-44, 22]], [.6, 4, .6], { erase: .5, dry: .4 }); P.stroke([[50, -16], [70, 4], [78, 20]], [.6, 4, .6], { erase: .6, dry: .3 }); P.stroke([[-46, 16], [0, 20], [52, 18]], [.6, 2, .6], { erase: .4, dry: .4 });
    for (let i = 0; i < 12; i++) { const t = i / 11, b = [lerp(-56, 52, t), -42 + Math.abs(t - .5) * 6]; P.stroke([b, polar(b, 100 - t * 20, 22), polar(b, 112 - t * 44, 42 + (i * 17) % 16)], [[0, 2], [.3, 7], [.65, 5], [1, .4]], { tone: [.12, .3, .9], halo: 1.6, dry: [0, .15, .6], rim: .8 }); }
    P.stroke([[-54, -44], [0, -48], [54, -42]], 5.5, { ch: 'G', tone: 1.1, halo: 2, dry: .1 });
  }

  function head(P, o) {
    ghantaHead(P, [0, 0], 0, { open: o.open || 0, ear: o.ear || 0 });
    const S = 1.08, h = (x, y) => [x * S, y * S];
    // drowned-temple ring through the nose
    P.stroke([h(140, 12), h(128, 30), h(138, 50), h(156, 48), h(160, 26)], [3, 5.5, 6.5, 5.5, 3], { ch: 'G', tone: 1.25, halo: 2.4, rim: .5 }); P.stroke([h(131, 34), h(140, 46)], [.6, 2, .6], { erase: .7 });
    // old scar across the bridge
    P.stroke([h(84, -46), h(74, -20), h(82, 8)], [.8, 3.4, .6], { erase: .85, dry: .12 }); for (const y of [-34, -20, -6]) P.stroke([h(70, y), h(88, y - 5)], [.5, 1.8, .5], { erase: .8 });
    if (o.eye) {
      P.wash(blob([h(-14, -40), h(16, -46), h(52, -36), h(64, -8), h(40, 6), h(4, 0)]), { tone: 1.3, rough: 1, halo: 0 });
      if (o.eye === 'pain') P.stroke([h(4, -36), h(46, -18), h(6, -2)], [1.4, 6, 1.4], { erase: .93 }); else P.stroke([h(2, -20), h(26, -10), h(54, -18)], [1.4, 5, 1.4], { erase: .9 });
    }
    // mooring rope lashed round the near horn
    const H = frame(h(-30, -54), -24, S);
    for (const [x, y, r] of [[-84, -20, 40], [-101, -30, 40], [-118, -42, 39]]) { const c = H(x, y), a = -24 + 214; rope(P, [polar(c, a + 90, r), polar(c, a, 8), polar(c, a - 90, r)], 9, { butt: true }); }
  }
  const headPart = (name, o) => ({ name, x0: -440, x1: 215, y0: -450, y1: 175, s: 1, draw: P => head(P, o) });

  const straw = (t0, seed) => P => P.stroke([[-6, 0], [110, -6 + seed % 3 * 5], [200, 3], [300, 0]], [[0, 3], [.12, 9], [.45, 13], [.8, 8], [1, .4]], { tone: [t0 * .6, t0, t0 * 1.6], dry: [.08, .26, .45, .85], halo: 2.4, keepHalo: 1, bristle: 4, rough: .1, rim: .8, seed: seed * 7.3 });

  function skirt(P) {
    // unit cloth: x across the belt (back to front), y down to the hem
    const W = 400, H = 250, box = [[0, 0, 1], [W, 0, 1], [W, H - 12, 1], [W * .75, H - 4], [W * .5, H], [W * .25, H - 4], [0, H - 12, 1]];
    P.wash(box, { tone: .05, rough: 2.4, halo: 6, edge: .3, edgeR: 6 }); P.clip(box);
    P.stroke([[14, -10], [22, 120], [18, 270]], [18, 34, 40], { tone: [.4, .55, .4], dry: [.2, .1, .4], rim: .5, bristle: 7, detail: 1 });
    for (let i = 0; i < 8; i++) { const x = 30 + i * 47, q = i % 2 ? 9 : -9; P.stroke([[x, 0], [x + q, 110], [x + q * .3, 262]], [1, 4 + (i % 3) * 3, 2], { tone: [1, .8, .5], dry: [.1, .25, .6], detail: 1 }); if (i % 2) P.stroke([[x + 14, 10], [x + 26, 130], [x + 20, 262]], [4, 16, 14], { tone: [.3, .28, .15], dry: [.1, .3, .6], rim: .5, detail: 1 }); }
    // river pattern above a malachite hem
    for (let r = 0; r < 2; r++) for (let i = 0; i < 12; i++) { const x = 6 + i * 35 + r * 17, y = 196 - r * 19; for (const q of [15, 9]) P.stroke([[x - q, y + 6], [x - q * .7, y - q * .55], [x, y - q * .9], [x + q * .7, y - q * .55], [x + q, y + 6]], [.5, 2, 2.3, 2, .5], { ch: 'G', tone: 1, dry: .12, detail: 1 }); }
    P.stroke([[-4, 218], [W * .5, 226], [W + 4, 218]], 10, { ch: 'G', tone: 1.15, dry: [.1, .18, .3], bristle: 5, detail: 1 }); P.stroke([[-4, 236], [W * .5, 243], [W + 4, 236]], 2.4, { tone: 1.1, dry: .2, detail: 1 });
    P.clip(null); P.stroke([[0, 0], [-1, 120], [0, H - 10]], [2, 6, 2], { tone: 1.3, dry: .15, detail: 1 }); P.stroke([[W, 0], [W + 1, 120], [W, H - 10]], [1, 5, 2], { tone: 1.3, dry: .2, detail: 1 });
  }

  function tail(P) {
    P.stroke([[-6, 0], [110, -3], [212, 2]], [14, 9, 7], { tone: 1.3, halo: 3 });
    for (let i = 0; i < 11; i++) { const y = lerp(-1, 1, i / 10); P.stroke([[200, y * 3], [252, y * 17], [300 + (i * 31) % 30, y * 21]], [[0, 4], [.4, 10], [1, .5]], { tone: 1.35, dry: [0, .25, .8], halo: i % 3 ? 0 : 2 }); }
    for (const x of [192, 201]) P.stroke([[x, -9], [x + 2, 0], [x, 9]], 3.4, { ch: 'G', tone: 1.2, halo: 1.4 });
  }

  function charm(P) {
    // paper strip: mooring debts written in made-up river marks
    P.stroke([[-4, 0], [16, 0]], 2.4, { tone: 1.3, halo: 1.6 });
    const c = [[14, -17, 1], [150, -19, 1], [156, -6, 1], [149, 4, 1], [155, 18, 1], [14, 17, 1]]; P.wash(c, { tone: .035, rough: .8, halo: 3.4, edge: .55, edgeR: 4 });
    P.stroke([[34, -9], [38, 0], [34, 10]], [1, 3, 1], { tone: 1.4, detail: 1 }); P.stroke([[48, -9], [52, 2], [62, -7], [66, 8]], [1.6, 3, 2, .8], { tone: 1.4, detail: 1 }); P.stroke([[76, 0], [98, -3]], [3, 1], { tone: 1.4, detail: 1 }); P.stroke([[86, -11], [84, 11]], [2.6, 1], { tone: 1.4, detail: 1 });
    P.wash([[112, -9], [130, -9], [130, 9], [112, 9]], { ch: 'G', tone: 1.15, rough: 1, halo: 0 }); P.stroke([[116, 0], [126, 0]], 1.6, { erase: .8 });
  }
  const strand = P => P.stroke([[-4, 0], [46, -4], [110, 2]], [[0, 2], [.3, 8], [.6, 5.5], [1, .4]], { tone: [.06, .12, .7], halo: 2, rim: 1.1, dry: [0, .1, .5] });
  function bead(P) { P.wash(limb([[-.5, 0], [.5, 0]], 17), { ch: 'G', tone: (x, y) => .7 + .7 * sstep(-12, 14, y), rough: .6, halo: 3, edge: .8, edgeR: 4 }); P.stroke([[-8, -7], [-1, -11], [6, -9]], [.6, 3, .6], { erase: .9 }); P.stroke([[-15, 4], [-4, 15], [12, 11]], [.8, 3, .8], { tone: 1.2, detail: 1 }); }

  return [
    { name: 'g.torso', x0: -110, x1: 432, y0: -240, y1: 240, s: .9, draw: torso }, { name: 'g.arm', x0: -112, x1: 470, y0: -110, y1: 130, s: 1, draw: arm }, { name: 'g.leg', x0: -135, x1: 400, y0: -125, y1: 125, s: .9, draw: leg }, { name: 'g.hoof', x0: -76, x1: 112, y0: -60, y1: 42, s: 1.1, draw: hoof },
    { name: 'g.fist', x0: -50, x1: 130, y0: -80, y1: 80, s: 1.1, draw: P => ghantaHand(P, [0, 0], 0, { size: 1.05 }) }, { name: 'g.open', x0: -50, x1: 200, y0: -130, y1: 130, s: 1.1, draw: P => ghantaHand(P, [0, 0], 0, { type: 'open', size: 1.05 }) },
    headPart('g.head', { open: 0 }), headPart('g.headGrit', { open: .4 }), headPart('g.headRoar', { open: 1, ear: -24 }), headPart('g.headHurt', { open: 1, eye: 'pain', ear: 26 }), headPart('g.headBlink', { eye: 'shut' }),
    ...[.55, .4, .24, .12].flatMap((t, i) => [0, 1].map(j => ({ name: 'g.straw' + i + j, x0: -12, x1: 306, y0: -24, y1: 24, s: 1, draw: straw(t, i * 2 + j + 1) }))),
    { name: 'g.rope', x0: 0, x1: 900, y0: -18, y1: 18, s: 1, draw: P => rope(P, [[-20, 0], [450, 0], [920, 0]], 11) }, { name: 'g.skirt', x0: -14, x1: 414, y0: -10, y1: 262, s: 1, draw: skirt }, { name: 'g.tail', x0: -24, x1: 340, y0: -40, y1: 40, s: 1, draw: tail },
    { name: 'g.charm', x0: -10, x1: 166, y0: -28, y1: 28, s: 1.2, draw: charm }, { name: 'g.strand', x0: -8, x1: 114, y0: -14, y1: 14, s: 1.1, draw: strand }, { name: 'g.bead', x0: -24, x1: 24, y0: -24, y1: 24, s: 1.4, draw: bead },
    { name: 'g.bell', x0: -44, x1: 320, y0: -172, y1: 172, s: 1.1, draw: P => bell(P, [0, 0], 0, { mouth: .32 }) },
  ].map(p => ({ ...G, ...p }));
})();
