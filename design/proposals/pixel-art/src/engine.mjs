// Volume-to-pixel engine: posed signed-distance volumes are ray-marched on the native
// pixel grid, lit, then quantised to hand-chosen palette ramps with selective outlines.
import zlib from 'node:zlib';
import fs from 'node:fs';

// ---------- vectors and rotations ----------
export const V = {
  add: (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]],
  sub: (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]],
  mul: (a, s) => [a[0] * s, a[1] * s, a[2] * s],
  dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
  cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
  len: a => Math.hypot(a[0], a[1], a[2]),
  norm: a => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; },
  mix: (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t],
};
const D = Math.PI / 180;
// A rotation is [X, Y, Z]: the world directions of the local axes.
export function rot(yaw = 0, pitch = 0, roll = 0) {
  const cy = Math.cos(yaw * D), sy = Math.sin(yaw * D), cp = Math.cos(pitch * D), sp = Math.sin(pitch * D), cr = Math.cos(roll * D), sr = Math.sin(roll * D);
  const f = (x, y, z) => { // Ry * Rx * Rz
    let a = x * cr - y * sr, b = x * sr + y * cr, c = z;
    let b2 = b * cp - c * sp, c2 = b * sp + c * cp;
    return [a * cy + c2 * sy, b2, -a * sy + c2 * cy];
  };
  return [f(1, 0, 0), f(0, 1, 0), f(0, 0, 1)];
}
export const apply = (R, v) => [R[0][0] * v[0] + R[1][0] * v[1] + R[2][0] * v[2], R[0][1] * v[0] + R[1][1] * v[1] + R[2][1] * v[2], R[0][2] * v[0] + R[1][2] * v[1] + R[2][2] * v[2]];
export const compose = (A, B) => [apply(A, B[0]), apply(A, B[1]), apply(A, B[2])];
// Frame whose Y axis follows dir and whose Z axis leans toward hint.
export function aim(dir, hint) {
  const y = V.norm(dir); let z = V.sub(hint, V.mul(y, V.dot(hint, y)));
  if (V.len(z) < 1e-3) z = V.sub([0.3, 0.2, 1], V.mul(y, V.dot([0.3, 0.2, 1], y)));
  z = V.norm(z); return [V.cross(y, z), y, z];
}
export const at = (o, R, v) => V.add(o, apply(R, v));
// Two-bone IK: returns the middle joint and the reachable end point.
export function ik(a, target, l1, l2, pole) {
  let d = V.sub(target, a), L = V.len(d); const max = (l1 + l2) * 0.998, min = Math.abs(l1 - l2) * 1.02;
  const n = V.norm(d); const Lc = Math.min(max, Math.max(min, L));
  const end = V.add(a, V.mul(n, Lc));
  const x = (l1 * l1 - l2 * l2 + Lc * Lc) / (2 * Lc), h = Math.sqrt(Math.max(0, l1 * l1 - x * x));
  let p = V.sub(pole, V.mul(n, V.dot(pole, n))); p = V.norm(p);
  return { mid: V.add(V.add(a, V.mul(n, x)), V.mul(p, h)), end };
}
export function rng(seed) { let s = seed >>> 0; return () => { s = (s + 0x6d2b79f5) >>> 0; let t = s; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }

function sdPoly(P, x, y) {
  const n = P.length; let d = 1e18, s = 1;
  for (let i = 0, j = n - 1; i < n; j = i++) {
    const vi = P[i], vj = P[j], ex = vj[0] - vi[0], ey = vj[1] - vi[1], wx = x - vi[0], wy = y - vi[1];
    let t = (wx * ex + wy * ey) / (ex * ex + ey * ey); t = t < 0 ? 0 : t > 1 ? 1 : t;
    const bx = wx - ex * t, by = wy - ey * t, dd = bx * bx + by * by; if (dd < d) d = dd;
    const c1 = y >= vi[1], c2 = y < vj[1], c3 = ex * wy > ey * wx;
    if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) s = -s;
  }
  return s * Math.sqrt(d);
}
export const inPoly = (P, x, y) => sdPoly(P, x, y) < 0;
export { sdPoly };

