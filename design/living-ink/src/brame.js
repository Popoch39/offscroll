'use strict';
// Brame's rig. Forty-odd joints: pelvis, three vertebrae, two neck bones, skull and jaw, gliding shoulder blades, two arms
// locked on the hilt, deer legs in four segments (thigh, shank, cannon bone, hoof), and a sword in three pieces.
// The mantle is a sheet of simulated cloth; ruff, ears, tabard, chain and pauldron are springs.

const BK = .8; // his parts are painted larger than he stands
const BRAME_LEN = { s1: 62, s2: 94, s3: 112, n1: 84, n2: 88, arm: 141, fore: 134, femur: 151, tibia: 150, cannon: 95, blade: 540, planted: 448 };

// A sheet of cloth hung from its top row. Points live in world space (x along his facing), so it feels every move he makes.
class Cloth {
  constructor(cols, rows, len, top, hem) { this.c = cols; this.r = rows; this.d = len / (rows - 1); this.top = top; this.hem = hem; const n = cols * rows; this.x = new Float64Array(n); this.y = new Float64Array(n); this.px = new Float64Array(n); this.py = new Float64Array(n); this.ox = new Float64Array(n); this.oy = new Float64Array(n); this.set = false; }
  step(h, pin, o) {
    const { c, r, d, x, y, px, py, ox, oy } = this, n = c * r;
    // a cut in the timeline moves the pins at once: carry the cloth along instead of stretching it
    if (this.set) { const p = pin(0), dx = p[0] - x[0], dy = p[1] - y[0]; if (Math.hypot(dx, dy) > 260) for (let i = 0; i < n; i++) { x[i] += dx; px[i] += dx; y[i] += dy; py[i] += dy; } }
    else { for (let i = 0; i < n; i++) { const a = i % c, j = (i / c) | 0, p = pin(a / (c - 1)); x[i] = px[i] = p[0] - j * d * .22 * (1 - a / (c - 1)); y[i] = py[i] = Math.min(p[1] + j * d, o.floor); } this.set = true; }
    ox.set(x); oy.set(y); const drag = Math.exp(-h * o.drag), g = o.gravity * h * h;
    for (let i = 0; i < n; i++) {
      const a = i % c, j = (i / c) | 0; if (!j) { const p = pin(a / (c - 1)); x[i] = px[i] = p[0]; y[i] = py[i] = p[1]; continue; }
      let vx = (x[i] - px[i]) * drag, vy = (y[i] - py[i]) * drag; const t = j / (r - 1), m = Math.hypot(vx, vy), cap = 5200 * h; if (m > cap) { vx *= cap / m; vy *= cap / m; }
      const gust = Math.sin(o.time * 2.3 + a * .9 - j * .55) * .6 + Math.sin(o.time * 3.7 - j * .8 + a * 1.7) * .4;
      // each fold has its own fall, so heavy brocade fans out at rest
      if (vy < 0) vy *= Math.exp(-h * 14); // air caught underneath: it is thrown up less than it falls
      if (x[i] > x[a]) vx -= (x[i] - x[a]) * 70 * h * h; // a mantle belongs behind him
      px[i] = x[i]; py[i] = y[i]; x[i] += vx + (o.wind * (.3 + t) - o.gravity * o.flare * (1 - .8 * a / (c - 1)) + gust * o.gust * t) * h * h; y[i] += vy + g + (o.lift * t + gust * o.gust * .25 * t) * h * h;
    }
    // stiffness is a force, so weight always wins over it and a thrown mantle falls back down
    const push = (a, b, e0, f) => { const dx = x[b] - x[a], dy = y[b] - y[a], e = Math.hypot(dx, dy) || 1e-6; if (e >= e0) return; const s = f * (1 - e / e0) * h * h / e; x[b] += dx * s; y[b] += dy * s; if (a >= c) { x[a] -= dx * s; y[a] -= dy * s; } };
    for (let i = 2 * c; i < n; i++) push(i - 2 * c, i, d * 1.9, 1300);
    for (let i = c; i < n; i++) if ((i + 1) % c) push(i, i + 1, lerp(this.top, this.hem, ((i / c) | 0) / (r - 1)) / (c - 1) * .8, 1300);
    for (let k = 0; k < 9; k++) {
      // rows never stretch; neighbours keep a loose spacing that opens towards the hem
      // ropes, not rods: a fold can close up towards us, otherwise the sheet stands on its collar like a tent
      for (let i = c; i < n; i++) if (Math.hypot(x[i] - x[i - c], y[i] - y[i - c]) > d) this.link(i - c, i, d, 1, i < 2 * c ? 1 : .5);
      for (let i = c; i < n; i++) if ((i + 1) % c) { const j = (i / c) | 0, w = lerp(this.top, this.hem, j / (r - 1)) / (c - 1), e = Math.hypot(x[i + 1] - x[i], y[i + 1] - y[i]); if (e > w * 1.25) this.link(i, i + 1, w * 1.25, .6, .5); }
      for (let i = c; i < n; i++) if (y[i] > o.floor) { y[i] = o.floor; px[i] = lerp(px[i], x[i], .16); }
      // hips and legs always push the cloth behind him, so it can never settle in front
      if (k > 5) for (const [bx, by, R] of o.bodies) for (let i = c; i < n; i++) { const w = 1 - (i % c) / (c - 1); if (w < .5) continue; const dy = y[i] - by; if (Math.abs(dy) >= R) continue; const edge = bx - Math.sqrt(R * R - dy * dy); if (x[i] > edge && x[i] < bx + R) { const s = Math.max(edge - x[i], -30) * .3 * w; x[i] += s; px[i] += s * .92; } }
    }
  }
  link(a, b, d, k, wb) { const { x, y } = this, dx = x[b] - x[a], dy = y[b] - y[a], e = Math.hypot(dx, dy) || 1e-6, f = (e - d) / e * k; x[b] -= dx * f * wb; y[b] -= dy * f * wb; if (wb < 1) { x[a] += dx * f * (1 - wb); y[a] += dy * f * (1 - wb); } }
  // Point of the sheet at (u, v), smooth in both directions.
  at(u, v, k) {
    const { c, r } = this, spl = (p0, p1, p2, p3, t) => .5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t * t * t), cu = clamp(u) * (c - 1), a = Math.min(c - 2, cu | 0), fu = cu - a, cv = clamp(v) * (r - 1), j = Math.min(r - 2, cv | 0), fv = cv - j, out = [0, 0];
    for (const [q, A, O] of [[0, this.x, this.ox], [1, this.y, this.oy]]) { const P = (i, m) => { const n = clamp(m, 0, r - 1) * c + i; return lerp(O[n], A[n], k); }, col = i => spl(P(i, j - 1), P(i, j), P(i, j + 1), P(i, j + 2), fv); out[q] = lerp(col(a), col(a + 1), fu); }
    return out;
  }
}

