'use strict';
// Ink engine: every mark is a density deposited in one of three pigment buffers
// (K = ink, V = cinnabar, G = malachite), then absorbed by paper (Beer-Lambert).
// Coordinates are "rig units"; the current transform maps them to pixels.

const TAU = Math.PI * 2, D2R = Math.PI / 180;
const clamp = (x, a = 0, b = 1) => x < a ? a : x > b ? b : x;
const lerp = (a, b, t) => a + (b - a) * t;
const sstep = (a, b, x) => { const t = clamp((x - a) / (b - a)); return t * t * (3 - 2 * t); };
const add = (a, b) => [a[0] + b[0], a[1] + b[1]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
const mix = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];
const len = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]);
const angOf = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]) / D2R;
const polar = (o, deg, r) => [o[0] + Math.cos(deg * D2R) * r, o[1] + Math.sin(deg * D2R) * r];

// Local frame: x along the angle, y to its right-hand side (down when angle = 0).
const frame = (o, deg, s = 1, flipY = 1) => {
  const c = Math.cos(deg * D2R) * s, n = Math.sin(deg * D2R) * s;
  const f = (x, y, corner) => { const Y = y * flipY; const p = [o[0] + x * c - Y * n, o[1] + x * n + Y * c]; if (corner) p[2] = 1; return p; };
  f.all = pts => pts.map(p => f(p[0], p[1], p[2]));
  f.inv = (X, Y) => { const dx = X - o[0], dy = Y - o[1]; return [(dx * c + dy * n) / (s * s), (-dx * n + dy * c) / (s * s) * flipY]; };
  f.ang = deg; f.s = s; f.o = o; f.flipY = flipY;
  return f;
};

// Two-bone IK. bend = +1 / -1 chooses the side of the middle joint. Returns [mid, end].
const ik = (a, b, l1, l2, bend) => {
  let d = len(a, b); const max = (l1 + l2) * 0.999, min = Math.abs(l1 - l2) * 1.01;
  if (d > max) { b = mix(a, b, max / d); d = max; } else if (d < min) { b = mix(a, b, min / d); d = min; }
  const base = angOf(a, b), k = Math.acos(clamp((l1 * l1 + d * d - l2 * l2) / (2 * l1 * d), -1, 1)) / D2R;
  return [polar(a, base + k * bend, l1), b];
};

// ---------- random and noise ----------
const rng = seed => () => { seed |= 0; seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const NV = new Float32Array(65536); { const r = rng(7); for (let i = 0; i < 65536; i++) NV[i] = r(); }
const noise = (x, y) => {
  const xi = Math.floor(x), yi = Math.floor(y); let fx = x - xi, fy = y - yi;
  fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy);
  const a = (yi & 255) << 8, b = ((yi + 1) & 255) << 8, c = xi & 255, d = (xi + 1) & 255;
  const p = NV[a | c], q = NV[a | d], r = NV[b | c], s = NV[b | d];
  return (p + (q - p) * fx) * (1 - fy) + (r + (s - r) * fx) * fy;
};
const fbm = (x, y) => noise(x, y) * .55 + noise(x * 2.1 + 17, y * 2.1 + 5) * .29 + noise(x * 4.3 + 3, y * 4.3 + 31) * .16;