// ---------- scene ----------
export class Scene {
  constructor() { this.prims = []; this.gk = new Map(); this.gl = new Map(); this.cur = 'default'; this.k = 0; this.ids = new Map(); }
  // Volumes in one group blend smoothly (k); a line may be drawn where two groups overlap.
  group(name, k = 0, line = name) { this.cur = name; if (!this.ids.has(name)) this.ids.set(name, this.ids.size); this.gk.set(this.ids.get(name), k); this.gl.set(this.ids.get(name), line); return this; }
  push(p, o = {}) {
    // clip: [[point, normal], ...] keeps only what lies behind each plane.
    if (o.clip) { const f = p.d, C = o.clip.map(([a, n]) => { n = V.norm(n); return [n[0], n[1], n[2], V.dot(a, n)]; }); p.d = (x, y, z) => { let d = f(x, y, z); for (const c of C) d = Math.max(d, x * c[0] + y * c[1] + z * c[2] - c[3]); return d; }; } p.g = this.ids.get(this.cur); p.tex = o.tex || null; p.neg = !!o.neg; p.bias = o.bias || 0; p.dl = o.dl || 0; this.prims.push(p); return this; }
  // Tapered capsule from a to b.
  cone(m, a, b, r1, r2, o) {
    const bx = b[0] - a[0], by = b[1] - a[1], bz = b[2] - a[2], l2 = bx * bx + by * by + bz * bz, rr = r1 - r2, a2 = l2 - rr * rr;
    if (a2 <= 1e-3) return this.ball(m, r1 > r2 ? a : b, Math.max(r1, r2), o);
    const il2 = 1 / l2, ax = a[0], ay = a[1], az = a[2], srr = Math.sign(rr) * rr * rr;
    const d = (x, y, z) => {
      const px = x - ax, py = y - ay, pz = z - az, yy = px * bx + py * by + pz * bz, zz = yy - l2;
      const qx = px * l2 - bx * yy, qy = py * l2 - by * yy, qz = pz * l2 - bz * yy, x2 = qx * qx + qy * qy + qz * qz;
      const y2 = yy * yy * l2, z2 = zz * zz * l2, k = srr * x2;
      if (Math.sign(zz) * a2 * z2 > k) return Math.sqrt(x2 + z2) * il2 - r2;
      if (Math.sign(yy) * a2 * y2 < k) return Math.sqrt(x2 + y2) * il2 - r1;
      return (Math.sqrt(x2 * a2 * il2) + yy * rr) * il2 - r1;
    };
    const l = Math.sqrt(l2);
    return this.push({ m, d, c: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2], r: l / 2 + Math.max(r1, r2), loc: (x, y, z) => [((x - ax) * bx + (y - ay) * by + (z - az) * bz) * il2, x, y, z] }, o);
  }
  ball(m, c, r, o) { const [cx, cy, cz] = c; return this.push({ m, c, r, d: (x, y, z) => Math.hypot(x - cx, y - cy, z - cz) - r, loc: (x, y, z) => [x - cx, y - cy, z - cz] }, o); }
  chain(m, pts, radii, o) { for (let i = 0; i + 1 < pts.length; i++) this.cone(m, pts[i], pts[i + 1], radii[i], radii[i + 1], o); return this; }
  // Any local-space distance function placed by an origin and a rotation.
  local(m, o, R, r, f, opt) {
    const [ox, oy, oz] = o, [X, Y, Z] = R, x0 = X[0], x1 = X[1], x2 = X[2], y0 = Y[0], y1 = Y[1], y2 = Y[2], z0 = Z[0], z1 = Z[1], z2 = Z[2];
    return this.push({ m, c: o, r, d: (x, y, z) => { x -= ox; y -= oy; z -= oz; return f(x * x0 + y * x1 + z * x2, x * y0 + y * y1 + z * y2, x * z0 + y * z1 + z * z2); },
      loc: (x, y, z) => { x -= ox; y -= oy; z -= oz; return [x * x0 + y * x1 + z * x2, x * y0 + y * y1 + z * y2, x * z0 + y * z1 + z * z2]; } }, opt);
  }
  ell(m, o, R, rad, opt) {
    const [a, b, c] = rad, mn = Math.min(a, b, c);
    return this.local(m, o, R, Math.max(a, b, c), (x, y, z) => { const k0 = Math.hypot(x / a, y / b, z / c); if (k0 < 1e-4) return -mn; const k1 = Math.hypot(x / (a * a), y / (b * b), z / (c * c)); return k0 * (k0 - 1) / k1; }, opt);
  }
  box(m, o, R, half, rd = 0.5, opt) {
    const [a, b, c] = half;
    return this.local(m, o, R, Math.hypot(a, b, c), (x, y, z) => { const qx = Math.abs(x) - a + rd, qy = Math.abs(y) - b + rd, qz = Math.abs(z) - c + rd; return Math.hypot(Math.max(qx, 0), Math.max(qy, 0), Math.max(qz, 0)) + Math.min(Math.max(qx, qy, qz), 0) - rd; }, opt);
  }
  // Extruded polygon in the local XY plane, optionally bent along X and Y.
  plate(m, o, R, poly, th, opt = {}) {
    const bx = opt.bendX || 0, by = opt.bendY || 0, rd = opt.round || 0; let r = 0; for (const p of poly) r = Math.max(r, Math.hypot(p[0], p[1])); r += th + Math.abs(bx) * r * r + Math.abs(by) * r * r;
    return this.local(m, o, R, r, (x, y, z) => { const zz = z - bx * x * x - by * y * y, dd = sdPoly(poly, x, y) - rd, w = Math.abs(zz) - th; return (Math.min(Math.max(dd, w), 0) + Math.hypot(Math.max(dd, 0), Math.max(w, 0))) * (bx || by ? 0.7 : 1); }, opt);
  }
  // Flat facet through three or more roughly coplanar world points.
  facet(m, pts, th, opt = {}) {
    let c = [0, 0, 0]; for (const p of pts) c = V.add(c, V.mul(p, 1 / pts.length));
    const x = V.norm(V.sub(pts[1], pts[0])), z = V.norm(V.cross(x, V.sub(pts[2], pts[0]))), R = [x, V.cross(z, x), z];
    return this.plate(m, c, R, pts.map(p => { const d = V.sub(p, c); return [V.dot(d, R[0]), V.dot(d, R[1])]; }), th, opt);
  }
  // Solid of revolution around local Y; profile is a polygon in (radius, y).
  lathe(m, o, R, prof, opt = {}) {
    let r = 0; for (const p of prof) r = Math.max(r, Math.hypot(p[0], p[1])); const rd = opt.round || 0;
    return this.local(m, o, R, r + rd, (x, y, z) => sdPoly(prof, Math.hypot(x, z), y) - rd, opt);
  }
  ring(m, o, R, R0, r0, opt) { return this.local(m, o, R, R0 + r0, (x, y, z) => Math.hypot(Math.hypot(x, z) - R0, y) - r0, opt); }
}

