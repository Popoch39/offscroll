'use strict';
// Istra's rig: joints, the crest of quills, cloth springs and paint order.
//   Crest: qu raises it (0 laid along the back, 1 standing), qs spreads it, ql stretches it, qk drives it (0 loose, 1 snapped into place),
//   qa turns it. nd / nq: the quill held in the near hand and its direction.

const ISTRA_ROWS = [
  // [part, first and last place along the back, count, length, angle offset, far tint]
  ['i.long1', .02, .86, 9, .93, 7, .75], ['i.long0', 0, .84, 10, 1, 0, 0], ['i.mid0', .05, .92, 9, 1, 3, 0], ['i.mid1', .02, .97, 9, .9, -3, 0], ['i.short', .04, 1, 9, 1, 2, 0],
];
const ISTRA_SLOTS = [.13, .29, .45, .61, .77]; // where the five threaded quills sit in the crest

class IstraRig {
  constructor() {
    this.q = Array.from({ length: 7 }, () => ({ a: 200, v: 0, o: 200, b: 0, bo: 0 })); this.skirt = [new Chain(5, 158), new Chain(5, 158)]; this.sleeve = 0; this.hair = [0, 1, 2, 3, 4].map(i => new Chain(5, 150 - i * 6)); this.tail = new Chain(3, 70); this.roll = new Chain(2, 60); this.ear = new Chain(2, 10);
    this.v = [0, 0]; this.p = null; this.b = new Float64Array(200); this.c = new Float64Array(16); this.ammo = [1, 1, 1, 1, 1];
  }
  joints(q, J = {}) {
    const hip = [q.hx, q.hy], r = q.rot, R = p => r ? polar(hip, angOf(hip, p) + r, len(hip, p)) : p, a1 = q.a1 + r, a2 = q.a2 + r, a3 = q.a3 + r;
    J.hip = hip; J.w = polar(hip, a1, 82 * q.st); J.c = polar(J.w, a2, 104 * q.st); J.n = polar(J.c, a3, 62 * q.st); J.a1 = a1; J.a2 = a2; J.a3 = a3; J.hd = q.hd + r; J.head = frame(J.n, J.hd)(52, -30);
    const C = frame(J.c, a2), B = frame(hip, a1); J.shN = C(-26, -8); J.shF = C(-12, 26);
    [J.elN, J.haN] = limbIK(J.shN, q.nA + r, q.nR, 112, 108, q.nB); [J.elF, J.haF] = limbIK(J.shF, q.fA + r, q.fR, 112, 108, q.fB);
    J.hipN = B(0, -14); J.hipF = B(4, 20); [J.knN, J.ftN] = footIK(J.hipN, R([q.lx, q.ly - 26]), 100, 104, q.lb); [J.knF, J.ftF] = footIK(J.hipF, R([q.rx, q.ry - 26]), 100, 104, q.rb); J.la = q.la + r; J.ra = q.ra + r;
    J.tail = B(-10, -56); J.skB = B(20, -30); J.skF = B(18, 34); J.roll = B(40, -20); J.rot = r; J.nq = q.nq + r; J.tip = polar(J.haN, J.nq, 268); J.ql = q.ql;
    // the back, from the nape to the tail: roots of the quills
    J.back = [frame(J.n, a3)(-2, -30), frame(J.c, a2)(0, -56), frame(J.w, a1)(12, -60), frame(hip, a1)(-6, -54)]; J.lean = (a1 + a2) / 2 + 78; return J;
  }
  root(J, t) { const x = clamp(t) * 3, i = Math.min(2, Math.floor(x)); return mix(J.back[i], J.back[i + 1], x - i); }
  // Direction of the quill at place t of the back, and how much it is still bending.
  dir(t, k) { const x = clamp(t) * 6, i = Math.min(5, Math.floor(x)), u = x - i, A = this.q[i], B = this.q[i + 1]; return [lerp(lerp(A.o, A.a, k), lerp(B.o, B.a, k), u), lerp(lerp(A.bo, A.b, k), lerp(B.bo, B.b, k), u)]; }
  // Keeps a rigid quill from going through the floor.
  above(r, a, L) { const lim = (this.floor - r[1]) / L, s = Math.sin(a * D2R); if (s <= lim || lim >= 1) return a; const m = Math.asin(clamp(lim, -1, 1)) / D2R; return a + near360((Math.cos(a * D2R) < 0 ? 180 - m : m) - a); }
  len(t) { return .74 + .36 * Math.sin(Math.PI * clamp(t * .86 + .1)); }
  tipOf(J, t, k, L = 420) { const [a, b] = this.dir(t, k); return polar(this.root(J, t), a + b * .6, L * this.len(t) * J.ql); }
  points(J, k) { const at = t => this.tipOf(J, t, k, 370); return { crest: at(.12), fan: at(.32), back: at(.52), low: at(.8), near: J.haN, far: J.haF, tip: J.tip, mid: mix(J.haN, J.tip, .5), body: J.c, head: J.head, foot: J.ftN, farFoot: J.ftF }; }
  low(J) { return [[J.head, 74], [J.c, 60], [J.hip, 60], [J.haN, 34], [J.ftN, 26], [J.ftF, 26]]; }
  hurt(J) { return [[J.head, 70], [J.n, 56], [J.c, 72], [J.w, 74], [J.hip, 70], [J.knN, 42], [J.ftN, 36], [J.knF, 42], [J.ftF, 36]]; }
  slot(J, i, k) { const t = ISTRA_SLOTS[i], r = this.root(J, t); return { p: r, a: this.dir(t, k)[0] }; }
  step(q, J, h, c) {
    const wx = c.face * c.X, wy = c.Y, first = !this.p; if (first) this.p = [wx + J.c[0], wy + J.c[1]];
    const vx = (wx + J.c[0] - this.p[0]) / h, vy = (wy + J.c[1] - this.p[1]) / h, s = 1 - Math.exp(-h * 34); this.p = [wx + J.c[0], wy + J.c[1]]; if (Math.abs(vx) + Math.abs(vy) < 60000) { this.v[0] += (vx - this.v[0]) * s; this.v[1] += (vy - this.v[1]) * s; }
    const V = this.v, sp = Math.min(1, Math.hypot(V[0], V[1]) / 2400), T = c.time;
    // the crest: seven springs along the back, softer toward the tail, so a snap runs down it like a wave
    for (let i = 0; i < 7; i++) {
      const t = i / 6, S = this.q[i], hz = lerp(lerp(5.4, 3.7, t), lerp(17, 12, t), q.qk), dm = lerp(.34, .62, q.qk), w = TAU * hz, mid = lerp(-184, -150, q.qu), half = lerp(47, 60, q.qu) * q.qs;
      let g = mid + lerp(half, -half, t) + J.lean + q.qa + Math.sin(T * 2.1 - i * .8) * 2.2 * (1 - q.qk); const l = 1 - q.qk * .8, x = Math.cos(g * D2R) - V[0] * .00016 * l, y = Math.sin(g * D2R) - V[1] * .00016 * l; g += near360(Math.atan2(y, x) / D2R - g);
      if (first) { S.a = g; S.v = 0; } if (c.seg !== this.seg && !first) { const o = Math.round((g - S.a) / 360) * 360; S.a += o; } S.o = S.a; S.bo = S.b; S.v += (w * w * (g - S.a) - 2 * dm * w * S.v) * h; S.a += S.v * h; const lag = clamp(-S.v * .014, -26, 26); S.b += (lag - S.b) * (1 - Math.exp(-h * 40));
      if (first) { S.o = S.a; S.bo = S.b = 0; }
    }
    this.seg = c.seg; this.floor = Math.abs(c.X) < GROUND && c.Y < 5 ? -c.Y - 8 : 1e9;
    const cloth = (ch, rest, grav, k, hz0, hz1, dmp, flut, ph) => { const f = (t, i) => { const x = Math.cos(rest * D2R) * (1 - t * .5) - V[0] * k, y = Math.sin(rest * D2R) * (1 - t * .5) + grav * (.3 + t) - V[1] * k, a = Math.atan2(y, x) / D2R; return ch.a[i] + near360(a + Math.sin(T * (4 + sp * 16) - i * .95 + ph) * flut * (.3 + sp) * (.3 + t) - ch.a[i]); }; if (first) ch.snap(() => rest); ch.step(h, f, hz0, hz1, dmp); ch.relax(34); };
    const half = near360(J.rot) * .55, open = clamp((J.ftN[0] - J.ftF[0]) / 240, -1, 1);
    cloth(this.skirt[0], 112 + half + Math.max(0, -open) * 16, .9, .00052, 5, 3.2, .42, 7, 0); cloth(this.skirt[1], 76 + half - Math.abs(open) * 14, .9, .00052, 5.2, 3.4, .42, 7, 1.4);
    for (let i = 0; i < 5; i++) cloth(this.hair[i], J.hd - 128 - i * 14 + (1 - q.qu) * -26, .12, .0005, 7.5, 4.4, .36, 5, i * .7);
    cloth(this.tail, 158 + J.lean * .4 + near360(J.rot), .35, .0005, 7, 5, .24, 6 + q.qk * 26, 2); cloth(this.roll, 92, 1, .0005, 3.4, 3, .24, 3, 0); cloth(this.ear, J.hd - 118, 0, .0002, 9, 8, .3, 0, 0);
  }
  quill(R, J, part, t, L, off, k, scale) { const [a, bend] = this.dir(t, k), r = this.root(J, t), b = this.c, len = L * this.len(t) * J.ql; let x = r[0], y = r[1]; b[0] = x; b[1] = y; for (let i = 0; i < 5; i++) { const g = (a + off + bend * (i / 4) * 1.4 - 4 + i * 2) * D2R; x += Math.cos(g) * len / 5; y += Math.sin(g) * len / 5; b[i * 2 + 2] = x; b[i * 2 + 3] = Math.min(y, Math.max(this.floor, r[1])); } R.ribbon(part, b, 6, 0, scale, 1); }
  crest(R, J, k, row) { const [part, t0, t1, n, l, off, far] = ISTRA_ROWS[row], L = { 'i.long0': 430, 'i.long1': 410, 'i.mid0': 300, 'i.mid1': 280, 'i.short': 170 }[part]; R.far = far; for (let i = n - 1; i >= 0; i--) { const t = lerp(t0, t1, i / (n - 1)); this.quill(R, J, part, t, L * l * (1 + .07 * Math.sin(i * 2.4 + row)), off + 2.4 * Math.sin(i * 4.1 + row * 2), k, L); } R.far = 0; }
  draw(R, q, J, k) {
    if (q.vis < .02) return; const b = this.b, far = v => { R.far = v; }, hf = frame(J.head, J.hd);
    const leg = (h, kn, ft, a) => { const n = bendLimb(b, h, kn, ft, .6); R.ribbon('i.leg', b, n, 0, 204); R.sprite('i.foot', ft[0], ft[1] - 4, a, .94); };
    const arm = (s, e, w, H, hand) => { const n = bendLimb(b, s, e, w, .5); R.ribbon('i.arm', b, n, 0, 220); R.sprite('i.' + hand, w[0], w[1], angOf(mix(e, w, .6), w) + H, 1.06); };
    this.crest(R, J, k, 0); this.crest(R, J, k, 1);
    for (let i = 4; i >= 0; i--) if (this.ammo[i] > .02) { const [a, bend] = this.dir(ISTRA_SLOTS[i], k), r = this.root(J, ISTRA_SLOTS[i]), g = this.above(r, a + bend * .5 + 2, 500 * J.ql), o = polar(r, g, 40 + 118 * this.ammo[i] * J.ql); R.sprite('i.needle', o[0], o[1], g, this.ammo[i]); const e = polar(o, g, 74); R.sprite('i.tassel', e[0], e[1], lerp(this.roll.o[1], this.roll.a[1], k) + 16 - i * 5, .8 * this.ammo[i]); }
    this.crest(R, J, k, 2);
    const T = this.tail.build(J.tail[0], J.tail[1], k); R.sprite('i.rattle', T[2], T[3], angOf([T[2], T[3]], [T[6], T[7]]), 1);
    far(.8); arm(J.shF, J.elF, J.haF, q.fH, q.fh); leg(J.hipF, J.knF, J.ftF, J.ra); far(.45); R.ribbon('i.skirt', this.skirt[0].build(J.skB[0], J.skB[1], k), 6, 0, 158); far(0);
    this.crest(R, J, k, 3);
    leg(J.hipN, J.knN, J.ftN, J.la); R.ribbon('i.skirt', this.skirt[1].build(J.skF[0] - 14, J.skF[1], k), 6, 0, 158, .92);
    const n = through(b, [J.hip, J.w, J.c, J.n], 6); R.ribbon('i.torso', b, n, 0, 250); this.crest(R, J, k, 4);
    R.sprite('i.roll', J.roll[0], J.roll[1], lerp(this.roll.o[1], this.roll.a[1], k) - 90, .8);
    for (let i = 4; i >= 0; i--) { const p = hf(18 - i * 20, -66 + i * i * 2.4); R.ribbon('i.hair', this.hair[i].build(p[0], p[1], k), 6, 0, 190); }
    const e = near360(lerp(this.ear.o[1], this.ear.a[1], k) - (J.hd - 118)), eN = hf(-34, -44); R.sprite('i.' + q.face, J.head[0], J.head[1], J.hd, 1.12); R.sprite('i.ear', eN[0], eN[1], J.hd - 132 + e, 1);
    if (q.nd === 'on') R.sprite('i.needle', ...polar(J.haN, J.nq, -62), J.nq, 1);
    arm(J.shN, J.elN, J.haN, q.nH, q.nh);
  }
}

const ISTRA_DEF = { name: 'Istra', id: 'i', base: ISTRA_BASE, clips: ISTRA_CLIPS, create: () => new IstraRig(), delay: { a2: .5, a3: 1, hd: 1.4, nH: .7, fH: .7, fA: .4 }, pigment: 3, gravity: .098, fall: 1.55, body: 46 };