// ---------- curves ----------
// Centripetal-ish Catmull-Rom. A point with a third truthy value is a hard corner.
function curve(pts, closed = false, step = 5) {
  const n = pts.length; if (n < 3 && !closed) return pts.slice();
  const out = [], at = i => closed ? pts[(i + n) % n] : pts[clamp(i, 0, n - 1)];
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const p0 = at(i - 1), p1 = at(i), p2 = at(i + 1), p3 = at(i + 2);
    const L = len(p1, p2), k = Math.max(2, Math.ceil(L / step));
    const la = Math.max(1e-3, len(p0, p1)), lb = Math.max(1e-3, len(p2, p3));
    const tan = (a, b, c, l1, l2) => [((b[0] - a[0]) / l1 * l2 + (c[0] - b[0]) / l2 * l1) / (l1 + l2) * L, ((b[1] - a[1]) / l1 * l2 + (c[1] - b[1]) / l2 * l1) / (l1 + l2) * L];
    const end1 = p1[2] || (!closed && i === 0), end2 = p2[2] || (!closed && i === n - 2);
    let m1 = end1 ? null : tan(p0, p1, p2, la, L), m2 = end2 ? null : tan(p1, p2, p3, L, lb);
    const ch = [p2[0] - p1[0], p2[1] - p1[1]];
    if (!m1) m1 = m2 ? [1.5 * ch[0] - .5 * m2[0], 1.5 * ch[1] - .5 * m2[1]] : ch;
    if (!m2) m2 = [1.5 * ch[0] - .5 * m1[0], 1.5 * ch[1] - .5 * m1[1]];
    for (let j = 0; j < k; j++) {
      const t = j / k, t2 = t * t, t3 = t2 * t, a = 2 * t3 - 3 * t2 + 1, b = t3 - 2 * t2 + t, c = -2 * t3 + 3 * t2, d = t3 - t2;
      out.push([a * p1[0] + b * m1[0] + c * p2[0] + d * m2[0], a * p1[1] + b * m1[1] + c * p2[1] + d * m2[1]]);
    }
  }
  if (!closed) out.push(pts[n - 1].slice(0, 2));
  return out;
}
const blob = pts => curve(pts, true, 4);

// Interpolates [[t, v], ...] or a plain array spread evenly over 0..1.
const prof = p => {
  if (typeof p === 'function') return p;
  if (typeof p === 'number') return () => p;
  const k = Array.isArray(p[0]) ? p : p.map((v, i) => [i / (p.length - 1), v]);
  return t => { if (t <= k[0][0]) return k[0][1]; for (let i = 1; i < k.length; i++) if (t <= k[i][0]) { const u = (t - k[i - 1][0]) / (k[i][0] - k[i - 1][0]), w = u * u * (3 - 2 * u) * .5 + u * .5; return lerp(k[i - 1][1], k[i][1], w); } return k[k.length - 1][1]; };
};

// Closed outline around a spine. left / right: half-width profiles (left = -normal side).
function limb(spine, left, right = left, round = true) {
  const c = curve(spine, false, 6), n = c.length, L = prof(left), R = prof(right), cum = [0];
  for (let i = 1; i < n; i++) cum.push(cum[i - 1] + len(c[i - 1], c[i]));
  const tot = cum[n - 1] || 1, A = [], B = [];
  for (let i = 0; i < n; i++) {
    const p = c[Math.max(0, i - 1)], q = c[Math.min(n - 1, i + 1)], l = len(p, q) || 1, nx = -(q[1] - p[1]) / l, ny = (q[0] - p[0]) / l, t = cum[i] / tot;
    A.push([c[i][0] - nx * L(t), c[i][1] - ny * L(t)]); B.push([c[i][0] + nx * R(t), c[i][1] + ny * R(t)]);
  }
  const cap = (o, from, to, dir) => { const r = [], a0 = angOf(o, from), rr = (len(o, from) + len(o, to)) / 2; for (let i = 1; i < 8; i++) r.push(polar(o, a0 + dir * 180 * i / 8, rr)); return r; };
  const end = round ? cap(c[n - 1], A[n - 1], B[n - 1], 1) : [], st = round ? cap(c[0], B[0], A[0], 1) : [];
  return A.concat(end, B.reverse(), st);
}
// Part of a closed polyline between fractions a..b (for contour lines).
const arc = (poly, a, b) => { const n = poly.length, o = []; const i0 = Math.round(a * n), i1 = Math.round(b * n); for (let i = i0; i <= i1; i++) o.push(poly[((i % n) + n) % n]); return o; };

