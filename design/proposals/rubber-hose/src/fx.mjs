// Shared print finish, hit effects and hand lettering.
import { INK, X, map, at, open, closed, tube, ell, star, cloud, rng } from './ink.mjs';

export const C = { paper: '#f7e9cd', cream: '#fff6e2', yellow: '#ffd31c', orange: '#ff8b2b', red: '#f2432f', pink: '#ff4d8d', teal: '#12b3a8', violet: '#6247d6', violetD: '#4a32b4', plum: '#2c1c4d' };

/** Paper grain and worn ink over the whole sheet; wobble roughens every edge a little. */
export function print(w, h, art, { wobble = 2, grain = 0.2, seed = 3 } = {}) {
  return '<defs><filter id="rough" x="-20" y="-20" width="' + (w + 40) + '" height="' + (h + 40) + '" filterUnits="userSpaceOnUse"><feTurbulence type="fractalNoise" baseFrequency=".035" numOctaves="2" seed="' + seed + '"/><feDisplacementMap in="SourceGraphic" scale="' + wobble + '" xChannelSelector="R" yChannelSelector="G"/></filter>'
    + '<filter id="grain" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".8" numOctaves="3" seed="8"/><feColorMatrix values="0 0 0 0 .2  0 0 0 0 .1  0 0 0 0 .22  0 0 0 -3.2 1.75"/></filter>'
    + '<filter id="worn" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".42" numOctaves="3" seed="21"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 .96  0 0 0 0 .88  0 0 0 9 -6.1"/></filter>'
    + '<filter id="fibre" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".012 .02" numOctaves="4" seed="5"/><feColorMatrix values="0 0 0 0 .45  0 0 0 0 .25  0 0 0 0 .3  0 0 0 -2 1.15"/></filter></defs>'
    + '<g filter="url(#rough)">' + art + '</g>'
    + '<rect width="' + w + '" height="' + h + '" filter="url(#fibre)" opacity=".07" style="mix-blend-mode:multiply"/>'
    + '<rect width="' + w + '" height="' + h + '" filter="url(#grain)" opacity="' + grain + '" style="mix-blend-mode:multiply"/>'
    + '<rect width="' + w + '" height="' + h + '" filter="url(#worn)" opacity="' + grain * 1.3 + '"/>';
}

export function impact(G, x, y, r, { rot = 0, seed = 1, sx = 1, colors = [C.red, C.yellow, C.cream], n = 11 } = {}) {
  G.blob(star(x, y, r * 0.56, r * 1.12, n, seed, rot, sx), { fill: colors[0], w: 9 });
  G.fill(star(x, y, r * 0.42, r * 0.86, n, seed + 1, rot + 9, sx), colors[1]);
  G.fill(star(x, y, r * 0.26, r * 0.56, n, seed + 2, rot + 3, sx), colors[2]);
}
/** Loose brush streaks fanning along a direction. */
export function streaks(G, x, y, ang, { n = 6, len = 300, spread = 160, w = 12, color = INK, seed = 1, curve = 0 } = {}) {
  const r = rng(seed * 31337 + 5), M = X(x, y, ang);
  for (let i = 0; i < n; i++) {
    const v = ((i + 0.5) / n - 0.5) * spread + (r() - 0.5) * 14, s = r() * len * 0.35, l = len * (0.55 + r() * 0.45);
    G.line(map(M, [[-s, v], [-s - l / 2, v + curve], [-s - l, v + curve * 0.2]]), { w: w * (0.6 + r() * 0.7), a: 0.12, b: 0.75, color });
  }
}
export function dust(G, x, y, s = 1, { seed = 1, fill = C.cream, shade = '#e2c8d8', w = 8 } = {}) {
  G.blob([cloud(x, y, 62 * s, 34 * s, 7, 0.34, seed), cloud(x + 72 * s, y + 12 * s, 36 * s, 20 * s, 6, 0.34, seed + 1)], { fill, shade, sd: 12 * s, w });
  G.line([[x - 24 * s, y + 4 * s], [x - 10 * s, y - 14 * s], [x + 12 * s, y - 8 * s], [x + 6 * s, y + 6 * s]], { w: w * 0.6, b: 0.5 });
}

