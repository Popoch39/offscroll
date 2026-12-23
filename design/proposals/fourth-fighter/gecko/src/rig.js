'use strict';
// Vellum's rig: joints, spring chains and paint order. The moult is the same rig drawn with the empty parts.

const VELLUM_BASE = {
  hx: -30, hy: -212, a1: -78, a2: -52, a3: -44, st: 1, hd: 8, nA: 58, nR: .62, nH: -40, nB: 1, fA: 22, fR: .62, fH: -30, fB: 1, lx: -128, ly: -24, la: 0, lb: -1, rx: 88, ry: -24, ra: 0, rb: -1,
  tA: 196, tB: 236, tC: 282, tk: .3, tl: 1, tw: 1, tf: 0, tail: 1, rot: 0, sx: 1, sy: 1, yaw: 1, vis: 1, blank: 0, dis: 0, nG: 0, nx: 60, ny: -14, fG: 0, fx: 90, fy: -14, mx: 0, my: 0, face: 'head', nh: 'rest', fh: 'rest',
};

// Even steps along the bend: long quads next to short ones show as hairlines across a sleeve.
function evenLimb(out, a, j, b, soft, n = 22) {
  const m = bendLimb(out, a, j, b, soft), src = Array.from(out.slice(0, m * 2)); let tot = 0; for (let i = 1; i < m; i++) tot += Math.hypot(src[i * 2] - src[i * 2 - 2], src[i * 2 + 1] - src[i * 2 - 1]);
  let i = 1, d = 0, l = Math.hypot(src[2] - src[0], src[3] - src[1]);
  for (let k = 0; k < n; k++) { const want = tot * k / (n - 1); while (i < m - 1 && d + l < want) { d += l; i++; l = Math.hypot(src[i * 2] - src[i * 2 - 2], src[i * 2 + 1] - src[i * 2 - 1]); } const u = l > 0 ? clamp((want - d) / l) : 0; out[k * 2] = lerp(src[i * 2 - 2], src[i * 2], u); out[k * 2 + 1] = lerp(src[i * 2 - 1], src[i * 2 + 1], u); }
  for (let p = 0; p < 7; p++) for (let k = 1; k < n - 1; k++) for (let c = 0; c < 2; c++) out[k * 2 + c] += ((out[k * 2 - 2 + c] + out[k * 2 + 2 + c]) / 2 - out[k * 2 + c]) * .5;
  return n;
}

// The smallest mip levels bleed into the seams of a bent sleeve as dots, so the atlas stops at a sharp one.
function crispAtlas(R) { const gl = R.gl; gl.activeTexture(gl.TEXTURE0); gl.texParameterf(gl.TEXTURE_2D, gl.TEXTURE_MAX_LOD, 1); }

