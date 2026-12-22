'use strict';
// Fighter A - Sabet, a secretary-bird court clerk who signs sentences with her feet.
// Rig units: ground is y = 0, she stands about 900 tall, faces +x.

const SABET = { tibia: 285, tarsus: 290, body: 235, upper: 125, fore: 145, head: 1.28 };

// One loaded brush stroke per feather: heavy belly, splitting dry tip.
let featherN = 0;
function feather(P, base, ang, L, w, o = {}) {
  const j = NV[(featherN = featherN + 1) & 4095], j2 = NV[(featherN * 7) & 4095]; w *= .86 + j * .3; L *= .95 + j2 * .1;
  const b = o.bend ?? 0, p1 = polar(base, ang, L * .35), p2 = polar(p1, ang + b * .5, L * .35), p3 = polar(p2, ang + b * 1.15, L * .3), k = o.tone ?? [1.15, 1.3, 1.4];
  const W = (o.shape || [[0, .25], [.2, .7], [.58, 1], [.84, .82], [.95, .42], [1, .06]]).map(q => [q[0], q[1] * w]);
  P.stroke([base, p1, p2, p3], W, { tone: Array.isArray(k) ? k.map(v => v * (.86 + j * .26)) : k * (.86 + j * .26), dry: o.dry ?? [0, .08, .22 + j * .3, .62], halo: o.halo ?? 2, rough: .1, bristle: 5.5, ch: o.ch, seed: o.seed ?? j * 90, rim: o.rim });
  if (o.rachis !== 0) P.stroke([base, p1, p2, mix(p2, p3, .4)], [.9, 1.2, .3], { erase: o.rachis ?? .5, rough: 0, dry: [.1, .3, .5] });
  return p3;
}

function sabetFoot(P, at, ang, o) {
  const { spread = 16, curl = 0, far = 0, size = 1 } = o, F = frame(at, ang, size, o.flipY || 1), red = far ? .8 : 1.02;
  const toe = (a, L, w, hind) => {
    const f = frame(at, ang + a * (o.flipY || 1), size, o.flipY || 1), c = curl, tip = f(L * .97, 6 + c * 34);
    const sp = [f(-4, 0), f(L * .3, -9 - c * 6), f(L * .66, -7 + c * 6), tip];
    const s2 = limb(sp, [[0, w * 1.05], [.25, w * .85], [.36, w * 1.05], [.55, w * .78], [.68, w * .98], [.9, w * .7], [1, w * .62]]);
    // hooked claw
    const g = frame(tip, ang + (a + 14 + c * 42) * (o.flipY || 1), size, o.flipY || 1), cl = blob([g(-7, -8, 1), g(14, -10), g(33, 4), g(41, 24, 1), g(24, 12), g(6, 9), g(-6, 8, 1)]);
    P.wash(cl, { tone: 1.7, rough: .4, halo: 2, mott: .1 });
    P.wash(s2, { ch: 'V', tone: red, rough: 1, halo: 3, edge: .5, edgeR: 5, mott: .3 });
    P.stroke([f(2, w * .7), f(L * .33, w * .62 - 8), f(L * .66, w * .7 - 6 + c * 6), f(L * .93, w * .6 + 5 + c * 32)], [.8, 2.4, 1.6, .8], { tone: 1.1, dry: .1, detail: 1 });
    for (const q of [.36, .5, .68]) P.stroke([f(L * q, -w - 6 + c * 3), f(L * q + 4, -w * .1 - 6 + c * 3)], [1.5, .6], { tone: .9, detail: 1 });
  };
  P.wash(blob([F(-13, -11), F(4, -15), F(22, -9), F(24, 7), F(2, 11), F(-13, 9)]), { ch: 'V', tone: red, rough: 1, halo: 0, knock: 1, edge: .3, edgeR: 5 });
  toe(180 - (o.hind ?? 14), 40, 10, 1);
  toe(-spread, 84, 11.5); toe(spread * .95, 88, 11.5); toe(0, 98, 12.5);
}

