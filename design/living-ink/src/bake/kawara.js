'use strict';
// Kawara's painted parts. Bones lie along +x from their upper joint. The scales are single sprites, laid on him
// row by row at run time like tiles on a roof, so each row can lift, slap shut and light up on its own.
// `kw.` because the gorge already has `k.`.
const KAWARA_PARTS = (() => {
  const dark = (P, pts, w, o = {}) => P.stroke(pts, w, { tone: 1.35, dry: [.15, .04, .22], detail: 1, ...o });
  const cut = (P, pts, w, o = {}) => P.stroke(pts, w, { erase: .74, dry: [.42, .25, .55], bristle: 6, detail: 1, ...o });
  const pig = (P, pts, w, o = {}) => P.stroke(pts, w, { ch: 'V', tone: .95, halo: 2, dry: .05, rim: .5, detail: 1, ...o });
  const thin = w => [[0, w * .25], [.25, w], [.7, w * .75], [1, .3]];
  const form = (P, poly, o, inside) => { P.wash(poly, { rough: 1.4, halo: 4.5, edge: .3, mott: .22, ...o }); if (inside) { P.clip(poly); inside(); P.clip(null); } };

  // ---------- scales ----------
  const SHAPES = [
    [[-10, -26], [22, -37], [56, -26], [80, -3, 1], [58, 24], [24, 37], [-10, 26]],
    [[-10, -27], [20, -38], [60, -30], [77, 4, 1], [54, 28], [20, 37], [-10, 27]],
    [[-10, -26], [24, -37], [58, -28], [66, -10, 1], [58, 0, 1], [74, 10, 1], [52, 27], [20, 37], [-10, 26]], // chipped
  ];
  const scale = (n, tone, glazed) => P => {
    const s = blob(SHAPES[n]); form(P, s, { tone: glazed ? .92 : (x, y) => tone * lerp(1.12, .78, sstep(0, 74, x)), ch: glazed ? 'V' : 'K', halo: 3.4, rough: .7, edge: .55, edgeR: 5 }, () => {
      if (glazed) P.wash(s, { tone: (x, y) => .75 * (1 - sstep(-6, 36, x)), knock: 0, halo: 0, mott: .3 });
      for (let i = -3; i <= 3; i++) cut(P, [[-4, i * 8], [28, i * 9.4], [62 - Math.abs(i) * 5, i * 6.4]], [.3, glazed ? 1.5 : 1.3, .5], { erase: glazed ? .55 : .5, dry: [.2, .3, .5], seed: i + 9 + n });
      cut(P, [[8, -29], [40, -28], [66, -9]], thin(3.4), { erase: .72, dry: .2 }); dark(P, [[6, 33], [40, 28], [70, 5]], thin(3), { dry: .1 });
    });
  };

  // ---------- trunk and tail ----------
  const TW = [[0, 78], [.3, 86], [.62, 88], [.84, 62], [1, 42]], TB = [[0, 74], [.3, 88], [.6, 76], [.84, 50], [1, 38]];
  function torso(P) {
    const body = limb([[-20, 0], [110, 2], [230, 0], [332, 0]], TW, TB);
    form(P, body, { tone: (x, y) => lerp(1.4, .2, sstep(-34, 30, y)), halo: 5.5 }, () => {
      hairs(P, scatter(46, 5, r => [30 + r() * 270, 22 + r() * 56, (r() - .5) * 26, .6 + r() * .6]), 196, 26, { tone: .75, w: 1.6 });
      for (const x of [86, 132, 180, 226]) dark(P, [[x, 84], [x - 8, 56], [x + 2, 30]], thin(2.2), { tone: .8 });
    });
    // rope belt
    const belt = limb([[22, -96], [34, 0], [20, 96]], 15, 15, false);
    form(P, belt, { tone: .16, halo: 4 }, () => { for (let i = -11; i < 12; i++) dark(P, [[12, i * 9 - 9], [50, i * 9 + 7]], [.6, 2.4, .6], { tone: 1.2, dry: .1 }); });
  }
  function tail(P) {
    const s = limb([[-26, 0], [140, 0], [300, 0], [452, 0]], [[0, 76], [.3, 66], [.7, 40], [1, 11]]);
    form(P, s, { tone: (x, y) => 1.35, halo: 5 }, () => { for (let i = 0; i < 10; i++) cut(P, [[i * 44 + 10, -60], [i * 44 + 24, 0], [i * 44 + 10, 60]], 1.6, { erase: .4 }); });
  }

  // ---------- head ----------
  const HEAD = [[-62, 4], [-52, -40], [-14, -64], [36, -60], [84, -38], [134, -14], [172, 2], [184, 13], [172, 25], [120, 28], [62, 40], [6, 50], [-40, 42]];
  const head = mood => P => {
    const h = blob(HEAD);
    form(P, h, { tone: (x, y) => lerp(1.25, .1, sstep(-20, 10, y + (x > 60 ? (x - 60) * -.1 : 0))), halo: 5, rough: 1 }, () => {
      hairs(P, scatter(26, 8, r => [-30 + r() * 130, 20 + r() * 26, 0, .6 + r() * .5]), 168, 18, { tone: .6, w: 1.3 });
      // small tiles from the brow back
      for (let r = 6; r >= 0; r--) for (let i = 0; i < 5; i++) { const x = 104 - r * 24 - i * 5, y = -54 + r * -1 + i * 13 + (5 - r) * (r < 3 ? 3.2 : 1) + (r % 2) * 6; if (y > -8 + r * 2) continue; P.wash(blob([[x + 14, y - 10], [x + 16, y + 9], [x - 4, y + 11], [x - 18, y + 1, 1], [x - 4, y - 11]]), { tone: 1.1 + (i % 2) * .3, halo: 1.8, rough: .4, edge: .3, edgeR: 3 }); cut(P, [[x + 8, y - 4], [x - 10, y]], thin(1.5), { erase: .55 }); }
      // the mark that every eye on the roster has: a wet stroke running from brow to nose
      dark(P, [[20, -4], [56, -8], [104, 2], [150, 12]], [[0, 3], [.25, 12], [.6, 5], [1, 1]], { tone: 1.5, dry: [.2, .02, .4] });
      cut(P, [[116, -16], [126, -2], [122, 12]], thin(3), { erase: .85 }); cut(P, [[128, -12], [137, 1]], thin(2.4), { erase: .85 });
    });
    P.wash(blob([[168, 0], [186, 8], [187, 18], [172, 23], [164, 12]]), { tone: 1.6, halo: 1.6, rough: .4 }); cut(P, [[173, 6], [181, 9]], thin(2));
    // eye
    const E = [54, -9]; if (mood === 'shut') { P.stroke([[36, -8], [54, -2], [72, -7]], thin(4), { tone: .02, halo: 3, rim: 1.4 }); dark(P, [[36, -8], [54, -2], [72, -7]], thin(3)); }
    else if (mood === 'pain') { P.wash(blob([[36, -22], [74, -20], [76, 4], [38, 6]]), { tone: .03, halo: 0, rough: .4 }); dark(P, [[40, -18], [70, -8], [42, 2]], [2, 5, 2]); }
    else { const k = mood === 'hard' ? .62 : .84; P.wash(blob([[E[0] - 19, E[1] + 1], [E[0] - 4, E[1] - 14 * k], [E[0] + 17, E[1] - 4 * k], [E[0] + 22, E[1] + 5], [E[0] + 2, E[1] + 11]]), { tone: .02, halo: 1.6, rough: .4 }); P.wash(blob([[E[0] - 6, E[1] - 9 * k], [E[0] + 9, E[1] - 7 * k], [E[0] + 10, E[1] + 6], [E[0] - 3, E[1] + 8]]), { ch: 'V', tone: .95, halo: 0, rough: .3 }); P.wash(blob([[E[0] + 1, E[1] - 5], [E[0] + 6, E[1] - 4], [E[0] + 6, E[1] + 4], [E[0] + 1, E[1] + 5]]), { tone: 1.6, halo: 0, rough: .2 }); dark(P, mood === 'hard' ? [[28, -30], [56, -20], [82, -7]] : [[32, -20], [52, -27], [80, -14]], mood === 'hard' ? [[0, 3], [.4, 8], [1, 1]] : thin(5.5), { tone: 1.6 }); }
    // round ear, half hidden by the headcloth
    form(P, blob([[-26, -2], [-10, -20], [6, -8], [2, 14], [-14, 20]]), { tone: .18, halo: 3 }, () => dark(P, [[-18, 6], [-8, -8], [0, 2]], thin(4)));
    // glazed-blue headcloth
    P.clip(h); const band = limb([[4, -74], [16, -40], [-4, -22], [-38, -14], [-66, -12]], [11, 12, 12, 11, 8], [11, 12, 12, 11, 8], false);
    form(P, band, { ch: 'V', tone: .95, halo: 3.4, rough: .7, edge: .4 }, () => { for (const d of [-5, 3]) P.stroke([[6 + d, -58], [18 + d, -40], [-2, -22 + d], [-60, -14 + d]], thin(1.8), { tone: 1.2, detail: 1, dry: .3 }); });
  };
  const jaw = P => form(P, blob([[-14, -10], [30, -6], [84, -6], [108, -2], [98, 7], [40, 14], [-10, 14]]), { tone: .2, halo: 3.5, rough: .6 }, () => { dark(P, [[-6, -6], [40, -3], [100, -2]], thin(4)); hairs(P, scatter(8, 4, r => [r() * 60, 8, 0, .7]), 170, 14, { tone: .7 }); });
  const knot = P => { form(P, blob([[-14, -12], [8, -15], [16, 2], [4, 15], [-14, 10]]), { ch: 'V', tone: 1, halo: 3, rough: .6, edge: .5 }, () => dark(P, [[-8, -6], [2, 0], [-6, 8]], thin(2.4))); };
  const strip = (L, w, seed) => P => { const s = [[0, -w * .5, 1], [L * .5, -w * .85], [L, -w, 1], [L - 12, -w * .2, 1], [L + 4, w * .5, 1], [L - 6, w, 1], [L * .5, w * .8], [0, w * .5, 1]]; form(P, curve(s, true, 5), { ch: 'V', tone: .92, halo: 3, rough: 1, edge: .4, dry: (x, y) => .5 * sstep(L * .7, L * 1.05, x), dryF: .3 }, () => { for (const d of [-.45, .3]) P.stroke([[4, w * d * .6], [L * .5, w * d], [L * .92, w * d * 1.2]], thin(1.8), { tone: 1.1, dry: [.1, .3, .6], detail: 1, seed }); }); };

  // ---------- arms: thin above, enormous below ----------
  const tiles = (P, list, s0) => { for (const [x, y, a, s, t = 1.25] of list) { const f = frame([x, y], a, s * s0); P.wash(blob(f.all(SHAPES[0])), { tone: t, halo: 2.8, rough: .6, edge: .4, edgeR: 4 }); for (const i of [-1.6, 0, 1.6]) cut(P, f.all([[0, i * 9], [30, i * 11], [58, i * 6]]), thin(1.5), { erase: .5 }); cut(P, f.all([[10, -28], [42, -26], [66, -8]]), thin(2.6), { erase: .7, dry: .2 }); } };
  function upperArm(P) { form(P, limb([[0, 0], [60, 3], [120, 0]], [40, 40, 33]), { tone: (x, y) => lerp(.34, 1.2, sstep(-14, 26, y)), halo: 5 }, () => hairs(P, scatter(12, 6, r => [20 + r() * 80, -30 + r() * 20, 0, .8]), 10, 18, { tone: .8 })); tiles(P, [[84, 20, 12, .62], [52, 18, 10, .7], [18, 14, 6, .8]], 1); }
  function forearm(P) {
    form(P, limb([[0, 0], [66, 2], [132, 0]], [34, 47, 36]), { tone: (x, y) => lerp(.3, 1.25, sstep(-10, 30, y)), halo: 5 }, () => {});
    tiles(P, [[84, 26, 10, .66], [52, 28, 14, .76], [18, 24, 16, .8]], 1);
    // wrapped wrist
    const w = limb([[90, -2], [134, -2]], [44, 38], [46, 40], false); form(P, w, { tone: .08, halo: 3.6 }, () => { for (let i = 0; i < 5; i++) dark(P, [[92 + i * 10, -48], [98 + i * 10, 0], [90 + i * 10, 48]], thin(2), { tone: 1 }); pig(P, [[122, -46], [128, 0], [122, 46]], 4.5); });
  }
  const claw = (P, pts, w) => { form(P, limb(pts, [[0, w], [.4, w * .85], [.8, w * .4], [1, 1]]), { tone: .62, halo: 3.4, rough: .5, edge: .6 }, () => { cut(P, pts.map(p => [p[0], p[1] - w * .4]), thin(w * .3), { erase: .8 }); dark(P, pts.map(p => [p[0], p[1] + w * .5]), thin(w * .3)); }); };
  function open(P) { claw(P, [[30, 24], [66, 38], [92, 66]], 11); form(P, blob([[-22, -30], [22, -36], [52, -18], [54, 16], [30, 34], [-20, 28]]), { tone: 1.1, halo: 4 }); claw(P, [[38, -22], [90, -24], [136, 8]], 14); claw(P, [[42, 2], [96, 8], [134, 46]], 14.5); tiles(P, [[2, -8, -4, .56, 1.35], [-2, 14, 8, .5, 1.35]], 1); }
  function fist(P) { form(P, blob([[-24, -34], [26, -44], [62, -30], [70, 4], [54, 36], [6, 42], [-24, 30]]), { tone: 1.15, halo: 4.5 }); claw(P, [[56, -28], [82, -8], [58, 14], [26, 12]], 13); claw(P, [[50, 2], [70, 24], [44, 38], [14, 32]], 12); tiles(P, [[6, -18, -4, .66, 1.35], [0, 12, 6, .56, 1.35]], 1); }

  // ---------- legs ----------
  function thigh(P) { form(P, limb([[-4, 0], [48, 0], [104, 0]], [62, 56, 38]), { tone: (x, y) => lerp(.3, 1.2, sstep(-24, 14, y)), halo: 5 }, () => {}); tiles(P, [[66, 22, 14, .64], [70, -12, -4, .58, .95], [32, 26, 18, .8], [34, -12, -2, .74, 1], [-2, 18, 10, .9], [2, -18, -6, .8, 1.05]], 1); }
  function shank(P) { form(P, limb([[0, 0], [44, 2], [92, 0]], [36, 34, 28]), { tone: (x, y) => lerp(.24, .9, sstep(-10, 24, y)), halo: 4.5 }, () => { for (let i = 0; i < 6; i++) dark(P, [[30 + i * 11, -38], [38 + i * 11, 0], [28 + i * 11, 38]], thin(2), { tone: 1 }); }); pig(P, [[90, -30], [96, 0], [90, 30]], 4.5); }
  function foot(P) { for (const x of [58, 38, 16]) claw(P, [[x, 8], [x + 24, 10], [x + 36, 24]], 9); form(P, blob([[-34, -8], [-18, -28], [20, -26], [58, -8], [66, 12], [52, 24, 1], [-30, 24, 1], [-42, 10]]), { tone: 1.15, halo: 4.5 }, () => { for (const x of [18, 38]) cut(P, [[x, -14], [x + 12, 4], [x + 10, 22]], thin(2.6)); }); for (const [p, w] of [[[[-36, 6], [0, -14], [34, -18]], 5], [[[8, 24], [24, 2], [36, -16]], 5]]) P.stroke(p, w, { tone: .1, halo: 2, rim: 1.4, detail: 1 }); }

  // ---------- closed ----------
  function disk(P) { form(P, blob(Array.from({ length: 16 }, (_, i) => polar([0, 0], i * 22.5, 132))), { tone: 1.5, halo: 0, rough: 2 }); }
  function shade(P) { P.wash(blob([[-150, 20], [-100, 100], [0, 146], [100, 100], [150, 20], [96, 58], [0, 88], [-96, 58]]), { tone: .8, knock: 0, halo: 0, rough: 3, soft: 12, mott: .2 }); }
  // one tile thrown loose
  const S = .95;
  return [
    ...[0, 1, 2].flatMap(n => [[.95, 'a'], [1.4, 'b']].map(([t, k]) => ({ name: 'kw.sc' + n + k, x0: -18, x1: 90, y0: -46, y1: 46, s: 1.1, draw: scale(n, t) }))), ...[0, 1, 2].map(n => ({ name: 'kw.gl' + n, x0: -18, x1: 90, y0: -46, y1: 46, s: 1.1, draw: scale(n, 1, true) })),
    { name: 'kw.torso', x0: -112, x1: 386, y0: -112, y1: 112, draw: torso }, { name: 'kw.tail', x0: -110, x1: 474, y0: -90, y1: 90, draw: tail },
    ...[['head', 'open'], ['headHard', 'hard'], ['headPain', 'pain'], ['headShut', 'shut']].map(([n, m]) => ({ name: 'kw.' + n, x0: -84, x1: 200, y0: -96, y1: 66, s: 1.3, draw: head(m) })), { name: 'kw.jaw', x0: -28, x1: 124, y0: -24, y1: 30, s: 1.2, draw: jaw },
    { name: 'kw.knot', x0: -26, x1: 28, y0: -28, y1: 28, s: 1.2, draw: knot }, { name: 'kw.scarf', x0: -8, x1: 156, y0: -32, y1: 32, draw: strip(142, 17, 3) }, { name: 'kw.apron', x0: -8, x1: 156, y0: -54, y1: 54, draw: strip(140, 40, 7) },
    { name: 'kw.upperArm', x0: -54, x1: 170, y0: -56, y1: 66, draw: upperArm }, { name: 'kw.forearm', x0: -50, x1: 186, y0: -64, y1: 76, draw: forearm }, { name: 'kw.open', x0: -40, x1: 156, y0: -60, y1: 90, s: 1.1, draw: open }, { name: 'kw.fist', x0: -42, x1: 108, y0: -66, y1: 66, s: 1.1, draw: fist },
    { name: 'kw.thigh', x0: -78, x1: 156, y0: -82, y1: 82, draw: thigh }, { name: 'kw.shank', x0: -46, x1: 134, y0: -48, y1: 48, draw: shank }, { name: 'kw.foot', x0: -56, x1: 112, y0: -44, y1: 42, s: 1.1, draw: foot },
    { name: 'kw.disk', x0: -146, x1: 146, y0: -146, y1: 146, s: .7, draw: disk }, { name: 'kw.shade', x0: -180, x1: 180, y0: -20, y1: 180, s: .5, draw: shade },
  ].map(p => ({ s: S, ...p }));
})();
