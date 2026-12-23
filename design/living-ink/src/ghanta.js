'use strict';
// Ghanta's rig: heavy joints, a bell on a real rope, and a raincape of 124 straws that each swing on their own.

class GhantaRig {
  constructor() {
    this.straw = []; const r = rng(31); let id = 0;
    for (const [n, u, L, w, lo, hi, v0, v1, top, tone] of [[36, 296, 340, 1.05, 8, -40, -204, 118, 0, 0], [30, 330, 250, 1, 14, -46, -204, 118, 0, 1], [32, 338, 190, .95, 20, -40, -202, 122, 1, 2], [26, 366, 115, .85, 26, -54, -196, 110, 1, 3]])
      for (let i = 0; i < n; i++) { const t = (i + r() * .9) / n; this.straw.push({ u: u + 26 * Math.sin(t * Math.PI) - 70 * Math.max(0, 1 - t * 6) ** 2, v: lerp(v0, v1, t), rest: lerp(lo, hi, t) + (r() - .5) * 12, swing: 1 - t * .4, len: L * (.78 + r() * .4) * (1 - .25 * t), w: w * (.85 + r() * .3), top, name: 'g.straw' + tone + (id++ % 2), hz: 3.2 + r() * 1.6, ph: r() * 6, a: 0, va: 0, b: 0, vb: 0, oa: 0, ob: 0 }); }
    this.tail = new Chain(9, 330); this.beard = [0, 1, 2, 3, 4, 5].map(() => new Chain(3, 110)); this.charms = [new Chain(4, 152), new Chain(4, 152)]; this.knot = [new Chain(4, 120), new Chain(4, 90)]; this.bell = { a: 90, v: 0, o: 90 }; this.hem = [0, 0, 0]; this.v = [0, 0]; this.p = null; this.seg = -1; this.ring = 0; this.b = new Float64Array(400);
  }
  joints(q, J = {}) {
    const P = [q.px, q.py], r = q.rot, R = p => r ? polar(P, angOf(P, p) + r, len(P, p)) : p, B = frame(P, q.body + r); J.P = P; J.B = B; J.r = r; J.ba = q.body + r;
    J.sN = B(262, 26); J.sF = B(276, 128); [J.eN, J.hN] = limbIK(J.sN, q.nA + r, q.nR, 215, 215, q.nB); const fa = angOf(mix(J.eN, J.hN, .5), J.hN); J.nAng = fa + q.nH; J.fist = polar(polar(J.hN, fa, 14), J.nAng, 52);
    let fA = q.fA + r, fR = q.fR; if (q.fg > 0) { const g = polar(J.hN, fa + 180, 8), a = angOf(J.sF, g); fA += near360(a - fA) * q.fg; fR = lerp(fR, len(J.sF, g) / 430, q.fg); } [J.eF, J.hF] = limbIK(J.sF, fA, fR, 215, 215, q.fB); J.fAng = angOf(mix(J.eF, J.hF, .5), J.hF) + q.fH;
    J.hpN = B(0, -46); J.hpF = B(6, 82); [J.kN, J.fN] = footIK(J.hpN, R([q.lx, q.ly]), 185, 175, q.lb); [J.kF, J.fF] = footIK(J.hpF, R([q.rx, q.ry]), 185, 175, q.rb); J.la = q.la + r; J.ra = q.ra + r;
    const nk = B(340, 40); J.head = R([0, 0]) && add(nk, r ? polar([0, 0], angOf([0, 0], [q.nx, q.ny]) + r, Math.hypot(q.nx, q.ny)) : [q.nx, q.ny]); J.hd = q.headAng + r; J.tail = B(-40, -130); J.bA = q.bA + r; J.q = q; return J;
  }
  bellAt(J, k) { const q = J.q, b = this.bell, a = lerp(lerp(b.o, b.a, k), J.bA, q.bp), h = polar(J.fist, a, q.rl), at = mix(h, [q.bx, q.by], q.bp), low = Math.max(at[1] + Math.sin(a * D2R) * 288, at[1] + Math.sin(a * D2R) * 270 + Math.abs(Math.cos(a * D2R)) * 142); if (low > this.floor + 14) at[1] -= low - this.floor - 14; return [at, a]; }
  points(J, k) { const [at, a] = this.bellAt(J, k), h = frame(J.head, J.hd); return { bell: polar(at, a, 150), bellLip: polar(at, a, 262), near: J.fist, far: J.hF, horn: h(30, -400), hornN: h(-352, -262), body: J.B(150, 0), head: J.head, tail: J.fist, brow: h(110, 10), foot: J.fN, farFoot: J.fF, knee: J.kN, farKnee: J.kF }; }
  low(J) { const h = frame(J.head, J.hd); return [[J.B(120, -90), 90], [h(-20, 0), 110], [h(30, -400), 14], [h(-352, -262), 14], [J.fN, 40], [J.fF, 40], [J.fist, 60], [J.hF, 60], [J.kN, 60]]; }
  hurt(J) { const h = frame(J.head, J.hd); return [[J.B(60, 10), 170], [J.B(250, 0), 180], [h(40, 0), 120], [J.kN, 90], [J.fN, 60], [J.kF, 90], [J.fF, 60], [J.eN, 80]]; }
  step(q, J, h, c) {
    const wx = c.face * c.X + J.head[0], wy = c.Y + J.head[1], first = !this.p; if (first) this.p = [wx, wy]; const vx = (wx - this.p[0]) / h, vy = (wy - this.p[1]) / h, s = 1 - Math.exp(-h * 30); this.p = [wx, wy]; if (Math.abs(vx) + Math.abs(vy) < 90000) { this.v[0] += (vx - this.v[0]) * s; this.v[1] += (vy - this.v[1]) * s; }
    const V = this.v, T = c.time, sp = Math.min(1, Math.hypot(V[0], V[1]) / 2400), blow = (rest, w, k, g, now) => { const x = Math.cos(rest * D2R) * w - V[0] * k, y = Math.sin(rest * D2R) * w + g - V[1] * k; return now + near360(Math.atan2(y, x) / D2R - now); };
    this.floor = Math.abs(c.X) < GROUND && c.Y < 5 ? -c.Y - 14 : 1e9; this.ring *= Math.exp(-h * 2.4);
    for (const s of this.straw) {
      const rest = J.ba + 180 + s.rest + q.cape * s.swing + Math.sin(T * (2.1 + sp * 12) + s.ph) * (1.6 + sp * 7); if (first) s.a = s.b = s.oa = s.ob = rest; const g = blow(rest, 1, .00034, .16, s.a), w = TAU * s.hz; s.oa = s.a; s.ob = s.b;
      s.va += (w * w * (g - s.a) - .84 * w * s.va) * h; s.a += s.va * h; const w2 = w * .74; s.vb += (w2 * w2 * (s.a + near360(blow(s.a + 5, 1, .0004, .34, s.b) - s.a) - s.b) - .72 * w2 * s.vb) * h; s.b += s.vb * h; const d = s.b - s.a; if (Math.abs(d) > 70) s.b = s.a + Math.sign(d) * 70;
    }
    const cloth = (ch, rest, w, k, g, z0, z1, dmp, fl, ph) => { if (first) ch.snap(() => rest); ch.step(h, (t, i) => blow(rest, w * (1 - t * .5), k, g * (.4 + t), ch.a[i]) + Math.sin(T * (3.5 + sp * 12) - i * .9 + ph) * fl * (.3 + sp), z0, z1, dmp); ch.relax(40); };
    if (first) this.tail.snap(() => q.tail); this.tail.step(h, t => blow(q.tail + J.r + (t < .3 ? 40 * (1 - t / .3) : -14 * t) + Math.sin(T * 1.9 - t * 3) * 8 * t, 1, .0004, .1, this.tail.a[Math.round(t * 8)]), 3.4, 2.1, .42); this.tail.relax(40);
    this.beard.forEach((b, i) => cloth(b, J.hd + 84 + i * 4, .5, .0005, .8, 5, 3.4, .32, 6, i)); this.charms.forEach((b, i) => cloth(b, 92 + i * 6, .2, .0006, 1, 3.6, 2.5, .26, 12, i * 2)); this.knot.forEach((b, i) => cloth(b, 90 + i * 10, .3, .0005, 1, 3.6, 2.8, .3, 5, i));
    const b = this.bell; if (first) b.a = b.o = J.bA; if (c.seg !== this.seg) { const o = Math.round((J.bA - b.a) / 360) * 360; b.a += o; b.o += o; this.seg = c.seg; } b.o = b.a; const w = TAU * (q.rl > 200 ? 16 : 11); b.v += (w * w * (J.bA - b.a) - 1.15 * w * b.v) * h; b.a += b.v * h; if (q.bp > .95) { b.a = J.bA; b.v = 0; }
    const H = this.hem, w3 = TAU * 2.7; H[2] = H[0]; H[1] += (w3 * w3 * (clamp(-V[0] * .05, -110, 110) - H[0]) - .5 * w3 * H[1]) * h; H[0] += H[1] * h;
  }
  rope(R, pts, w = 1) { const b = this.b, n = through(b, pts, 6); let L = 0; for (let i = 1; i < n; i++) L += Math.hypot(b[i * 2] - b[i * 2 - 2], b[i * 2 + 1] - b[i * 2 - 1]); const p = R.parts['g.rope'], x0 = p.x0, x1 = p.x1, l = Math.min(890, L / w); p.x0 = 4; p.x1 = 4 + l; R.ribbon('g.rope', b, n, 4, 4 + l, w); p.x0 = x0; p.x1 = x1; }
  draw(R, q, J, k) {
    if (q.vis < .02) return; const b = this.b, B = J.B, far = v => { R.far = v; }, [bAt, bA] = this.bellAt(J, k), hf = frame(J.head, J.hd);
    const bone = (name, a, c, l) => R.sprite(name, a[0], a[1], angOf(a, c), len(a, c) / l, 1), hand = (e, w, a, name) => { const p = polar(w, angOf(e, w), 14); R.sprite('g.' + name, p[0], p[1], a); };
    const arm = (s, e, w) => { bone('g.upperArm', s, e, 215); bone('g.forearm', e, w, 215); };
    const leg = (h, kn, f, a) => { bone('g.thigh', h, kn, 185); bone('g.shin', kn, f, 175); R.sprite('g.hoof', f[0], f[1], a); };
    // the near hand closes over the rope, so it is painted after it
    const nearHand = () => hand(J.eN, J.hN, J.nAng, q.nh);
    const bell = () => { const wob = this.ring > .01 ? Math.sin(performance.now ? this.wob = (this.wob || 0) + .9 : 0) * .035 * this.ring : 0; const d = len(J.fist, bAt), sag = Math.max(0, 150 - d) * .35 + Math.min(60, Math.max(0, q.rl - d) * .5), top = polar(bAt, bA + 180, 14); if (!q.bo || q.bp < .5) this.rope(R, [J.fist, add(mix(J.fist, top, .5), [0, sag]), top], .95); if (!q.bo) nearHand(); R.sprite('g.bell', bAt[0], bAt[1], bA, 1 + wob * .4, 1 - wob); };
    const straw = top => { for (const s of this.straw) { if (s.top !== top) continue; const o = B(s.u, s.v), a = lerp(s.oa, s.a, k), c = lerp(s.ob, s.b, k), m = polar(o, a, s.len * .45), e = polar(m, (a + c) / 2 + (c - a) * .7, s.len * .55); let i = 0; for (let t = 0; t <= 4; t++) { const u = t / 4, v = 1 - u; b[i++] = v * v * o[0] + 2 * v * u * m[0] + u * u * e[0]; b[i++] = v * v * o[1] + 2 * v * u * m[1] + u * u * e[1]; } R.ribbon(s.name, b, 5, 0, 300, s.w); } };
    { const p = this.tail.build(J.tail[0], J.tail[1], k, 1, this.floor); R.ribbon('g.tail', p, 10, 0, 326); }
    if (q.bo) bell();
    far(.8); arm(J.sF, J.eF, J.hF); hand(J.eF, J.hF, J.fAng, q.fh); leg(J.hpF, J.kF, J.fF, J.ra); far(0);
    { const n = through(b, [B(-60, 0), B(120, -6), B(400, 0)], 5); R.ribbon('g.torso', b, n, -60, 400); }
    leg(J.hpN, J.kN, J.fN, J.la);
    // skirt: belt to hem, the hem swings late
    { const up = p => J.r ? polar(J.P, angOf(J.P, p) - J.r, len(J.P, p)) : p, over = p => J.r ? polar(J.P, angOf(J.P, p) + J.r, len(J.P, p)) : p, a = up(J.kN), c = up(J.kF), sw = lerp(this.hem[2], this.hem[0], k), bk = a[0] < c[0] ? a : c, fr = a[0] < c[0] ? c : a, hB = [bk[0] - 104 + sw, bk[1] + 38], hF = [fr[0] + 74 + sw * .7, fr[1] + 30], t0 = up(B(54, -186)), t1 = up(B(68, 216)), low = Math.max(hB[1], hF[1]) + 10;
      R.patch('g.skirt', 8, 5, [-14, 414, -10, 262], (u, v) => { const x = clamp((u * 428 - 14) / 400, -.03, 1.03), y = (v * 272 - 10) / 250, m = 4 * x * (1 - x), T0 = mix(t0, t1, x), H0 = mix(hB, hF, x); H0[1] = lerp(H0[1], low, m * .7); T0[0] -= Math.cos((J.ba - J.r) * D2R) * m * 14; const bow = Math.sin(clamp(y) * Math.PI), out = (x - .5) * 34 * bow; return over([lerp(T0[0], H0[0], y) + out - sw * .22 * bow, lerp(T0[1], H0[1], y)]); });
      R.ribbon('g.sash', b, through(b, [B(74, -184), B(46, -60), B(50, 80), B(76, 206)], 6), 0, 430); const kn = B(54, 110); this.knot.forEach((c, i) => { R.ribbon('g.cord', c.build(kn[0] + i * 9, kn[1], k), 5, 0, i ? 128 : 150); }); R.sprite('g.bead', kn[0], kn[1], 0, 1.15); }
    straw(0); arm(J.sN, J.eN, J.hN); if (q.bo) nearHand(); straw(1);
    R.ribbon('g.collar', b, through(b, [B(330, -192), B(374, -150), B(388, -68), B(376, 16), B(344, 104), B(300, 160)], 5), 0, 400);
    for (let i = 0; i < 7; i++) { const t = i / 6, p = mix(B(366, 62), B(262, 196), t), g = Math.sin(t * Math.PI) * 46; R.sprite('g.bead', p[0] + Math.cos(J.ba * D2R) * 8 + g * .5, p[1] + g, 0, .85 + .25 * Math.sin(t * Math.PI)); }
    this.beard.forEach((c, i) => { const p = hf(44 + i * 19, 40 - i * 1.5); R.ribbon('g.strand', c.build(p[0], p[1], k), 4, 0, 110, 1.1); });
    R.sprite('g.' + q.face, J.head[0], J.head[1], J.hd);
    const L = frame(hf(-32.4, -58.3), J.hd - 24, 1.08); this.charms.forEach((c, i) => { const p = L(-154 - i * 26, -42 - i * 32); R.ribbon(i ? 'g.tally' : 'g.charm', c.build(p[0], p[1], k), 5, 0, 155, .95); });
    if (!q.bo) bell();
  }
}

const GHANTA_DEF = { name: 'Ghanta', id: 'g', base: GHANTA_BASE, clips: GHANTA_CLIPS, create: () => new GhantaRig(), delay: { nx: 1.2, ny: 1.2, headAng: 1.8, cape: 1, nH: .6, fH: .6 }, pigment: 1, gravity: .1, fall: 1.85, tint: 'malachite', body: 90 };