function sabetLeg(P, hip, q, far) {
  const [ankle, foot] = ik(hip, q.at, SABET.tibia, SABET.tarsus * (q.fs || 1), q.bend ?? 1), k = far ? .62 : 1, ta = angOf(ankle, foot);
  const back = q.bend === -1 ? 1 : -1; // side on which the shaggy feathers hang
  // tarsus: bare scaled shank dipped in cinnabar
  const sh = limb([ankle, mix(ankle, foot, .5), foot], [[0, 15], [.08, 15], [.2, 9.5], [.8, 8.5], [.93, 12], [1, 13]]);
  const g = (x, y) => clamp(((x - ankle[0]) * (foot[0] - ankle[0]) + (y - ankle[1]) * (foot[1] - ankle[1])) / (SABET.tarsus ** 2));
  P.wash(sh, { tone: (x, y) => (far ? .3 : .16) * (1 - sstep(0, .45, g(x, y))) + .03, rough: 1.2, halo: 4, edge: .5, edgeR: 5 });
  P.wash(sh, { ch: 'V', tone: (x, y) => sstep(.12, .8, g(x, y)) * (far ? .8 : 1), knock: 0, rough: 1.2, edge: .25, edgeR: 5 });
  const T = frame(ankle, ta), L = len(ankle, foot);
  P.stroke([T(-6, 14), T(L * .2, 9.5), T(L * .6, 8.5), T(L * .96, 12)], [3.6, 2.2, 1.6, 2.8], { tone: 1.25 * k, dry: [0, .1, .35, .1], detail: 1 });
  P.stroke([T(6, -14), T(L * .22, -9.5), T(L * .7, -8.6)], [2.4, 1.2, .5], { tone: 1 * k, dry: .2, detail: 1 });
  for (let i = 0; i < 9; i++) { const x = L * (.12 + i * .092); P.stroke([T(x, -7), T(x + 4, 1), T(x, 7)], [.5, 1.3, .4], { tone: .8 * k, detail: 1 }); }
  sabetFoot(P, foot, q.ang ?? 0, { ...q, far });
  // feathered "breeches": one heavy wet stroke, breaking into dry tufts on the trailing side
  const A = frame(hip, angOf(hip, ankle)), D = len(hip, ankle), r = rng(far ? 21 : 12), s = back, la = angOf(hip, ankle);
  const br = blob([A(-46, -20 * s), A(-14, 60 * s), A(60, 68 * s), A(130, 50 * s), A(196, 27 * s), A(244, 17 * s), A(D + 6, 12 * s), A(D + 12, 0), A(D + 4, -12 * s), A(240, -15 * s), A(180, -29 * s), A(100, -54 * s), A(20, -66 * s), A(-34, -54 * s)]);
  P.wash(br, { tone: (x, y) => (1.3 + .3 * noise(x * .02, y * .02)) * k, rough: 2.5, halo: 5, edge: .25, mott: .18, dryAng: la, dryF: .2, dry: (x, y) => { const [u, v] = A.inv(x, y); return .42 * sstep(10, 60, v * -s) * sstep(-10, 90, u) + (far ? .12 : 0); } });
  for (let i = 0; i < 15; i++) { const t = .1 + i * .058, b = A(D * t, lerp(64, 9, sstep(.05, .95, t)) * s * .8); feather(P, b, la + s * (30 - i * 1.6) + (r() - .5) * 16, (92 - i * 3.6) * (.75 + r() * .5), 12 - i * .45, { tone: 1.35 * k, bend: -20 * s, halo: i % 3 ? 0 : 1.6, rachis: 0, dry: [0, .2, .45, .8] }); }
  for (let i = 0; i < 5; i++) { const y0 = lerp(-40, 44, i / 4), x0 = 6 + 34 * ((i * 7) % 3); P.stroke([A(x0, y0 * s), A(x0 + 76, y0 * .8 * s), A(x0 + 136, y0 * .42 * s)], [.4, 2.4, .3], { erase: far ? .22 : .5, dry: [.3, .45, .7] }); }
  return { ankle, foot };
}

