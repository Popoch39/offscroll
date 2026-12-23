'use strict';
// Animation core: keyframed poses sampled at any time, clip blending, and spring chains for everything that trails.
// Times are in ticks (60 per second). One tick is one frame of frame data.

const EASE = {
  lin: u => u, in: u => u * u * u, in2: u => u * u, out: u => 1 - (1 - u) ** 3, out2: u => 1 - (1 - u) ** 2, snap: u => 1 - (1 - u) ** 5, io: u => u < .5 ? 4 * u * u * u : 1 - (2 - 2 * u) ** 3 / 2,
  back: u => 1 + 2.4 * (u - 1) ** 3 + 1.4 * (u - 1) ** 2, hold: u => u < 1 ? 0 : 1,
};

// spec: { len, loop, keys: [[tick, {param: value}, ease?], ...] }. Without an ease, keys are joined by a
// monotone cubic: smooth through the pose, never past it. String values (faces, hands) switch on the key.
function compileClip(name, spec, base) {
  const tr = {}, len = spec.len, put = (p, t, v, e) => (tr[p] = tr[p] || []).push([t, v, e]);
  // echo: the other leg does the same thing, half a cycle later.
  for (const [t, pose, ease] of spec.keys) for (const p in pose) { put(p, t, pose[p], ease); if (spec.echo && spec.echo.map[p]) put(spec.echo.map[p], (t + spec.echo.shift) % len, pose[p], ease); }
  const num = [], txt = [];
  for (const p in tr) {
    let k = tr[p].sort((a, b) => a[0] - b[0]);
    // A value first mentioned mid-clip leaves the base pose at the key before it, not at tick 0.
    if (!spec.loop && k[0][0] > 0 && base[p] !== undefined) { const before = spec.keys.map(q => q[0]).filter(t => t < k[0][0]); k.unshift([Math.max(0, ...before), base[p]]); if (k[0][0] > 0) k.unshift([0, base[p]]); }
    if (typeof k[0][1] === 'string') { txt.push([p, k]); continue; }
    if (spec.loop && k.length > 1) { if (k[k.length - 1][0] !== len) k.push([len, k[0][1], k[0][2]]); const inner = k.filter(q => q[0] < len), turn = k[k.length - 1][1] - k[0][1]; k = [...inner.map(q => [q[0] - len, q[1] - turn, q[2]]), ...k.filter(q => q[0] < len), ...inner.map(q => [q[0] + len, q[1] + turn, q[2]])]; }
    const n = k.length, T = k.map(q => q[0]), V = k.map(q => q[1]), M = new Array(n).fill(0), D = [];
    for (let i = 0; i < n - 1; i++) D.push((V[i + 1] - V[i]) / Math.max(1e-6, T[i + 1] - T[i]));
    for (let i = 1; i < n - 1; i++) M[i] = D[i - 1] * D[i] <= 0 ? 0 : (() => { const a = T[i] - T[i - 1], b = T[i + 1] - T[i], w1 = 2 * b + a, w2 = b + 2 * a; return (w1 + w2) / (w1 / D[i - 1] + w2 / D[i]); })();
    num.push({ p, T, V, M, E: k.map(q => q[2] ? EASE[q[2]] : null) });
  }
  return { name, len, loop: !!spec.loop, num, txt, spec, hit: spec.hit || [], base };
}
const track = (k, t) => { const { T, V, M, E } = k, n = T.length; if (t <= T[0]) return V[0]; if (t >= T[n - 1]) return V[n - 1]; let i = 1; while (T[i] < t) i++; const h = T[i] - T[i - 1], u = (t - T[i - 1]) / h; if (E[i]) return lerp(V[i - 1], V[i], E[i](u)); const u2 = u * u, u3 = u2 * u; return (2 * u3 - 3 * u2 + 1) * V[i - 1] + (u3 - 2 * u2 + u) * h * M[i - 1] + (3 * u2 - 2 * u3) * V[i] + (u3 - u2) * h * M[i]; };

