// Vector brush. A stroke is a bundle of bristles, each one a thin closed ribbon.
// Loaded bristles overlap into a solid shape; as the ink runs out they thin and separate.

const D2R = Math.PI / 180;
export const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a, b, t) => a + (b - a) * t;
export const rng = seed => () => { seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const hash = n => rng(Math.floor(n) * 7919 + 13)();
const wave = x => { const i = Math.floor(x), f = x - i; return lerp(hash(i), hash(i + 1), f * f * (3 - 2 * f)); };

export const ellipse = (cx, cy, rx, ry, from, to, step = 12) => {
  const n = Math.max(2, Math.ceil(Math.abs(to - from) / step));
  return Array.from({ length: n + 1 }, (_, i) => { const a = lerp(from, to, i / n) * D2R; return [cx + Math.cos(a) * rx, cy + Math.sin(a) * ry]; });
};

// Catmull-Rom through the points, resampled at an even spacing.
function path(pts, step) {
  const raw = [];
  for (let i = 0; i < pts.length - 1; i++) {
    const p = pts[Math.max(0, i - 1)], a = pts[i], b = pts[i + 1], q = pts[Math.min(pts.length - 1, i + 2)];
    const n = Math.max(2, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 4));
    for (let k = 0; k < n; k++) {
      const t = k / n, f = d => .5 * (2 * a[d] + (b[d] - p[d]) * t + (2 * p[d] - 5 * a[d] + 4 * b[d] - q[d]) * t * t + (3 * a[d] - p[d] - 3 * b[d] + q[d]) * t ** 3);
      raw.push([f(0), f(1)]);
    }
  }
  raw.push(pts.at(-1));
  const cum = [0]; for (let i = 1; i < raw.length; i++) cum.push(cum[i - 1] + Math.hypot(raw[i][0] - raw[i - 1][0], raw[i][1] - raw[i - 1][1]));
  const total = cum.at(-1), n = Math.max(4, Math.round(total / step)), out = []; let j = 0;
  for (let i = 0; i <= n; i++) { const s = total * i / n; while (j < cum.length - 2 && cum[j + 1] < s) j++; const u = (s - cum[j]) / (cum[j + 1] - cum[j] || 1); out.push([lerp(raw[j][0], raw[j + 1][0], u), lerp(raw[j][1], raw[j + 1][1], u)]); }
  return { pts: out, total };
}
// Smooth curve through evenly spread values, without a plateau at each one.
const profile = p => { const k = typeof p === 'number' ? [p, p] : p; return t => { const x = clamp(t) * (k.length - 1), i = Math.min(k.length - 2, Math.floor(x)), f = x - i, a = k[i], b = k[i + 1], m = ((k[i + 2] ?? b) - a) / 2, l = (b - (k[i - 1] ?? a)) / 2; return Math.max(0, a + f * (l + f * (3 * (b - a) - 2 * l - m + f * (l + m - 2 * (b - a))))); }; };