class BrameRig {
  constructor() {
    this.mantle = new Cloth(6, 13, 570, 84, 270); this.tabard = new Chain(6, 196); this.ears = [{ a: 0, v: 0, o: 0 }, { a: 0, v: 0, o: 0 }]; this.plates = [0, 1, 2, 3].map(() => ({ a: 0, v: 0, o: 0 })); this.chain = [0, 0, 0, 0, 0, 0]; this.hem = [0, 0, 0]; this.tufts = []; this.v = [0, 0]; this.p = null; this.ring = 0; this.b = new Float64Array(400);
    // ruff: [part, position along the neck, across it, length, layer]
    const r = rng(19); for (const [n, t0, t1, v0, v1, rest, L, white, layer] of [[11, .0, .95, -52, -32, 172, 1.12, 0, 0], [10, .04, .12, -56, 66, 192, 1.28, 0, 1], [8, .2, .28, -46, 60, 188, 1.12, 1, 1], [10, .4, .48, -42, 52, 190, 1.08, 0, 1], [8, .68, .76, -32, 42, 186, .86, 0, 1]]) for (let i = 0; i < n; i++) { const f = (i + r() * .5) / n; this.tufts.push({ u: lerp(t0, t1, layer ? r() : f), v: lerp(v0, v1, f), rest: rest - (layer ? (f - .5) * 44 : 14 * f) + (r() - .5) * 12, len: L * (.85 + r() * .3), name: 'b.tuft' + (white * 2 + i % 2), hz: 3.6 + r() * 1.8, ph: r() * 6, layer, a: 0, va: 0, b: 0, vb: 0, oa: 0, ob: 0 }); }
  }
  joints(q, J = {}) {
    const L = BRAME_LEN, P = [q.px, q.py], r = q.rot, R = p => r ? polar(P, angOf(P, p) + r, len(P, p)) : p, a1 = q.a1 + r, a2 = q.a2 + r, a3 = q.a3 + r; J.P = P; J.r = r; J.a1 = a1; J.a3 = a3; J.q = q;
    J.s1 = polar(P, a1, L.s1); J.s2 = polar(J.s1, a2, L.s2); J.s3 = polar(J.s2, a3, L.s3); J.n1 = polar(J.s3, q.k1 + r, L.n1); J.n2 = polar(J.n1, q.k2 + r, L.n2); J.k1 = q.k1 + r; J.k2 = q.k2 + r; J.hd = q.hd + r; J.head = polar(J.n2, J.hd - 20, 22);
    const C = frame(J.s3, a3), B = frame(P, a1); J.C = C; J.B = B;
    // sword and hands. The near arm carries the hilt; planted, the ground does and both arms follow.
    // Turned around him (az), blade and arm lose the length that points at us, and the near side of the turn looks lower.
    let nA = q.nA, nR = q.nR, sA = q.sA, seen = 1, stuck = 0;
    if (q.az || q.aw) { const turn = (p, az, most) => { const n = Math.sin(az * D2R), x = clamp(Math.cos(az * D2R) * q.yaw / Math.max(.09, q.yaw * q.yaw), -most, most), c = Math.cos(p * D2R), v = [c * x, Math.sin(p * D2R) + c * n * .24]; return [Math.atan2(v[1], v[0]) / D2R, Math.hypot(v[0], v[1])]; }; let k; [nA, k] = turn(nA, q.az, 1); nR *= k; [sA, seen] = turn(sA, q.az + q.aw, 1e9); }
    J.beyond = Math.sin((q.az + q.aw) * D2R) < -.1; J.sA = sA + r; let sN = C(-30, -34 - q.tw * 46), sF = C(-22, 30 + q.tw * 46), H0 = polar(sN, nA + r, nR * (L.arm + L.fore)); const slide = -q.gp * 84 * BK;
    // The ground can only hold a blade that points at it. Otherwise the hand would follow the hilt underground.
    if (q.pl > 0) { const h = polar([q.plx, 0], q.sA + 180, L.planted - slide), k = clamp((Math.sin(q.sA * D2R) - .3) / .5); stuck = q.pl * k * k * (3 - 2 * k); H0 = mix(H0, h, stuck); }
    // shoulder blades glide towards what the hands reach for
    const glide = (s, h) => { const d = len(s, h), k = clamp((d - 215) * .55, -10, 40); return d > 1 ? polar(s, angOf(s, h), k) : s; };
    J.sN = glide(sN, H0); [J.eN, J.hN] = limbIK(J.sN, angOf(J.sN, H0), len(J.sN, H0) / (L.arm + L.fore), L.arm, L.fore, q.nB);
    J.grip = polar(J.hN, J.sA, -slide); const F1 = polar(J.grip, J.sA, slide + q.fo), Ff = polar(sF, q.fA + r, q.fR * (L.arm + L.fore)), F = mix(Ff, F1, q.fg);
    J.sF = glide(sF, F); [J.eF, J.hF] = limbIK(J.sF, angOf(J.sF, F), len(J.sF, F) / (L.arm + L.fore), L.arm, L.fore, q.fB); J.nAng = J.sA; const wr = angOf(J.eF, J.hF) + q.fH; J.fAng = wr + near360(J.sA - wr) * q.fg; J.fOpen = q.fg < .5;
    // deer legs: the cannon bone folds as the leg closes and rises when the heel leaves the ground
    J.hipN = B(4, -12); J.hipF = B(8, 26);
    const leg = (hip, x, y, a, bend) => { const s = R([x, y - Math.max(0, Math.sin(a * D2R)) * 34]), A = a + r, ft = polar(s, A - 90, 42 * BK), D = L.femur + L.tibia + L.cannon - 8, c = clamp(1 - len(hip, ft) / D), ca = -99 - 78 * c + a * .62 + r, hk = polar(ft, ca, L.cannon), [kn, h2] = footIK(hip, hk, L.femur, L.tibia, bend); return [kn, h2, ft, A]; };
    [J.kN, J.kkN, J.fN, J.aN] = leg(J.hipN, q.lx, q.ly, q.la, q.lb); [J.kF, J.kkF, J.fF, J.aF] = leg(J.hipF, q.rx, q.ry, q.ra, q.rb);
    // how much of the blade's length we see
    const dip = Math.sin(J.sA * D2R) * (L.blade + q.sp * 118) * seen, room = -14 - J.grip[1]; J.fs = (q.gd > .5 && dip > room ? clamp(room / dip, .3, 1) : 1) * Math.max(.12, seen) * lerp(1, L.planted / L.blade, stuck);
    return J;
  }
  points(J) { const h = frame(J.head, J.hd, BK), S = J.grip, sp = J.q.sp * 118, at = d => polar(S, J.sA, d * J.fs); return { tip: at(BRAME_LEN.blade + sp), blade: at(400 + sp * .7), mid: at(242 + sp * .4), tail: at(BRAME_LEN.blade + sp), near: J.hN, far: J.hF, bell: h(170, 26), mouth: h(170, 26), antler: h(-40, -400), antlerLow: h(90, -230), body: J.s2, head: J.head, foot: J.fN, farFoot: J.fF, knee: J.kN, farKnee: J.kF, hip: J.P }; }
  low(J) { const h = frame(J.head, J.hd, BK); return [[J.s2, 84], [J.P, 74], [h(0, 0), 60], [h(120, 10), 30], [h(-40, -400), 8], [J.kN, 34], [J.kF, 34], [J.fN, 34], [J.fF, 34], [J.hN, 26], [J.hF, 26]]; }
  hurt(J) { const h = frame(J.head, J.hd, BK); return [[J.P, 84], [J.s2, 92], [J.s3, 78], [h(20, 0), 62], [h(110, 10), 34], [J.eN, 40], [J.kN, 46], [J.kkN, 32], [J.fN, 34], [J.kF, 46], [J.kkF, 32], [J.fF, 34]]; }
  step(q, J, h, c) {
    const ox = c.face * c.X / BRAME_SIZE, oy = c.Y / BRAME_SIZE, wx = ox + J.s3[0], wy = oy + J.s3[1], first = !this.p; if (first) this.p = [wx, wy]; const vx = (wx - this.p[0]) / h, vy = (wy - this.p[1]) / h, s = 1 - Math.exp(-h * 34); this.p = [wx, wy]; if (Math.abs(vx) + Math.abs(vy) < 90000) { this.v[0] += (vx - this.v[0]) * s; this.v[1] += (vy - this.v[1]) * s; }
    const V = this.v, T = c.time, sp = Math.min(1, Math.hypot(V[0], V[1]) / 2400), over = Math.abs(c.X) < GROUND && c.Y < 5; this.floor = over ? -oy - 5 : 1e9; this.ring *= Math.exp(-h * 2.4);
    const spring = (o, g, hz, d) => { if (first) o.a = o.o = g; const w = TAU * hz; o.o = o.a; o.v += (w * w * (g - o.a) - 2 * d * w * o.v) * h; o.a += o.v * h; }, blow = (rest, w, k, g, now) => { const x = Math.cos(rest * D2R) * w - V[0] * k, y = Math.sin(rest * D2R) * w + g - V[1] * k; return now + near360(Math.atan2(y, x) / D2R - now); };
    const C = J.C, pin = u => { const p = C(lerp(-44, 2, u), lerp(-66, 4, u)); return [ox + p[0], oy + p[1]]; };
    this.mantle.step(h, pin, { floor: over ? -5 : 1e9, gravity: 7200, flare: .3, drag: 4.4, wind: q.wd * -5200 - 190, lift: -Math.abs(q.wd) * 900, gust: 230 + sp * 900, time: T, bodies: [[ox + J.P[0], oy + J.P[1], 84], [ox + J.kN[0], oy + J.kN[1], 40], [ox + J.kF[0], oy + J.kF[1], 40]] });
    for (const t of this.tufts) { const base = lerp(J.k1, J.k2, t.u), rest = base + t.rest + Math.sin(T * (2 + sp * 13) + t.ph) * (1.4 + sp * 6); if (first) t.a = t.b = t.oa = t.ob = rest; t.oa = t.a; t.ob = t.b; const w = TAU * t.hz, g = blow(rest, 1, .00026, .1, t.a); t.va += (w * w * (g - t.a) - .9 * w * t.va) * h; t.a += t.va * h; const w2 = w * .8, g2 = t.a + near360(blow(t.a, 1, .0003, .2, t.b) - t.a); t.vb += (w2 * w2 * (g2 - t.b) - .8 * w2 * t.vb) * h; t.b += t.vb * h; const d = t.b - t.a; if (Math.abs(d) > 60) t.b = t.a + Math.sign(d) * 60; }
    // ears swing back with speed and pin flat when he strains
    for (let i = 0; i < 2; i++) spring(this.ears[i], clamp((V[0] * .008) + q.ear * 26 + Math.sin(T * .9 + i * 2) * 2, -40, 34) - V[1] * .006, 4.6 + i * .5, .26);
    // each leaf of the pauldron follows the arm a little more, and a little later, than the one above it
    const up = angOf(J.sN, J.eN), sh = J.a3 + 180, lift = near360(up - sh); this.plates.forEach((p, i) => spring(p, sh + lift * (.16 + i * .2), 7.5 - i * .9, .34));
    const H = this.hem, w3 = TAU * 2.9; H[2] = H[0]; H[1] += (w3 * w3 * (clamp(-V[0] * .045, -90, 90) - H[0]) - .52 * w3 * H[1]) * h; H[0] += H[1] * h;
    const K = this.chain, w4 = TAU * 3.1; K[4] = K[0]; K[5] = K[2]; K[1] += (w4 * w4 * (clamp(-V[0] * .02, -34, 34) - K[0]) - .5 * w4 * K[1]) * h; K[0] += K[1] * h; K[3] += (w4 * w4 * (clamp(-V[1] * .018, -30, 26) - K[2]) - .5 * w4 * K[3]) * h; K[2] += K[3] * h;
    // the tabard hangs, and is carried by whichever thigh comes forward
    const th = Math.min(angOf(J.hipN, J.kN), angOf(J.hipF, J.kF)), rest = clamp(th + 10, 22, 92), tb = this.tabard; if (first) tb.snap(() => 90); tb.step(h, (t, i) => { const g = blow(lerp(rest, 90, t * .7), 1, .00032, .5, tb.a[i]) + Math.sin(T * (3 + sp * 11) - i * .9) * 4 * (.3 + sp); return tb.a[i] + near360(g - tb.a[i]); }, 5.4, 3.1, .36); tb.relax(38);
  }
  draw(R, q, J, k) {
    if (q.vis < .02) return; const b = this.b, L = BRAME_LEN, far = v => { R.far = v; };
    const bone = (n, a, c, l) => R.sprite(n, a[0], a[1], angOf(a, c), len(a, c) / l * BK, BK), at = (n, p, a, s = BK) => R.sprite(n, p[0], p[1], a, s);
    const leg = (hp, kn, hk, ft, a) => { bone('b.cannon', hk, ft, L.cannon); at('b.hoof', ft, a); bone('b.tibia', kn, hk, L.tibia); bone('b.femur', hp, kn, L.femur); };
    const arm = (s, e, w) => { bone('b.upperArm', s, e, L.arm); bone('b.forearm', e, w, L.fore); at('b.elbow', e, angOf(s, w)); };
    const sword = () => {
      const S = J.grip, a = J.sA, u = q.sp, fs = J.fs, long = L.blade / 446, off = [.16, .52, 1].map(f => f * u * 118 * fs), g = i => polar(S, a, off[i]);
      if (u > .01) { const p0 = polar(S, a, 50 * fs), p1 = polar(S, a, 400 * long * fs + off[2]), n = through(b, [p0, polar(mix(p0, p1, .33), a + 90, 6 * u), polar(mix(p0, p1, .66), a - 90, 7 * u), p1], 6); R.ribbon('b.vein', b, n, 0, 600, BK * (1.15 - u * .35)); }
      R.sprite('b.hilt', S[0], S[1], a, BK * lerp(1, fs, .5), BK); for (let i = 2; i >= 0; i--) { const p = g(i); const s = polar(p, a + 90, [0, 5, -4][i] * u); R.sprite('b.shard' + i, s[0], s[1], a + [0, -2.4, 1.8][i] * u, BK * fs * long, BK); }
    };
    // ---- mantle
    { // drawn from its first pin, so the collar never leaves the shoulders between two steps
      const m = this.mantle, o = m.at(0, 0, k), c = J.C(-44, -66), dx = c[0] - o[0], dy = c[1] - o[1]; R.patch('b.mantle', 10, 18, [-24, 320, -32, 746], (u, v) => { const e = (u * 344 - 24) / 300, t = (v * 778 - 32) / 720, p = m.at(e, t, k), w = lerp(m.top, m.hem, clamp(t)), z = m.at(.5, t, k), z0 = m.at(.5, t - .17, k), z1 = m.at(.5, t + .17, k), l = len(z0, z1) || 1, nx = (z1[1] - z0[1]) / l, ny = (z0[0] - z1[0]) / l, s = (p[0] - z[0]) * nx + (p[1] - z[1]) * ny, D = (clamp(e) - .5) * w * .62 * sstep(0, .3, t);
      // whichever way the mantle flies, it keeps showing its width: never edge-on
      const add = D < 0 ? Math.min(0, D - s) : Math.max(0, D - s); p[0] += nx * add; p[1] += ny * add; return [p[0] + dx + (e < 0 ? e * w : e > 1 ? (e - 1) * w : 0), p[1] + dy + (t < 0 ? t * 570 : t > 1 ? (t - 1) * 570 : 0)]; }); }
    // ---- far side
    far(.8); at('b.antlerBroken', frame(J.head, J.hd, BK)(26, -44), J.hd - 84, BK * .86);
    leg(J.hipF, J.kF, J.kkF, J.fF, J.aF); far(0);
    if (q.sb || J.beyond) sword();
    far(.8); arm(J.sF, J.eF, J.hF); if (J.fOpen) at('b.' + q.fh, J.hF, J.fAng); far(0);
    // ---- body
    leg(J.hipN, J.kN, J.kkN, J.fN, J.aN);
    { const sw = lerp(this.hem[2], this.hem[0], k), up = p => J.r ? polar(J.P, angOf(J.P, p) - J.r, len(J.P, p)) : p, over = p => J.r ? polar(J.P, angOf(J.P, p) + J.r, len(J.P, p)) : p, n = up(J.kN), f = up(J.kF), bk = n[0] < f[0] ? n : f, fr = n[0] < f[0] ? f : n, t0 = up(J.B(22, -78)), t1 = up(J.B(22, 80)), down = angOf(J.P, mix(n, f, .5)), drop = 196, hB = [Math.min(bk[0] - 52, lerp(t0[0], bk[0], .9) - 26) + sw, bk[1] + 34], hF = [Math.max(fr[0] + 34, lerp(t1[0], fr[0], .8) + 14) + sw * .7, fr[1] + 26], fit = (t, h) => { const d = len(t, h); return d > drop * 1.12 ? mix(t, h, drop * 1.12 / d) : d < drop * .84 ? polar(t, angOf(t, h) || down, drop * .84) : h; }, B0 = fit(t0, hB), F0 = fit(t1, hF);
      R.patch('b.tunic', 9, 7, [-16, 280, -22, 296], (u, v) => { const x = (u * 296 - 16) / 260, y = (v * 318 - 22) / 250, m = 4 * clamp(x) * (1 - clamp(x)), T0 = mix(t0, t1, x), H0 = mix(B0, F0, x); H0[1] += m * 20; const bow = Math.sin(clamp(y) * Math.PI); return over([lerp(T0[0], H0[0], y) + (x - .5) * 26 * bow - sw * .2 * bow, lerp(T0[1], H0[1], y)]); });
      const o = J.B(18, 34); R.ribbon('b.tabard', this.tabard.build(o[0], o[1], k, 1, this.floor), 7, 0, 244, BK); }
    R.ribbon('b.torso', b, through(b, [polar(J.P, J.a1, -10), J.P, J.s1, J.s2, J.s3], 5), -12, 335, BK * q.br);
    // ---- neck, chain, ruff, head
    const tuft = layer => { for (const t of this.tufts) { if (t.layer !== layer) continue; const f = t.u * 2, o0 = f < 1 ? mix(J.s3, J.n1, f) : mix(J.n1, J.n2, f - 1), o = frame(o0, lerp(J.k1, J.k2, t.u))(0, t.v), a = lerp(t.oa, t.a, k), c = lerp(t.ob, t.b, k), l = 118 * t.len * BK, m = polar(o, a, l * .45), e = polar(m, (a + c) / 2 + (c - a) * .7, l * .55); let i = 0; for (let n = 0; n <= 4; n++) { const u = n / 4, v = 1 - u; b[i++] = v * v * o[0] + 2 * v * u * m[0] + u * u * e[0]; b[i++] = v * v * o[1] + 2 * v * u * m[1] + u * u * e[1]; } R.ribbon(t.name, b, 5, -6, 118, BK * 1.35); } };
    { const nb = polar(J.s3, J.a3, -34); R.ribbon('b.neck', b, through(b, [nb, J.s3, J.n1, J.n2, polar(J.n2, J.hd - 24, 24)], 5), -26, 216, BK); }
    { const cx = lerp(this.chain[4], this.chain[0], k), cy = lerp(this.chain[5], this.chain[2], k), A = J.C(-34, -58), Z = J.C(-26, 62); for (let i = 0; i < 11; i++) { const t = i / 10, m = Math.sin(t * Math.PI), p = mix(A, Z, t), t2 = t + .02, p2 = mix(A, Z, t2), m2 = Math.sin(t2 * Math.PI), P = [p[0] + cx * m, p[1] + (62 + cy) * m], Q = [p2[0] + cx * m2, p2[1] + (62 + cy) * m2]; at(i === 8 ? 'b.linkGold' : 'b.link', P, angOf(P, Q), BK * .9); } }
    tuft(0); tuft(1);
    const hf = frame(J.head, J.hd, BK), e = this.ears.map(o => lerp(o.o, o.a, k));
    at('b.jaw', hf(6, 34), J.hd + q.jw * 27); far(.4); at('b.ear', hf(-34, -34), J.hd + 184 + e[1], BK * .9); far(0);
    at('b.' + q.face, J.head, J.hd); at('b.ear', hf(-46, -26), J.hd + 168 + e[0], BK * 1.02); at('b.antler', hf(-14, -52), J.hd - 104, BK * 1.02);
    // ---- near side
    if (!q.sb && !J.beyond) sword(); if (!J.fOpen) { far(.35); at('b.fist', J.hF, J.fAng); far(0); }
    arm(J.sN, J.eN, J.hN); at('b.fist', J.hN, J.nAng);
    for (let i = 3; i >= 0; i--) { const p = this.plates[i], o = polar(J.sN, J.a3 + 180, i * 3), a = lerp(p.o, p.a, k), q2 = polar(o, angOf(J.sN, J.eN), i * 23); at('b.plate' + i, q2, a, BK * 1.02); }
  }
}

const BRAME_DEF = { name: 'Brame', id: 'b', base: BRAME_BASE, clips: BRAME_CLIPS, create: () => new BrameRig(), delay: { a3: .4, k1: 1, k2: 1.6, hd: 2.2, ear: 1.5, fH: .6 }, pigment: 3, gravity: .1, fall: 1.75, tint: 'gold', body: 68 };