function sabetWing(P, sh, q, far) {
  const [el, wr] = ik(sh, q.at, SABET.upper, SABET.fore, q.bend ?? 1), k = far ? .6 : 1, n = q.n ?? 8, fa = angOf(el, wr), ua = angOf(sh, el);
  const sec = q.sec ?? [fa + 90, fa + 60], sl = q.secL ?? [120, 165], f = q.fan, m = q.len ?? [190, 250], sd = Math.sign(Math.sin((sec[0] - fa) * D2R)) || 1;
  // sleeve: tertials and secondaries hang from the arm bones
  for (let i = 0; i < 4; i++) { const t = i / 4; feather(P, mix(sh, el, .25 + t * .7), lerp(sec[0] + (q.tert ?? 14), sec[0], t), sl[0] * (.72 + t * .24), 19, { tone: [.35 * k, .5 * k, 1.1 * k], bend: q.sb ?? 8, rachis: .35 }); }
  for (let i = 0; i < 7; i++) { const t = i / 6; feather(P, mix(el, wr, t * .97), lerp(sec[0], sec[1], t), lerp(sl[0], sl[1], t), 17.5, { tone: [.7 * k, 1.15 * k, 1.45 * k], bend: q.sb ?? 8, rachis: .45 }); }
  // primaries: long black pen quills
  for (let i = 0; i < n; i++) { const t = i / (n - 1), a = lerp(f[0], f[1], t), L = lerp(m[0], m[1], Math.sin(t * Math.PI * .72)); feather(P, polar(wr, a, 5), a, L, q.fw ?? 13.5, { tone: 1.5 * k, bend: q.fb ?? 10, dry: [0, .06, .25, .7] }); }
  // covert rows: pale dabs, larger to smaller, like roof tiles
  const at = t => t < .46 ? mix(sh, el, t / .46) : mix(el, wr, (t - .46) / .54);
  for (const [row, L, w, off, tn] of [[0, 74, 15, 6, .3], [1, 52, 13, 2, .13], [2, 34, 11, -5, .05]]) {
    const c = 11 - row; for (let i = 0; i < c; i++) {
      const t = (i + .4) / c * .93, base = polar(at(t), t < .46 ? ua - 90 * sd : fa - 90 * sd, -off), dir = lerp(lerp(sec[0] + 8, sec[1], t), (t > .85 ? (f[0] + f[1]) / 2 : sec[1]), sstep(.75, 1, t));
      feather(P, base, dir, L * lerp(1.15, .7, t), w * lerp(1.15, .8, t), { tone: [(far ? .3 : .02) + tn * .4, (far ? .35 : .05) + tn, (far ? .6 : .3) + tn * 1.6], halo: 2.6, rachis: 0, dry: [0, 0, .1, .3], rim: far ? .4 : 1.1, bend: 6 });
    }
  }
  // leading edge: a single calligraphic stroke, shoulder to wrist
  const e = (a, d, r) => polar(a, d - 90 * sd, r), le = [e(sh, ua, 24), e(mix(sh, el, .55), ua, 19), e(el, (ua + fa) / 2, 12), e(mix(el, wr, .5), fa, 11), e(wr, fa, 5), polar(wr, (f[0] + f[1]) / 2, 20)];
  P.stroke(le, [2.5, 9, 6.5, 8, 6, 1], { tone: 1.45 * k, dry: [.35, .05, .2, .1, .3], halo: 1.5, bristle: 4 });
  return { el, wr };
}

