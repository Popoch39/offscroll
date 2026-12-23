// Brush-ink SVG engine: smooth shapes with a variable-width ink contour, flat print shading, tapered brush lines.
// Light comes from the upper left, so contours swell on the lower right.
export const INK = '#1d1330';
const L = [0.52, 0.854];
const f1 = (n) => n.toFixed(1);

// ---------- transforms ----------
export const X = (x = 0, y = 0, rot = 0, sx = 1, sy = sx) => {
  const r = (rot * Math.PI) / 180, c = Math.cos(r), s = Math.sin(r);
  return [c * sx, s * sx, -s * sy, c * sy, x, y];
};
export const mul = (m, n) => [
  m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1],
  m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3],
  m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5],
];
export const at = (m, p) => [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5], p[2]];
export const map = (m, pts) => pts.map((p) => at(m, p));

// ---------- curves ----------
function crSpan(p0, p1, p2, p3, n) {
  const d = (a, b) => Math.max(1e-3, Math.hypot(a[0] - b[0], a[1] - b[1]) ** 0.5);
  const t0 = 0, t1 = t0 + d(p0, p1), t2 = t1 + d(p1, p2), t3 = t2 + d(p2, p3), out = [];
  const mix = (a, b, ta, tb, t) => [((tb - t) * a[0] + (t - ta) * b[0]) / (tb - ta), ((tb - t) * a[1] + (t - ta) * b[1]) / (tb - ta)];
  for (let i = 0; i < n; i++) {
    const t = t1 + ((t2 - t1) * i) / n;
    const a1 = mix(p0, p1, t0, t1, t), a2 = mix(p1, p2, t1, t2, t), a3 = mix(p2, p3, t2, t3, t);
    out.push(mix(mix(a1, a2, t0, t2, t), mix(a2, a3, t1, t3, t), t1, t2, t));
  }
  return out;
}
/** Smooth open curve through points. */
export function open(pts, n = 14) {
  if (pts.length < 2) return pts;
  const refl = (a, b) => [2 * a[0] - b[0] + 0.01, 2 * a[1] - b[1] + 0.01];
  const q = [refl(pts[0], pts[1]), ...pts, refl(pts[pts.length - 1], pts[pts.length - 2])];
  const out = [];
  for (let i = 1; i < q.length - 2; i++) out.push(...crSpan(q[i - 1], q[i], q[i + 1], q[i + 2], n));
  out.push(pts[pts.length - 1].slice(0, 2));
  return out;
}
/** Smooth closed curve; a third item 'c' on a point makes it a hard corner. */
export function closed(pts, n = 14) {
  const k = pts.findIndex((p) => p[2]);
  if (k < 0) {
    const m = pts.length, out = [];
    for (let i = 0; i < m; i++) out.push(...crSpan(pts[(i + m - 1) % m], pts[i], pts[(i + 1) % m], pts[(i + 2) % m], n));
    return out;
  }
  const r = [...pts.slice(k), ...pts.slice(0, k), pts[k]], out = [];
  let run = [r[0]];
  for (let i = 1; i < r.length; i++) {
    run.push(r[i]);
    if (r[i][2]) { out.push(...open(run, n).slice(0, -1)); run = [r[i]]; }
  }
  return out;
}
export function resample(pts, step, isClosed) {
  const q = isClosed ? [...pts, pts[0]] : pts, out = [q[0].slice(0, 2)];
  let carry = 0;
  for (let i = 1; i < q.length; i++) {
    const [ax, ay] = q[i - 1], [bx, by] = q[i], d = Math.hypot(bx - ax, by - ay);
    let t = step - carry;
    while (t <= d) { out.push([ax + ((bx - ax) * t) / d, ay + ((by - ay) * t) / d]); t += step; }
    carry = d - (t - step);
  }
  if (!isClosed) out.push(q[q.length - 1].slice(0, 2));
  return out;
}
export const bez = (a, c1, c2, b, n = 40) => Array.from({ length: n + 1 }, (_, i) => {
  const t = i / n, u = 1 - t;
  return [0, 1].map((k) => u * u * u * a[k] + 3 * u * u * t * c1[k] + 3 * u * t * t * c2[k] + t * t * t * b[k]);
});
/** Rubber limb centre line from a to b, pushed sideways by two bend amounts. */
export function hose(a, b, b1 = 0, b2 = b1) {
  const dx = b[0] - a[0], dy = b[1] - a[1], d = Math.hypot(dx, dy) || 1, nx = -dy / d, ny = dx / d;
  return resample(bez(a, [a[0] + dx * 0.33 + nx * b1, a[1] + dy * 0.33 + ny * b1], [a[0] + dx * 0.67 + nx * b2, a[1] + dy * 0.67 + ny * b2], b), 4);
}
const lerpArr = (w, t) => {
  if (typeof w === 'function') return w(t);
  if (!Array.isArray(w)) return w;
  const x = t * (w.length - 1), i = Math.min(w.length - 2, Math.floor(x)), u = x - i, s = u * u * (3 - 2 * u);
  return w[i] * (1 - s) + w[i + 1] * s;
};
const normals = (c) => c.map((p, i) => {
  const a = c[Math.max(0, i - 2)], b = c[Math.min(c.length - 1, i + 2)], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
  return [-(b[1] - a[1]) / d, (b[0] - a[0]) / d];
});
/** Tube polygon around a centre line. w is the half width along it. o0/o1 select a lengthwise stripe (-1..1). */
export function tube(c, w, { t0 = 0, t1 = 1, cap0 = true, cap1 = true, o0 = -1, o1 = 1 } = {}) {
  const n = normals(c), N = c.length - 1, i0 = Math.round(t0 * N), i1 = Math.round(t1 * N), A = [], B = [];
  for (let i = i0; i <= i1; i++) {
    const h = lerpArr(w, i / N);
    A.push([c[i][0] + n[i][0] * h * o0, c[i][1] + n[i][1] * h * o0]);
    B.push([c[i][0] + n[i][0] * h * o1, c[i][1] + n[i][1] * h * o1]);
  }
  // half circle that turns from one side of the line to the other
  const cap = (i, flip) => {
    const h = lerpArr(w, i / N), a = Math.atan2(n[i][1], n[i][0]) + flip;
    return Array.from({ length: 23 }, (_, k) => { const th = a - (Math.PI * (k + 1)) / 24; return [c[i][0] + Math.cos(th) * h, c[i][1] + Math.sin(th) * h]; });
  };
  const full = o0 === -1 && o1 === 1;
  return [...B, ...(cap1 && full ? cap(i1, 0) : []), ...A.reverse(), ...(cap0 && full ? cap(i0, Math.PI) : [])];
}
export const onCurve = (c, t) => {
  const i = Math.round(Math.max(0, Math.min(1, t)) * (c.length - 1)), n = normals(c)[i];
  return { p: c[i], n, a: (Math.atan2(-n[0], n[1]) * 180) / Math.PI };
};
export const ell = (cx, cy, rx, ry = rx, rot = 0, n = 48) => {
  const m = X(cx, cy, rot);
  return Array.from({ length: n }, (_, i) => at(m, [Math.cos((i / n) * 2 * Math.PI) * rx, Math.sin((i / n) * 2 * Math.PI) * ry]).slice(0, 2));
};
export const rng = (s) => () => ((s = (s * 16807 + 11) % 2147483647) / 2147483647);
/** Scalloped cloud outline (perm, smoke, flour). */
export function cloud(cx, cy, rx, ry, n, depth, seed = 1, rot = 0) {
  const r = rng(seed * 7919 + 3), m = X(cx, cy, rot), th = [];
  let a = 0;
  for (let i = 0; i < n; i++) { th.push(a); a += 0.75 + r() * 0.5; }
  const out = [];
  for (let i = 0; i < n; i++) {
    const a0 = (th[i] / a) * 2 * Math.PI, a1 = ((i + 1 < n ? th[i + 1] : a) / a) * 2 * Math.PI, k = depth * (0.85 + r() * 0.3);
    const P = (t, q) => at(m, [Math.cos(t) * rx * q, Math.sin(t) * ry * q]);
    const c = P(a0, 1); c[2] = 'c'; out.push(c);
    out.push(P(a0 + (a1 - a0) * 0.12, 1 + k * 0.62), P(a0 + (a1 - a0) * 0.5, 1 + k), P(a0 + (a1 - a0) * 0.88, 1 + k * 0.62));
  }
  return closed(out, 6);
}
/** Impact star. */
export function star(cx, cy, r0, r1, n, seed = 1, rot = 0, sx = 1) {
  const r = rng(seed * 104729 + 7), m = X(cx, cy, rot, sx, 1), out = [];
  for (let i = 0; i < n * 2; i++) {
    const a = ((i + (r() - 0.5) * 0.45) / (n * 2)) * 2 * Math.PI, q = i % 2 ? r0 * (0.9 + r() * 0.2) : r1 * (0.72 + r() * 0.5);
    out.push(at(m, [Math.cos(a) * q, Math.sin(a) * q]).slice(0, 2));
  }
  return out;
}