// ---------- ray marching ----------
function march(sc, basis, x0, y0, step, W, H) {
  // basis: [right, up, toward viewer]; pixel (i,j) looks along -basis[2].
  const [Rx, Ry, Rz] = basis, T = 8, tw = Math.ceil(W / T), th = Math.ceil(H / T);
  const tiles = Array.from({ length: tw * th }, () => []);
  const pr = sc.prims.map((p, i) => ({ p, i, u: V.dot(p.c, Rx), v: V.dot(p.c, Ry), w: V.dot(p.c, Rz), r: p.r + (sc.gk.get(p.g) || 0) + 0.6 }));
  pr.sort((a, b) => a.p.g - b.p.g || (a.p.neg - b.p.neg) || a.i - b.i);
  for (const q of pr) {
    const i0 = Math.max(0, Math.floor((q.u - q.r - x0) / step / T)), i1 = Math.min(tw - 1, Math.floor((q.u + q.r - x0) / step / T));
    const j0 = Math.max(0, Math.floor((y0 - q.v - q.r) / step / T)), j1 = Math.min(th - 1, Math.floor((y0 - q.v + q.r) / step / T));
    for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) tiles[j * tw + i].push(q);
  }
  const depth = new Float32Array(W * H).fill(-1e9), hit = new Int32Array(W * H).fill(-1), gd = { d: 0, g: 0, p: null };
  const mapAll = (L, x, y, z, only) => {
    let best = 1e9, bg = -1, bp = null; const n = L.length; let i = 0;
    while (i < n) {
      const g = L[i].p.g; if (only >= 0 && g !== only) { i++; continue; }
      const k = sc.gk.get(g) || 0; let d = 1e9, pd = 1e9, pp = null;
      for (; i < n && L[i].p.g === g; i++) {
        const q = L[i].p; let e = q.d(x, y, z);
        if (q.neg) { const h = Math.max(0, 1 - Math.abs(d + e) / Math.max(k, 0.01)); d = Math.max(d, -e) + h * h * k * 0.25; if (-e > d - 0.15) { pp = q; } continue; }
        if (e - q.bias < pd) { pd = e - q.bias; pp = q; }
        if (k > 0) { const h = Math.max(0, 1 - Math.abs(d - e) / k); d = Math.min(d, e) - h * h * k * 0.25; } else if (e < d) d = e;
      }
      if (d < best) { best = d; bg = g; bp = pp; }
    }
    gd.d = best; gd.g = bg; gd.p = bp; return best;
  };
  return { W, H, depth, hit, tiles, tw, T, mapAll, gd, x0, y0, step, basis,
    run(onHit) {
      for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
        const L0 = tiles[(j / T | 0) * tw + (i / T | 0)]; if (!L0.length) continue;
        const u = x0 + (i + 0.5) * step, v = y0 - (j + 0.5) * step; let zmax = -1e9, zmin = 1e9; const L = [];
        for (const q of L0) { const du = q.u - u, dv = q.v - v; if (du * du + dv * dv < q.r * q.r) { L.push(q); if (q.w + q.r > zmax) zmax = q.w + q.r; if (q.w - q.r < zmin) zmin = q.w - q.r; } }
        if (!L.length) continue;
        const ox = Rx[0] * u + Ry[0] * v, oy = Rx[1] * u + Ry[1] * v, oz = Rx[2] * u + Ry[2] * v;
        let w = zmax, ok = false;
        for (let s = 0; s < 140 && w > zmin; s++) { const d = mapAll(L, ox + Rz[0] * w, oy + Rz[1] * w, oz + Rz[2] * w, -1); if (d < 0.03) { ok = true; break; } w -= Math.max(0.03, d * 0.9); }
        if (!ok) continue;
        depth[j * W + i] = w; if (onHit) onHit(i, j, ox + Rz[0] * w, oy + Rz[1] * w, oz + Rz[2] * w, L, L0);
      }
      return this;
    } };
}

