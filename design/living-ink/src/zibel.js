'use strict';
// Zibel's rig: joints, spring chains and paint order.

class ZibelRig {
  constructor() {
    this.tail = new Chain(16, 752); this.scarf = [new Chain(10, 392), new Chain(9, 330)]; this.locks = [new Chain(5, 186), new Chain(5, 160), new Chain(5, 130)]; this.flaps = [new Chain(4, 150), new Chain(4, 150)]; this.gourd = new Chain(2, 60); this.ears = new Chain(2, 10);
    this.v = [0, 0]; this.p = null; this.seg = -1; this.sway = 0; this.b = new Float64Array(200);
  }
  joints(q, J = {}) {
    const hip = [q.hx, q.hy], R = p => q.rot ? polar(hip, angOf(hip, p) + q.rot, len(hip, p)) : p, r = q.rot, a1 = q.a1 + r, a2 = q.a2 + r, a3 = q.a3 + r;
    J.hip = hip; J.w = polar(hip, a1, 108 * q.st); J.c = polar(J.w, a2, 132 * q.st); J.n = polar(J.c, a3, 95 * q.st); J.a1 = a1; J.a2 = a2; J.a3 = a3; J.hd = q.hd + r; J.head = frame(J.n, J.hd)(54, -40);
    const C = frame(J.c, a2), B = frame(hip, a1); const sN = C(-22, -10), sF = C(-8, 24), tN = polar(sN, q.nA + r, q.nR * 250), tF = polar(sF, q.fA + r, q.fR * 250);
    // A shoulder goes with the hand that reaches, and pulls the other one back. The hands stay where the clip puts them.
    const gN = 30 * clamp((q.nR - .55) / .6), gF = 30 * clamp((q.fR - .55) / .6); J.shN = polar(polar(sN, q.nA + r, gN), q.fA + r, -.4 * gF); J.shF = polar(polar(sF, q.fA + r, gF), q.nA + r, -.4 * gN);
    [J.elN, J.haN] = footIK(J.shN, tN, 124, 126, q.nB); [J.elF, J.haF] = footIK(J.shF, tF, 124, 126, q.fB);
    J.hipN = B(4, -10); J.hipF = B(8, 18); [J.knN, J.ftN] = footIK(J.hipN, R([q.lx, q.ly]), 172, 170, q.lb); [J.knF, J.ftF] = footIK(J.hipF, R([q.rx, q.ry]), 172, 170, q.rb); J.la = q.la + r; J.ra = q.ra + r;
    J.tail = B(-4, -44); J.scarf = frame(J.n, a3)(-34, -34); J.flap = B(118, -34); J.gourd = B(70, 34); J.rot = r; return J;
  }
  points(J, k) { const p = this.tail.build(J.tail[0], J.tail[1], k, this.tailLen || 1, this.floor); return { tail: [p[32], p[33]], tailMid: [p[20], p[21]], near: J.haN, far: J.haF, body: J.w, head: J.head, foot: J.ftN, farFoot: J.ftF, knee: J.knN, farKnee: J.knF }; }
  low(J) { return [[J.head, 74], [J.c, 50], [J.hip, 50], [J.haN, 34], [J.haF, 34], [J.elN, 30], [J.elF, 30], [J.ftN, 26], [J.ftF, 26], [J.knN, 40]]; }
  drive(q, r) { const s = [q.tA + r, q.tB + r, q.tC + r, q.tD + r]; return t => { const x = t * 3, i = Math.min(2, Math.floor(x)), u = x - i; return lerp(s[i], s[i + 1], u * u * (3 - 2 * u) * .5 + u * .5); }; }
  step(q, J, h, c) {
    const wx = c.face * c.X + J.tail[0], wy = c.Y + J.tail[1], first = !this.p; if (first) this.p = [wx, wy];
    const vx = (wx - this.p[0]) / h, vy = (wy - this.p[1]) / h, s = 1 - Math.exp(-h * 38); this.p = [wx, wy]; if (Math.abs(vx) + Math.abs(vy) < 90000) { this.v[0] += (vx - this.v[0]) * s; this.v[1] += (vy - this.v[1]) * s; }
    const V = this.v, sp = Math.min(1, Math.hypot(V[0], V[1]) / 2600), d = this.drive(q, J.rot), T = c.time; this.tailLen = q.tl; this.floor = Math.abs(c.X) < GROUND && c.Y < 5 ? -c.Y - 22 : 1e9;
    if (first) this.tail.snap(d); if (c.seg !== this.seg) { const o = Math.round((d(.5) - this.tail.a[8]) / 360) * 360; for (let i = 0; i < this.tail.n; i++) { this.tail.a[i] += o; this.tail.o[i] += o; } this.seg = c.seg; }
    const loose = 1 - q.tk, wind = .00042 * loose * loose;
    // A wave that runs to the tip: at rest the tail is never still, and never straight.
    this.sway += h * (2.6 + sp * 11);
    this.tail.whip(h, t => { const g = d(t) + Math.sin(this.sway - t * 5.2) * 28 * loose * t; const x = Math.cos(g * D2R) - V[0] * wind * t, y = Math.sin(g * D2R) - V[1] * wind * t; return g + near360(Math.atan2(y, x) / D2R - g); }, lerp(4.2, 18, q.tk), lerp(3.2, 16, q.tk), lerp(.7, .74, q.tk), lerp(.82, .4, q.tk)); this.tail.relax(34);
    // cloth and hair: gravity against the wind of her own motion, with a travelling flutter
    const cloth = (ch, rest, grav, k, hz0, hz1, dmp, flut, ph) => { const f = (t, i) => { const x = Math.cos(rest * D2R) * (1 - t * .6) - V[0] * k, y = Math.sin(rest * D2R) * (1 - t * .6) + grav * (.3 + t) - V[1] * k, a = Math.atan2(y, x) / D2R; return ch.a[i] + near360(a + Math.sin(T * (5 + sp * 17) - i * .95 + ph) * flut * (.35 + sp) * (.3 + t) - ch.a[i]); }; if (first) ch.snap(() => rest); ch.step(h, f, hz0, hz1, dmp); ch.relax(34); };
    cloth(this.scarf[0], 172 + J.rot, .75, .0011, 5, 2.6, .5, 15, 0); cloth(this.scarf[1], 156 + J.rot, .85, .0010, 4.4, 2.3, .5, 17, 1.7);
    for (let i = 0; i < 3; i++) cloth(this.locks[i], J.hd + 196 + i * 17, .3, .0007, 7, 4, .42, 8, i);
    const half = (J.rot - Math.round(J.rot / 360) * 360) * .5;
    cloth(this.flaps[0], 112 + half, .9, .0006, 5.5, 3.6, .4, 7, 0); cloth(this.flaps[1], 128 + half, .9, .0006, 5.1, 3.3, .4, 7, 1); cloth(this.gourd, 90, 1, .0005, 3.4, 3, .22, 3, 0);
    cloth(this.ears, J.hd - 112, 0, .00022, 9, 8, .3, 0, 0);
  }
  draw(R, q, J, k) {
    if (q.vis < .02) return; const b = this.b, far = v => { R.far = v; }, T = this.tail.build(J.tail[0], J.tail[1], k, q.tl, this.floor), hf = frame(J.head, J.hd);
    const tail = () => R.ribbon('z.tail', T, 17, 6, 752, q.tw), leg = (h, kn, ft, a) => { const n = bendLimb(b, h, kn, ft, .62); R.ribbon('z.leg', b, n, 0, 342); R.sprite('z.foot', ft[0], ft[1], a); };
    const arm = (s, e, w, H, hand) => { const n = bendLimb(b, s, e, w, .46); R.ribbon('z.arm', b, n, 0, 250); const a = angOf(mix(e, w, .6), w) + H; R.sprite(hand === 'fist' ? 'z.fist' : 'z.claw', w[0], w[1], a, 1.08); };
    if (!(q.tf > .5)) tail();
    far(.85); arm(J.shF, J.elF, J.haF, q.fH, q.fh); leg(J.hipF, J.knF, J.ftF, J.ra); far(0);
    for (let i = 1; i >= 0; i--) { const c = this.scarf[i], p = c.build(J.scarf[0] + i * 5, J.scarf[1] + i * 7, k, 1, this.floor); R.ribbon('z.scarf', p, c.n + 1, 0, 392, t => 1 - .25 * Math.sin(t * 3)); }
    far(.6); R.ribbon('z.flap', this.flaps[1].build(J.flap[0] + 14, J.flap[1], k), 5, 0, 148); far(0);
    // A folded back swells, a stretched one does not.
    const fold = 1 + .5 * clamp(1 - len(J.hip, J.n) / (335 * q.st), 0, .32); R.ribbon('z.torso', b, through(b, [J.hip, J.w, J.c, J.n], 6), 0, 335, () => fold);
    leg(J.hipN, J.knN, J.ftN, J.la); R.ribbon('z.flap', this.flaps[0].build(J.flap[0] - 6, J.flap[1] + 4, k), 5, 0, 148);
    R.sprite('z.gourd', J.gourd[0], J.gourd[1], lerp(this.gourd.o[1], this.gourd.a[1], k) - 90, .8);
    if (q.tf > .5) tail();
    const e = near360(lerp(this.ears.o[1], this.ears.a[1], k) - (J.hd - 112)), eF = hf(-6, -74), eN = hf(-44, -62); far(.5); R.sprite('z.ear', eF[0], eF[1], J.hd - 98 + e, .84, .84); far(0);
    const lk = hf(-66, -44); for (let i = 2; i >= 0; i--) R.ribbon('z.lock', this.locks[i].build(lk[0], lk[1], k), 6, 0, 186);
    const sw = frame(J.n, J.a3)(-26, 0); R.sprite('z.scarfWrap', sw[0], sw[1], J.a3, 1.02);
    R.sprite('z.' + q.face, J.head[0], J.head[1], J.hd, 1.18); R.sprite('z.ear', eN[0], eN[1], J.hd - 126 + e * 1.3, .98, .98);
    arm(J.shN, J.elN, J.haN, q.nH, q.nh);
  }
}

const ZIBEL_DEF = { name: 'Zibel', id: 'z', base: ZIBEL_BASE, clips: ZIBEL_CLIPS, create: () => new ZibelRig(), delay: { a2: .5, a3: 1, hd: 1.4, nH: .7, fH: .7, fA: .4 }, pigment: 0, gravity: .1, fall: 1.7, tint: 'cinnabar', body: 46 };