// ---------- stroke lettering ----------
const O = [[30, 0], [4, 22], [2, 62], [28, 100], [56, 78], [58, 30], [32, 0], [22, 4]];
const GLYPH = {
  A: [[[4, 100], [28, 0], [58, 100]], [[14, 66], [50, 62]]], B: [[[8, 0], [8, 100]], [[6, 2], [48, 14], [40, 46], [10, 48]], [[10, 48], [58, 62], [46, 96], [6, 99]]],
  C: [[[54, 16], [30, 0], [4, 40], [12, 90], [40, 100], [56, 82]]], D: [[[8, 0], [8, 100]], [[4, 2], [48, 20], [54, 66], [36, 96], [6, 99]]],
  E: [[[8, 0], [8, 100]], [[8, 2], [54, 0]], [[8, 48], [44, 46]], [[8, 99], [56, 97]]], F: [[[8, 0], [8, 100]], [[8, 2], [54, 0]], [[8, 48], [44, 46]]],
  G: [[[54, 16], [30, 0], [4, 40], [12, 90], [40, 100], [56, 80], [54, 56]], [[32, 56], [58, 55]]], H: [[[8, 0], [8, 100]], [[54, 0], [54, 100]], [[8, 50], [54, 48]]],
  I: [[[14, 0], [14, 100]]], L: [[[8, 0], [8, 98]], [[8, 98], [52, 97]]], M: [[[4, 100], [12, 0]], [[12, 0], [36, 62]], [[36, 62], [62, 0]], [[62, 0], [70, 100]]], N: [[[8, 100], [8, 0]], [[8, 0], [52, 100]], [[52, 100], [54, 0]]],
  O: [O], P: [[[8, 0], [8, 100]], [[6, 2], [54, 14], [46, 50], [10, 54]]], R: [[[8, 0], [8, 100]], [[6, 2], [52, 14], [44, 46], [10, 50]], [[26, 50], [56, 100]]],
  S: [[[52, 14], [30, 0], [6, 20], [20, 46], [48, 58], [50, 88], [26, 100], [4, 86]]], T: [[[2, 2], [58, 0]], [[30, 2], [30, 100]]], U: [[[6, 0], [6, 70], [28, 100], [52, 74], [54, 0]]],
  W: [[[2, 0], [18, 100]], [[18, 100], [36, 34]], [[36, 34], [54, 100]], [[54, 100], [72, 0]]], Z: [[[4, 2], [54, 0]], [[54, 0], [4, 98]], [[4, 98], [58, 97]]],
  0: [O], 1: [[[4, 18], [22, 0], [22, 100]]], 2: [[[6, 24], [28, 0], [52, 20], [40, 54], [4, 98]], [[4, 98], [56, 97]]], 3: [[[6, 8], [42, 2], [48, 30], [22, 46]], [[22, 46], [56, 62], [44, 96], [4, 92]]],
  4: [[[40, 100], [40, 0]], [[40, 0], [2, 66]], [[2, 66], [58, 64]]], 5: [[[52, 2], [12, 0]], [[12, 0], [8, 44]], [[8, 44], [44, 42], [54, 74], [30, 100], [4, 90]]], 6: [[[48, 4], [14, 34], [6, 76], [30, 100], [54, 76], [36, 50], [10, 62]]],
  7: [[[4, 2], [56, 0]], [[56, 0], [22, 100]]], 8: [[[30, 48], [8, 26], [30, 0], [50, 24], [30, 48], [4, 76], [30, 100], [56, 76], [32, 48]]], 9: [[[52, 36], [28, 52], [6, 28], [28, 0], [52, 24], [46, 70], [22, 100]]],
  ':': [[[34, 22], [34, 38]], [[34, 74], [34, 90]]],
  '%': [[[14, 4], [2, 20], [16, 34], [28, 18], [14, 4]], [[58, 4], [8, 100]], [[52, 66], [38, 82], [52, 98], [64, 80], [52, 66]]],
};
const W = { I: 28, M: 74, W: 74, 1: 36, ':': 68, '%': 68, ' ': 34 };
export const textWidth = (s, h) => [...s].reduce((a, c) => a + (W[c] ?? 60) + 16, -16) * (h / 100);
export function letter(G, s, x, y, h, { color = C.cream, ink = INK, w = 19, out = 13, shadow = 0, jig = 3, seed = 2, lean = -0.08 } = {}) {
  const r = rng(seed * 7717 + 1), k = h / 100, layers = [];
  let cx = x;
  for (const ch of s) {
    const j = (r() - 0.5) * jig * 2, a = (r() - 0.5) * jig;
    for (const st of GLYPH[ch] || []) layers.push(open(map([Math.cos(a / 57) * k, Math.sin(a / 57) * k, lean * k, k, cx - lean * h, y + j * k], st)));
    cx += ((W[ch] ?? 60) + 16) * k;
  }
  const o = { raw: true, a: 0, b: 0 }, m = G.m; G.m = 1;
  if (shadow) for (const l of layers) G.line(l.map((p) => [p[0] + shadow, p[1] + shadow]), { ...o, w: (w + out * 2) * k, color: ink });
  if (out) for (const l of layers) G.line(l, { ...o, w: (w + out * 2) * k, color: ink });
  for (const l of layers) G.line(l, { ...o, w: w * k, color });
  G.m = m;
}