class VellumRig {
  constructor(skin) {
    this.skin = skin; this.tail = new Chain(12, 452); this.seals = new Chain(4, 104); this.v = [0, 0]; this.p = null; this.seg = -1; this.sway = 0; this.b = new Float64Array(240);
  }
  joints(q, J = {}) {
    const hip = [q.hx, q.hy], r = q.rot, R = p => r ? polar(hip, angOf(hip, p) + r, len(hip, p)) : p, a1 = q.a1 + r, a2 = q.a2 + r, a3 = q.a3 + r;
    J.hip = hip; J.w = polar(hip, a1, 92 * q.st); J.c = polar(J.w, a2, 92 * q.st); J.n = polar(J.c, a3, 54 * q.st); J.a1 = a1; J.a2 = a2; J.a3 = a3; J.hd = q.hd + r; J.head = frame(J.n, J.hd)(62, -26);
    const C = frame(J.c, a2), B = frame(hip, a1); J.shN = C(-4, -8); J.shF = C(8, 24);
    // A hand reaches along its angle, or holds a fixed place on the floor or the page: nG / fG go from one to the other.
    const hand = (s, a, reach, bend, g, x, y) => { if (g < .001) return limbIK(s, a + r, reach, 128, 132, bend); const p = mix(polar(s, a + r, reach * 260), R([x, y]), g); return footIK(s, p, 128, 132, bend); };
    [J.elN, J.haN] = hand(J.shN, q.nA, q.nR, q.nB, q.nG, q.nx, q.ny); [J.elF, J.haF] = hand(J.shF, q.fA, q.fR, q.fB, q.fG, q.fx, q.fy);
    J.hipN = B(0, -8); J.hipF = B(4, 18); [J.knN, J.ftN] = footIK(J.hipN, R([q.lx, q.ly]), 150, 154, q.lb); [J.knF, J.ftF] = footIK(J.hipF, R([q.rx, q.ry]), 150, 154, q.rb); J.la = q.la + r; J.ra = q.ra + r;
    J.tail = B(-6, -38); J.seals = B(18, 34); J.tube = C(-30, -46); J.nH = angOf(mix(J.elN, J.haN, .6), J.haN) + q.nH; J.fH = angOf(mix(J.elF, J.haF, .6), J.haF) + q.fH; J.rot = r; return J;
  }
  points(J, k) {
    const p = this.tail.build(J.tail[0], J.tail[1], k, this.tailLen || 1, this.floor);
    return { tail: [p[20], p[21]], tailTip: [p[24], p[25]], tailMid: [p[12], p[13]], near: polar(J.haN, J.nH, 42), far: polar(J.haF, J.fH, 42), body: J.w, chest: J.c, head: J.head, foot: polar(J.ftN, J.la, 44), farFoot: polar(J.ftF, J.ra, 44), knee: J.knN };
  }
  low(J) { return [[J.head, 70], [J.c, 52], [J.hip, 48], [J.haN, 30], [J.haF, 30], [J.ftN, 24], [J.ftF, 24], [J.knN, 40]]; }
  hurt(J) { return [[J.head, 74], [J.c, 60], [J.w, 56], [J.hip, 56], [J.knN, 42], [J.ftN, 36], [J.knF, 42], [J.ftF, 36]]; }
  drive(q, r) { const s = [q.tA + r, q.tB + r, q.tC + r]; return t => { const x = t * 2, i = Math.min(1, Math.floor(x)), u = x - i; return lerp(s[i], s[i + 1], u * u * (3 - 2 * u) * .5 + u * .5); }; }
  step(q, J, h, c) {
    const wx = c.face * c.X + J.tail[0], wy = c.Y + J.tail[1], first = !this.p; if (first) this.p = [wx, wy];
    const vx = (wx - this.p[0]) / h, vy = (wy - this.p[1]) / h, s = 1 - Math.exp(-h * 38); this.p = [wx, wy]; if (Math.abs(vx) + Math.abs(vy) < 30000) { this.v[0] += (vx - this.v[0]) * s; this.v[1] += (vy - this.v[1]) * s; }
    const V = this.v, sp = Math.min(1, Math.hypot(V[0], V[1]) / 2600), d = this.drive(q, J.rot), live = this.skin ? .12 : 1; this.tailLen = q.tl; this.floor = Math.abs(c.X) < GROUND && c.Y < 5 ? -c.Y / q.sy - 34 : 1e9;
    if (first) { this.tail.snap(d); this.seals.snap(() => 90); }
    if (c.seg !== this.seg) { const o = Math.round((d(.5) - this.tail.a[6]) / 360) * 360; for (let i = 0; i < this.tail.n; i++) { this.tail.a[i] += o; this.tail.o[i] += o; } this.seg = c.seg; }
    const loose = 1 - q.tk, wind = .00036 * loose * loose; this.sway += h * (1.9 + sp * 10);
    this.tail.whip(h, t => { const g = d(t) + Math.sin(this.sway - t * 3.4) * 15 * loose * t * live, x = Math.cos(g * D2R) - V[0] * wind * t, y = Math.sin(g * D2R) - V[1] * wind * t; return g + near360(Math.atan2(y, x) / D2R - g); }, lerp(4.4, 18, q.tk), lerp(3, 14, q.tk), lerp(.66, .74, q.tk), lerp(.85, .42, q.tk)); this.tail.relax(30);
    this.seals.step(h, (t, i) => { const g = Math.atan2(.9 - V[1] * .0005, -V[0] * .0007) / D2R; return this.seals.a[i] + near360(g - this.seals.a[i]); }, 4.2, 3.2, .24); this.seals.relax(40);
  }
  draw(R, q, J, k) {
    if (q.vis < .02) return; const pre = this.skin || q.blank > .5 ? 'm.' : 'v.', b = this.b, far = v => { R.far = pre === 'm.' ? v * .45 : v; }, T = this.tail.build(J.tail[0], J.tail[1], k, q.tl, this.floor); if (q.dis > .001) R.dis = q.dis;
    const tail = () => { if (q.tail > .5) R.ribbon(pre + 'tail', T, 13, 4, 470, t => t < .22 ? 1 : q.tw); else if (pre === 'v.') R.sprite('v.stump', J.tail[0], J.tail[1], angOf([T[0], T[1]], [T[2], T[3]])); };
    const leg = (h, kn, ft, a) => { const n = evenLimb(b, h, kn, ft, .92); R.ribbon(pre + 'leg', b, n, 0, 304); R.sprite(pre + 'foot', ft[0], ft[1], a, 1.12); };
    const arm = (s, e, w, a, hand) => { const n = evenLimb(b, s, e, w, .82); R.ribbon(pre + 'arm', b, n, 0, 260); R.sprite(pre + hand, w[0], w[1], a, 1.16); };
    if (!(q.tf > .5)) tail();
    far(.8); arm(J.shF, J.elF, J.haF, J.fH, q.fh); leg(J.hipF, J.knF, J.ftF, J.ra); far(0);
    R.sprite(pre + 'tube', J.tube[0], J.tube[1], J.a2 + 12); R.sprite(pre + 'collar', J.n[0], J.n[1], J.a3);
    R.ribbon(pre + 'torso', b, through(b, [J.hip, J.w, J.c, J.n], 6), 0, 232);
    R.ribbon(pre + 'seals', this.seals.build(J.seals[0], J.seals[1], k), 5, 0, 104);
    leg(J.hipN, J.knN, J.ftN, J.la); if (q.tf > .5) tail();
    R.sprite(pre === 'm.' ? 'm.head' : 'v.' + q.face, J.head[0], J.head[1], J.hd, 1.02);
    arm(J.shN, J.elN, J.haN, J.nH, q.nh);
  }
}

