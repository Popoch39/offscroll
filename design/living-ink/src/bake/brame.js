'use strict';
// Brame, a stag king whose greatsword and antler broke and were mended with gold.
// Bones are painted straight along +x and posed at run time: a limb from its upper joint down (+y is its back side),
// the spine and neck from the pelvis up (+y is the chest side). The sword runs along +x with the near hand at the origin.

const BRAME_PARTS = (() => {
  const dark = (P, pts, w, o = {}) => P.stroke(pts, w, { tone: 1.3, dry: [.2, .04, .22], detail: 1, ...o });
  const cut = (P, pts, w, o = {}) => P.stroke(pts, w, { erase: .74, dry: [.42, .25, .55], bristle: 6, detail: 1, ...o });
  const gold = (P, pts, w, o = {}) => P.stroke(pts, w, { ch: 'V', tone: .82, halo: 2.4, dry: .02, rim: .7, detail: 1, ...o });
  const thin = w => [[0, w * .25], [.25, w], [.7, w * .75], [1, .3]];
  const form = (P, poly, o, inside) => { P.wash(poly, { rough: 1.4, halo: 4.5, edge: .3, mott: .22, ...o }); if (inside) { P.clip(poly); inside(); P.clip(null); } };
  // A mended crack: a jagged line of gold with short branches.
  const crack = (P, pts, w, seed, branches = 3) => {
    const r = rng(seed), q = [], J = i => Math.min(w * 5, len(pts[i], pts[i + 1]) * .22), L = Math.min(w * 6, len(pts[0], pts[1]) * .5);
    for (let i = 0; i < pts.length - 1; i++) for (let k = 0; k < 4; k++) q.push([...add(mix(pts[i], pts[i + 1], k / 4), k ? [(r() - .5) * J(i), (r() - .5) * J(i)] : [0, 0]), 1]); q.push(pts[pts.length - 1]);
    for (let i = 0; i < branches; i++) { const p = q[2 + Math.floor(r() * (q.length - 3))], a = r() * 360, m = polar(p, a, L); gold(P, [p.slice(0, 2), m, polar(m, a + 50 * (r() - .5), L)], [w * .6, w * .4, .4]); }
    gold(P, q, [[0, w * .5], [.3, w], [.8, w * .8], [1, w * .3]]);
  };

  // ---------- body ----------
  function torso(P) {
    const W = [[0, 84], [.16, 84], [.34, 80], [.62, 104], [.84, 90], [1, 52]], body = limb([[-24, 0], [110, -3], [220, 2], [338, 0]], W, W);
    form(P, body, { tone: .5, halo: 5.5 }, () => {
      for (let r = 0; r < 13; r++) for (let i = 0; i < 9; i++) {
        const x = 330 - r * 25 , y = -124 + i * 31 + (r % 2) * 15.5, lit = clamp((y + 100) / 200), s = blob([[x + 26, y - 15], [x + 26, y + 15], [x + 4, y + 15], [x - 13, y, 1], [x + 4, y - 15]]);
        P.wash(s, { tone: lerp(1.35, .72, lit * lit), halo: 1.7, rough: .5, edge: .3, edgeR: 4 }); cut(P, [[x + 18, y - 7], [x + 8, y - 7], [x - 3, y - 1]], [.4, 1.7, .4], { dry: .15 });
      }
    });
    crack(P, [[232, 92], [190, 40], [128, 36], [84, -16]], 4.4, 21, 4);
    // belt and buckle, carved with a bare tree
    const belt = curve([[-12, -90], [-2, 0], [-10, 92]], false).concat(curve([[36, 92], [46, 0], [36, -90]], false));
    form(P, belt, { tone: 1.4, halo: 4 }, () => { for (const x of [2, 28]) cut(P, [[x - 6, -88], [x + 4, 0], [x - 4, 88]], 1.3, { dry: .1 }); });
    form(P, blob([[14, 6], [-12, 32], [14, 60], [44, 32]]), { ch: 'V', tone: .85, halo: 3, edge: .9, edgeR: 5 }, () => { dark(P, [[-6, 32], [38, 32]], 2.2); dark(P, [[32, 18], [16, 32], [32, 46]], 2); });
  }
  function neck(P) {
    const n = limb([[-26, 0], [100, 0], [216, 0]], [[0, 74], [.5, 52], [1, 42]], [[0, 74], [.5, 54], [1, 40]]);
    form(P, n, { tone: 1, halo: 4.5, dryAng: 0, dryF: .12, dry: (x, y) => .3 * sstep(10, 60, y) }, () => { for (const y of [-34, -12, 14]) cut(P, [[-20, y * 1.4], [90, y], [200, y * .8]], thin(4)); });
  }
  const tuft = (white, seed) => P => P.stroke([[-6, 0], [52, -6], [118, 3]], [[0, 2], [.12, 9], [.32, 13], [.64, 9], [1, .4]], white ? { tone: [.02, .06, .34], halo: 2.2, rim: .9, dry: [0, .12, .45], seed } : { tone: 1.3, halo: 2.2, dry: [0, .14, .55], bristle: 6, seed });
  function link(ch) { return P => { const o = Array.from({ length: 15 }, (_, k) => [14 * Math.cos(k * .449), 9.5 * Math.sin(k * .449)]); P.stroke(o, 3.4, ch ? { ch: 'V', tone: .85, halo: 2.2, rim: .8 } : { tone: .12, halo: 2.2, rim: 1.8 }); }; }

  // ---------- head ----------
  // eye: open | hard | pain | shut
  const skull = eye => P => {
    const sk = curve([[-66, 8], [-58, -36], [-22, -60], [22, -56], [58, -38], [98, -20], [140, -10], [166, 0], [175, 13], [168, 25, 1], [140, 26], [108, 28], [76, 34], [44, 54], [4, 62], [-38, 56]], true);
    form(P, sk, { tone: .3, edge: .35, edgeR: 6, halo: 5, rough: .8 }, () => {
      P.stroke([[-30, 54], [30, 50], [90, 28], [164, 24]], [20, 17, 9, 5], { erase: .92, dry: [.4, .2, .1] });
      P.stroke([[-50, -40], [20, -52], [80, -26], [140, -8]], [14, 13, 9, 6], { tone: [.8, .9, .7, .4], dry: [.1, .15, .3, .5], bristle: 6, detail: 1 });
      P.stroke([[142, -8], [152, 10], [148, 26]], [8, 9, 7], { erase: .95 });
      hairs(P, scatter(56, 7, r => [-56 + r() * 116, -34 + r() * 62, (r() - .5) * 26]), 182, 20, { tone: .7, w: .9 });
    });
    dark(P, [[-20, -60], [24, -57], [60, -38], [100, -20], [150, -8]], [1, 3, 3, 2.4, 1]); dark(P, [[167, 25], [140, 26], [108, 28], [84, 32]], [1.4, 2.8, 2.8, .6], { dry: 0 });
    form(P, blob([[152, -8], [168, -6], [178, 7], [174, 18], [160, 17], [154, 6]]), { tone: 1.5, halo: 2 }, () => cut(P, [[160, -3], [168, -1], [173, 7]], thin(2.4)));
    if (eye === 'pain') { P.stroke([[18, -22], [44, -12], [66, -4]], [1, 5.5, 1.4], { tone: 1.55, detail: 1 }); P.stroke([[20, 2], [44, -10], [62, -8]], [.8, 4, 1], { tone: 1.55, detail: 1 }); }
    else if (eye === 'shut') { P.stroke([[14, -16], [38, -8], [66, -3]], [1, 5, 1.2], { tone: 1.55, detail: 1 }); }
    else {
      const h = eye === 'hard' ? 3.5 : 0; P.wash(curve([[18, -13 + h, 1], [34, -18 + h * 1.4], [54, -14 + h], [65, -4, 1], [46, -2], [30, -5]], true), { tone: .01, halo: 2.4, rough: .1, mott: 0 });
      P.wash(limb([[46, -9 + h * .6], [46.6, -8.4 + h * .6]], 7), { ch: 'V', tone: .95, halo: 0, knock: 0, rough: .1 }); P.stroke([[39, -8 + h * .5], [54, -7 + h * .5]], [.8, 2.6, .8], { tone: 1.6, detail: 1 });
      P.stroke([[6, -12 + h * .4], [30, -20 + h * 1.3], [52, -18 + h * 1.4], [69, -3]], [1, 6, 6, 1.6], { tone: 1.55, detail: 1 }); dark(P, [[22, -7], [44, 0], [64, -3]], [.6, 2.4, 1]);
    }
    const b = eye === 'hard' ? 6 : 0; P.stroke([[0, -36 - b * .4], [30, -36 + b * .3], [58, -25 + b], [76, -8]], [1, 5, 6.5, 1], { tone: 1.4, dry: .1, detail: 1 });
    // the dark tear line every stag carries
    P.stroke([[62, -4], [79, 5], [89, 16], [91, 26]], [2, 5, 4, .6], { tone: 1.45, dry: [0, 0, .2, .5], detail: 1 });
    furEdge(P, [[34, 52], [-6, 58], [-48, 44]], 10, 52, 9, -40, { white: 1, seed: 6, curl: 16 });
    furEdge(P, [[-44, -42], [-12, -58], [22, -56]], 11, 38, 8, 24, { seed: 9, curl: 24 });
  };
  function jaw(P) {
    // hinge at the origin; the inside of the mouth is painted on it, so it shows when it opens
    form(P, curve([[-8, 2, 1], [30, -10], [90, -14], [140, -12], [142, -2], [90, 6], [30, 18]], true), { tone: 1.45, halo: 0, rough: .5 }, () => P.stroke([[36, 0], [80, -7], [126, -7]], [2, 7, 3], { ch: 'V', tone: .8 }));
    form(P, curve([[-14, -4], [20, 4], [70, -1], [126, -5], [148, -6, 1], [150, 4], [132, 11], [90, 15], [44, 26], [2, 32], [-18, 18]], true), { tone: .05, edge: .45, edgeR: 6, halo: 4, rough: .6 }, () => P.stroke([[0, 28], [60, 18], [130, 8]], [7, 6, 3], { tone: .5, dry: .25, detail: 1 }));
    dark(P, [[149, 3], [130, 12], [90, 16], [44, 27], [0, 33]], [1, 3, 3, 3.4, 1], { dry: 0 });
    furEdge(P, [[70, 20], [30, 30], [-10, 32]], 11, 62, 10, -62, { seed: 5, curl: 26 });
  }
  function ear(P) {
    form(P, blob([[-8, -10], [40, -28], [96, -22], [138, 2, 1], [92, 20], [36, 22], [-8, 12]]), { tone: .85 });
    form(P, blob([[12, -4], [50, -14], [94, -9], [120, 2], [88, 10], [40, 12]]), { tone: .04, halo: 0 }, () => P.stroke([[10, 8], [60, 8], [116, 2]], [8, 8, 1], { tone: .6, dry: .3, detail: 1 }));
    furEdge(P, [[14, 6], [60, 8]], 6, 34, 5, -20, { white: 1, seed: 4 });
  }
  const antler = snapped => P => {
    const tine = (pts, w0) => form(P, limb(pts, [w0, w0 * .72, 1]), { tone: 1.25, halo: 4, rough: 1 }, () => cut(P, pts.map(p => [p[0] - 2, p[1] - w0 * .3]), thin(w0 * .3)));
    if (snapped) {
      form(P, limb([[0, 0], [56, -44], [128, -72]], [18, 14, 13], undefined, false), { tone: 1.2 }, () => cut(P, [[6, -6], [60, -50], [120, -76]], thin(4))); tine([[26, -16], [40, 40], [86, 78]], 11);
      for (const [x, y, l] of [[126, -86, 24], [130, -74, 34], [126, -62, 16]]) P.stroke([[x - 6, y], [x + l, y - 6]], [6, .4], { tone: 1.3, halo: 1.6 });
    } else {
      const beam = [[0, 0], [56, -44], [140, -74], [236, -58], [318, 0], [372, 62]];
      tine([[24, -16], [40, 48], [98, 96]], 12); tine([[112, -66], [128, 4], [186, 44]], 12); tine([[232, -56], [236, 14], [282, 72]], 11); tine([[262, -48], [330, -76], [398, -62]], 10); tine([[318, 2], [378, 0], [422, 26]], 8);
      form(P, limb(beam, [[0, 19], [.08, 16], [.5, 13], [.85, 8], [1, 1.5]]), { tone: 1.28, rough: 1.4 }, () => { for (const k of [-6, 0, 6]) cut(P, beam.map(p => [p[0], p[1] + k]), [.5, 2, 1.6, .4], { dry: [.3, .4, .5] }); });
      crack(P, [[164, -88], [182, -73], [168, -62], [184, -48]], 5, 71, 2); crack(P, [[226, 14], [240, 20], [250, 10]], 3.4, 75, 1);
      for (const [x, y, l] of [[166, -52, 26], [184, -44, 44]]) gold(P, [[x, y], [x + l * .6, y + 2], [x + l, y]], [3, 2, 3.6], { halo: 1.6 });
    }
    P.wash(limb([[-4, 4], [6, -4]], 22), { tone: 1.35, halo: 3, rough: 3 });
  };

  // ---------- arms ----------
  function upperArm(P) {
    form(P, limb([[-10, 0], [88, 2], [178, 0]], [[0, 42], [.4, 42], [1, 31]], [[0, 42], [.5, 38], [1, 31]]), { tone: 1.2, halo: 5 }, () => { cut(P, [[4, -26], [90, -22], [170, -14]], thin(6)); cut(P, [[20, 12], [100, 14], [168, 6]], thin(4)); });
  }
  function forearm(P) {
    const v = limb([[-6, 0], [84, 0], [168, 0]], [[0, 34], [.35, 35], [1, 22]], [[0, 33], [.35, 33], [1, 22]]);
    form(P, v, { tone: .08, edge: .6, edgeR: 6, halo: 5 }, () => { P.stroke([[-4, 22], [84, 22], [168, 15]], [12, 13, 8], { tone: .65, dry: .2, detail: 1 }); for (const x of [30, 66, 102, 138]) dark(P, [[x, -40], [x + 13, 0], [x, 40]], [1, 3, 1]); });
    dark(P, arc(v, .02, .44), [1, 3, 2]); dark(P, arc(v, .54, .95), [2, 4, 1]); crack(P, [[12, -6], [84, -4], [136, 8]], 3.4, 51, 2); gold(P, [[162, -25], [166, 0], [162, 25]], 5);
  }
  const elbow = P => form(P, blob([[-30, -20], [0, -34], [30, -18], [34, 8], [8, 32], [-26, 22]]), { tone: 1.35, halo: 4 }, () => { cut(P, [[-22, -14], [0, -24], [22, -10]], thin(4)); gold(P, [[-8, 14], [8, 0], [18, 14]], [.8, 2.4, .8], { halo: 0 }); });
  function fist(P) {
    form(P, blob([[-32, -20], [-10, -29], [22, -26], [34, -6], [30, 14], [2, 23], [-28, 17], [-38, 0]]), { tone: 1.34, halo: 4.5 }, () => cut(P, [[-28, -14], [-4, -23], [24, -18]], thin(4)));
    for (let i = 0; i < 4; i++) { const x = -22 + i * 15.5; P.wash(limb([[x - 2, -10], [x + 3, 6], [x - 1, 19]], [8.6, 8.4, 6.6]), { tone: 1.4, halo: 2.4, rough: .4 }); cut(P, [[x - 1, -7], [x + 2, 4]], thin(2.6)); }
    P.wash(limb([[-8, -24], [16, -20], [34, -9]], [9, 8.2, 5.6]), { tone: 1.4, halo: 2.4, rough: .4 }); gold(P, [[-30, -8], [-12, -14], [2, -8]], [1, 2.8, 1], { halo: 1.4 });
  }
  function open(P) {
    form(P, blob([[-16, -18], [14, -24], [40, -20], [48, 0], [40, 20], [12, 24], [-16, 16]]), { tone: 1.34, halo: 4.5 }, () => cut(P, [[-10, -10], [16, -16], [38, -12]], thin(4)));
    for (const [y, a, l] of [[-16, -22, 34], [-5, -6, 40], [7, 10, 38], [16, 27, 30]]) { const e = polar([36, y], a, l * .6); P.wash(limb([[30, y], e, polar(e, a + 16, l * .55)], [8.6, 8, 5]), { tone: 1.4, halo: 2.4, rough: .4 }); }
    P.wash(limb([[4, 16], [20, 34], [34, 40]], [9, 8, 5]), { tone: 1.4, halo: 2.4, rough: .4 }); gold(P, [[-14, -8], [6, -2], [22, -8]], [1, 2.8, 1], { halo: 1.4 });
  }
  // one leaf of the pauldron, worn on the shoulder: origin at the joint, +x down the arm
  const plate = i => P => {
    const r = 74 - i * 7, up = p => [p[1], -p[0]], pl = blob([[-r, 4], [-r * .7, -46], [0, -66], [r * .72, -44], [r, 6], [r * .5, 16], [4, 36, 1], [-r * .5, 16]].map((p, k) => k === 6 ? [...up(p), 1] : up(p)));
    form(P, pl, { tone: (x, y) => .95 + .45 * sstep(-r, r, y), halo: 4.5, edge: .4 }, () => {
      cut(P, [[-60, 0], [-10, -3], [32, -4]], thin(3)); for (const s of [-1, 1]) for (const k of [-.1, .22, .5]) cut(P, [[-26 + k * 60, -2], [-34 + k * 60, -s * r * .4], [-30 + k * 62, -s * r * .8]], thin(2.4));
    });
    gold(P, [[-r * .94, 6], [-r * .5, 15], [4, 34], [r * .5, 15], [r * .94, 8]].map(up), [1.5, 3.4, 4, 3.4, 1.5], { halo: 1.6 });
    if (!i) crack(P, [[-54, -6], [-12, -26], [8, 0], [-38, 14]].map(up), 3.8, 61, 3);
  };

  // ---------- legs ----------
  function femur(P) {
    form(P, limb([[-20, 0], [90, -4], [190, 0]], [[0, 56], [.4, 52], [1, 33]], [[0, 56], [.4, 46], [1, 32]]), { tone: 1.12, halo: 5, dryAng: 0, dryF: .1, dry: (x, y) => .3 * sstep(0, 50, y) }, () => { for (const [y, w] of [[-26, 6], [-4, 4], [22, 5]]) cut(P, [[0, y], [90, y * .9], [182, y * .5]], thin(w)); });
  }
  function tibia(P) {
    form(P, limb([[-8, 0], [80, 6], [190, 0]], [[0, 34], [.35, 32], [1, 19]], [[0, 32], [.3, 36], [1, 19]]), { tone: 1.25, halo: 5 }, () => cut(P, [[10, 16], [90, 20], [178, 6]], thin(5)));
    const gr = curve([[-26, -10, 1], [-34, -30], [6, -46], [80, -42], [150, -26], [172, -12, 1], [120, -2], [60, 2], [10, 6]], true);
    form(P, gr, { tone: .08, edge: .6, edgeR: 6, halo: 4 }, () => { P.stroke([[0, -4], [80, -8], [160, -10]], [8, 9, 5], { tone: .55, dry: .2, detail: 1 }); for (const x of [24, 54, 84, 114]) dark(P, [[x - 8, -52], [x + 6, -22], [x, 8]], [.8, 2.6, .8], { tone: .9 }); });
    gold(P, [[-24, -8], [-33, -30], [6, -46], [80, -42], [148, -26]], [2, 4.4, 3.4, 2.4, .8]); crack(P, [[20, -34], [70, -20], [118, -22]], 2.6, 33, 2);
  }
  function cannon(P) {
    form(P, limb([[-6, 0], [58, 0], [120, 0]], [[0, 21], [.3, 16], [.75, 14], [1, 20]], [[0, 23], [.3, 17], [.75, 15], [1, 21]]), { tone: 1.3, halo: 4.5 }, () => cut(P, [[6, -8], [58, -6], [112, -8]], thin(4)));
  }
  function hoof(P) {
    // fetlock at the origin, sole 42 below
    form(P, curve([[-28, -4, 1], [26, -8, 1], [58, 20], [71, 42, 1], [28, 42, 1], [21, 28], [13, 42, 1], [-32, 42, 1], [-36, 20]], true), { tone: 1.4, halo: 4 }, () => { cut(P, [[22, 0], [42, 20], [54, 38]], thin(4)); cut(P, [[-12, 4], [4, 20], [12, 38]], thin(3)); });
    furEdge(P, [[-30, -14], [0, -8], [26, -16]], 9, 32, 7, 84, { white: 1, seed: 26 });
  }

  // ---------- cloth, painted flat and hung on simulated points ----------
  function tunic(P) {
    // x across (0 back, 260 front), y from belt to torn hem
    const t = curve([[4, -8, 1], [130, -10], [256, -8, 1], [262, 100], [266, 250, 1], [232, 226], [204, 268, 1], [172, 222], [146, 206, 1], [114, 252], [82, 286, 1], [54, 246], [14, 270, 1], [-2, 130]], true);
    form(P, t, { tone: (x, y) => 1.12 + .3 * noise(x * .02, y * .02), halo: 5, dryAng: 90, dryF: .1, dry: (x, y) => .36 * sstep(150, 280, y) }, () => { for (const [a, b, c, w] of [[30, 26, 34, 7], [66, 64, 76, 5], [104, 108, 112, 6], [146, 152, 148, 4], [186, 196, 200, 7], [226, 238, 246, 5]]) cut(P, [[a, -4], [b, 120], [c, 262]], thin(w)); });
    crack(P, [[22, 60], [40, 130], [28, 210]], 3, 90, 3);
  }
  function tabard(P) {
    // hangs along +x: the emblem is a tree split in two and mended
    const t = curve([[-6, -36, 1], [100, -40], [204, -44, 1], [240, 0, 1], [204, 44, 1], [100, 40], [-6, 36, 1]], true);
    form(P, t, { tone: .05, edge: .5, edgeR: 6, halo: 4 }, () => {
      P.stroke([[0, 26], [100, 28], [204, 32]], [8, 10, 6], { tone: .3, dry: .3, detail: 1 });
      for (const s of [-1, 1]) { dark(P, [[208, s * 3], [140, s * 3], [110, s * 5]], [2.4, 3.6, 2]); for (const [x, l, h] of [[130, 26, 26], [114, 28, 44], [104, 20, 62], [142, 18, 14]]) dark(P, [[x, s * 5], [x - h * .45, s * l * .7], [x - h, s * l]], [2.4, 2.4, .6], { dry: 0 }); }
      crack(P, [[20, 2], [110, -2], [226, 0]], 3, 14, 2);
    });
    dark(P, [[-4, -36], [100, -40], [204, -44], [240, 0]], [1.4, 3, 3, 2]); dark(P, [[-4, 36], [100, 40], [204, 44], [240, 0]], [1.4, 3, 3, 2]); gold(P, [[196, -44], [231, 0], [196, 44]], [3, 4.4, 3]);
  }
  function mantle(P) {
    // x across (0 back edge, 300 front edge), y from collar to torn hem at 720
    const m = curve([[40, -14, 1], [150, -20], [262, -14, 1], [284, 180], [300, 420], [306, 690, 1], [276, 640], [250, 716, 1], [222, 654], [186, 726, 1], [160, 668], [120, 734, 1], [96, 664], [58, 722, 1], [34, 654], [-10, 702, 1], [-2, 420], [18, 180]], true);
    form(P, m, { tone: (x, y) => 1.04 + .32 * noise(x * .014, y * .014), dry: (x, y) => .6 * sstep(500, 730, y), dryAng: 90, dryF: .08, halo: 6 }, () => {
      for (const [a, b, c, w] of [[62, 40, 24, 8], [98, 88, 70, 5], [138, 138, 124, 9], [178, 186, 176, 5], [216, 236, 246, 7], [246, 270, 284, 4]]) cut(P, [[a, 10], [b, 340], [c, 690]], thin(w));
      const r = rng(41); for (let i = 0; i < 34; i++) { const f = frame([24 + r() * 250, 90 + r() * 470], 60 + r() * 60, .8 + r() * .4); cut(P, f.all([[-18, 0], [0, 0], [24, 0]]), [.4, 1.3, .4], { erase: .6 }); for (const s of [-1, 1]) for (const k of [-6, 3, 11]) cut(P, f.all([[k, 0], [k + 5, 6 * s], [k + 4, 12 * s]]), [.5, 2.4, .5], { erase: .55 }); }
    });
    crack(P, [[86, 70], [60, 220], [94, 350], [56, 490], [70, 640]], 4.6, 5, 6); crack(P, [[204, 260], [226, 400], [196, 540]], 3.4, 9, 3);
    for (const [x, y, a] of [[74, 140, 10], [66, 246, -14], [86, 330, 16], [72, 430, -10], [58, 530, 12]]) P.stroke([polar([x, y], a, -20), polar([x, y], a, 20)], [1.4, 3, 1.4], { tone: .05, halo: 1.6, rim: 1.4, detail: 1 });
  }

  // ---------- the sword ----------
  const G0 = 44; // guard, from the near hand
  function hilt(P) {
    form(P, [[-108, -12, 1], [G0 - 14, -13, 1], [G0 - 14, 13, 1], [-108, 12, 1]], { tone: .1 }, () => { for (let i = 0; i < 15; i++) P.stroke([[-116 + i * 10, -18], [-106 + i * 10, 18]], 3.4, { tone: 1.3, detail: 1 }); });
    for (const s of [-1, 1]) { form(P, limb([[G0 + 2, 6 * s], [G0, 48 * s], [G0 + 18, 86 * s], [G0 + 54, 104 * s]], [15, 13, 9, 1.5]), { tone: 1.38, halo: 4 }, () => cut(P, [[G0 - 5, 10 * s], [G0 - 6, 50 * s], [G0 + 14, 88 * s]], thin(4))); form(P, limb([[G0 + 2, 56 * s], [G0 - 22, 74 * s], [G0 - 30, 92 * s]], [8, 6, 1]), { tone: 1.38, halo: 3 }); }
    form(P, blob([[G0 - 16, -18], [G0 + 22, -22], [G0 + 38, 0], [G0 + 22, 22], [G0 - 16, 18]]), { ch: 'V', tone: .85, halo: 3, edge: .9, edgeR: 5 }, () => dark(P, [[G0 - 8, 0], [G0 + 12, -8], [G0 + 26, 0], [G0 + 12, 8], [G0 - 8, 0]], 2));
    form(P, blob([[-106, -20], [-128, -20], [-140, 0], [-128, 20], [-106, 20]]), { tone: 1.4, halo: 3.5 }, () => cut(P, [[-126, -14], [-134, 0]], thin(3)));
  }
  const PIECES = [
    [[20, -34, 1], [150, -37, 1], [166, -12, 1], [140, 8, 1], [158, 37, 1], [20, 34, 1]],
    [[158, -34, 1], [318, -36, 1], [296, -6, 1], [330, 14, 1], [312, 38, 1], [168, 40, 1], [152, 10, 1], [176, -10, 1]],
    [[330, -40, 1], [440, -38, 1], [516, 0, 1], [440, 32, 1], [324, 34, 1], [342, 14, 1], [308, -6, 1]],
  ].map(c => c.map(p => [p[0] + G0, p[1], 1]));
  const shard = i => P => {
    const c = PIECES[i], S = p => [p[0] + G0, p[1]];
    form(P, c, { tone: .03, halo: 4, rough: .4, edge: .8, edgeR: 4 }, () => {
      P.stroke([[14, -3], [260, -2], [430, 0]].map(S), [15, 14, 6], { tone: 1.3, dry: [.05, .12, .3], detail: 1, seed: 4 }); P.stroke([[14, 28], [260, 30], [450, 24]].map(S), [7, 7, 5], { tone: .36, dry: .25, detail: 1, seed: 6 });
      cut(P, [[30, -9], [260, -9], [410, -4]].map(S), [.6, 2.2, .6], { dry: .2, seed: 8 }); for (let k = 0; k < 9; k++) { const x = 44 + k * 40; cut(P, [[x, 5], [x + 9, -4], [x + 22, 4], [x + 30, -3]].map(S), [.4, 1.6, 1.6, .4], { erase: .8, dry: .1 }); }
      if (!i) crack(P, [[46, 34], [78, 14], [112, 22]].map(S), 2.6, 41, 1);
    });
    dark(P, c.concat([c[0]]), 1.7, { dry: .05 });
    const E = [[[158, -37], [174, -11], [147, 9], [165, 39]], [[325, -39], [303, -6], [337, 14], [319, 37]]]; P.clip(limb([[G0 + 14, 0], [G0 + 522, 0]], 42));
    if (i < 2) crack(P, E[i].map(S), 5.2, 31 + i * 6, 3); if (i) crack(P, E[i - 1].map(S), 5.2, 25 + i * 6, 0); P.clip(null);
  };
  // molten gold strung between the pieces
  const vein = P => { P.stroke([[-10, 0], [150, 5], [300, -4], [450, 4], [610, 0]], [9, 12, 8, 12, 9], { ch: 'V', tone: .9, halo: 2.5, rim: .8, rough: .3 }); P.stroke([[-10, -4], [200, -3], [420, -7], [610, -4]], [1, 3, 2, 1], { erase: .7, dry: .4 }); };

  const S = .95;
  return [
    { name: 'b.torso', x0: -36, x1: 352, y0: -132, y1: 132, draw: torso }, { name: 'b.neck', x0: -34, x1: 226, y0: -86, y1: 86, draw: neck },
    ...[0, 1, 2, 3].map(i => ({ name: 'b.tuft' + i, x0: -10, x1: 124, y0: -20, y1: 20, draw: tuft(i > 1, i + 3) })), { name: 'b.link', x0: -22, x1: 22, y0: -18, y1: 18, s: 1.2, draw: link(0) }, { name: 'b.linkGold', x0: -22, x1: 22, y0: -18, y1: 18, s: 1.2, draw: link(1) },
    ...[['head', 'open'], ['headHard', 'hard'], ['headPain', 'pain'], ['headShut', 'shut']].map(([n, e]) => ({ name: 'b.' + n, x0: -118, x1: 190, y0: -98, y1: 112, s: 1.25, draw: skull(e) })), { name: 'b.jaw', x0: -70, x1: 162, y0: -30, y1: 100, s: 1.25, draw: jaw }, { name: 'b.ear', x0: -20, x1: 150, y0: -40, y1: 38, s: 1.1, draw: ear },
    { name: 'b.antler', x0: -34, x1: 436, y0: -112, y1: 116, s: 1, draw: antler(false) }, { name: 'b.antlerBroken', x0: -34, x1: 180, y0: -108, y1: 96, s: 1, draw: antler(true) },
    { name: 'b.upperArm', x0: -62, x1: 220, y0: -56, y1: 56, draw: upperArm }, { name: 'b.forearm', x0: -50, x1: 202, y0: -50, y1: 50, s: 1.05, draw: forearm }, { name: 'b.elbow', x0: -44, x1: 48, y0: -46, y1: 44, s: 1.05, draw: elbow }, { name: 'b.fist', x0: -52, x1: 52, y0: -46, y1: 40, s: 1.15, draw: fist }, { name: 'b.open', x0: -30, x1: 116, y0: -60, y1: 60, s: 1.1, draw: open },
    ...[0, 1, 2, 3].map(i => ({ name: 'b.plate' + i, x0: -80, x1: 50, y0: -86, y1: 86, s: 1.05, draw: plate(i) })),
    { name: 'b.femur', x0: -88, x1: 236, y0: -70, y1: 70, draw: femur }, { name: 'b.tibia', x0: -54, x1: 222, y0: -62, y1: 56, s: 1.05, draw: tibia }, { name: 'b.cannon', x0: -36, x1: 150, y0: -32, y1: 34, s: 1.05, draw: cannon }, { name: 'b.hoof', x0: -52, x1: 84, y0: -30, y1: 52, s: 1.15, draw: hoof },
    { name: 'b.tunic', x0: -16, x1: 280, y0: -22, y1: 296, draw: tunic }, { name: 'b.tabard', x0: -14, x1: 250, y0: -54, y1: 54, draw: tabard }, { name: 'b.mantle', x0: -24, x1: 320, y0: -32, y1: 746, s: .85, draw: mantle },
    { name: 'b.hilt', x0: -154, x1: G0 + 66, y0: -118, y1: 118, s: 1.05, draw: hilt }, ...[0, 1, 2].map(i => ({ name: 'b.shard' + i, x0: [G0 + 8, G0 + 138, G0 + 292][i], x1: [G0 + 182, G0 + 346, G0 + 530][i], y0: -54, y1: 54, s: 1.05, draw: shard(i) })), { name: 'b.vein', x0: 0, x1: 600, y0: -20, y1: 20, s: .8, draw: vein },
  ].map(p => ({ s: S, ...p }));
})();