// Overlap: parts further from the hips read the clip slightly late, so motion travels through the body.
function samplePose(clip, t, out, delay) {
  Object.assign(out, clip.base); const wrap = x => clip.loop ? ((x % clip.len) + clip.len) % clip.len : x, w = wrap(t);
  for (const k of clip.num) { const d = delay && delay[k.p]; out[k.p] = track(k, d ? (clip.loop ? wrap(t - d) : Math.max(0, t - d)) : w); }
  for (const [p, k] of clip.txt) { let v = k[0][1]; for (const q of k) if (q[0] <= w + 1e-6) v = q[1]; out[p] = v; }
  return out;
}

const ANGLE = /^(a[123]|hd|nA|fA|nH|fH|la|ra|t[ABCD]|rot|body|headAng|bA|cape|nT|fT|sA|az|k[12])$/;
const near360 = d => d - Math.round(d / 360) * 360;

// A chain of n links whose directions are springs chasing a target direction. Position-free, so it can never tangle or explode.
class Chain {
  constructor(n, len) { this.n = n; this.L = len / n; this.a = new Float64Array(n).fill(90); this.v = new Float64Array(n); this.o = new Float64Array(n).fill(90); this.pts = new Float64Array((n + 1) * 2); }
  snap(f) { for (let i = 0; i < this.n; i++) { this.a[i] = this.o[i] = f(i / (this.n - 1)); this.v[i] = 0; } }
  // hz: spring frequency at root and tip; damp: 1 = no overshoot
  step(h, f, hz0, hz1, damp) { const n = this.n; for (let i = 0; i < n; i++) { const t = i / (n - 1), w = TAU * lerp(hz0, hz1, t), g = f(t, i); this.o[i] = this.a[i]; const acc = w * w * (g - this.a[i]) - 2 * damp * w * this.v[i]; this.v[i] += acc * h; this.a[i] += this.v[i] * h; } }
  // The same, but a link also inherits the share `follow` of how far the one before it still is from its own target:
  // a swing starts at the root and runs down to the tip, where independent links would turn as one stiff rod.
  whip(h, f, hz0, hz1, damp, follow) { const n = this.n; let behind = 0; for (let i = 0; i < n; i++) { const t = i / (n - 1), w = TAU * lerp(hz0, hz1, t), own = f(t), g = own + follow * behind; this.o[i] = this.a[i]; const acc = w * w * (g - this.a[i]) - 2 * damp * w * this.v[i]; this.v[i] += acc * h; this.a[i] += this.v[i] * h; behind = this.a[i] - own; } }
  // Keeps neighbouring links within a maximum fold, so cloth curls instead of creasing.
  relax(max) { for (let i = 1; i < this.n; i++) { const d = this.a[i] - this.a[i - 1], w = near360(d), c = clamp(w, -max, max), s = this.a[i - 1] + c - this.a[i]; if (s) { this.o[i] += d - w ? Math.round((w - d) / 360) * 360 : 0; this.a[i] += s; if (c !== w) this.v[i] *= .9; } } }
  // Smooth flat polyline from an anchor, blended between the last two steps.
  build(x, y, k, scale = 1, floor = 1e9) { const p = this.pts, l = this.L * scale; p[0] = x; p[1] = y; for (let i = 0; i < this.n; i++) { const a = lerp(this.o[i], this.a[i], k) * D2R; x += Math.cos(a) * l; y = Math.min(y + Math.sin(a) * l, Math.max(floor, p[1])); p[i * 2 + 2] = x; p[i * 2 + 3] = y; } return p; }
}

