'use strict';
// Helpers shared by the three swordfighter proposals. Everything is painted by the ink-wash engine.
// Each fighter gets one mineral pigment, written in the V buffer and coloured when the picture is finished.

const PIG = { cinnabar: [.13, 1.72, 2.5], indigo: [2.5, 1.35, .42], ochre: [.17, .62, 2.5], plum: [.66, 1.95, .74] };

const line = (P, pts, w, o = {}) => P.stroke(pts, w, { tone: 1.3, dry: [.2, .04, .22], detail: 1, ...o });
const cut = (P, pts, w, o = {}) => P.stroke(pts, w, { erase: .74, dry: [.42, .25, .55], bristle: 6, detail: 1, ...o });
const pig = (P, pts, w, o = {}) => P.stroke(pts, w, { ch: 'V', tone: 1.15, dry: .06, detail: 1, ...o });
const taper = w => [[0, w * .25], [.25, w], [.7, w * .75], [1, .3]];

// A filled shape, then marks clipped inside it.
function form(P, poly, o, inside) { P.wash(poly, { rough: 1.4, halo: 4.5, edge: .3, mott: .22, ...o }); if (inside) { P.clip(poly); inside(); P.clip(null); } }

// A loaded lock of hair: black body, split tip, a few dry highlights along the bristles.
function lock(P, pts, w, o = {}) {
  P.stroke(pts, [[0, w * .08], [.1, w * .6], [.26, w], [.62, w * .72], [.88, w * .3], [1, .4]], { tone: 1.35, halo: o.halo ?? 2.6, dry: [0, .06, .16, .5], bristle: Math.max(4, w * .4), seed: o.seed ?? 1, ch: o.ch, rough: .08 });
  const c = curve(pts, false, 6), n = c.length, side = (k, f0, f1) => { const q = []; for (let i = Math.floor(n * f0); i < n * f1; i += 4) { const a = angOf(c[Math.max(0, i - 2)], c[Math.min(n - 1, i + 2)]), t = i / n; q.push(polar(c[i], a - 90, w * k * (1 - t * .75))); } return q; };
  for (const [k, a, b, z] of o.shine || [[.42, .1, .62, .1], [-.05, .2, .8, .07], [-.5, .08, .55, .08]]) { const q = side(k, a, b); if (q.length > 2) cut(P, q, [.3, w * z, .3], { erase: .62 }); }
}

const at = (pts, t) => { const c = curve(pts, false, 4), i = clamp(Math.round(t * (c.length - 1)), 1, c.length - 2); return { p: c[i], a: angOf(c[i - 1], c[i + 1]) }; };

// Straw sandal and bound foot, toes along +x. o: tone of the skin.
function sandal(P, o, a, s, flip = 1, skin = 1.3) {
  const f = frame(o, a, s, flip);
  form(P, f.all([[-46, 18, 1], [-40, 30], [40, 32], [112, 30], [120, 20, 1], [40, 20]]), { tone: .5, halo: 3, rough: .8 }, () => { for (let i = 0; i < 15; i++) line(P, f.all([[-42 + i * 11, 16], [-36 + i * 11, 34]]), [.5, 1.6, .5]); });
  form(P, blob(f.all([[-38, -14], [-16, -30], [16, -28], [54, -10], [94, -2], [114, 10], [110, 21, 1], [-34, 21, 1], [-46, 4]])), { tone: skin, halo: 3.5 }, () => { cut(P, f.all([[20, -20], [56, -5], [92, 3]]), taper(4)); for (const x of [84, 98]) cut(P, f.all([[x, 4], [x + 8, 12], [x + 6, 22]]), taper(2.4)); });
  for (const [p, w] of [[[[-34, 14], [-6, -12], [30, -26]], 4.6], [[[30, -26], [54, 0], [76, 18]], 4.6], [[[-44, -2], [-10, -20], [24, -30]], 4]]) { P.stroke(f.all(p), w, { tone: .1, halo: 2.4, rim: 1.6, detail: 1 }); }
}

function finishInk(P, pigment, bare) {
  const { W, H, K, V, paper } = P, c = document.createElement('canvas'); c.width = W; c.height = H;
  const x = c.getContext('2d'), im = x.createImageData(W, H), d = im.data, b = [240, 232, 214], e = PIG[pigment];
  for (let y = 0, i = 0; y < H; y++) for (let X = 0; X < W; X++, i++) {
    const m = bare ? 1 : 1 + (fbm(X * .0035, y * .0035) - .5) * .05 + (paper[i] - .5) * .045, k = K[i], v = V[i], j = i * 4;
    d[j] = b[0] * m * Math.exp(-k * 2.35 - v * e[0]); d[j + 1] = b[1] * m * Math.exp(-k * 2.38 - v * e[1]); d[j + 2] = b[2] * m * Math.exp(-k * 2.2 - v * e[2]); d[j + 3] = 255;
  }
  x.putImageData(im, 0, 0); return c;
}
const FIGHTERS = {};
