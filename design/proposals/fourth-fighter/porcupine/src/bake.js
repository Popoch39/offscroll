'use strict';
// Istra, the needle doctor: every painted part. Same conventions as living-ink/src/bake/zibel.js: limbs lie along +x,
// and on an upright limb +y is the belly side of the torso and the back side of arms and legs.

const ISTRA_PARTS = (() => {
  const ink = (P, pts, w, o = {}) => P.stroke(pts, w, { tone: 1.3, dry: [.2, .05, .25], detail: 1, ...o });
  const cut = (P, pts, w, o = {}) => P.stroke(pts, w, { erase: .72, dry: [.35, .2, .5], bristle: 6, detail: 1, ...o });
  const pig = (P, pts, w, o = {}) => P.stroke(pts, w, { ch: 'V', tone: 1.15, dry: .06, detail: 1, ...o });
  const thin = w => [[0, .4], [.3, w], [.7, w * .8], [1, .3]];

  // A quill: root at 0, tip at L. bands: [[from, to], ...] painted in ink over bare paper.
  function quill(P, L, w, bands, seed) {
    const poly = limb([[-8, 0], [L * .35, -1], [L, 0]], [[0, w * .55], [.2, w], [.55, w * .82], [.9, w * .3], [1, .5]], [[0, w * .55], [.2, w], [.55, w * .82], [.9, w * .3], [1, .5]]);
    P.wash(poly, { tone: .03, rough: .5, halo: 2.6, edge: .55, edgeR: 3 }); P.clip(poly);
    for (const [a, b] of bands) P.stroke([[a * L, 0], [(a + b) / 2 * L, .4], [b * L, 0]], w * 1.5, { tone: 1.45, dry: [.12, 0, .05, .3], butt: true, bristle: 5, rough: .03, seed: seed + a * 9 });
    P.clip(null); cut(P, [[L * .06, -w * .3], [L * .4, -w * .36], [L * .8, -w * .1]], [.3, w * .16, .3], { erase: .5 });
    ink(P, [[-4, w * .6], [L * .22, w * .98], [L * .6, w * .74], [L * .96, w * .14]], [.4, 1.5, 1.2, .3], { dry: [.1, .05, .2] });
  }
  // The threaded quill: a plum collar and an eye, the only ones she throws.
  function needle(P) {
    quill(P, 330, 9.5, [[.0, .1], [.34, .52], [.68, 1]], 3);
    P.wash(limb([[46, 0], [104, 0]], [9.5, 10.5, 9.5], [9.5, 10.5, 9.5]), { ch: 'V', tone: 1.2, rough: .4, halo: 1.6, edge: .4, edgeR: 3 });
    for (const x of [54, 64, 74, 84, 94]) P.stroke([[x - 4, -10], [x, 0], [x + 4, 10]], [.6, 1.5, .6], { tone: 1.2, detail: 1 });
    P.wash(limb([[14, 0], [15, 0]], 4.4), { tone: .02, rough: 0, halo: 2 }); P.stroke([[8, 0], [14, -5], [21, 0], [14, 5], [8, 0]], 1.4, { ch: 'V', tone: 1.3 });
  }
  function tassel(P) { for (const [a, l] of [[-9, 62], [-3, 74], [4, 70], [10, 58]]) P.stroke([[0, 0], polar([0, 0], a * .5, l * .5), polar([0, 0], a, l)], [[0, 2], [.5, 4], [1, .4]], { ch: 'V', tone: 1.15, dry: [0, .1, .5], halo: 1.4 }); P.wash(limb([[-3, 0], [9, 0]], 5.5), { ch: 'V', tone: 1.35, rough: .3, halo: 1.6 }); }
  function hair(P) { P.stroke([[-4, 0], [60, -4], [130, 1], [190, -4]], [[0, 5], [.2, 7], [.6, 5], [1, .4]], { tone: 1.4, halo: 2.4, dry: [0, .04, .1, .4], bristle: 4 }); P.stroke([[112, 1], [150, 0], [190, -4]], [[0, 3], [.4, 4], [1, .4]], { tone: .02, halo: 1.6, dry: .05 }); cut(P, [[8, -2], [60, -5], [104, -1]], thin(1.4)); }

  function torso(P) {
    const spine = [[-26, 0], [90, -3], [180, 2], [262, 0]], back = [[0, 60], [.25, 66], [.55, 64], [.8, 50], [1, 36]], belly = [[0, 62], [.22, 72], [.5, 68], [.8, 52], [1, 36]], body = limb(spine, back, belly);
    P.wash(body, { tone: 1.2, rough: 2, halo: 5, edge: .3, mott: .2 });
    // the coat: bare paper, open on the chest
    const coat = blob([[-62, -56, 1], [-20, -66], [40, -70], [120, -68], [196, -56], [236, -40, 1], [226, 2], [196, 26], [140, 40], [70, 58], [-20, 66], [-62, 62, 1], [-66, 0]]);
    P.wash(coat, { tone: .035, rough: 1.6, halo: 4.5, edge: .3, edgeR: 7 }); P.clip(coat);
    P.stroke([[-62, -44], [90, -52], [220, -34]], [17, 15, 10], { tone: [.42, .34, .2], dry: [.2, .25, .5], rim: .3, bristle: 8, detail: 1 });
    // a chart of the meridians, printed on the cloth
    for (const l of [[[-62, -14], [60, -20], [150, -12], [226, -20]], [[-62, 16], [50, 14], [120, 18], [200, 8]], [[-30, 42], [30, 40], [90, 36]], [[60, -20], [84, 14]], [[150, -12], [128, 17]]]) ink(P, l, [.6, 1.6, .7], { tone: .85, dry: .12 });
    for (const [x, y] of [[8, -18], [60, -20], [106, -17], [150, -12], [192, -16], [10, 15], [50, 14], [84, 16], [128, 17], [170, 12], [30, 40], [66, 38]]) { P.wash(limb([[x, y], [x + .5, y]], 5), { tone: .02, rough: 0, halo: 0, edge: 0 }); P.wash(limb([[x, y], [x + .5, y]], 3.6), { ch: 'V', tone: 1.3, rough: .2, halo: 0 }); }
    P.clip(null);
    pig(P, [[236, -42], [226, 2], [196, 27], [140, 41], [70, 59], [-58, 66]], [6, 8, 8, 7.5, 7, 6.5], { halo: 2.2, butt: true }); cut(P, [[230, -36], [218, -2], [190, 18], [136, 32], [68, 49], [-26, 57]], [.6, 1.5, 1.5, 1.3, .6]);
    // white bib of the species, spilling over the collar
    furEdge(P, [[262, 16], [236, 38], [206, 48]], 9, 40, 9, 10, { white: 1, seed: 8 });
    // sash
    const sash = curve([[16, -72], [8, 0], [18, 76]], false).concat(curve([[66, 66], [58, 0], [64, -74]], false));
    P.wash(sash, { tone: 1.35, rough: 1.4, halo: 4, edge: .3 }); P.clip(sash); for (const k of [.3, .62]) cut(P, [[lerp(16, 64, k), -72], [lerp(8, 58, k), 0], [lerp(18, 66, k), 74]], [.6, 1.9, .6]); P.clip(null);
    pig(P, [[40, -73], [33, 0], [42, 72]], [4, 5, 4], { halo: 1.4 }); P.wash(blob([[20, 44], [44, 36], [58, 50], [48, 68], [24, 66]]), { ch: 'V', tone: 1.2, rough: .8, halo: 2.6, edge: .4 });
    ink(P, [[-28, -60], [60, -68], [130, -66], [214, -48]], [1.4, 3.6, 3.4, 1.4]);
  }

  // Front and back tails of the coat: pale, printed, plum hem.
  function skirt(P) {
    const q = blob([[-14, -40, 1], [60, -52], [150, -64, 1], [166, -20], [160, 24], [168, 62, 1], [70, 50], [-14, 40, 1]]);
    P.wash(q, { tone: .035, rough: 1.5, halo: 4.5, edge: .32, edgeR: 6 }); P.clip(q);
    P.stroke([[-10, 26], [70, 34], [160, 44]], [10, 13, 15], { tone: [.4, .3, .22], dry: [.2, .3, .5], rim: .3, bristle: 7, detail: 1 });
    for (const l of [[[-14, -18], [70, -24], [160, -32]], [[-14, 6], [70, 6], [160, 4]]]) ink(P, l, [.6, 1.6, .7], { tone: .85, dry: .12 });
    for (const [x, y] of [[34, -21], [84, -25], [124, -29], [54, 6], [104, 5]]) P.wash(limb([[x, y], [x + .5, y]], 3.8), { ch: 'V', tone: 1.3, rough: .2, halo: 1.4 });
    P.clip(null); pig(P, [[148, -66], [165, -20], [158, 24], [166, 64]], [6, 8, 8, 6], { halo: 2, butt: true }); cut(P, [[139, -58], [153, -18], [147, 22], [154, 56]], [.6, 1.6, 1.5, .6]);
    ink(P, [[-10, -39], [60, -52], [148, -65]], [1, 3, 1.4]); ink(P, [[-10, 39], [70, 50], [164, 63]], [1, 3.6, 1.4]);
  }

  function leg(P) {
    const l = limb([[-18, 0], [90, 3], [204, 0]], [[0, 50], [.3, 48], [.6, 34], [1, 22]], [[0, 50], [.3, 52], [.62, 38], [1, 22]]);
    P.wash(l, { tone: (x, y) => 1.1 + .3 * noise(x * .03, y * .03), rough: 1.8, halo: 4.6, edge: .35, mott: .2, dryF: .1, dry: (x, y) => .3 * sstep(-10, -50, y) }); P.clip(l);
    for (const [a, b, c, w] of [[[0, -24], [80, -30], [140, -18], 3.4], [[6, 14], [84, 18], [140, 12], 3]]) cut(P, [a, b, c], thin(w), { erase: .6 });
    // bound shin
    const b = [[142, -44], [210, -44], [210, 44], [142, 44]]; P.wash(b, { tone: .08, rough: 1, halo: 0, edge: .3 }); P.stroke([[142, 20], [208, 14]], [8, 6], { tone: .4, dry: .25, detail: 1 });
    for (let i = 0; i < 6; i++) ink(P, [[142 + i * 12, -34], [150 + i * 12, 0], [156 + i * 12, 34]], [1, 2.3, 1], { tone: 1 });
    P.clip(null); pig(P, [[142, -35], [148, 0], [142, 38]], [4.6, 5.4, 4.6], { halo: 1.6, butt: true }); ink(P, [[152, 34], [184, 26], [206, 22]], [1, 3.4, 1.6]); ink(P, [[152, -30], [184, -24], [206, -21]], [1, 2.6, 1.4]);
  }
  function foot(P) {
    for (const [x, y] of [[104, 10], [94, 18], [78, 21]]) P.wash(blob([[x, y - 7, 1], [x + 18, y - 5], [x + 34, y + 7, 1], [x + 14, y + 6], [x, y + 6, 1]]), { tone: .06, rough: .3, halo: 2, edge: 1.1, edgeR: 3 });
    P.wash(blob([[-34, -8], [-18, -24], [16, -24], [58, -12], [96, -2], [114, 10], [112, 22, 1], [-28, 24, 1], [-40, 10]]), { tone: 1.35, rough: 1.2, halo: 4, edge: .3, mott: .15 });
    cut(P, [[10, -15], [50, -6], [92, 2]], thin(4)); for (const x of [84, 98]) cut(P, [[x, 4], [x + 7, 12], [x + 6, 21]], thin(2.2));
    P.wash(blob([[-40, 20, 1], [116, 20, 1], [112, 30], [-34, 31]]), { tone: .3, rough: .7, halo: 2.6, edge: .7, edgeR: 4 }); for (let i = 0; i < 12; i++) ink(P, [[-32 + i * 12, 21], [-27 + i * 12, 30]], [.5, 1.4, .5], { tone: .9 });
    pig(P, [[-34, 10], [-6, -14], [28, -20]], 4, { halo: 1.6 }); pig(P, [[28, -20], [50, 0], [68, 20]], 4, { halo: 1.6 });
  }

  function arm(P) {
    const f = limb([[90, 0], [160, 2], [222, 0]], [[0, 26], [.5, 22], [1, 17]], [[0, 26], [.5, 24], [1, 17]]);
    P.wash(f, { tone: 1.3, rough: 1.4, halo: 4, edge: .3 }); for (const y of [-9, 4]) cut(P, [[136, y], [174, y + 2], [208, y]], thin(2.6), { erase: .55 });
    for (let i = 0; i < 3; i++) P.stroke([[186 + i * 9, -20], [190 + i * 9, 0], [186 + i * 9, 20]], [1.2, 3, 1.2], { tone: .06, halo: 1 });
    // wide sleeve
    const s = blob([[-34, -20], [-18, -38], [20, -40], [80, -38], [136, -44, 1], [146, 0], [150, 62, 1], [96, 52], [30, 40], [-20, 38], [-38, 14]]);
    P.wash(s, { tone: .035, rough: 1.5, halo: 4.6, edge: .3, edgeR: 6 }); P.clip(s);
    P.stroke([[-20, 26], [60, 32], [146, 46]], [9, 12, 15], { tone: [.4, .34, .28], dry: [.2, .25, .5], rim: .3, bristle: 7, detail: 1 });
    ink(P, [[-30, -8], [40, -12], [142, -14]], [.6, 1.6, .7], { tone: .85 }); ink(P, [[20, 14], [80, 12], [144, 20]], [.6, 1.4, .6], { tone: .85 });
    for (const [x, y] of [[0, -10], [40, -12], [88, -13], [62, 13], [110, 15]]) P.wash(limb([[x, y], [x + .5, y]], 3.8), { ch: 'V', tone: 1.3, rough: .2, halo: 1.4 });
    P.clip(null); pig(P, [[135, -46], [145, 0], [149, 64]], [7, 8.5, 7], { halo: 2, butt: true }); cut(P, [[125, -40], [134, 0], [137, 56]], [.6, 1.6, .6]);
    ink(P, [[-20, -37], [20, -40], [78, -38], [130, -43]], [1, 3.4, 2.6, 1]); ink(P, [[-20, 38], [30, 41], [96, 52], [146, 62]], [1, 4, 3.6, 1.4]);
  }
  const digit = (P, a, ang, L, w) => { const e = polar(a, ang, L * .62), t = polar(e, ang + 12, L * .44); P.wash(blob([polar(t, ang + 104, w * .55), polar(t, ang + 18, 15), polar(t, ang - 78, w * .55)]), { tone: .04, rough: .2, halo: 1.6, edge: 1.1, edgeR: 3 }); P.wash(limb([a, e, t], [w, w * .95, w * .72]), { tone: 1.4, rough: .5, halo: 2.4 }); cut(P, [polar(a, ang - 60, w * .4), polar(e, ang - 90, w * .3)], [.4, 1.6, .4], { erase: .5 }); };
  const palm = P => { P.wash(blob([[-14, -18], [10, -25], [36, -22], [44, 0], [36, 21], [10, 23], [-14, 17]]), { tone: 1.35, rough: 1, halo: 4, edge: .3 }); };
  function handOpen(P) { digit(P, [4, 16], 62, 28, 8); palm(P); for (const [y, a, L] of [[-16, -20, 34], [-5, -5, 40], [7, 10, 38], [17, 28, 30]]) digit(P, [30, y], a, L, 8.4); }
  // two fingers out, the others folded: how she holds a pulse, and a quill
  function handPoint(P) { palm(P); for (const [y, a] of [[-14, -3], [-2, 3]]) digit(P, [30, y], a, 46, 8.4); for (const y of [10, 20]) P.wash(limb([[30, y], [46, y + 3]], [9, 8]), { tone: 1.4, rough: .5, halo: 2.4 }); P.wash(limb([[8, 18], [34, 14]], [8.5, 7]), { tone: 1.4, rough: .5, halo: 2.4 }); }
  function handFist(P) { P.wash(blob([[-14, -19], [10, -28], [40, -26], [54, -8], [52, 14], [36, 26], [8, 25], [-14, 17]]), { tone: 1.35, rough: 1.1, halo: 4.2, edge: .3 }); for (const y of [-16, -2, 12]) P.wash(limb([[34, y], [54, y + 1]], [8.6, 7.6]), { tone: 1.4, rough: .5, halo: 2.4 }); P.wash(limb([[8, 18], [28, 25], [44, 18]], [9, 9.5, 7]), { tone: 1.4, rough: .5, halo: 2.4 }); cut(P, [[2, -19], [20, -24], [38, -22]], thin(2.6)); }

  function ear(P) { const o = blob([[-14, -18], [8, -30], [34, -26], [48, -4], [40, 18], [12, 26], [-12, 16]]); P.wash(o, { tone: 1.2, rough: 1, halo: 3.6, edge: .3 }); P.clip(o); P.wash(blob([[2, -12], [24, -14], [34, -2], [24, 12], [4, 12]]), { ch: 'V', tone: .9, rough: 1, halo: 0, edge: .4, edgeR: 4 }); P.clip(null); cut(P, [[-4, -22], [18, -25], [36, -14]], thin(2.6)); furEdge(P, [[-8, 14], [10, 20]], 4, 26, 5, -60, { white: 1, seed: 3 }); }
  // rolled needle case, tied at the hip
  function roll(P) { ink(P, [[0, -4], [2, 12], [0, 26]], 2.4, { halo: 1.4 }); const r = blob([[-24, 22], [24, 20], [30, 34], [28, 84], [22, 96], [-22, 97], [-29, 84], [-30, 34]]); P.wash(r, { tone: 1.2, rough: 1, halo: 3.6, edge: .3 }); P.clip(r); for (const y of [34, 84]) pig(P, [[-32, y], [0, y + 3], [32, y]], 4); for (const x of [-14, 0, 14]) cut(P, [[x, 40], [x + 1, 60], [x, 78]], thin(2)); P.clip(null); for (const [x, a] of [[-14, -96], [-3, -90], [9, -84]]) P.stroke([[x, 24], polar([x, 24], a, 22)], [[0, 2.6], [1, .5]], { tone: 1.2, halo: 1.2 }); }
  // the rattle: hollow quills at the end of her tail
  function rattle(P) { for (const [a, l, w] of [[-20, 84, 7], [22, 82, 7], [-9, 98, 7.5], [11, 96, 7.5], [1, 106, 8]]) { const f = frame([0, 0], a); P.wash(limb([f(-4, 0), f(l * .5, 0), f(l, 0)], [[0, w * .4], [.55, w * .8], [.9, w], [1, w * .7]]), { tone: .04, rough: .4, halo: 2.4, edge: .7, edgeR: 3 }); P.stroke([f(2, 0), f(l * .32, 0)], [w * .5, w * .6], { tone: 1.4, dry: [0, .1, .4], detail: 1 }); P.wash(limb([f(l * .97, 0), f(l, 0)], w * .5), { tone: 1.5, rough: 0, halo: 0 }); } P.wash(blob([[-16, -14], [6, -16], [18, 0], [6, 16], [-16, 14]]), { tone: 1.35, rough: 1, halo: 3 }); }

  function head(P, o) {
    const h = (x, y, c) => c ? [x, y, 1] : [x, y], op = o.open || 0, jaw = frame([10, 32], op * 26);
    if (op > .1) { P.wash(blob([h(24, 24), h(88, 18), jaw(70, -6), jaw(26, 4)]), { ch: 'V', tone: 1.3, rough: .8, halo: 0 }); }
    P.wash(blob([jaw(-52, 0), jaw(0, -6), jaw(50, -8), jaw(80, -8), jaw(84, 4), jaw(60, 18), jaw(10, 30), jaw(-46, 28)]), { tone: 1.15, rough: 1.3, halo: 4, edge: .3 });
    if (op > .1) for (const x of [66, 74]) P.wash(blob([jaw(x - 4, -5, 1), jaw(x + 1, -21, 1), jaw(x + 5, -5, 1)]), { tone: .02, rough: .1, halo: 1.6, edge: .8, edgeR: 2 });
    // a long blunt skull: high nose, no stop
    const sk = blob([h(-78, 6), h(-72, -40), h(-38, -68), h(6, -74), h(52, -66), h(92, -50), h(118, -28), h(122, -2), h(108, 18), h(74, 26), h(30, 34), h(-14, 46), h(-60, 42)]);
    P.wash(sk, { tone: (x, y) => 1.1 + .3 * noise(x * .04, y * .04), rough: 1.7, halo: 5, edge: .3, mott: .2, dryAng: 175, dryF: .13, dry: (x, y) => .3 * sstep(0, -70, y) }); P.clip(sk);
    // pale muzzle and cheek
    P.wash(blob([h(126, -20), h(104, -30), h(82, -16), h(70, 4), h(40, 16), h(30, 34), h(78, 34), h(126, 20)]), { tone: .1, rough: 2.2, halo: 0, knock: .93, edge: .25, edgeR: 6 });
    hairs(P, scatter(22, 6, r => [-60 + r() * 120, -50 + r() * 60, (r() - .5) * 20, .7 + r() * .6]), 172, 16, { erase: .55, w: 1.6 });
    P.clip(null);
    // white band under the cheek
    furEdge(P, [h(30, 34), h(-10, 47), h(-46, 46), h(-72, 26)], 14, 44, 9, -22, { white: 1, seed: 14, curl: 16 });
    // nose, mouth, whiskers
    P.wash(blob([h(104, -34), h(120, -30), h(128, -16), h(122, -4), h(110, -6), h(102, -18)]), { tone: 1.6, rough: .5, halo: 2.2 }); cut(P, [h(110, -28), h(119, -23)], [1.8, .8], { erase: .9 });
    ink(P, [h(116, -4), h(110, 12), h(84, 20), h(56, o.smile ? 14 : 22)], [.8, 2.4, 3, .7], { tone: 1.6 });
    P.wash(blob([h(96, 14, 1), h(100, 30, 1), h(108, 12, 1)]), { tone: .01, rough: .1, halo: 1.8, edge: 1, edgeR: 2 });
    for (let i = 0; i < 5; i++) P.stroke([h(98 - i * 5, 0 + i * 3), h(72 - i * 6, 6 + i * 13), h(34 - i * 6, 18 + i * 20)], [1.6, 1.3, .3], { tone: i % 2 ? .02 : 1.5, halo: .9 });
    // eye
    if (o.eye === 'shut') { cut(P, [h(20, -30), h(38, -21), h(58, -28)], [1, 4.6, 1], { erase: .96 }); }
    else if (o.eye === 'pain') { cut(P, [h(20, -42), h(54, -26), h(22, -12)], [1.2, 5.2, 1.2], { erase: .96 }); }
    else {
      const w = o.eye === 'wide' ? 4 : 0, e = [h(16, -26), h(28, -40 - w), h(48, -39 - w), h(62, -24), h(46, -13 + w), h(26, -14 + w)]; P.wash(blob(e), { tone: .01, rough: .2, halo: 1.4, mott: 0 }); P.clip(blob(e));
      P.wash(limb([h(42, -27), h(42.5, -27)], 11.5), { ch: 'V', tone: 1.2, rough: 0, halo: 0, edge: .5, edgeR: 3 }); P.wash(limb([h(44, -27), h(44.5, -27)], 5), { tone: 2, rough: 0, halo: 0, knock: 0 }); P.wash(limb([h(38, -32), h(38.5, -32)], 3), { tone: 0, rough: 0, halo: 0 }); P.clip(null);
      const f = o.eye === 'hard' ? 7 : 0; if (!o.eye) { P.clip(blob(e)); P.wash(blob([h(6, -52), h(72, -52), h(72, -27), h(40, -33), h(6, -26)]), { tone: 1.2, rough: .4, halo: 0 }); P.clip(null); } ink(P, [h(10, -30 - f * .5), h(30, -44 + f * .4 - w), h(52, -40 + f - w), h(66, -22)], [1, 5, 4.6, 1.2], { tone: 2 }); cut(P, [h(8, -50 - w), h(32, -57 + f - w), h(58, -46 + f)], [1, 4.4, 1], { erase: .85 });
    }
    // small round lens, plum cord
    P.stroke(Array.from({ length: 19 }, (_, i) => polar([40, -27], -90 + i * 20, 29)), 2.6, { ch: 'V', tone: 1.35, halo: 1.5 }); cut(P, [h(54, -46), h(63, -36)], [.6, 2.6, .6], { erase: .9 });
    P.stroke([h(12, -24), h(-20, -16), h(-52, -20)], [2, 1.8, 1.4], { ch: 'V', tone: 1.3, halo: 1.4 }); P.stroke([h(66, -38), h(80, -46), h(92, -44)], [2, 2.2, 1.4], { ch: 'V', tone: 1.3, halo: 1.4 });
    ink(P, [h(-72, -40), h(-38, -69), h(6, -75), h(52, -67), h(92, -51)], [1, 4, 4, 3, 1], { tone: 1.5 });
  }
  const H1 = (name, o) => ({ name, x0: -130, x1: 150, y0: -100, y1: 116, s: 1.5, draw: P => head(P, o) });
  const Q = (name, L, w, b, seed) => ({ name, x0: -14, x1: L + 8, y0: -w - 5, y1: w + 5, s: 1.3, draw: P => quill(P, L, w, b, seed) });
  return [
    { name: 'i.torso', x0: -60, x1: 300, y0: -94, y1: 104, s: 1.3, draw: torso }, { name: 'i.skirt', x0: -30, x1: 186, y0: -82, y1: 82, s: 1.25, draw: skirt }, { name: 'i.leg', x0: -40, x1: 226, y0: -66, y1: 68, s: 1.25, draw: leg }, { name: 'i.foot', x0: -60, x1: 156, y0: -44, y1: 42, s: 1.25, draw: foot },
    { name: 'i.arm', x0: -58, x1: 236, y0: -62, y1: 82, s: 1.25, draw: arm }, { name: 'i.open', x0: -30, x1: 116, y0: -62, y1: 74, s: 1.3, draw: handOpen }, { name: 'i.point', x0: -30, x1: 116, y0: -46, y1: 48, s: 1.3, draw: handPoint }, { name: 'i.fist', x0: -30, x1: 78, y0: -44, y1: 48, s: 1.3, draw: handFist },
    { name: 'i.ear', x0: -40, x1: 64, y0: -44, y1: 50, s: 1.4, draw: ear }, { name: 'i.roll', x0: -44, x1: 44, y0: -12, y1: 108, s: 1.3, draw: roll }, { name: 'i.rattle', x0: -30, x1: 122, y0: -48, y1: 48, s: 1.3, draw: rattle },
    Q('i.long0', 430, 9, [[.0, .16], [.36, .6], [.82, 1]], 1), Q('i.long1', 410, 9.6, [[.0, .28], [.5, .74]], 7), Q('i.mid0', 300, 10, [[.0, .2], [.44, .72]], 12), Q('i.mid1', 280, 10.5, [[.0, .34], [.62, 1]], 17), Q('i.short', 170, 9.5, [[.0, .5], [.8, 1]], 21),
    { name: 'i.needle', x0: -14, x1: 338, y0: -17, y1: 17, s: 1.5, draw: needle }, { name: 'i.tassel', x0: -12, x1: 82, y0: -20, y1: 20, s: 1.4, draw: tassel }, { name: 'i.hair', x0: -14, x1: 200, y0: -16, y1: 14, s: 1.3, draw: hair },
    H1('i.head', { smile: 1 }), H1('i.headHard', { eye: 'hard' }), H1('i.headFierce', { eye: 'hard', open: .8 }), H1('i.headHurt', { eye: 'pain', open: 1 }), H1('i.headBlink', { eye: 'shut', smile: 1 }), H1('i.headWide', { eye: 'wide', open: .4 }),
  ].map(p => ({ ch: 'V', ...p }));
})();