const d = (pts) => 'M' + pts.map((p) => f1(p[0]) + ' ' + f1(p[1])).join('L') + 'Z';
let uid = 0;

// ---------- drawing surface ----------
export class Ink {
  constructor({ mul: m = 1, dots = true, flat = null, dot = 9 } = {}) {
    this.m = m; this.dots = dots && !flat; this.flat = flat; this.dot = dot; this.out = []; this.defs = []; this.pats = {};
  }
  pattern(color) {
    if (!this.pats[color]) {
      const id = (this.pats[color] = 'h' + uid++), s = this.dot;
      this.defs.push('<pattern id="' + id + '" width="' + s + '" height="' + s + '" patternUnits="userSpaceOnUse" patternTransform="rotate(38)"><circle cx="' + s / 2 + '" cy="' + s / 2 + '" r="' + s * 0.34 + '" fill="' + color + '"/></pattern>');
    }
    return 'url(#' + this.pats[color] + ')';
  }
  /** Contour band grown outwards from a polygon, heavier on the shadow side. */
  grow(poly, w) {
    const p = resample(poly, 4, true);
    let area = 0;
    for (let i = 0; i < p.length; i++) { const q = p[(i + 1) % p.length]; area += p[i][0] * q[1] - q[0] * p[i][1]; }
    const s = area > 0 ? 1 : -1, N = p.length, ph = (p[0][0] * 0.13 + p[0][1] * 0.07) % 6.28;
    return p.map((c, i) => {
      const a = p[(i + N - 2) % N], b = p[(i + 2) % N], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      const nx = (s * (b[1] - a[1])) / l, ny = (-s * (b[0] - a[0])) / l, k = (nx * L[0] + ny * L[1] + 1) / 2;
      const h = w * this.m * (0.42 + 1.15 * k ** 1.6) * (1 + 0.14 * Math.sin(i / 9.5 + ph) + 0.08 * Math.sin(i / 3.7 + ph * 2));
      return [c[0] + nx * h, c[1] + ny * h];
    });
  }
  /** One merged form: contour under everything, then fill, then shadow. */
  blob(polys, { fill = '#fff', shade, sd = 16, hd = 1.9, w = 9, ink = INK, op = 1, ring = false } = {}) {
    if (typeof polys[0][0] === 'number') polys = [polys];
    if (this.flat) { for (const p of polys) this.out.push('<path d="' + d(w ? this.grow(p, w) : p) + '" fill="' + this.flat + '"/>'); return this; }
    if (w) for (const p of polys) this.out.push('<path d="' + d(this.grow(p, w)) + d(p) + '"' + (ring ? ' fill-rule="evenodd"' : '') + ' fill="' + ink + '"/>');
    for (const p of polys) this.out.push('<path d="' + d(p) + '" fill="' + fill + '"' + (op < 1 ? ' opacity="' + op + '"' : '') + (op < 1 ? '' : ' stroke="' + fill + '" stroke-width=".8"') + '/>');
    if (shade) {
      const all = polys.flat(), xs = all.map((p) => p[0]), ys = all.map((p) => p[1]);
      const x0 = Math.min(...xs) - 5, y0 = Math.min(...ys) - 5, W = Math.max(...xs) - x0 + 10, H = Math.max(...ys) - y0 + 10;
      const c = 'c' + uid++;
      this.defs.push('<clipPath id="' + c + '">' + polys.map((p) => '<path d="' + d(p) + '"/>').join('') + '</clipPath>');
      const layer = (dist, paint) => {
        const m = 'm' + uid++;
        this.defs.push('<mask id="' + m + '" maskUnits="userSpaceOnUse" x="' + f1(x0) + '" y="' + f1(y0) + '" width="' + f1(W) + '" height="' + f1(H) + '"><rect x="' + f1(x0) + '" y="' + f1(y0) + '" width="' + f1(W) + '" height="' + f1(H) + '" fill="#fff"/><g transform="translate(' + f1(-dist * L[0]) + ' ' + f1(-dist * L[1]) + ')">' + polys.map((p) => '<path d="' + d(p) + '" fill="#000"/>').join('') + '</g></mask>');
        this.out.push('<g clip-path="url(#' + c + ')"><rect x="' + f1(x0) + '" y="' + f1(y0) + '" width="' + f1(W) + '" height="' + f1(H) + '" fill="' + paint + '" mask="url(#' + m + ')"/></g>');
      };
      if (this.dots && hd > 1) layer(sd * hd, this.pattern(shade));
      layer(sd, shade);
    }
    return this;
  }
  /** Tapered brush line through points. */
  line(pts, { w = 8, a = 0.15, b = 0.15, color = INK, raw = false, press = 0 } = {}) {
    if (this.flat) return this;
    const c = resample(raw ? pts : open(pts), 3), N = c.length - 1;
    if (N < 1) return this;
    const n = normals(c), A = [], B = [], ph = (pts[0][0] + pts[0][1]) % 6.28;
    c.forEach((p, i) => {
      const t = i / N, e = (x) => (x >= 1 ? 1 : Math.sin((x * Math.PI) / 2) ** 0.8);
      const h = (w / 2) * this.m * (a ? Math.max(0.12, e(t / a)) : 1) * (b ? Math.max(0.12, e((1 - t) / b)) : 1) * (1 + 0.12 * Math.sin(i / 11 + ph)) * (1 + press * Math.sin(t * Math.PI));
      A.push([p[0] + n[i][0] * h, p[1] + n[i][1] * h]); B.push([p[0] - n[i][0] * h, p[1] - n[i][1] * h]);
    });
    this.out.push('<path d="' + d([...A, ...B.reverse()]) + '" fill="' + color + '" stroke="' + color + '" stroke-width="' + f1(Math.min(1.2, w * 0.2)) + '" stroke-linejoin="round"/>');
    return this;
  }
  fill(poly, color, op = 1, extra = '') {
    if (this.flat) return this;
    this.out.push('<path d="' + d(poly) + '" fill="' + color + '" opacity="' + op + '" ' + extra + '/>');
    return this;
  }
  halftone(poly, color) { return this.fill(poly, this.pattern(color)); }
  clip(polys, fn) {
    if (this.flat) return this;
    if (typeof polys[0][0] === 'number') polys = [polys];
    const c = 'c' + uid++;
    this.defs.push('<clipPath id="' + c + '">' + polys.map((p) => '<path d="' + d(p) + '"/>').join('') + '</clipPath>');
    this.out.push('<g clip-path="url(#' + c + ')">'); fn(this); this.out.push('</g>');
    return this;
  }
  raw(s) { this.out.push(s); return this; }
  push(s) { this.out.push('<g ' + s + '>'); return this; }
  pop() { this.out.push('</g>'); return this; }
  toString() { return '<defs>' + this.defs.join('') + '</defs>' + this.out.join('\n'); }
}