// A cast-off tail, alive on the floor. ph: wriggle, z: size.
class LeafRig {
  constructor() { this.c = new Chain(12, 452); this.first = true; this.t = 0; }
  joints(q, J = {}) { J.o = [q.hx, q.hy]; J.r = q.rot; J.wag = q.wag; return J; }
  points(J, k) { const p = this.c.build(J.o[0], J.o[1], k, 1, this.floor); return { tail: [p[14], p[15]], tailTip: [p[24], p[25]], body: [p[10], p[11]] }; }
  low() { return [[[0, 0], 0]]; }
  hurt() { return []; }
  step(q, J, h, c) { this.t += h; this.floor = -c.Y - 12; const f = t => J.r + Math.sin(this.t * 17 - t * 4.2) * J.wag * (.35 + t); if (this.first) { this.c.snap(f); this.first = false; } if (c.seg !== this.seg) { const o = Math.round((J.r - this.c.a[0]) / 360) * 360; for (let i = 0; i < this.c.n; i++) { this.c.a[i] += o; this.c.o[i] += o; } this.seg = c.seg; } this.c.step(h, f, 11, 9, .5); }
  draw(R, q, J, k) { if (q.vis < .02) return; const p = this.c.build(J.o[0], J.o[1], k, 1, this.floor); R.ribbon('v.tail', p, 13, 4, 470, q.tw); }
}
const LEAF_BASE = { hx: 0, hy: -14, rot: 0, wag: 30, tw: .8, sx: 1, sy: 1, yaw: 1, vis: 1, mx: 0, my: 0 };
const LEAF_CLIPS = {
  gone: { len: 60, loop: true, keys: [[0, { vis: 0 }], [30, { vis: 0 }]] },
  toss: { len: 26, keys: [[0, { hx: 0, hy: -330, rot: -30, wag: 14, mx: 0, my: 0, tw: 1 }], [11, { my: -230, mx: 270, rot: -78, wag: 34, tw: .7 }, 'out2'], [24, { my: 316, mx: 500, rot: 14 }, 'in2'], [26, { rot: 0, wag: 46 }]] },
  wriggle: { len: 30, loop: true, keys: [[0, { rot: 0, wag: 34, tw: .62 }], [10, { hy: -14, wag: 44, tw: .8 }], [15, { hy: -40, wag: 26 }], [20, { hy: -14, wag: 42, tw: .6 }]] },
  sprung: { len: 34, keys: [[0, { hy: -14, wag: 50, tw: .7 }], [10, { my: -250, mx: 60, rot: -200, wag: 20 }, 'out2'], [26, { my: 0, mx: 110, rot: -360 }, 'in2'], [34, { wag: 6 }]] },
};