// ---------- palette materials ----------
export const hex = h => { const n = parseInt(h.slice(1), 16); return ((n >> 16) & 255) | (n & 0xff00) | ((n & 255) << 16) | 0xff000000; };
// ramp runs dark to light; line is the outline colour; rim the back-light colour.
export function mat(ramp, o = {}) { return { ramp: ramp.map(hex), line: hex(o.line || ramp[0]), rim: o.rim ? hex(o.rim) : null, spec: o.spec || 0, shin: o.shin || 20, gain: o.gain ?? 1, off: o.off || 0, flat: !!o.flat, prio: o.prio || 1, noLine: !!o.noLine, dither: o.dither || 0, thin: !!o.thin, metal: o.metal || 0 }; }

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map(v => (v + 0.5) / 16 - 0.5);

// Renders a scene to a sprite: {w, h, px (ABGR), ox, oy} where (ox, oy) is the pixel of world origin.
export function render(sc, mats, opt) {
  const { scale, w, h, ox, oy } = opt, ss = opt.ss || 3, step = 1 / (scale * ss), W = w * ss, H = h * ss;
  const key = V.norm(opt.key || [0.5, 0.75, 0.6]), rimDir = opt.rim ? V.norm(opt.rim) : null, amb = opt.amb ?? 0.2, keyI = opt.keyI ?? 0.85, fill = opt.fill ?? 0.12;
  const half = V.norm(V.add(key, [0, 0, 1]));
  const main = march(sc, [[1, 0, 0], [0, 1, 0], [0, 0, 1]], -ox / scale, oy / scale, step, W, H);
  // Shadow map seen from the key light.
  const lb = (() => { const z = key, x = V.norm(V.cross([0, 1, 0], z)); return [x, V.cross(z, x), z]; })();
  let u0 = 1e9, u1 = -1e9, v0 = 1e9, v1 = -1e9; for (const p of sc.prims) { const u = V.dot(p.c, lb[0]), v = V.dot(p.c, lb[1]); u0 = Math.min(u0, u - p.r); u1 = Math.max(u1, u + p.r); v0 = Math.min(v0, v - p.r); v1 = Math.max(v1, v + p.r); }
  const sst = Math.max(step, 0.22), sh = march(sc, lb, u0, v1, sst, Math.ceil((u1 - u0) / sst), Math.ceil((v1 - v0) / sst)).run();
  const sbias = opt.sbias ?? 1.6;
  const names = Object.keys(mats), idx = Object.fromEntries(names.map((n, i) => [n, i])), M = names.map(n => mats[n]);
  const fm = new Int16Array(W * H).fill(-1), fl = new Float32Array(W * H), fr = new Float32Array(W * H), fg = new Int16Array(W * H).fill(-1);
  main.run((i, j, x, y, z, L, L0) => {
    main.mapAll(L, x, y, z, -1); const g = main.gd.g, p = main.gd.p, e = 0.12, f = (a, b, c) => main.mapAll(L0, a, b, c, g);
    let nx = f(x + e, y, z) - f(x - e, y, z), ny = f(x, y + e, z) - f(x, y - e, z), nz = f(x, y, z + e) - f(x, y, z - e); const nl = Math.hypot(nx, ny, nz) || 1; nx /= nl; ny /= nl; nz /= nl;
    let m = p.m, dl = p.dl; if (p.tex) { const t = p.tex(p.loc(x, y, z), [x, y, z]); if (t) { if (typeof t === 'string') m = t; else { if (t.m) m = t.m; dl += t.dl || 0; } } }
    const mi = idx[m]; if (mi === undefined) throw new Error('unknown material ' + m); const mm = M[mi], q = j * W + i;
    const bx = x + nx * 0.8, by = y + ny * 0.8, bz = z + nz * 0.8, su = Math.floor((bx * lb[0][0] + by * lb[0][1] + bz * lb[0][2] - u0) / sst), sv = Math.floor((v1 - (bx * lb[1][0] + by * lb[1][1] + bz * lb[1][2])) / sst);
    let lit = 1; if (su >= 0 && sv >= 0 && su < sh.W && sv < sh.H && sh.depth[sv * sh.W + su] > bx * key[0] + by * key[1] + bz * key[2] + sbias) lit = 0;
    let ao = 1; for (const s of [2, 5]) { const d = main.mapAll(L0, x + nx * s, y + ny * s, z + nz * s, -1); ao -= Math.max(0, s - d) / s * 0.3; }
    const nd = nx * key[0] + ny * key[1] + nz * key[2];
    let l = amb * (0.6 + 0.4 * ny) + fill * Math.max(0, nz) + keyI * Math.max(0, nd) * lit; l *= 0.45 + 0.55 * ao;
    if (mm.spec) { const s = Math.max(0, nx * half[0] + ny * half[1] + nz * half[2]); l += Math.pow(s, mm.shin) * mm.spec * (lit ? 1 : 0.15); }
    if (mm.metal) { const rx = 2 * nz * nx, ry = 2 * nz * ny; l += mm.metal * (Math.cos(rx * 6.2 - 2.2) * 0.75 + (ry > -0.12 && ry < 0.05 ? -0.35 : 0)); }
    fm[q] = mi; fg[q] = g; fl[q] = l * mm.gain + mm.off + dl;
    if (rimDir) fr[q] = Math.max(0, nx * rimDir[0] + ny * rimDir[1] + nz * rimDir[2]);
  });
  // Downsample by majority material, so every output pixel is one clean decision.
  const om = new Int16Array(w * h).fill(-1), og = new Int16Array(w * h).fill(-1), ot = new Int8Array(w * h), oz = new Float32Array(w * h).fill(-1e9), orr = new Float32Array(w * h);
  const cnt = new Float32Array(M.length), need = ss * ss * (opt.cover ?? 0.5);
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    cnt.fill(0); let n = 0, best = -1, thin = 0;
    for (let b = 0; b < ss; b++) for (let a = 0; a < ss; a++) { const q = (j * ss + b) * W + i * ss + a, m = fm[q]; if (m >= 0) { n++; cnt[m] += M[m].prio; if (M[m].thin) thin++; if (best < 0 || cnt[m] > cnt[best]) best = m; } }
    if (n < need && !(thin && thin >= ss * ss * 0.3)) continue;
    let l = 0, c = 0, z = -1e9, r = 0, g = -1; const gc = {};
    for (let b = 0; b < ss; b++) for (let a = 0; a < ss; a++) { const q = (j * ss + b) * W + i * ss + a; if (fm[q] === best) { l += fl[q]; r += fr[q]; c++; z = Math.max(z, main.depth[q]); gc[fg[q]] = (gc[fg[q]] || 0) + 1; } }
    for (const k in gc) if (g < 0 || gc[k] > gc[g]) g = +k;
    const o = j * w + i, mm = M[best], nR = mm.ramp.length; l /= c; if (mm.dither) l += BAYER[(j & 3) * 4 + (i & 3)] * mm.dither;
    om[o] = best; og[o] = g; oz[o] = z; orr[o] = r / c; ot[o] = mm.flat ? 0 : Math.max(0, Math.min(nR - 1, Math.floor(l * nR)));
  }
  // Cluster clean-up: a lone tone pixel joins its neighbours.
  for (let pass = 0; pass < 2; pass++) for (let j = 1; j < h - 1; j++) for (let i = 1; i < w - 1; i++) {
    const o = j * w + i; if (om[o] < 0 || M[om[o]].prio > 1 || M[om[o]].dither) continue; let same = 0; const c = {};
    for (const q of [o - 1, o + 1, o - w, o + w]) if (om[q] === om[o] && og[q] === og[o]) { if (ot[q] === ot[o]) same++; c[ot[q]] = (c[ot[q]] || 0) + 1; }
    if (!same) { let b = -1; for (const k in c) if (c[k] >= 2 && (b < 0 || c[k] > c[b])) b = +k; if (b >= 0) ot[o] = b; }
  }
  const px = new Uint32Array(w * h), lineJump = opt.lineJump ?? 2.2, gl = sc.gl;
  const solid = o => om[o] >= 0;
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const o = j * w + i; if (om[o] >= 0) px[o] = M[om[o]].ramp[ot[o]]; }
  // Rim light: one crisp pixel band on edges that face the back light.
  if (rimDir) { const rw = opt.rimW || 1; for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    const o = j * w + i; if (om[o] < 0 || !M[om[o]].rim || orr[o] < (opt.rimT ?? 0.55)) continue; let edge = false;
    const dx = Math.sign(Math.round(rimDir[0] * 1.4)), dy = -Math.sign(Math.round(rimDir[1] * 1.4));
    for (let s = 1; s <= rw && !edge; s++) for (const [a, b] of [[dx * s, 0], [0, dy * s]]) { if (!a && !b) continue; const x = i + a, y = j + b; if (x < 0 || y < 0 || x >= w || y >= h) continue; const q = y * w + x; if (om[q] < 0 || (oz[o] - oz[q] > 6)) edge = true; }
    if (edge) px[o] = M[om[o]].rim;
  } }
  // Inner lines: the surface behind gets a dark pixel where another volume overlaps it.
  const inner = [];
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const o = j * w + i; if (om[o] < 0 || M[om[o]].noLine) continue;
    for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const x = i + a, y = j + b; if (x < 0 || y < 0 || x >= w || y >= h) continue; const q = y * w + x; if (om[q] < 0 || M[om[q]].noLine) continue; const jump = oz[q] - oz[o];
      if ((gl.get(og[q]) !== gl.get(og[o]) && jump > lineJump * 0.35) || jump > lineJump * 2.2) { inner.push(o); break; } } }
  for (const o of inner) px[o] = M[om[o]].line;
  // Outer outline: one pixel outside the shape, coloured by the material it hugs; lit edges use a lighter tone.
  if (opt.outline !== false) for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const o = j * w + i; if (om[o] >= 0) continue; let b = -1, lit = 0;
    for (const [a, c] of [[0, 1], [-1, 0], [1, 0], [0, -1]]) { const x = i + a, y = j + c; if (x < 0 || y < 0 || x >= w || y >= h) continue; const q = y * w + x; if (om[q] >= 0 && !(M[om[q]].noLine)) { if (b < 0 || oz[q] > oz[b]) b = q; } }
    if (b >= 0) px[o] = opt.outlineColor ? hex(opt.outlineColor) : M[om[b]].line; }
  return { w, h, px, ox, oy, solid: om, depth: oz };
}

