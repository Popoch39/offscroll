import { V, rot, apply, compose, aim, at, ik } from './engine.mjs';

// Rotates vector v around unit axis k by a degrees.
export function spin(v, k, a) { a *= Math.PI / 180; const c = Math.cos(a), s = Math.sin(a), d = V.dot(k, v) * (1 - c), x = V.cross(k, v); return [v[0] * c + x[0] * s + k[0] * d, v[1] * c + x[1] * s + k[1] * d, v[2] * c + x[2] * s + k[2] * d]; }

// Catmull-Rom samples through control points: n points evenly spread in parameter.
export function spline(P, n) {
  const out = [], m = P.length - 1; for (let i = 0; i < n; i++) { const t = i / (n - 1) * m, k = Math.min(m - 1, Math.floor(t)), f = t - k, a = P[Math.max(0, k - 1)], b = P[k], c = P[k + 1], d = P[Math.min(m, k + 2)];
    out.push([0, 1, 2].map(j => 0.5 * (2 * b[j] + (c[j] - a[j]) * f + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * f * f + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * f * f * f))); } return out;
}

const CURL = { fist: [[88, 98, 50]], open: [[6, 12, 8]], claw: [[28, 42, 30]], grip: [[70, 80, 45]], point: [[2, 4, 2], [84, 98, 50], [88, 98, 50], [88, 98, 50]], two: [[2, 4, 2], [4, 6, 4], [88, 98, 50], [88, 98, 50]], relax: [[22, 28, 18], [28, 34, 20], [34, 40, 24], [38, 44, 26]] };
// Human hand. R: y along the fingers, z out of the palm. side: +1 right hand, -1 left hand.
export function hand(sc, name, mPalm, mTip, o, R, side, type, s = 1) {
  const P = (x, y, z) => at(o, R, [x * s, y * s, z * s]);
  sc.group(name, 0.8 * s, name);
  sc.cone(mPalm, P(0, -0.6, 0), P(0, 1.2, 0), 1.9 * s, 2.1 * s);
  sc.box(mPalm, P(0.1 * side, 3.1, 0), R, [2.7 * s, 2.5 * s, 1.35 * s], 1.1 * s);
  const C = CURL[type], len = [[2.5, 1.7, 1.3], [2.8, 1.9, 1.4], [2.6, 1.8, 1.3], [2.1, 1.4, 1.1]];
  for (let i = 0; i < 4; i++) {
    const c = C[Math.min(i, C.length - 1)], fx = (1.95 - i * 1.3) * side, spread = type === 'open' || type === 'claw' ? (1.5 - i) * 9 * side : type === 'two' && i < 2 ? (i ? -9 : 9) * side : 0;
    let p = P(fx, 5.1 - (i === 3 ? 0.5 : 0), 0.1), d = apply(R, V.norm([Math.sin(spread * Math.PI / 180), Math.cos(spread * Math.PI / 180), 0])), r = 0.98 * s; const ax = R[0];
    for (let k = 0; k < 3; k++) { d = spin(d, ax, c[k]); const q = V.add(p, V.mul(d, len[i][k] * s)); sc.group(name + 'f' + i, 0.3 * s, name + (type === 'open' ? '' : i)); sc.cone(k === 0 ? mPalm : mTip, p, q, r, r * 0.93); p = q; r *= 0.93; }
  }
  sc.group(name + 'th', 0.5 * s, name + 't');
  const closed = type === 'fist' || type === 'grip' || type === 'point' || type === 'two';
  const t0 = P(1.9 * side, 1.4, 0.5), t1 = closed ? P(2.6 * side, 3.4, 1.9) : P(3.9 * side, 3.3, 0.9), t2 = closed ? P(0.3 * side, 4.4, 2.9) : P(5.0 * side, 5.4, 1.1);
  sc.cone(mPalm, t0, t1, 1.25 * s, 1.1 * s); sc.cone(mTip, t1, t2, 1.05 * s, 0.9 * s);
}
export { V, rot, apply, compose, aim, at, ik };