// ---------- painter ----------
class Ink {
  constructor(W, H, o = {}) {
    this.W = W; this.H = H; const n = W * H;
    this.K = new Float32Array(n); this.V = new Float32Array(n); this.G = new Float32Array(n);
    this.paper = new Float32Array(n); this.sil = !!o.sil; this.fade = 1; this.k = 1;
    this.cv = document.createElement('canvas'); this.cv.width = W; this.cv.height = H;
    this.cx = this.cv.getContext('2d', { willReadFrequently: true });
    this.clipMask = null; this.set(1, 0, 0);
    const g = o.grain || 1;
    for (let y = 0, i = 0; y < H; y++) for (let x = 0; x < W; x++, i++)
      this.paper[i] = noise(x * .55 / g, y * .5 / g) * .45 + noise(x * .19 / g + 9, y * .23 / g) * .35 + noise(x * .05 / g, y * .32 / g + 40) * .2;
  }
  set(s, tx, ty, flip = 1) { this.s = s; this.tx = tx; this.ty = ty; this.fx = flip; }
  t(p) { return [this.tx + p[0] * this.s * this.fx, this.ty + p[1] * this.s]; }
  box(pp, pad) {
    let a = 1e9, b = 1e9, c = -1e9, d = -1e9; for (const p of pp) { if (p[0] < a) a = p[0]; if (p[0] > c) c = p[0]; if (p[1] < b) b = p[1]; if (p[1] > d) d = p[1]; }
    a = Math.max(0, Math.floor(a - pad)); b = Math.max(0, Math.floor(b - pad)); c = Math.min(this.W, Math.ceil(c + pad)); d = Math.min(this.H, Math.ceil(d + pad));
    return c > a && d > b ? [a, b, c - a, d - b] : null;
  }
  mask(polys, bx, grow = 0) {
    const c = this.cx, [x, y, w, h] = bx; c.clearRect(x, y, w, h); c.fillStyle = c.strokeStyle = '#000'; c.lineJoin = 'round'; c.beginPath();
    for (const pp of polys) { pp.forEach((p, i) => i ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1])); c.closePath(); }
    c.fill(); if (grow > 0) { c.lineWidth = grow * 2; c.stroke(); }
    const d = c.getImageData(x, y, w, h).data, m = new Float32Array(w * h); for (let i = 0; i < m.length; i++) m[i] = d[i * 4 + 3] / 255; return m;
  }
  blur(m, w, h, r) {
    r = Math.max(1, Math.round(r)); let a = m, b = new Float32Array(m.length);
    for (let k = 0; k < 2; k++) {
      for (let y = 0; y < h; y++) { let s = 0; const o = y * w; for (let x = -r; x <= r; x++) s += a[o + clamp(x, 0, w - 1)] * (x < 0 ? 0 : 1); for (let x = 0; x < w; x++) { b[o + x] = s / (2 * r + 1); s += (x + r + 1 < w ? a[o + x + r + 1] : 0) - (x - r >= 0 ? a[o + x - r] : 0); } }
      const c = new Float32Array(m.length);
      for (let x = 0; x < w; x++) { let s = 0; for (let y = 0; y <= r && y < h; y++) s += b[y * w + x]; for (let y = 0; y < h; y++) { c[y * w + x] = s / (2 * r + 1); s += (y + r + 1 < h ? b[(y + r + 1) * w + x] : 0) - (y - r >= 0 ? b[(y - r) * w + x] : 0); } }
      a = c; if (k === 0) b = new Float32Array(m.length);
    }
    return a;
  }
  // Clip following marks to a shape (null to release).
  clip(poly) {
    if (!poly) { this.clipMask = null; return; }
    const pp = poly.map(p => this.t(p)), bx = this.box(pp, 2); if (!bx) { this.clipMask = { bx: [0, 0, 0, 0], m: [] }; return; }
    this.clipMask = { bx, m: this.mask([pp], bx) };
  }
  clipAt(x, y) { const c = this.clipMask, [a, b, w, h] = c.bx; x -= a; y -= b; return x < 0 || y < 0 || x >= w || y >= h ? 0 : c.m[y * w + x]; }

  // Filled wash. o: ch, tone (number or (x,y)=>density), knock, halo, rough, edge, edgeR, mott, dry (number or fn), dryAng, dryF, soft
  wash(poly, o = {}) {
    if (this.sil && (o.detail || o.fx)) return;
    const polys = (Array.isArray(poly[0][0]) ? poly : [poly]).map(q => q.map(p => this.t(p))), s = this.s;
    const rough = (o.rough ?? 3) * s, halo = (o.halo ?? 5) * s, edgeR = Math.max(1, (o.edgeR ?? 9) * s), soft = (o.soft ?? 0) * s;
    const bx = this.box(polys.flat(), rough + halo + edgeR + soft * 2 + 3); if (!bx) return; const [bx0, by0, w, h] = bx;
    let m = this.mask(polys, bx); const B = this[o.ch || 'K'], { K, V, G, W, paper } = this, seed = o.seed ?? 0;
    if (this.sil) { for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = (by0 + y) * W + bx0 + x; K[i] = Math.max(K[i], m[y * w + x] * 3); } return; }
    if ((o.knock ?? 1) > 0) {
      const mk = halo > 0.3 ? this.mask(polys, bx, halo) : m, kn = o.knock ?? 1;
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { let a = mk[y * w + x]; if (!a) continue; const i = (by0 + y) * W + bx0 + x; if (halo > .3) a = lerp(m[y * w + x], a, sstep(.3, .46, noise(((bx0 + x) - this.tx) / s * .028 + seed + 4, ((by0 + y) - this.ty) / s * .028))); if (this.clipMask) a *= this.clipAt(bx0 + x, by0 + y); const q = 1 - a * kn; K[i] *= q; V[i] *= q; G[i] *= q; }
    }
    if (soft > .5) m = this.blur(m, w, h, soft);
    const bl = o.edge ? this.blur(m, w, h, edgeR) : null, toneF = typeof o.tone === 'function' ? o.tone : null, tone0 = o.tone ?? 1, mott = o.mott ?? .35, edge = o.edge ?? 0;
    const dryF = typeof o.dry === 'function' ? o.dry : null, dry0 = dryF ? 0 : o.dry ?? 0, da = (o.dryAng ?? 0) * D2R, dc = Math.cos(da), ds = Math.sin(da), df = o.dryF ?? .16, fade = this.fade, grain = o.grain ?? .35;
    const rf = .035, rf2 = .14;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const px = bx0 + x, py = by0 + y, ux = (px - this.tx) / s * this.fx, uy = (py - this.ty) / s;
      let a;
      if (rough > .2) {
        const nx = (noise(ux * rf + seed, uy * rf) - .5) * 1.3 + (noise(ux * rf2 + 50, uy * rf2 + seed) - .5) * .7, ny = (noise(ux * rf + 90, uy * rf + seed) - .5) * 1.3 + (noise(ux * rf2 + seed, uy * rf2 + 70) - .5) * .7;
        const sx = x + nx * rough * 2, sy = y + ny * rough * 2; let ix = Math.floor(sx), iy = Math.floor(sy);
        ix = clamp(ix, 0, w - 2); iy = clamp(iy, 0, h - 2); const fx = clamp(sx - ix), fy = clamp(sy - iy), q = iy * w + ix;
        a = (m[q] * (1 - fx) + m[q + 1] * fx) * (1 - fy) + (m[q + w] * (1 - fx) + m[q + w + 1] * fx) * fy;
      } else a = m[y * w + x];
      if (a < .004) continue; if (this.clipMask) { a *= this.clipAt(px, py); if (a < .004) continue; }
      const i = py * W + px, g = paper[i];
      let d = toneF ? toneF(ux, uy) : tone0; d *= 1 + (fbm(ux * .012 + seed * 3.1, uy * .012 + seed) - .5) * 2 * mott;
      if (bl) { const e = clamp((a - bl[y * w + x]) * 2.1); d += edge * e * e; }
      const dr = dryF ? dryF(ux, uy) : dry0;
      if (dr > 0) { const al = ux * dc + uy * ds, ac = -ux * ds + uy * dc, n = noise(al * .011 + seed, ac * df) * .5 + noise(al * .03 + 7, ac * df * 2.6 + seed) * .3 + g * .2; a *= sstep(dr * .92 - .13, dr * .92 + .07, n); }
      d *= 1 + grain * (g - .5) * (d > 1 ? .4 : 1.6);
      if (d > 0) B[i] += d * a * fade * (B === K ? this.k : 1);
    }
  }

  // Bristle stroke. w: half-width profile. o: ch, tone (profile), dry (profile 0..1), halo, bristle, rough, erase, edge, glaze
  stroke(pts, w, o = {}) {
    if (this.sil && (o.erase || o.detail || o.fx)) return;
    const s = this.s, wp = prof(w), c = curve(pts.map(p => p), false, Math.max(2, 3 / s)), n = c.length; if (n < 2) return;
    const cum = [0]; for (let i = 1; i < n; i++) cum.push(cum[i - 1] + len(c[i - 1], c[i])); const tot = cum[n - 1] || 1;
    const pp = c.map(p => this.t(p)), ws = cum.map(l => Math.max(.02, wp(l / tot)) * s), mw = Math.max(...ws), halo = this.sil ? 0 : (o.halo ?? 0) * s;
    const bx = this.box(pp, mw + halo + 3); if (!bx) return; const [x0, y0, bw, bh] = bx;
    const vb = new Float32Array(bw * bh).fill(9), sb = new Float32Array(bw * bh), wb = new Float32Array(bw * bh), nb = new Float32Array(bw * bh);
    // butt ends: a ragged cut across the first and last segment
    const nrm = (a, b) => { const l = len(a, b) || 1; return [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; }, j3 = Math.min(3, n - 1), tA = nrm(pp[0], pp[j3]), tB = nrm(pp[n - 1 - j3], pp[n - 1]), rag = (q, t, w) => (noise((-q[0] * t[1] + q[1] * t[0]) / w * 7 + 40, 3) - .5) * w * .9;
    for (let i = 0; i < n - 1; i++) {
      const a = pp[i], b = pp[i + 1], w1 = ws[i], w2 = ws[i + 1], r = Math.max(w1, w2) + halo + 1.5, dx = b[0] - a[0], dy = b[1] - a[1], L2 = dx * dx + dy * dy || 1e-6, L = Math.sqrt(L2);
      const xa = Math.max(0, Math.floor(Math.min(a[0], b[0]) - r - x0)), xb = Math.min(bw - 1, Math.ceil(Math.max(a[0], b[0]) + r - x0)), ya = Math.max(0, Math.floor(Math.min(a[1], b[1]) - r - y0)), yb = Math.min(bh - 1, Math.ceil(Math.max(a[1], b[1]) + r - y0));
      for (let y = ya; y <= yb; y++) for (let x = xa; x <= xb; x++) {
        const qx = x + x0 + .5 - a[0], qy = y + y0 + .5 - a[1]; let t = (qx * dx + qy * dy) / L2; const tc = clamp(t);
        if (o.butt) { const lim = mw * 1.6 / s; if (cum[i] < lim) { const u = [x + x0 - pp[0][0], y + y0 - pp[0][1]]; if (u[0] * tA[0] + u[1] * tA[1] < rag(u, tA, ws[0] + 1)) continue; } if (tot - cum[i] < lim) { const u = [x + x0 - pp[n - 1][0], y + y0 - pp[n - 1][1]]; if (u[0] * tB[0] + u[1] * tB[1] > rag(u, tB, ws[n - 1] + 1)) continue; } }
        const ex = qx - dx * tc, ey = qy - dy * tc, d = Math.sqrt(ex * ex + ey * ey), ww = Math.max(.35, w1 + (w2 - w1) * tc), sd = (qy * dx - qx * dy) / L >= 0 ? 1 : -1, v = d / ww, k = y * bw + x;
        if (v < Math.abs(vb[k])) { vb[k] = v * sd; sb[k] = cum[i] + (cum[i + 1] - cum[i]) * tc; wb[k] = ww; nb[k] = (qy * dx - qx * dy) / L / mw; }
      }
    }
    const { K, V, G, W, paper } = this, B = this[o.ch || 'K'], tone = prof(o.tone ?? 1), dry = prof(o.dry ?? 0), br = o.bristle ?? Math.max(3, mw / s * .35), rough = o.rough ?? .12, seed = o.seed ?? (this._sd = (this._sd || 0) + 1.37), edge = o.edge ?? .15, rim = o.rim ?? 0, ed = o.edgeDry ?? 0, cover = o.cover ?? 0, fade = this.fade, er = o.erase;
    for (let y = 0; y < bh; y++) for (let x = 0; x < bw; x++) {
      const k = y * bw + x, v = vb[k]; if (v > 8) continue; const vn = o.conv ? v : nb[k]; const av = Math.abs(v), ww = wb[k], S = sb[k], t = S / tot, i = (y + y0) * W + x + x0; let cl = 1; if (this.clipMask) { cl = this.clipAt(x + x0, y + y0); if (!cl) continue; }
      if (halo > 0) { const h = (o.keepHalo ? 1 : 1 - sstep(.35, .7, dry(t))) * clamp((1 + halo * sstep(.22, .5, noise(S * .02 + seed * 5, v > 0 ? 11 : 77)) / ww - av) * ww + .5) * cl; if (h > 0) { const q = 1 - h * .96; K[i] *= q; V[i] *= q; G[i] *= q; } }
      const rr = this.sil ? 0 : (noise(S * .06 + seed * 7, v > 0 ? 3 : 60) - .5) * 2 * rough;
      let a = clamp((1 + rr - av) * ww + .5) * Math.min(1, ww / .7) * cl; if (a <= 0) continue;
      if (this.sil) { K[i] = Math.max(K[i], a * 3); continue; }
      let dr = dry(t); const g = paper[i];
      if (ed) dr += ed * sstep(.55, 1, av);
      if (dr > 0) { const b = noise(vn * br + seed * 11, S * .007 + seed) * .5 + noise(vn * br * 2.6 + 31, S * .016 + seed) * .3 + g * .2; a *= sstep(dr * .9 - .12, dr * .9 + .06, b); }
      if (er) { const q = 1 - a * er; K[i] *= q; V[i] *= q; G[i] *= q; continue; }
      let d = tone(t); d *= 1 + edge * av * av * av; if (rim) d *= 1 + rim * sstep(1 - 3.5 * s / ww, 1, av); d *= 1 + (g - .5) * (d > 1 ? .15 : .55) + (noise(vn * br * .8 + seed, S * .01) - .5) * .35;
      if (cover) { const q = 1 - a * cover; K[i] *= q; V[i] *= q; G[i] *= q; }
      B[i] += d * a * fade * (B === K ? this.k : 1);
    }
  }
  // Drops thrown from a point along a direction.
  splat(o0, deg, o = {}) {
    if (this.sil) return; const r = rng(o.seed ?? 5), n = Math.round((o.n ?? 40) * 1.6), polys = [];
    for (let i = 0; i < n; i++) {
      const a = deg + (r() + r() - 1) * (o.spread ?? 40), d = (o.from ?? 0) + Math.pow(r(), 1.4) * (o.dist ?? 300), z = (o.size ?? 9) * (.09 + .95 * Math.pow(r(), 5)), tail = r() < .4 ? 1 + r() * 3.2 : 1.15, c = polar(o0, a, d), f = frame(c, a + (r() - .5) * 16), ph = r() * 9, q = [];
      for (let j = 0; j < 18; j++) { const th = j / 18 * TAU, rr = z * (1 + .07 * Math.sin(th * 3 + ph)), X = Math.cos(th), back = X < 0 ? tail : 1; q.push(f(X * rr * back, Math.sin(th) * rr * (X < 0 ? Math.pow(1 + X * .999, tail > 1.3 ? .8 : .3) : 1))); }
      polys.push(q);
    }
    this.wash(polys, { ch: o.ch, tone: o.tone ?? 1.2, knock: 0, rough: .5, mott: .3, edge: .25, edgeR: 3 });
  }
  finish(o = {}) {
    const { W, H, K, V, G, paper } = this, c = document.createElement('canvas'); c.width = W; c.height = H; const x = c.getContext('2d'), im = x.createImageData(W, H), d = im.data, base = o.base || [240, 232, 214], vig = o.vig ?? .1;
    for (let y = 0, i = 0; y < H; y++) for (let X = 0; X < W; X++, i++) {
      const lo = fbm(X * .0035, y * .0035) - .5, g = paper[i] - .5, ex = (X / W - .5) * 2, ey = (y / H - .5) * 2, vg = 1 - vig * Math.pow((ex * ex + ey * ey) / 2, 1.4), fib = noise(X * .02 + y * .4, y * .02 - X * .012) > .93 ? -.02 : 0, m = (1 + lo * .06 + g * .05 + fib) * vg;
      const k = K[i], v = V[i], gr = G[i], j = i * 4;
      d[j] = base[0] * m * Math.exp(-k * 2.35 - v * .13 - gr * 2.3); d[j + 1] = base[1] * m * Math.exp(-k * 2.38 - v * 1.72 - gr * .52); d[j + 2] = base[2] * m * Math.exp(-k * 2.2 - v * 2.5 - gr * .66); d[j + 3] = 255;
    }
    x.putImageData(im, 0, 0); return c;
  }
}
