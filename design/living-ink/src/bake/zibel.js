'use strict';
// Zibel, the unsold brush: an ermine whose tail is a loaded calligraphy brush.
// Limb parts are painted straight along +x and bent at run time. On an upright limb +y is the belly side for the
// torso (painted bottom to top) and the back side for arms and legs (painted top to bottom).

const ZIBEL_PARTS = (() => {
  const id = (x, y, c) => c ? [x, y, 1] : [x, y];

  function torso(P) {
    const spine = [[-22, 0], [110, -5], [225, 4], [336, 0]], back = [[0, 54], [.22, 50], [.42, 42], [.68, 60], [.86, 44], [1, 36]], belly = [[0, 52], [.25, 42], [.42, 38], [.68, 62], [.86, 46], [1, 36]];
    const body = limb(spine, back, belly);
    P.wash(body, { tone: .03, rough: 2, halo: 5, edge: .22, edgeR: 6 });
    P.clip(body);
    P.stroke([[-30, -38], [110, -34], [225, -44], [340, -26]], [22, 20, 28, 20], { tone: [.7, .8, .8, .6], dry: [.15, .1, .2, .35], rim: .4, bristle: 8, detail: 1 });
    P.stroke([[-20, 30], [90, 24], [200, 40]], [14, 10, 12], { tone: [.3, .16, .1], dry: [.2, .4, .6], detail: 1, bristle: 6 });
    hairs(P, scatter(34, 5, r => [210 + r() * 110, 6 + r() * 44, 150 + r() * 40, .7 + r() * .6]), 0, 15, { tone: .5 });
    P.clip(null);
    P.stroke([[-24, 51], [40, 45], [112, 34], [196, 58], [250, 60], [322, 38]], [1, 4, 3.4, 5.5, 4, 1], { tone: 1.3, dry: [.3, .1, .1, 0, .3], detail: 1 });
    // chest ruff spilling over the vest opening
    furEdge(P, [[300, 34], [262, 54], [214, 58]], 9, 40, 9, 12, { white: 1, seed: 8 });
    // vest
    const vest = blob([[122, -58, 1], [170, -66], [232, -74], [284, -58], [306, -34, 1], [290, -4], [250, 18], [196, 30], [146, 40], [118, 44, 1], [112, -6]]);
    P.wash(vest, { tone: (x, y) => 1.12 + .3 * noise(x * .03, y * .03), rough: 1.6, halo: 4.5, edge: .35, mott: .2, dryAng: 0, dryF: .12, dry: (x, y) => .34 * sstep(-10, -70, y) });
    P.clip(vest);
    // scratched wave crests
    for (let r = 0; r < 6; r++) for (let i = 0; i < 6; i++) { const x = 134 + r * 26, y = -62 + i * 22 + (r % 2) * 11; for (const q of [11, 6.5]) P.stroke([[x, y - q], [x + q * .85, y - q * .5], [x + q, y], [x + q * .85, y + q * .5], [x, y + q]], [.4, 1.3, 1.5, 1.3, .4], { erase: .5, dry: [.2, .25, .5], detail: 1 }); }
    P.clip(null);
    P.stroke([[307, -34], [290, -3], [250, 19], [196, 31], [146, 41], [116, 45]], [5.5, 7, 7, 6.5, 6.5, 6], { ch: 'V', tone: 1.15, halo: 2, dry: .06, butt: true });
    P.stroke([[303, -40], [284, -10], [247, 11], [194, 22], [144, 32], [118, 36]], [.8, 1.6, 1.6, 1.4, 1.4, .8], { erase: .75, dry: .15, detail: 1 });
    P.stroke([[121, -60], [111, -8], [117, 45]], [5, 5.5, 5], { ch: 'V', tone: 1.15, halo: 1.6, dry: .06, butt: true });
    // sash
    const sash = curve([[38, -60], [30, -4], [40, 56]], false).concat(curve([[108, 48], [100, 0], [106, -56]], false));
    P.wash(sash, { ch: 'V', tone: 1.05, rough: 1.6, halo: 4, edge: .5, edgeR: 7 });
    P.clip(sash);
    for (const [k, w] of [[.2, 2], [.42, 3], [.78, 2.4]]) P.stroke([[lerp(38, 106, k), -58], [lerp(30, 100, k), -2], [lerp(40, 108, k), 54]], [.7, w, .7], { tone: .85, dry: .2, detail: 1 });
    P.stroke([[52, -52], [44, 0], [54, 50]], [8, 13, 6], { tone: .24, dry: .3, rim: .4, detail: 1 });
    P.clip(null);
    P.stroke([[70, -60], [63, -2], [72, 55]], [5, 5.5, 5], { tone: 1.5, halo: 1.5 }); P.stroke([[71, -54], [64, -2], [73, 50]], [.5, 1.3, .5], { erase: .7, dry: .4 });
    P.wash(blob([[52, 12], [66, 2], [82, 10], [84, 28], [68, 36], [52, 28]]), { tone: 1.45, rough: 1, halo: 3 }); P.stroke([[58, 14], [68, 9], [78, 15]], [.5, 2.2, .5], { erase: .6 });
    P.stroke([[38, -60], [30, -4], [40, 57]], [1.4, 3.2, 1.2], { tone: 1.3, dry: .15, detail: 1 }); P.stroke([[108, 49], [100, 0], [106, -57]], [1.2, 3, 1.4], { tone: 1.3, dry: .15, detail: 1 });
    P.stroke([[-24, -52], [36, -52]], [1.5, 4], { tone: 1.2, dry: .2, detail: 1 });
  }

  function leg(P) {
    // bandaged shank first, the trouser cuff falls over it
    const sh = limb([[196, 0], [268, 3], [346, 0]], [[0, 30], [.35, 27], [.8, 17], [1, 17]], [[0, 30], [.35, 33], [.8, 18], [1, 17]]);
    P.wash(sh, { tone: .05, rough: 1.2, halo: 4, edge: .45, edgeR: 6 }); P.clip(sh);
    P.stroke([[196, 22], [268, 24], [346, 12]], [9, 11, 6], { tone: .38, dry: .25, rim: .3, detail: 1 });
    for (let i = 0; i < 9; i++) { const x = 212 + i * 15.5; P.stroke([[x - 9, -34], [x + 2, 0], [x + 13, 34]], [1, 2.6, 1], { tone: 1, dry: .15, detail: 1 }); P.stroke([[x - 4, -34], [x + 7, 0], [x + 18, 34]], [.5, 1.2, .5], { tone: .4, detail: 1 }); }
    P.clip(null);
    P.stroke([[214, -30], [262, -26], [310, -18], [346, -17]], [1, 3, 2, 2], { tone: 1.2, dry: .1, detail: 1 }); P.stroke([[214, 32], [266, 34], [312, 19], [346, 17]], [1, 4, 3, 2], { tone: 1.3, dry: .1, detail: 1 });
    const tr = blob([[-46, -46], [-10, -66], [60, -76], [130, -78], [186, -64], [216, -36, 1], [220, 0], [216, 38, 1], [190, 76], [130, 90], [50, 78], [-20, 62], [-52, 16]]);
    P.wash(tr, { tone: (x, y) => 1.02 + .35 * noise(x * .02, y * .025) + .25 * sstep(20, 90, y), rough: 2.4, halo: 5, edge: .4, mott: .25, dryAng: 4, dryF: .1, dry: (x, y) => .36 * sstep(-20, -78, y) * sstep(-20, 60, x) });
    P.clip(tr);
    for (const [a, b, c, w] of [[[-20, -30], [90, -46], [206, -20], 4.5], [[10, 10], [110, 6], [210, 4], 3.4], [[30, 46], [126, 52], [208, 20], 5], [[-10, 34], [50, 60], [120, 76], 3], [[120, -66], [172, -50], [208, -28], 3]]) P.stroke([a, b, c], [.6, w, .8], { erase: .72, dry: [.4, .3, .5], bristle: 6 });
    // brushed hem pattern
    P.stroke([[176, -70], [186, 0], [178, 80]], [3, 3.6, 3], { ch: 'V', tone: 1.1, dry: .2, detail: 1 }); P.stroke([[166, -74], [176, 0], [167, 84]], [1, 1.4, 1], { erase: .7, dry: .2, detail: 1 });
    P.clip(null);
    P.stroke([[214, -38], [220, 0], [214, 40]], [6.5, 7.5, 6.5], { ch: 'V', tone: 1.15, halo: 2.4, butt: true }); P.stroke([[209, -36], [214, 0], [209, 38]], [.6, 1.6, .6], { tone: 1.2, detail: 1 });
  }

  function foot(P) {
    const f = blob([[-30, -12], [-14, -24], [14, -22], [46, -10], [82, -4], [106, 6], [110, 20], [96, 27, 1], [-22, 27, 1], [-36, 14]]);
    for (const [x, y] of [[98, 14], [86, 20], [70, 23]]) P.wash(blob([[x, y - 7, 1], [x + 16, y - 6], [x + 30, y + 6, 1], [x + 14, y + 4], [x, y + 6, 1]]), { tone: .06, rough: .3, halo: 2, edge: 1.1, edgeR: 3 });
    P.wash(f, { tone: 1.35, rough: 1.2, halo: 4, edge: .3, mott: .15 });
    P.stroke([[52, -2], [66, 8], [66, 22]], [.6, 2.6, .6], { erase: .65 }); P.stroke([[76, 2], [88, 10], [88, 22]], [.6, 2.6, .6], { erase: .65 }); P.stroke([[4, -14], [40, -6], [70, -1]], [.8, 4, .6], { erase: .5, dry: [.4, .4, .7] });
    // bandage over the instep
    const b = blob([[-24, -22, 1], [16, -24, 1], [34, -10], [34, 26, 1], [8, 27, 1], [2, 4], [-26, 0, 1]]);
    P.wash(b, { tone: .06, rough: 1, halo: 2.5, edge: .5, edgeR: 5 }); P.clip(b); for (const [a, c] of [[[-26, -10], [30, -16]], [[-4, -2], [36, 0]], [[2, 12], [36, 14]]]) P.stroke([a, c], [1, 2.4], { tone: .95, dry: .15, detail: 1 }); P.clip(null);
    P.stroke([[34, -12], [38, 6], [34, 26]], [.8, 3, .8], { tone: 1.3, detail: 1 });
    furEdge(P, [[-34, 14], [-30, -4]], 4, 18, 5, -130, { seed: 4 });
  }

  function arm(P) {
    const a = limb([[-8, 0], [120, 2], [258, 0]], [[0, 34], [.2, 33], [.42, 25], [.58, 26], [.8, 20], [1, 16]], [[0, 34], [.22, 32], [.44, 25], [.6, 28], [.8, 20], [1, 16]]);
    P.wash(a, { tone: .03, rough: 1.5, halo: 4.5, edge: .24, edgeR: 6 }); P.clip(a);
    P.stroke([[20, 24], [120, 20], [180, 20]], [10, 10, 6], { tone: [.5, .5, .3], dry: [.2, .2, .5], rim: .4, bristle: 6, detail: 1 });
    hairs(P, scatter(16, 9, r => [44 + r() * 90, -20 + r() * 30, (r() - .5) * 20]), 0, 14, { tone: .5 });
    const wrap = [[146, -40], [246, -40], [246, 40], [146, 40]]; P.wash(wrap, { tone: .17, rough: 1, halo: 0, edge: .2 });
    P.stroke([[146, 18], [246, 12]], [8, 6], { tone: .4, dry: .2, detail: 1 });
    for (let i = 0; i < 8; i++) { const x = 150 + i * 13; P.stroke([[x - 6, -30], [x + 2, 0], [x + 9, 30]], [1, 2.6, 1], { tone: 1.1, dry: .12, detail: 1 }); }
    P.stroke([[150, -30], [146, 0], [150, 30]], [3, 3.6, 3], { ch: 'V', tone: 1.1, detail: 1 });
    P.clip(null);
    P.stroke([[24, -33], [100, -25], [150, -27], [210, -20], [256, -16]], [1, 3.6, 3, 2.4, 1.6], { tone: 1.25, dry: [.2, .05, .2], detail: 1 }); P.stroke([[24, 33], [100, 25], [150, 28], [210, 20], [256, 16]], [1, 4.6, 4, 3, 1.8], { tone: 1.3, dry: [.1, .05, .2], detail: 1 });
    furEdge(P, [[98, 24], [130, 27]], 5, 26, 6, 26, { white: 1, seed: 6 });
    // shoulder cap of the vest
    const cap = blob([[-38, -24], [-20, -42], [18, -42], [44, -34, 1], [52, 0], [44, 36, 1], [14, 42], [-22, 40], [-40, 16]]);
    P.wash(cap, { tone: 1.25, rough: 1.6, halo: 4, edge: .3, mott: .2, dryAng: 90, dryF: .12, dry: (x, y) => .3 * sstep(-10, -42, y) });
    P.stroke([[44, -36], [53, 0], [44, 38]], [5, 6, 5], { ch: 'V', tone: 1.15, halo: 1.8, butt: true }); P.stroke([[34, -34], [42, 0], [34, 34]], [.6, 1.7, .6], { erase: .7, dry: .2 });
    P.stroke([[-24, -26], [0, -32], [26, -28]], [.8, 5, .8], { erase: .55, dry: [.5, .4, .6], bristle: 6 });
  }

  const claw = (P, p, a, L, w) => { const f = frame(p, a); P.wash(blob([f(-3, -w, 1), f(L * .5, -w * .9), f(L, w * .7, 1), f(L * .45, w * .6), f(-3, w, 1)]), { tone: .03, rough: .2, halo: 1.8, edge: 1.3, edgeR: 3 }); };
  function handFist(P) {
    P.wash(blob([[-14, -20], [12, -30], [46, -28], [60, -8], [58, 16], [40, 28], [8, 26], [-14, 18]]), { tone: 1.35, rough: 1.2, halo: 4.5, edge: .3 });
    for (const [y, w] of [[-18, 9], [-1, 10], [16, 9]]) { P.wash(limb([[36, y], [59, y + 1]], [w, w * .9]), { tone: 1.4, rough: .6, halo: 2.6 }); claw(P, [44, y + 5], 168, 14, 3.4); }
    P.wash(limb([[8, 20], [30, 27], [48, 20]], [9, 10, 7]), { tone: 1.4, rough: .6, halo: 2.6 }); P.stroke([[2, -20], [22, -26], [42, -24]], [.6, 3, .6], { erase: .55, dry: .4 });
  }
  function handClaw(P) {
    P.wash(blob([[-14, -17], [10, -25], [38, -24], [46, 0], [38, 22], [10, 24], [-14, 16]]), { tone: 1.35, rough: 1.2, halo: 4.5, edge: .3 });
    for (const [y, a, L] of [[-18, -26, 36], [-6, -7, 42], [8, 12, 40], [18, 33, 32]]) { const e = polar([32, y], a, L * .6), t = polar(e, a + 18, L * .5); claw(P, t, a + 26, 27, 5); P.wash(limb([[28, y], e, t], [9, 8.5, 6.5]), { tone: 1.4, rough: .6, halo: 2.6 }); P.stroke([[34, y - 4], polar(e, a - 90, 4)], [.5, 2], { erase: .5, dry: .4 }); }
    const t = polar([6, 20], 66, 26); claw(P, t, 40, 20, 4.4); P.wash(limb([[4, 14], t], [9, 6.5]), { tone: 1.4, rough: .6, halo: 2.6 });
  }

  function tail(P) {
    // A fox-like plume, thin at the root: tufts break the outline everywhere, because two clean parallel edges read as a stick.
    const top = [[0, 12], [.08, 18], [.28, 30], [.5, 44], [.68, 50], [.82, 38], [.93, 17], [1, 1.5]], poly = limb([[-14, 0], [240, -3], [500, 3], [752, 0]], top, top);
    P.wash(poly, { tone: .03, rough: 3, halo: 5.5, edge: .16, edgeR: 9 });
    for (const s of [-1, 1]) {
      furEdge(P, [[20, 12 * s], [220, 22 * s], [440, 32 * s]], 17, 62, 10, 15 * s, { white: 1, seed: 21 + s, curl: -13 * s });
      furEdge(P, [[60, 8 * s], [260, 14 * s], [450, 20 * s]], 13, 58, 9, 11 * s, { white: 1, seed: 31 + s, curl: -11 * s });
    }
    // soft shade under the fur, in short overlapping licks instead of one long grain
    for (const [x, y, da, k] of scatter(20, 41, q => [70 + q() * 300, 4 + q() * 17, q() * 14, .7 + q() * .6])) P.stroke([[x, y], polar([x, y], 6 + da, 26 * k), polar([x, y], da - 6, 56 * k)], [.6, 6 * k, .5], { tone: [.2, .34, .1], dry: [.2, .3, .6], detail: 1 });
    // wet black belly of the brush, its bristles creeping up into the white
    const r = rng(17), dark = blob([[452, -34], [510, -46], [580, -44], [650, -30], [650, 30], [580, 44], [510, 46], [452, 34], [478, 0]]);
    P.wash(dark, { tone: 1.3, rough: 2.6, halo: 0, knock: 0, edge: .3, mott: .2, dryAng: 0, dryF: .14, dry: x => Math.max(.8 * sstep(556, 446, x), .98 * sstep(606, 650, x)) });
    for (let i = 0; i < 30; i++) { const y = lerp(-38, 38, i / 29), x = 350 + r() * 110; P.stroke([[x, y * .62], [(x + 560) / 2, y * (.92 + r() * .16)], [572, y * 1.06]], [.4, 2.6 + r() * 2.8, 3], { tone: 1.3, dry: [.55, .3, .05], detail: 1 }); }
    for (const s of [-1, 1]) furEdge(P, [[470, 28 * s], [560, 34 * s], [650, 24 * s]], 11, 58, 8, 9 * s, { seed: 51 + s, curl: -15 * s, tone: 1.3 });
    // cinnabar load
    const w = u => 50 * Math.pow(clamp((754 - u) / 185), .8), red = [], lo = []; for (let u = 586; u <= 754; u += 6) { red.push([u, -Math.min(42, w(u))]); lo.unshift([u, Math.min(42, w(u))]); }
    P.wash(red.concat(lo), { ch: 'V', tone: (x, y) => 1.12 + .2 * noise(x * .02, y * .1), rough: 2.4, halo: 0, knock: 0, edge: .3, edgeR: 7, mott: .25, dryAng: 0, dryF: .14, dry: x => .95 * sstep(640, 588, x) });
    for (let i = 0; i < 15; i++) { const y = lerp(-36, 36, i / 14); P.stroke([[566 + r() * 20, y], [628, y * .9], [656 + r() * 60, y * .56]], [2, 5, .4], { tone: 1.35, dry: [0, .1, .7], detail: 1 }); }
    for (let i = 0; i < 9; i++) { const y = lerp(-26, 26, i / 8); P.stroke([[636, y], [692, y * .6], [748, y * .1]], [.4, 1.6, .5], i % 2 ? { tone: .6, dry: .3, detail: 1 } : { erase: .5, dry: .45 }); }
    P.stroke([[700, 9], [735, 7], [772, -7]], [7, 5, .4], { ch: 'V', tone: 1.2 }); P.stroke([[696, -11], [734, -8], [760, 5]], [6, 4, .4], { ch: 'V', tone: 1.2 });
    // broken contour: a few licks of ink along the fur, never a line
    for (const s of [-1, 1]) for (const [x, l] of [[-8, 60], [84, 46], [168, 58], [262, 44], [344, 56]]) { const y = s * (15 + (x + 8) * .062); P.stroke([[x, y], [x + l * .5, y + 5 * s], [x + l, y + 3 * s]], [.5, s > 0 ? 3.6 : 2.6, .4], { tone: 1.2, dry: [.1, .15, .6], detail: 1 }); }
    hairs(P, scatter(54, 31, q => [40 + q() * 370, -22 + q() * 44, (q() - .5) * 30, .7 + q() * .9]), 0, 24, { tone: .42, w: 1.5 });
  }

  function ear(P) {
    // seen from the side: root at the origin, grows along +x, opening towards the brow (+y)
    const o = blob([[-16, -22], [14, -34], [46, -30], [70, -8], [66, 12], [40, 28], [8, 28], [-16, 18]]);
    P.wash(o, { tone: .04, rough: 1.2, halo: 4, edge: .3, edgeR: 5 });
    P.clip(o); P.wash(blob([[-10, 2], [20, -8], [48, -6], [62, 6], [50, 24], [16, 30], [-10, 22]]), { tone: x => 1.15 - .5 * sstep(10, 60, x), rough: 1.4, halo: 0, edge: .3, edgeR: 5 }); P.stroke([[-4, 12], [22, 6], [48, 8]], [1, 7, 1], { ch: 'V', tone: 1.1, halo: 1, dry: [.1, .1, .5] }); P.clip(null);
    furEdge(P, [[-6, 22], [14, 26]], 4, 40, 6, -70, { white: 1, seed: 3 });
    P.stroke([[-14, -23], [14, -35], [46, -31], [71, -8], [67, 12]], [1, 4.6, 5.4, 5, 1], { tone: 1.4, dry: [.1, 0, .1, .2], detail: 1 });
  }

  function lock(P) { P.stroke([[-6, 0], [60, -6], [130, 2], [186, -3]], [[0, 5], [.25, 11], [.6, 13], [.85, 7], [1, .4]], { tone: 1.4, halo: 3, dry: [0, .05, .2, .6], bristle: 6 }); P.stroke([[4, -2], [60, -8], [120, -1]], [.6, 2, .5], { erase: .55, dry: .35 }); }

  function scarf(P) {
    const w = [[0, 17], [.2, 22], [.6, 28], [.92, 31], [1, 28]];
    P.stroke([[-6, 0], [120, -3], [250, 3], [392, 0]], w, { ch: 'V', tone: [1.2, 1.05, 1.05, 1.1], dry: [0, .04, .1, .5], halo: 4, rough: .07, bristle: 6, butt: true });
    for (const [y, x0, x1, q] of [[-9, 10, 330, 3], [7, 40, 380, 2.4], [17, 150, 360, 1.8]]) P.stroke([[x0, y * .7], [(x0 + x1) / 2, y + 3], [x1, y]], [.6, q, .5], { tone: .75, dry: [.1, .2, .6], detail: 1 });
    P.stroke([[60, -14], [200, -17], [330, -19]], [.6, 3, .6], { erase: .4, dry: [.4, .45, .7] });
    for (const x of [318, 334]) P.stroke([[x, -30], [x + 3, 0], [x, 31]], [2.2, 2.6, 2.2], { tone: 1.3, dry: .15, detail: 1 });
  }
  function scarfWrap(P) {
    // around the neck: x runs up the neck
    const lo = blob([[-34, -44], [-8, -56], [20, -50], [30, -10], [26, 40], [4, 62], [-22, 54], [-38, 10]]), hi = blob([[6, -46], [30, -50], [50, -38], [56, 0], [44, 44], [20, 52], [8, 34], [12, -6]]);
    for (const q of [hi, lo]) { P.wash(q, { ch: 'V', tone: 1.1, rough: 1.8, halo: 3.6, edge: .5, edgeR: 7 }); }
    for (const l of [[[-20, -46], [-14, 4], [-14, 50]], [[4, -52], [8, 4], [4, 58]], [[30, -46], [38, 0], [30, 46]]]) P.stroke(l, [.7, 3, .7], { tone: .9, dry: .2, detail: 1 });
    P.stroke([[-32, 24], [-12, 44], [10, 50]], [2, 12, 2], { tone: .35, dry: .3, rim: .3, detail: 1 });
    P.wash(blob([[-26, -62], [-4, -70], [14, -58], [10, -40], [-12, -36], [-28, -46]]), { ch: 'V', tone: 1.2, rough: 1.4, halo: 3.4, edge: .5, edgeR: 5 }); P.stroke([[-20, -58], [-4, -52], [8, -44]], [.6, 2.6, .6], { tone: 1, detail: 1 });
  }

  function flap(P) {
    const q = blob([[-10, -20, 1], [60, -30], [138, -34, 1], [150, 4], [140, 34, 1], [60, 26], [-10, 20, 1]]);
    P.wash(q, { tone: 1.2, rough: 1.6, halo: 4, edge: .3, mott: .25, dryAng: 0, dryF: .13, dry: x => .3 * sstep(60, 150, x) }); P.stroke([[138, -35], [150, 4], [139, 36]], [5, 6, 5], { ch: 'V', tone: 1.15, halo: 1.6, butt: true });
    P.stroke([[4, -8], [70, -12], [132, -18]], [.6, 3, .6], { erase: .6, dry: [.3, .3, .6] }); P.stroke([[4, 8], [70, 11], [132, 18]], [.6, 2.4, .6], { erase: .5, dry: [.4, .3, .6] });
  }

  function gourd(P) {
    P.stroke([[0, 0], [2, 20], [0, 40]], 2.2, { tone: 1.4, halo: 1.6 });
    P.wash(blob([[-8, 38], [8, 38], [18, 54], [12, 70], [30, 84], [34, 108], [16, 128], [-16, 128], [-34, 108], [-30, 84], [-12, 70], [-18, 54]]), { tone: (x, y) => .28 + .6 * sstep(-5, 34, -x), rough: 1, halo: 4, edge: .8, edgeR: 6 });
    P.stroke([[-14, 70], [0, 75], [14, 70]], 3.4, { ch: 'V', tone: 1.2, halo: 1.4 }); P.stroke([[14, 90], [19, 104], [12, 118]], [.6, 4, .6], { erase: .85 }); P.wash(blob([[-7, 28], [7, 28], [9, 40], [-9, 40]]), { ch: 'V', tone: 1.25, rough: .5, halo: 2 });
    P.stroke([[-10, 96], [-2, 90], [2, 104], [-8, 112]], [.6, 2.4, 2, .5], { tone: 1.3, detail: 1 });
  }

  function head(P, o) {
    const h = id, op = o.open || 0, jaw = frame([18, 34], op * 30);
    if (op > .1) {
      P.wash(blob([h(40, 22), h(112, 10), jaw(84, -14), jaw(40, 0), h(24, 34)]), { ch: 'V', tone: 1.3, rough: .8, halo: 0 }); P.wash(blob([h(30, 24), h(72, 20), jaw(46, -8), jaw(22, 2)]), { tone: 1.1, rough: 1, halo: 0, knock: 0 });
      P.stroke([jaw(24, 0), jaw(54, -13), jaw(78, -10)], [5, 9, 3], { ch: 'V', tone: .75, halo: 1.4 });
    }
    // lower jaw
    P.wash(blob([jaw(-46, 6), jaw(-10, -8), jaw(40, -6), jaw(80, -16), jaw(90, -8), jaw(76, 8), jaw(38, 20), jaw(-10, 28), jaw(-48, 26)]), { tone: .04, rough: 1.4, halo: 4, edge: .3, edgeR: 6 });
    P.stroke([jaw(92, -10), jaw(76, 9), jaw(38, 21), jaw(-8, 29)], [1, 3.6, 4, 1], { tone: 1.3, dry: [0, .05, .3], detail: 1 });
    if (op > .1) for (const [x, w] of [[74, 5], [60, 3.4], [50, 3]]) P.wash(blob([jaw(x - w, -11, 1), jaw(x + 1, -13 - w * 2.6, 1), jaw(x + w, -11, 1)]), { tone: .02, rough: .1, halo: 1.6, edge: .8, edgeR: 2 });
    // skull: paper white
    const sk = blob([h(-76, 8), h(-72, -36), h(-40, -68), h(2, -76), h(40, -66), h(68, -44), h(104, -28), h(126, -14), h(130, 2), h(116, 14), h(84, 20), h(50, 26), h(20, 40), h(-14, 56), h(-58, 52)]);
    P.wash(sk, { tone: .025, rough: 1.8, halo: 5, edge: .22, edgeR: 6 });
    P.clip(sk);
    // warm grey crown, then the thief's mask
    P.stroke([h(-80, -30), h(-36, -64), h(10, -74), h(52, -60)], [13, 11, 8, 4], { tone: [.6, .5, .35, .2], dry: [.2, .25, .35, .6], rim: .3, bristle: 8, detail: 1 });
    P.wash(blob([h(108, -18), h(84, -28), h(60, -42), h(28, -44), h(0, -34), h(-26, -28), h(-56, -34, 1), h(-30, -14), h(-2, -4), h(24, 1), h(52, 1), h(80, -8), h(102, -11)]), { tone: (x, y) => 1.05 + .3 * noise(x * .04, y * .04), rough: 1.6, halo: 0, knock: .9, edge: .4, edgeR: 6, dryAng: 160, dryF: .16, dry: x => .6 * sstep(0, -56, x) });
    P.stroke([h(-60, 40), h(-10, 36), h(40, 16)], [10, 10, 3], { tone: [.35, .22, .1], dry: [.3, .3, .6], rim: .3, detail: 1 });
    P.clip(null);
    // cinnabar war paint: two strokes swept back from the eye, one on the brow
    P.stroke([h(48, 4), h(16, 16), h(-26, 22), h(-50, 16)], [1, 5.4, 5, .5], { ch: 'V', tone: 1.2, dry: [0, .05, .5], halo: 1.2 }); P.stroke([h(56, 14), h(28, 26), h(-4, 34)], [.8, 4, .5], { ch: 'V', tone: 1.2, dry: [0, .1, .5], halo: 1.2 });
    P.wash(blob([h(28, -66), h(38, -60), h(34, -51), h(24, -56)]), { ch: 'V', tone: 1.25, rough: .6, halo: 1.6 });
    // nose and mouth line
    P.wash(blob([h(112, -20), h(126, -20), h(136, -10), h(132, 1), h(120, 2), h(112, -8)]), { tone: 1.6, rough: .5, halo: 2 }); P.stroke([h(120, -15), h(128, -13)], [1.6, .8], { erase: .9 });
    P.stroke([h(124, 2), h(118, 13), h(92, 19), h(62, 20), h(o.smirk ? 30 : 38, o.smirk ? 8 : 22)], [.8, 2.4, 3.2, 3, .7], { tone: 1.6, detail: 1 });
    P.wash(blob([h(98, 15, 1), h(103, op > .1 ? 38 : 30, 1), h(109, 13, 1)]), { tone: .01, rough: .1, halo: 1.8, edge: 1, edgeR: 2 }); if (op > .1) for (const x of [84, 74, 64]) P.wash(blob([h(x - 4, 18, 1), h(x, 27, 1), h(x + 4, 18, 1)]), { tone: .01, rough: .1, halo: 1.4, edge: 1, edgeR: 2 });
    // eye
    if (o.eye === 'shut' || o.eye === 'pain') {
      if (o.eye === 'shut') { P.stroke([h(16, -22), h(36, -13), h(62, -20)], [1, 5.4, 1], { erase: .95 }); P.stroke([h(14, -20), h(36, -10), h(64, -18)], [1, 3, 1], { tone: 1.7, detail: 1 }); }
      else { P.stroke([h(16, -36), h(52, -20), h(18, -6)], [1.2, 5.6, 1.2], { erase: .96 }); P.stroke([h(20, -33), h(50, -20), h(22, -9)], [.6, 1.8, .6], { ch: 'V', tone: 1.2, detail: 1 }); }
    } else {
      const wide = o.eye === 'wide' ? 5 : 0, ey = [h(10, -20), h(24, -35 - wide), h(46, -34 - wide), h(68, -16), h(48, -8 + wide * .6), h(24, -8 + wide * .4)];
      P.wash(blob(ey), { tone: .01, rough: .2, halo: 2.6, mott: 0, edge: .1 }); P.clip(blob(ey));
      P.wash(limb([h(45, -22), h(45.5, -22)], 14), { ch: 'V', tone: 1.15, rough: 0, halo: 0, edge: .6, edgeR: 4 }); P.wash(limb([h(47, -28), h(47, -15)], [3, 3]), { tone: 2, rough: 0, halo: 0, knock: 0 }); P.wash(limb([h(41, -28), h(41.5, -28)], 3.6), { tone: 0, rough: 0, halo: 0 });
      P.stroke([h(10, -28 - wide), h(40, -34 - wide), h(68, -20)], [3, 5, 2], { tone: .5, dry: .1, detail: 1 }); P.clip(null);
      const lid = o.eye === 'fierce' ? 7 : 0; P.stroke([h(-6, -20 - lid * .4), h(12, -30 - wide), h(34, -39 + lid * .5 - wide), h(54, -30 + lid - wide), h(72, -13)], [.8, 4.4, 7, 5.6, 1.2], { tone: 1.9, detail: 1 }); P.stroke([h(14, -12), h(34, -4 + wide * .5), h(58, -8)], [.6, 2.4, .6], { tone: 1.7, detail: 1 });
      P.stroke([h(8, -50 - wide), h(32, -54 + lid * .8 - wide), h(58, -42 + lid)], [1, 5, 1], { erase: .85, dry: [.2, .15, .5] });
    }
    // contour, cheek and whiskers
    P.stroke([h(-74, -34), h(-42, -69), h(2, -77), h(40, -67), h(68, -45), h(104, -29)], [1.5, 5.5, 5, 4, 3.4, 1.2], { tone: 1.4, dry: [.2, 0, .1, .15], detail: 1 });
    furEdge(P, [h(22, 42), h(-10, 54), h(-44, 54), h(-70, 36)], 13, 42, 8.5, -26, { white: 1, seed: 14, curl: 16 });
    furEdge(P, [h(-66, 40), h(-78, 10), h(-74, -26)], 9, 36, 8, -72, { white: 1, seed: 15, curl: -10 });
    for (let i = 0; i < 4; i++) P.stroke([h(96 - i * 5, 2 + i * 4), h(70 - i * 6, -2 + i * 12), h(26 - i * 4, 4 + i * 19)], [1.8, 1.4, .3], { tone: 1.5, halo: .8 });
    for (const [x, y] of [[104, 6], [96, 8], [90, 12]]) P.wash(limb([h(x, y), h(x + .5, y)], 1.6), { tone: 1.4, rough: 0, halo: 0 });
  }
  const headPart = (name, o) => ({ name, x0: -130, x1: 160, y0: -110, y1: 125, s: 1.5, draw: P => head(P, o) });

  return [
    { name: 'z.torso', x0: -90, x1: 385, y0: -100, y1: 110, s: 1.25, draw: torso }, { name: 'z.leg', x0: -75, x1: 375, y0: -100, y1: 112, s: 1.2, draw: leg }, { name: 'z.foot', x0: -70, x1: 145, y0: -46, y1: 44, s: 1.2, draw: foot },
    { name: 'z.arm', x0: -60, x1: 280, y0: -62, y1: 70, s: 1.2, draw: arm }, { name: 'z.fist', x0: -30, x1: 84, y0: -48, y1: 50, s: 1.3, draw: handFist }, { name: 'z.claw', x0: -30, x1: 130, y0: -70, y1: 80, s: 1.3, draw: handClaw },
    { name: 'z.tail', x0: -30, x1: 785, y0: -90, y1: 90, s: 1.25, draw: tail }, { name: 'z.ear', x0: -40, x1: 90, y0: -58, y1: 62, s: 1.4, draw: ear }, { name: 'z.lock', x0: -20, x1: 200, y0: -26, y1: 26, s: 1.2, draw: lock },
    { name: 'z.scarf', x0: -20, x1: 410, y0: -46, y1: 46, s: 1.2, draw: scarf }, { name: 'z.scarfWrap', x0: -60, x1: 76, y0: -90, y1: 80, s: 1.3, draw: scarfWrap }, { name: 'z.flap', x0: -26, x1: 172, y0: -50, y1: 52, s: 1.2, draw: flap }, { name: 'z.gourd', x0: -50, x1: 50, y0: -10, y1: 146, s: 1.3, draw: gourd },
    headPart('z.head', { smirk: 1 }), headPart('z.headFierce', { open: .75, eye: 'fierce' }), headPart('z.headFocus', { eye: 'fierce' }), headPart('z.headHurt', { open: .95, eye: 'pain' }), headPart('z.headBlink', { eye: 'shut', smirk: 1 }), headPart('z.headWide', { open: .5, eye: 'wide' }),
  ].map(p => ({ ch: 'V', ...p }));
})();