function sabetHead(P, at, ang, o) {
  const S = SABET.head * (o.size || 1), h = frame(at, ang, S, o.flipY || 1), op = o.open ?? 0;
  // crest: a fan of writing quills
  const c = o.crest || {}, n = 9, r = rng(3);
  for (let i = 0; i < n; i++) {
    const t = i / (n - 1), sp = (c.spread ?? 34) * 1.45, a = (c.ang ?? 200) + lerp(-sp, sp, t) * (o.flipY ?? 1), L = (c.len ?? 205) * (.68 + .42 * Math.sin(Math.PI * (.2 + t * .62))) * (i % 2 ? .82 : 1.1);
    feather(P, h(lerp(-8, -44, t), lerp(-37, 16, t)), a, L, 15.5, { bend: c.bend ?? 18, tone: [1.2, 1.35, 1.6], shape: [[0, .22], [.3, .26], [.55, .62], [.78, 1], [.92, .72], [1, .06]], dry: [0, 0, .28], halo: 2.4, rachis: .45 });
  }
  // lower mandible
  const m = frame(h(30, op > .15 ? 11 : 7), ang + op * 30 * (o.flipY || 1), S, o.flipY || 1);
  if (op > .15) { P.wash(blob([h(24, 4, 1), h(56, 4), m(34, 4), m(6, 14), h(20, 14)]), { ch: 'V', tone: 1.3, rough: .3, halo: 0 }); const tg = curve([m(2, 1), m(18, -3), m(33, -2)]); P.stroke(tg, [3 * S, 3.4 * S, .6], { ch: 'V', tone: 1.1, halo: 1 }); }
  P.wash(blob([m(-6, 0, 1), m(16, 1), m(35, 1, 1), m(28, 9), m(10, 14), m(-8, 12)]), { tone: .95, rough: .5, halo: 1.6, edge: .4, edgeR: 4 });
  // skull
  const sk = blob([h(-46, 8), h(-42, -17), h(-20, -36), h(10, -38), h(36, -28), h(44, -12), h(38, 9), h(24, 21), h(2, 29), h(-20, 40), h(-42, 42)]);
  P.wash(sk, { tone: .03, rough: 1.4, halo: 3, edge: .2, edgeR: 5 });
  P.clip(sk); P.stroke([h(-44, 34), h(-14, 24), h(20, 24)], [6 * S, 9 * S, 4 * S], { tone: [.5, .3, .15], dry: [.2, .1, .5], rim: .5, detail: 1 }); P.stroke([h(-40, -10), h(-22, -28), h(4, -34)], [5 * S, 6 * S, 3 * S], { tone: [.35, .2, .1], dry: [.1, .3, .6], rim: .4, detail: 1 }); P.clip(null);
  // cinnabar mask
  P.wash(blob([h(45, -17, 1), h(26, -30), h(2, -27), h(-14, -14), h(-27, 6, 1), h(-8, 9), h(8, 17), h(24, 18), h(39, 9, 1)]), { ch: 'V', tone: (x, y) => 1.12, rough: 1.4, halo: 0, edge: .5, edgeR: 7, mott: .4 });
  // hooked bill
  const bill = blob([h(37, -23, 1), h(52, -25), h(68, -17), h(79, -1), h(80, 18, 1), h(71, 8), h(60, 5), h(46, 8), h(30, 9, 1), h(37, -6)]);
  P.wash(bill, { tone: (x, y) => { const u = ((x - at[0]) * Math.cos(ang * D2R) + (y - at[1]) * Math.sin(ang * D2R)) / S; return .35 + 1.25 * sstep(42, 74, u); }, rough: .6, halo: 1.4, edge: .7, edgeR: 5 });
  P.stroke([h(42, -17), h(56, -18), h(67, -10)], [.5, 2.6, .5], { erase: .8 });
  P.stroke([h(16, 11), h(34, 9), h(52, 6), h(70, 8)], [.6, 2.2, 2.6, .6], { tone: 1.7, detail: 1 });
  P.stroke([h(47, -12), h(52, -11)], [1.2, 2.4], { tone: 1.6, detail: 1 });
  // eye
  const lid = o.lid ?? .35, ey = h(15, -11);
  P.wash(blob([h(1, -13), h(9, -21), h(20, -20), h(29, -10), h(19, -2), h(7, -3)]), { tone: .02, rough: 0, halo: 1.8, edge: 0, mott: 0 });
  P.wash(limb([h(17.5, -11.6), h(18, -11.2)], 7.2 * S * .82), { tone: 1.9, rough: 0, halo: 0, mott: 0 });
  P.wash(limb([h(20.4, -14), h(20.6, -14)], 1.9 * S), { tone: 0, rough: 0, halo: 0, mott: 0, detail: 1 });
  P.stroke([h(-9, -12), h(0, -14 + 0), h(9, -23 + lid * 12), h(22, -20 + lid * 14), h(36, -8 + lid * 6)], [.8, 3.4, 5.2, 5.6, 1.2], { tone: 1.9, rough: .05, detail: 1 });
  P.stroke([h(4, -4), h(16, 0), h(27, -7)], [.6, 2, .6], { tone: 1.7, detail: 1 });
  for (let i = 0; i < 4; i++) P.stroke([h(-1 + i * 4.5, -16 - i * 1.4), h(-13 + i * 5, -25 - i * 2), h(-20 + i * 6, -37 - i * 1.5)], [2.2, 1.7, .4], { tone: 1.8, detail: 1 });
  // ink contour
  P.stroke([h(38, -28), h(12, -39), h(-20, -37), h(-43, -16)], [1, 4.4, 3.4, 1.5], { tone: 1.4, dry: [.1, 0, .3], detail: 1 });
  P.stroke([h(26, 21), h(4, 30), h(-16, 41)], [.8, 3.2, .8], { tone: 1.2, dry: [0, .1, .5], detail: 1 });
}