// Rounded two-bone limb as a flat polyline.
function bendLimb(out, a, j, b, soft = .5) { const n = 13, p = mix(j, a, soft), q = mix(j, b, soft); let i = 0; out[i++] = a[0]; out[i++] = a[1]; const m = mix(a, p, .5); out[i++] = m[0]; out[i++] = m[1]; for (let k = 0; k < 9; k++) { const t = k / 8, s = 1 - t; out[i++] = s * s * p[0] + 2 * s * t * j[0] + t * t * q[0]; out[i++] = s * s * p[1] + 2 * s * t * j[1] + t * t * q[1]; } const r = mix(q, b, .5); out[i++] = r[0]; out[i++] = r[1]; out[i++] = b[0]; out[i++] = b[1]; return n; }
// Smooth flat polyline through points.
function through(out, pts, per = 5) { let i = 0; const n = pts.length; for (let s = 0; s < n - 1; s++) { const p0 = pts[Math.max(0, s - 1)], p1 = pts[s], p2 = pts[s + 1], p3 = pts[Math.min(n - 1, s + 2)]; for (let k = 0; k < per; k++) { const t = k / per, t2 = t * t, t3 = t2 * t; for (let c = 0; c < 2; c++) out[i++] = .5 * (2 * p1[c] + (p2[c] - p0[c]) * t + (2 * p0[c] - 5 * p1[c] + 4 * p2[c] - p3[c]) * t2 + (3 * p1[c] - p0[c] - 3 * p2[c] + p3[c]) * t3); } } out[i++] = pts[n - 1][0]; out[i++] = pts[n - 1][1]; return i / 2; }
// Two-bone IK with a continuous bend (-1..1) and a little stretch past full reach, which reads as a smear.
function limbIK(a, ang, reach, l1, l2, bend) { const D = (l1 + l2) * reach, b = polar(a, ang, D), d = Math.min(D, (l1 + l2) * .999), base = (l1 * l1 + d * d - l2 * l2) / (2 * l1 * Math.max(d, 1)), k = Math.acos(clamp(base, -1, 1)); const r = D > d ? D / d : 1; return [add(polar(a, ang, Math.cos(k) * l1 * r), polar([0, 0], ang + 90, Math.sin(k) * l1 * bend)), b]; }
function footIK(a, b, l1, l2, bend) { return limbIK(a, angOf(a, b), len(a, b) / (l1 + l2), l1, l2, bend); }

// What a fighter must provide: base pose, delay table, clips, joints(pose), step(joints, h, ctx), draw(R, k).
class Actor {
  constructor(def) { this.def = def; this.pose = {}; this.tmp = {}; this.clips = {}; for (const n in def.clips) this.clips[n] = compileClip(n, def.clips[n], def.base); this.rig = def.create(); this.segs = []; }
  // Lays clips on the timeline. segs: [{ t, clip, off, blend, dx, x, y, face }]
  script(segs) {
    this.segs = segs.map(s => ({ blend: 5, off: 0, rate: 1, ...s, c: this.clips[s.clip] })); for (const s of this.segs) if (!s.c) throw new Error('Unknown clip ' + s.clip + ' for ' + this.def.name);
    for (let i = 0; i < this.segs.length; i++) { const s = this.segs[i], q = this.segs[i - 1]; s.d = null; if (!q || !s.blend) continue; const a = this.at(s.t - 1e-4, {}, i - 1), b = samplePose(s.c, s.off, {}, this.def.delay), d = {}; for (const p in b) if (typeof b[p] === 'number') { let v = a[p] - b[p]; if (p === 'mx' || p === 'my') continue; if (ANGLE.test(p)) v = near360(v); if (Math.abs(v) > 1e-4) d[p] = v; } s.d = d; }
  }
  segAt(F) { let i = 0; while (i + 1 < this.segs.length && this.segs[i + 1].t <= F) i++; return i; }
  at(F, out, idx = this.segAt(F)) { const s = this.segs[idx], t = (F - s.t) * s.rate + s.off; samplePose(s.c, t, out, this.def.delay); if (s.spin) out.rot += s.spin * (F - s.t) / (1 + (F - s.t) * .012); if (s.d && F - s.t < s.blend) { const u = clamp((F - s.t) / s.blend), w = 1 - u * u * u * (u * (6 * u - 15) + 10); for (const p in s.d) out[p] += s.d[p] * w; } return out; }
}