// o: w half-width profile, dry dryness profile (0 loaded, 1 empty), cut slants of the two ends, fray raggedness of the two ends
export function stroke(points, o = {}) {
  const w = profile(o.w ?? 90), dry = profile(o.dry ?? [0, 0, .1, .5]), [cutA, cutB] = o.cut ?? [.35, .35], [frayA, frayB] = o.fray ?? [.1, .45], seed = o.seed ?? 1, N = o.bristles ?? 34;
  const { pts, total } = path(points, o.step ?? 9), n = pts.length, polys = [];
  const at = pts.map((p, i) => { const a = pts[Math.max(0, i - 1)], b = pts[Math.min(n - 1, i + 1)], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return { p, nx: -(b[1] - a[1]) / l, ny: (b[0] - a[0]) / l, s: total * i / (n - 1) }; });
  const W0 = w(0), W1 = w(1), half = 1 / N;
  for (let j = 0; j < N; j++) {
    const v = (j + .5) / N * 2 - 1, limit = .2 + .85 * (wave(j * .42 + seed * 17) * .65 + hash(j + seed * 131) * .35);
    const s0 = W0 * (cutA * (1 + v) + frayA * wave(j * .8 + seed * 5) + frayA * .25 * hash(j + seed * 31)), s1 = total - W1 * (cutB * (1 - v) + frayB * wave(j * .7 + seed * 9) + frayB * .3 * hash(j + seed * 57));
    let run = [];
    const flush = () => {
      if (run.length > 1) { const L = [], R = []; for (const q of run) { L.push([q.x - q.nx * q.h, q.y - q.ny * q.h]); R.push([q.x + q.nx * q.h, q.y + q.ny * q.h]); } polys.push(L.concat(R.reverse())); }
      run = [];
    };
    // Each bristle starts and stops exactly on the cut, not on the nearest sample.
    const on = s => { const x = clamp(s / total) * (n - 1), i = Math.min(n - 2, Math.floor(x)), f = x - i, A = at[i], C = at[i + 1]; return { p: [lerp(A.p[0], C.p[0], f), lerp(A.p[1], C.p[1], f)], nx: lerp(A.nx, C.nx, f), ny: lerp(A.ny, C.ny, f), s }; };
    for (const a of [on(s0), ...at.filter(q => q.s > s0 && q.s < s1), on(s1)]) {
      const t = a.s / total, ww = w(t);
      const lack = dry(t) + .16 * dry(t) * (wave(a.s * .012 + j * 3.7 + seed) - .5) * 2 - limit, g = clamp(1 - lack * 6);
      if (g < .16) { flush(); continue; }
      const h = ww * half * (g >= 1 ? 1.7 : g * 1.1), off = v * ww * (1 + .018 * Math.sin(a.s * .011 + seed * 3 + v));
      const tip = !frayA && !frayB ? 1 : clamp(Math.min(a.s - s0, s1 - a.s) / (ww * .16) + .35);
      run.push({ x: a.p[0] + a.nx * off, y: a.p[1] + a.ny * off, nx: a.nx, ny: a.ny, h: h * tip });
    }
    flush();
  }
  return polys;
}

// Drops thrown along a direction, stretched by their speed.
export function drops(x, y, deg, o = {}) {
  const r = rng(o.seed ?? 1), out = [];
  for (let i = 0; i < (o.n ?? 8); i++) {
    const a = (deg + (r() - .5) * (o.spread ?? 50)) * D2R, d = lerp(o.from ?? 0, o.to ?? 200, r()), z = (o.size ?? 20) * (.25 + .75 * r() ** 2), tail = 1.2 + r() * 1.6, c = Math.cos(a), s = Math.sin(a);
    out.push(Array.from({ length: 28 }, (_, k) => { const t = k / 28 * Math.PI * 2, X = Math.cos(t), back = X < 0, px = X * z * (back ? tail : 1), py = Math.sin(t) * z * (back ? Math.sqrt(1 + X * .92) : 1) * .92; return [x + c * d + px * c - py * s, y + s * d + px * s + py * c]; }));
  }
  return out;
}

export const move = (polys, f) => polys.map(p => p.map(f));
export const bounds = polys => { let a = 1e9, b = 1e9, c = -1e9, d = -1e9; for (const p of polys) for (const [x, y] of p) { a = Math.min(a, x); b = Math.min(b, y); c = Math.max(c, x); d = Math.max(d, y); } return [a, b, c, d]; };
// Every ribbon must wind the same way, or overlaps would cancel out.
const area = p => p.reduce((s, [x, y], i) => { const q = p[(i + 1) % p.length]; return s + x * q[1] - q[0] * y; }, 0);
export const d = polys => polys.map(p => 'M' + (area(p) < 0 ? [...p].reverse() : p).map(q => q[0].toFixed(1) + ' ' + q[1].toFixed(1)).join('L') + 'Z').join('');