function sabet(P, q) {
  const hip = q.hip, B = frame(hip, q.body, 1, q.flip || 1), sh = B(198, 2), sash = q.sash || {};
  const order = q.order || ['wingF', 'tail', 'legF', 'body', 'legN', 'sash', 'neck', 'head', 'wingN'];
  const part = {
    wingF: () => q.wingF && sabetWing(P, B(206, 22), q.wingF, true),
    wingN: () => q.wingN && sabetWing(P, sh, q.wingN, false),
    legF: () => sabetLeg(P, B(6, 20), q.legF, true),
    legN: () => sabetLeg(P, B(4, -2), q.legN, false),
    tail: () => {
      const t = q.tail || {}, a = t.ang ?? 150, b = t.bend ?? 20, o0 = B(-34, -10);
      for (let i = 0; i < 5; i++) feather(P, B(-26, -22 + i * 9), a + (i - 2) * 9, 135, 17, { tone: [.4, .8, 1.4], bend: b, rachis: .35 });
      for (const [d, L] of [[-5, 330 * (t.len || 1)], [5, 290 * (t.len || 1)]]) {
        const p = [o0, polar(o0, a + d, L * .33), polar(polar(o0, a + d, L * .33), a + d + b, L * .33)]; p.push(polar(p[2], a + d + b * 2, L * .34));
        P.stroke(p, [[0, 9], [.4, 11], [.8, 15], [.94, 12], [1, 1]], { tone: [[0, .35], [.62, .4], [.7, 1.5], [.86, 1.5], [.9, .1], [1, .1]], halo: 3, dry: [0, .1, .1] });
        P.stroke(p, [1, 1.4, 1.2, .4], { tone: 1, detail: 1, dry: .2 });
      }
    },
    body: () => {
      const b = blob([B(-46, -14), B(-8, -44), B(70, -64), B(160, -64), B(228, -42), B(262, -12), B(262, 26), B(214, 70), B(140, 84), B(56, 66), B(-20, 36)]);
      P.wash(b, { tone: .03, rough: 2.5, halo: 5, edge: .18, edgeR: 5 });
      P.clip(b); P.stroke([B(250, -34), B(170, -44), B(70, -42), B(-20, -24)], [16, 27, 25, 12], { tone: [.55, .75, .6, .5], dry: [.3, .12, .25, .1], rim: .5, bristle: 7, detail: 1 }); P.stroke([B(120, -10), B(60, 6), B(-10, 8)], [6, 20, 26], { tone: [.12, .3, .45], dry: [.6, .2, 0], rim: .5, detail: 1 }); P.clip(null);
      P.stroke([B(-20, 38), B(56, 68), B(140, 86), B(214, 72), B(250, 40)], [1, 4.5, 5.5, 3.5, 1], { tone: 1.3, dry: [.4, .1, 0, .2, .5], detail: 1 });
      P.stroke([B(-30, -36), B(70, -66), B(160, -66), B(230, -42)], [2, 5, 6, 2], { tone: 1.3, dry: [.1, .1, .3, .6], detail: 1 });
      const r = rng(4); for (let i = 0; i < 26; i++) { const p = [70 + r() * 165, -30 + r() * 95]; if (p[1] > 74 - Math.abs(p[0] - 140) * .3) continue; P.stroke([B(p[0] + 9, p[1] - 5), B(p[0], p[1]), B(p[0] + 7, p[1] + 7)], [.3, 1.7, .3], { tone: .55, detail: 1 }); }
    },
    sash: () => {
      const a = sash.ang ?? 120, bd = sash.bend ?? 25, kn = B(46, -56), L = sash.len ?? 260;
      for (const [d, l, w] of [[-9, L, 15], [11, L * .8, 13]]) { const p1 = polar(kn, a + d, l * .3), p2 = polar(p1, a + d + bd, l * .34), p3 = polar(p2, a + d - bd * .3, l * .36); P.stroke([kn, p1, p2, p3], [[0, 5], [.25, w * .8], [.65, w * 1.1], [1, w * .9]], { ch: 'V', tone: [1.2, 1, 1.1], dry: [0, .12, .4, 1], halo: 3, rough: .12, bristle: 5, butt: true }); }
      const band = curve([B(28, -60), B(24, 6), B(40, 70)], false).concat(curve([B(92, 82), B(76, 10), B(80, -66)], false));
      P.wash(band, { ch: 'V', tone: (x, y) => 1.08, rough: 1.6, halo: 3, edge: .5, edgeR: 7, dryF: .2 });
      for (const k of [.35, .66]) P.stroke([B(lerp(28, 80, k), -60), B(lerp(24, 76, k), 8), B(lerp(40, 92, k), 73)], [.6, 2.2, .6], { tone: .9, dry: .25, detail: 1 });
      P.stroke([B(28, -62), B(24, 6), B(40, 72)], [1.4, 3.4, 1.2], { tone: 1.3, dry: .15, detail: 1 }); P.stroke([B(80, -67), B(76, 10), B(92, 83)], [1, 2.6, 1], { tone: 1.2, dry: .2, detail: 1 });
      P.wash(blob([add(kn, [-20, -12]), add(kn, [2, -19]), add(kn, [19, -6]), add(kn, [14, 15]), add(kn, [-12, 16])]), { ch: 'V', tone: 1.2, rough: 1.5, halo: 2.5, edge: .5, edgeR: 5 });
      // the seal block on its cord
      const s0 = B(38, 48), sa = sash.seal ?? 80, s1 = polar(s0, sa, 62), s2 = polar(s0, sa, 116), nx = polar([0, 0], sa + 90, 19), cs = [add(s1, nx), add(s2, nx), sub(s2, nx), sub(s1, nx)];
      P.stroke([s0, mix(s0, s1, .5), s1], 2.4, { tone: 1.5 });
      P.wash(cs, { tone: 1.5, rough: .8, halo: 3, mott: .15 }); const m2 = mix(s1, s2, .74); P.wash([add(m2, nx), add(s2, nx), sub(s2, nx), sub(m2, nx)], { ch: 'V', tone: 1.25, rough: .5, halo: 0 });
      P.stroke([mix(add(s1, nx), sub(s1, nx), .75), mix(add(m2, nx), sub(m2, nx), .75)], 1.6, { erase: .6 });
    },
    neck: () => {
      const H = frame(q.head, q.headAng, SABET.head, q.hflip || 1), n0 = B(222, 6), a = H(-20, 10), nk = [n0, B(222 + (q.nk1 ?? 62), 4 + (q.nk1y ?? 0)), H(q.nk2 ? q.nk2[0] : -34, q.nk2 ? q.nk2[1] : 48), a];
      const s = limb(nk, [[0, 60], [.25, 44], [.6, 31], [1, 34]], [[0, 58], [.25, 42], [.6, 30], [1, 34]]);
      P.wash(s, { tone: .03, rough: 2, halo: 4, edge: .18, edgeR: 5 });
      const c = curve(nk, false, 6), off = (d, t0, t1) => { const o = []; for (let i = Math.floor(t0 * (c.length - 1)); i <= t1 * (c.length - 1); i += 2) { const p = c[Math.max(0, i - 1)], n = c[Math.min(c.length - 1, i + 1)], an = angOf(p, n), t = i / c.length; o.push(polar(c[i], an + 90 * Math.sign(d), Math.abs(d) * lerp(1.45, .85, sstep(0, .6, t)))); } return o; };
      P.clip(s); P.stroke(off((q.hflip || 1) * -22, 0, 1), [22, 17, 14, 12], { tone: [.3, .5, .4, .3], dry: [.4, .15, .2, .4], rim: .5, bristle: 6, detail: 1 }); P.clip(null);
      P.stroke(off(33, .02, .92), [1, 4.5, 4, 1.5], { tone: 1.3, dry: [.5, .1, 0, .2], detail: 1 });
      P.stroke(off(-34, .05, .9), [1, 5, 4.2, 1.5], { tone: 1.3, dry: [.4, .1, .15, .3], detail: 1 });
      for (let i = 0; i < 7; i++) { const t = .12 + i * .1; P.stroke(off((i % 2 ? 1 : -1) * (6 + (i * 5) % 13), t, t + .17), [.4, 2.6, .4], { tone: .6, dry: .3, detail: 1 }); }
      // ruff at the base of the neck
      for (let i = 0; i < 7; i++) { const t = i / 6; feather(P, B(238 - Math.abs(t - .5) * 10, lerp(-44, 54, t)), q.body + 180 + (q.flip || 1) * lerp(24, -24, t), 58, 12, { tone: [.12, .3, .6], bend: 0, halo: 3, rachis: 0, dry: [0, .1, .4] }); }
    },
    head: () => sabetHead(P, q.head, q.headAng, { open: q.open, lid: q.lid, crest: q.crest, flipY: q.hflip }),
  };
  for (const n of order) part[n]();
}
