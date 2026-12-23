'use strict';
// Kawara's rig: pelvis, four vertebrae up to the skull, two arms, two short legs, a heavy tail that is a whip of springs,
// and about seventy loose scales in rows. Closed, the same scales are laid out again on a ball.
//   px py: pelvis; a1 a2 a3 k: spine and neck; hd: skull; jw: jaw; tw: chest twist; br: breath;
//   nA nR nB nH / fA fR fB fH: arms (angle, reach, elbow side, wrist); nh fh: 'open' or 'fist';
//   tA tB tC: tail direction at the root, its bend, and the extra bend of the tip; tS: how hard he drives it;
//   fl: scales raised (0 shut, 1 bristling); lt: lit rows, 0 to 3;
//   form: 'body' or 'ball'; ro: turn of the ball; op: how far the ball has started to open;
//   lx ly la lb / rx ry ra rb: feet and knees; rot sx sy yaw mx my: whole body.

const KL = { s1: 84, s2: 92, s3: 88, k: 62, arm: 118, fore: 130, thigh: 100, shank: 88, tail: 430, ball: 128 };
const KAWARA_SIZE = 1.24, BALL_R = 176 * KAWARA_SIZE;

class KawaraRig {
  constructor() {
    this.tail = new Chain(14, KL.tail); this.scarf = [new Chain(6, 150), new Chain(6, 122)]; this.apron = new Chain(5, 96); this.set = false; this.v = [0, 0]; this.p = null; this.time = 0; this.b = new Float64Array(400); this.c = new Float64Array(400);
    this.rows = Array.from({ length: 24 }, () => ({ a: 0, v: 0, o: 0 })); const r = rng(23), pick = () => ({ n: r() < .16 ? 2 : r() < .5 ? 0 : 1, g: r() < .13, j: (r() - .5) * 8, k: r() < .5 ? 'a' : 'b' });
    // [row, place along the bone, place across it, size]: from the tip of the tail up, so the upper rows cover the lower ones
    this.ts = []; for (let i = 0; i < 14; i++) { const t = 1 - i / 13, m = i < 3 ? 2 : i < 8 ? 3 : 4; for (let c = 0; c < m; c++) { const v = m === 1 ? 0 : (c + (i % 2 ? .28 : -.28) * .5) / (m - 1) * 2 - 1; this.ts.push({ i, t: Math.max(.0, t * .97), v: clamp(v, -1, 1), s: lerp(1, .5, t ** 1.3), ...pick() }); } }
    this.bs = []; for (let i = 0; i < 10; i++) { const t = i / 9; for (const c of i % 2 ? [3, 2, 1, 0] : [2.5, 1.5, .5, -.35]) this.bs.push({ i: 14 + i, t: t * .97 + .03, v: lerp(-1, .22, c / 3) , s: lerp(1.04, .66, t ** 2.4), ...pick() }); }
    // the ball: three rings, and the tail wound over them
    this.ring = []; for (const [n, d, s, o] of [[15, 122, 1.06, 0], [13, 88, .98, 9], [9, 48, .86, 4]]) for (let i = 0; i < n; i++) this.ring.push({ a: i / n * 360 + o, d, s, ...pick() });
    this.wrap = []; for (let i = 0; i < 13; i++) { const t = i / 12; for (const c of i < 3 ? [0] : [-.5, .5]) this.wrap.push({ a: 210 - t * 232, d: lerp(26, 138, t ** .8) + c * lerp(14, 50, t), s: lerp(.46, .92, t), t, ...pick() }); }
  }
  joints(q, J = {}) {
    const P = [q.px, q.py], r = q.rot, turn = p => r ? polar(P, angOf(P, p) + r, len(P, p)) : p; J.q = q; J.P = P; J.r = r;
    const d = [q.a1 + r, q.a2 + r, q.a3 + r, q.k + r]; J.d = d; J.s1 = polar(P, d[0], KL.s1); J.s2 = polar(J.s1, d[1], KL.s2); J.s3 = polar(J.s2, d[2], KL.s3); J.n1 = polar(J.s3, d[3], KL.k); J.hd = q.hd + r; J.head = polar(J.n1, J.hd, 38);
    const C = frame(J.s3, d[2]), B = frame(P, d[0]); J.C = C; J.B = B; J.root = B(6, -30);
    J.sN = C(-26, 2 - q.tw * 22); J.sF = C(-14, 30 + q.tw * 24); [J.eN, J.hN] = limbIK(J.sN, q.nA + r, q.nR, KL.arm, KL.fore, q.nB); [J.eF, J.hF] = limbIK(J.sF, q.fA + r, q.fR, KL.arm, KL.fore, q.fB);
    // hands rest on the floor, they never go through it
    const fl = (this.floor ?? 1e9) - 32; if (J.hN[1] > fl) [J.eN, J.hN] = footIK(J.sN, [J.hN[0], fl], KL.arm, KL.fore, q.nB); if (J.hF[1] > fl) [J.eF, J.hF] = footIK(J.sF, [J.hF[0], fl], KL.arm, KL.fore, q.fB);
    J.nAng = angOf(J.eN, J.hN) + q.nH; J.fAng = angOf(J.eF, J.hF) + q.fH;
    // nor does his snout
    const low = fl - J.head[1], tip = 160 * Math.sin(J.hd * D2R); if (J.q.form !== 'ball' && tip > low) { const a = Math.asin(clamp(low / 160, -1, 1)) / D2R; J.hd = Math.cos(J.hd * D2R) >= 0 ? a : 180 - a; }
    J.hipN = B(4, 18); J.hipF = B(0, 34); const foot = (x, y, a) => { const toe = turn([x + 46, y]), an = polar(toe, a + r + 208, 56); return [an, a + r]; }; [J.ftN, J.laN] = foot(q.lx, q.ly, q.la); [J.ftF, J.laF] = foot(q.rx, q.ry, q.ra);
    J.knN = footIK(J.hipN, J.ftN, KL.thigh, KL.shank, q.lb)[0]; J.knF = footIK(J.hipF, J.ftF, KL.thigh, KL.shank, q.rb)[0]; J.c = J.s2; J.w = J.s1; J.hip = P; return J;
  }
  points(J, k = 1) {
    if (J.q.form === 'ball') { const c = J.P, o = { ball: c, body: c, chest: c, tip: polar(c, J.q.ro + 200, 170), top: polar(c, -100, 150), heel: polar(c, 90, 150), back: polar(c, 180, 120) }; o.fist = o.fistF = o.both = o.head = o.tail = o.tailMid = c; return o; }
    const T = this.tail.pts, at = i => [T[i * 2], T[i * 2 + 1]]; this.tail.build(J.root[0], J.root[1], k, 1, this.floor);
    return { tail: at(14), tailMid: at(9), tailLow: at(5), fist: polar(J.hN, J.nAng, 52), fistF: polar(J.hF, J.fAng, 52), both: mix(polar(J.hN, J.nAng, 48), polar(J.hF, J.fAng, 48), .5), head: J.head, mouth: polar(J.head, J.hd, 130), chest: J.s3, body: J.s2, ball: J.s1, shoulder: J.C(20, -40), top: J.s2, heel: J.P, back: J.C(-60, -80), tip: at(14) };
  }
  low(J) { if (J.q.form === 'ball') return [[J.P, 170]]; return [[J.head, 50], [J.s3, 80], [J.s2, 84], [J.s1, 84], [J.P, 74], [J.ftN, 28], [J.ftF, 28], [J.hN, 30], [J.hF, 30]]; }
  hurt(J) { if (J.q.form === 'ball') return [[J.P, 190]]; return [[J.head, 84], [J.s3, 92], [J.s2, 100], [J.s1, 98], [J.P, 84], [J.knN, 56], [J.ftN, 44], [J.ftF, 44], [[this.tail.pts[8], this.tail.pts[9]], 66]]; }
  step(q, J, h, ctx) {
    this.time = ctx.time; const v = this.v; let ax = 0, ay = 0;
    if (this.p) { let dx = (ctx.X - this.p[0]) * ctx.face, dy = ctx.Y - this.p[1]; if (Math.hypot(dx, dy) > 260) dx = dy = 0; const nx = clamp(dx / h, -4200, 4200), ny = clamp(dy / h, -4200, 4200), e = 1 - Math.exp(-h * 26), ox = v[0], oy = v[1]; v[0] += (nx - v[0]) * e; v[1] += (ny - v[1]) * e; ax = (v[0] - ox) / h; ay = (v[1] - oy) / h; } this.p = [ctx.X, ctx.Y];
    this.floor = ctx.Y > 20 ? 1e9 : -ctx.Y / Math.max(.3, q.sy) - 26;
    const base = J.r, f = t => base + q.tA + q.tB * t + q.tC * t * t + Math.sin(ctx.time * 2.1 - t * 3) * 3 * t + clamp(v[1] * .012, -26, 26) * t * (q.tS > 1.5 ? .2 : 1);
    const L = p => { const o = this.head = p; return o; }; L(J.head);
    // loose cloth: it hangs, and the air pushes it back
    const drag = (extra = 0, g = 1100) => Math.atan2(g - v[1] * .9, -v[0] * .75 - extra) / D2R, hang = (c, a, hz0, hz1, damp) => { const w = Math.sin(ctx.time * 3.1) * 5; c.step(h, (t, i) => { const g = a + w * t; return c.a[i] + near360(g - c.a[i]); }, hz0, hz1, damp); };
    if (!this.set) { this.tail.snap(f); this.scarf.forEach(c => c.snap(() => 120)); this.apron.snap(() => 90); this.set = true; }
    this.tail.whip(h, f, 4.6 * q.tS, 6.4 * q.tS, q.tS > 1.5 ? .72 : .5, q.tS > 1.5 ? .35 : .22); this.tail.relax(30);
    const lag = clamp((J.hd - (this.oh ?? J.hd)) / h * .02, -40, 40); this.oh = J.hd; hang(this.scarf[0], drag(1500, 260) - lag, 3.4, 2.2, .34); hang(this.scarf[1], drag(1100, 420) - lag, 2.9, 1.9, .3); hang(this.apron, clamp(drag(-60, 1500), 20, 165), 3.2, 2.6, .4); this.scarf.forEach(c => c.relax(44)); this.apron.relax(36);
    this.rows.forEach((s, i) => { s.o = s.a; const g = q.fl + Math.max(-.25, clamp(-ay * .000012, -.2, .5)), w = TAU * (7.5 + (i % 5) * .5); s.v += (w * w * (g - s.a) - 2 * .32 * w * s.v) * h; s.a += s.v * h; });
  }
  lit(q, u) { const i = u < .5 ? 0 : u < .74 ? 1 : 2, f = i === 0 ? u / .5 : i === 1 ? (u - .5) / .24 : (u - .74) / .26; return clamp((q.lt - i) * 2 - f); }
  scale(R, m, x, y, a, s, sy, lit) {
    const g = m.g || 0; R.sprite(g ? 'k.gl' + m.n : 'k.sc' + m.n + m.k, x, y, a, s, sy);
    if (lit > .02 && !g) { R.alpha = lit * (.86 + .14 * Math.sin(this.time * 9 - x * .02)); R.sprite('k.gl' + m.n, x, y, a, s, sy); R.alpha = 1; }
  }
  ball(R, q, J, k) {
    const c = J.P, ro = q.ro, fl = lerp(this.rows[12].o, this.rows[12].a, k) + q.op; R.sprite('k.disk', c[0], c[1], ro);
    for (const m of this.ring) { const a = m.a + ro, d = m.d * (1 + fl * .16), p = polar(c, a, d); this.scale(R, m, p[0], p[1], a - 82 + clamp(fl, -.2, 1.4) * 46 + m.j * .6, m.s, m.s * (1 - .12 * clamp(fl)), this.lit(q, .5 + .5 * (1 - m.d / 125))); }
    for (const m of this.wrap) { const a = m.a + ro, d = m.d * (1 + fl * .22), p = polar(c, a, d); this.scale(R, m, p[0], p[1], a + 98 - clamp(fl, -.2, 1.4) * 40 + m.j * .5, m.s, m.s * .92, this.lit(q, .5 * (1 - m.t) )); }
    R.alpha = .5; R.sprite('k.shade', c[0], c[1], 0, 1.06); R.alpha = 1;
  }
  draw(R, q, J, k) {
    if (q.form === 'ball') return this.ball(R, q, J, k);
    const b = this.b, c = this.c, far = v => { R.far = v; };
    const arm = (s, e, h) => { let n = bendLimb(b, s, e, e, .3); R.ribbon('k.upperArm', [s[0], s[1], (s[0] + e[0]) / 2, (s[1] + e[1]) / 2, e[0], e[1]], 3, 0, 118); R.ribbon('k.forearm', [e[0], e[1], (e[0] + h[0]) / 2, (e[1] + h[1]) / 2, h[0], h[1]], 3, 0, 130); };
    const leg = (h, n, f, a) => { R.ribbon('k.shank', [n[0], n[1], (n[0] + f[0]) / 2, (n[1] + f[1]) / 2, f[0], f[1]], 3, 0, 88); R.ribbon('k.thigh', [h[0], h[1], (h[0] + n[0]) / 2, (h[1] + n[1]) / 2, n[0], n[1]], 3, 0, 100, 1); R.sprite('k.foot', f[0], f[1], a); };
    // ---- far side
    far(.55); const hand = (n, p, a) => R.sprite('k.' + n, p[0], p[1], a); if (q.ff) { } arm(J.sF, J.eF, J.hF); hand(q.fh, J.hF, J.fAng); leg(J.hipF, J.knF, J.ftF, J.laF); far(0);
    // ---- tail
    const T = this.tail.build(J.root[0], J.root[1], k, 1, this.floor); R.ribbon('k.tail', T, 15, 0, 446);
    const on = (pts, n, t) => { const x = clamp(t) * (n - 1), i = Math.min(n - 2, Math.floor(x)), u = x - i, i0 = Math.max(0, i - 1), i1 = Math.min(n - 1, i + 2); return [lerp(pts[i * 2], pts[i * 2 + 2], u), lerp(pts[i * 2 + 1], pts[i * 2 + 3], u), Math.atan2(pts[i1 * 2 + 1] - pts[i0 * 2 + 1], pts[i1 * 2] - pts[i0 * 2]) / D2R]; };
    const lift = i => { const s = this.rows[i]; return lerp(s.o, s.a, k); };
    for (const m of this.ts) { const p = on(T, 15, m.t), w = lerp(60, 9, m.t ** .9), e = Math.abs(m.v), f = lift(m.i), o = polar(p, p[2] + 90, m.v * w * (.82 + f * .1)); this.scale(R, m, o[0], o[1], p[2] + m.v * (15 + f * 44) + m.j, m.s * (1 + f * .06), m.s * lerp(1, .7, e * e), this.lit(q, m.i / 23)); }
    // ---- trunk, the neck included
    const n = through(c, [J.P, J.s1, J.s2, J.s3, J.n1], 5), br = q.br; R.ribbon('k.torso', c, n, 0, 322, t => 1 + (br - 1) * Math.sin(Math.PI * clamp(t * 1.2)));
    const W = prof([[0, 80], [.3, 90], [.62, 92], [.84, 62], [1, 44]]);
    // the head sits under the last rows of scales
    const hf = frame(J.head, J.hd), kn = hf(-58, -14); 
    if (q.jw > .02) R.sprite('k.jaw', ...hf(30, 22), J.hd + q.jw * 24); else R.sprite('k.jaw', ...hf(30, 20), J.hd + 2);
    R.sprite('k.' + q.face, J.head[0], J.head[1], J.hd);    for (const m of this.bs) { const p = on(c, n, m.t), f = lift(m.i), e = Math.max(0, -m.v), o = polar(p, p[2] + 90, m.v * W(m.t) * (.84 + f * .1) * br); this.scale(R, m, o[0], o[1], p[2] + 180 - m.v * (20 + f * 46) + m.j, m.s * (1 + f * .06), m.s * lerp(1, .66, e * e), this.lit(q, m.i / 23)); }
    far(.2); this.scarf[1].build(kn[0], kn[1] + 4, k); R.ribbon('k.scarf', this.scarf[1].pts, 7, 0, 142, .8); far(0); this.scarf[0].build(kn[0], kn[1], k); R.ribbon('k.scarf', this.scarf[0].pts, 7, 0, 142, .95); R.sprite('k.knot', kn[0], kn[1], J.hd - 20);
    // ---- near side
    const ap = J.B(20, 58); this.apron.build(ap[0], ap[1], k, 1, this.floor); R.ribbon('k.apron', this.apron.pts, 6, 0, 140, .82);
    leg(J.hipN, J.knN, J.ftN, J.laN); arm(J.sN, J.eN, J.hN); hand(q.nh, J.hN, J.nAng);
    const ua = angOf(J.sN, J.eN), f = lift(21); for (const [i, u, v, s] of [[0, 34, -14, .78], [1, 36, 20, .8], [2, 0, 4, 1.02]]) { const o = add(polar(J.sN, ua, u - 14), polar([0, 0], ua + 90, v)); this.scale(R, { n: i, k: i === 2 ? 'b' : 'a', g: i === 2 }, o[0], o[1], ua + v * .5 + (v < 0 ? -1 : 1) * f * 24, s, s, this.lit(q, .97)); }
  }
}