// ---------- native-resolution canvas ----------
export class Img {
  constructor(w, h, c) { this.w = w; this.h = h; this.px = new Uint32Array(w * h); if (c) this.px.fill(hex(c)); }
  set(x, y, c) { x |= 0; y |= 0; if (x >= (this.c0 || 0) && y >= 0 && x < (this.c1 || this.w) && y < this.h) this.px[y * this.w + x] = typeof c === 'string' ? hex(c) : c; }
  get(x, y) { return x >= 0 && y >= 0 && x < this.w && y < this.h ? this.px[y * this.w + x] : 0; }
  rect(x, y, w, h, c) { c = hex(c); for (let j = Math.max(0, y | 0); j < Math.min(this.h, (y + h) | 0); j++) for (let i = Math.max(0, x | 0); i < Math.min(this.w, (x + w) | 0); i++) this.px[j * this.w + i] = c; }
  // fn(x, y) returns a hex colour or null; bounding box limits the work.
  each(x0, y0, x1, y1, fn) { for (let j = Math.max(0, Math.floor(y0)); j < Math.min(this.h, y1); j++) for (let i = Math.max(this.c0 || 0, Math.floor(x0)); i < Math.min(this.c1 || this.w, x1); i++) { const c = fn(i, j); if (c) this.px[j * this.w + i] = hex(c); } }
  poly(P, c) { const xs = P.map(p => p[0]), ys = P.map(p => p[1]), f = typeof c === 'function' ? c : () => c; this.each(Math.min(...xs), Math.min(...ys), Math.max(...xs) + 1, Math.max(...ys) + 1, (x, y) => inPoly(P, x + 0.5, y + 0.5) ? f(x, y) : null); }
  disc(cx, cy, r, c, ry = r) { const f = typeof c === 'function' ? c : () => c; this.each(cx - r, cy - ry, cx + r + 1, cy + ry + 1, (x, y) => ((x + 0.5 - cx) / r) ** 2 + ((y + 0.5 - cy) / ry) ** 2 < 1 ? f(x, y) : null); }
  line(x0, y0, x1, y1, c) { x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1); const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1; let e = dx + dy; for (let n = 0; n < 5000; n++) { this.set(x0, y0, c); if (x0 === x1 && y0 === y1) break; const e2 = 2 * e; if (e2 >= dy) { e += dy; x0 += sx; } if (e2 <= dx) { e += dx; y0 += sy; } } }
  // Vertical dithered gradient through a colour list.
  grad(y0, y1, cols, soft = 1, x0 = 0, x1 = this.w) { this.each(x0, y0, x1, y1, (x, y) => { const t = (y - y0) / (y1 - y0) * (cols.length - 1), k = Math.floor(t + 0.5 + BAYER[(y & 3) * 4 + (x & 3)] * soft); return cols[Math.max(0, Math.min(cols.length - 1, k))]; }); }
  blit(s, x, y, o = {}) { const sw = s.w, sh = s.h; for (let j = 0; j < sh; j++) for (let i = 0; i < sw; i++) { let c = s.px[j * sw + (o.flip ? sw - 1 - i : i)]; if (c >>> 24) { if (o.tint) c = hex(o.tint); this.set(x + i, y + j, c); } } }
  save(path, k = 1) { fs.writeFileSync(path, png(this, k)); }
}
export const bayer = (x, y) => BAYER[(y & 3) * 4 + (x & 3)] + 0.5;

export function png(img, k = 1) {
  const W = img.w * k, H = img.h * k, raw = Buffer.alloc((W * 3 + 1) * H);
  for (let j = 0; j < H; j++) { const r = j * (W * 3 + 1); if (j % k) { raw.copy(raw, r, r - (W * 3 + 1), r); continue; } for (let i = 0; i < W; i++) { const c = img.px[(j / k | 0) * img.w + (i / k | 0)], o = r + 1 + i * 3; raw[o] = c & 255; raw[o + 1] = (c >> 8) & 255; raw[o + 2] = (c >> 16) & 255; } }
  const tab = png.t ||= Int32Array.from({ length: 256 }, (_, n) => { for (let i = 0; i < 8; i++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n; });
  const crc = b => { let c = -1; for (const v of b) c = tab[(c ^ v) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
  const chunk = (t, d) => { const b = Buffer.alloc(12 + d.length); b.writeUInt32BE(d.length, 0); b.write(t, 4, 'latin1'); d.copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, 8 + d.length)), 8 + d.length); return b; };
  const ih = Buffer.alloc(13); ih.writeUInt32BE(W, 0); ih.writeUInt32BE(H, 4); ih[8] = 8; ih[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}
