'use strict';
// Fighter B - Ghanta, a water-buffalo ferrywoman who swings a drowned temple's bell on a mooring rope.
// Rig units: ground is y = 0, hump about 780 tall, faces +x.

const GHANTA = { thigh: 185, shin: 175, upper: 215, fore: 215, bell: 270 };

function rope(P, pts, w = 11, o = {}) {
  const c = curve(pts, false, 4);
  P.stroke(pts, w, { tone: o.tone ?? .1, halo: 3, rough: .06, rim: 5, butt: o.butt });
  let d = 0; const k = o.far ? .7 : 1;
  for (let i = 1; i < c.length - 1; i++) { d += len(c[i - 1], c[i]); if (d > w * 1.25) { d = 0; const a = angOf(c[i - 1], c[i + 1]); P.stroke([polar(c[i], a - 125, w * 1.05), polar(c[i], a - 100, w * .25), polar(c[i], a + 50, w * 1.05)], [.6, 2.3, .6], { tone: 1.2 * k, detail: 1 }); } }
}

function bell(P, top, ang, o = {}) {
  const S = o.size ?? 1, f = frame(top, ang, S), L = GHANTA.bell, m = o.mouth ?? .2, my = m * 60, lip = 142;
  // crown loop
  P.stroke([f(34, -30), f(4, -26), f(-14, 0), f(4, 26), f(34, 30)], [10 * S, 12 * S, 13 * S, 12 * S, 10 * S], { ch: 'G', tone: 1.5, halo: 3 }); P.stroke([f(34, -40), f(0, -36), f(-26, 0), f(-2, 34)], [1, 4, 5, 1], { tone: 1.2, detail: 1 });
  const lipPts = []; for (let i = 0; i <= 12; i++) { const a = Math.PI * i / 12; lipPts.push(f(L + Math.sin(a) * my, -Math.cos(a) * -lip)); }
  const side = curve([f(24, 34), f(34, 74), f(64, 96), f(130, 104), f(200, 114), f(246, 130), f(L, lip)], false), side2 = curve([f(L, -lip), f(246, -130), f(200, -114), f(130, -104), f(64, -96), f(34, -74), f(24, -34)], false);
  const body = side.concat(m > 0 ? lipPts : [], side2);
  P.wash(body, { ch: 'G', tone: (x, y) => { const [u, v] = f.inv(x, y); return .62 + .75 * sstep(20, 130, v * (o.shade ?? 1)) + .25 * sstep(40, 0, u) + .25 * (fbm(x * .02, y * .02) - .4); }, rough: 2, halo: 6, edge: .7, edgeR: 10, mott: .7 });
  P.clip(body);
  const band = (u, w, t, d) => { const k = u / L * my * .9, r = 150; P.stroke([f(u, -r), f(u + k * .75, -r * .6), f(u + k, 0), f(u + k * .75, r * .6), f(u, r)], w * S, { tone: t, dry: d, bristle: 3, detail: 1 }); };
  // wet shade, dry corrosion
  P.stroke([f(20, 70), f(120, 78), f(200, 88), f(L + 20, 112)], [20 * S, 30 * S, 34 * S, 36 * S].map(v => v), { tone: [.5, .7, .8, .9], dry: [.2, .1, .3, .45], detail: 1, bristle: 6 });
  P.stroke([f(40, -58), f(130, -62), f(230, -78)], [9 * S, 13 * S, 9 * S], { erase: .75, dry: [.3, .35, .6], bristle: 5 });
  band(62, 4.5, 1.3, .15); band(74, 1.6, 1.1, .2); band(176, 5, 1.3, .15); band(188, 1.8, 1.1, .2); band(236, 3, 1.2, .3);
  for (let r = 0; r < 3; r++) for (let i = -3; i <= 3; i++) { const u = 94 + r * 30, a = i * 24 * D2R, v = Math.sin(a) * (102 + r * 4), k = u / L * my * .9 * Math.cos(a), w = 8.5 * Math.cos(a) + 2; P.wash(limb([f(u + k - .5, v), f(u + k + .5, v)], w * S), { ch: 'G', tone: 1.7, rough: .4, halo: 1.6, detail: 1 }); P.stroke([f(u + k + 7, v - w * .8), f(u + k + 9, v), f(u + k + 5, v + w)], [.6, 3, .6], { tone: 1.4, detail: 1 }); }
  P.stroke([f(200, -8), f(222, 4), f(214, 26), f(230, 34)], [1, 4, 3, .6], { tone: 1.1, dry: .2, detail: 1 }); P.stroke([f(204, -44), f(228, -36)], [3.4, .8], { tone: 1.1, detail: 1 });
  P.clip(null);
  if (m > .3) { const e = []; for (let i = 0; i < 40; i++) { const a = i / 40 * TAU; e.push(f(L + Math.sin(a) * my * .86, Math.cos(a) * lip * .9)); } P.wash(e, { tone: 1.6, rough: 1, halo: 0, detail: 1 }); const c0 = f(L + my * .1, 0); P.wash(limb([f(L - 10, 0), f(L + my * .35, 6)], [15 * S, 22 * S]), { ch: 'G', tone: 1.2, halo: 3, rough: 1, detail: 1 }); }
  // contour
  P.stroke(side.map(p => p), [1.5, 6, 5, 7, 2], { tone: 1.5, dry: [.1, 0, .1, .2], detail: 1 }); P.stroke(side2, [1.5, 4, 3, 5, 1.5], { tone: 1.35, dry: [.3, .2, .4, .1], detail: 1 });
  if (m > 0) P.stroke(lipPts, [2, 5, 7, 5, 2], { tone: 1.5, dry: .1, detail: 1 });
}

function ghantaHand(P, at, ang, o = {}) {
  const S = o.size ?? 1.05, h = frame(at, ang, S, o.flip ?? 1), k = o.far ? .62 : 1, sk = 1.12 * k;
  const nail = (a, b, c, d) => P.wash(blob([a, b, c, d]), { tone: .1, rough: .4, halo: 1.5, rim: 1, edge: 1.4, edgeR: 3 });
  if (o.type === 'open') {
    P.wash(blob([h(-24, -38), h(30, -52), h(72, -44), h(78, 0), h(66, 42), h(20, 46), h(-24, 36)]), { tone: sk, rough: 2, halo: 4, edge: .4 });
    for (const [y, a, L] of [[-34, -24, 74], [0, -4, 84], [32, 18, 72]]) { const f = frame(h(58, y), ang + a * (o.flip ?? 1), S, o.flip ?? 1); P.wash(limb([f(-8, 0), f(L * .5, -7), f(L, 5)], [21 * S, 20 * S, 17 * S]), { tone: sk, rough: 1.5, halo: 3.5, edge: .4 }); nail(f(L - 12, -15), f(L + 22, -13), f(L + 30, 9), f(L - 6, 19)); P.stroke([f(8, -14), f(L * .5, -20), f(L * .8, -13)], [.5, 3, .5], { erase: .5, dry: .4 }); }
    const t = frame(h(4, 34), ang + 62 * (o.flip ?? 1), S, o.flip ?? 1); P.wash(limb([t(-8, 0), t(34, 4), t(62, -6)], [23 * S, 21 * S, 15 * S]), { tone: sk, rough: 1.5, halo: 3.5, edge: .4 }); nail(t(52, -16), t(80, -18), t(84, 0), t(58, 8));
    return;
  }
  // closed fist, knuckles forward, three thick fingers
  P.wash(blob([h(-26, -40), h(24, -58), h(74, -54), h(100, -22), h(98, 24), h(74, 54), h(20, 54), h(-24, 40)]), { tone: sk, rough: 2, halo: 5, edge: .4 });
  for (const [y, w] of [[-34, 21], [3, 22], [38, 19]]) { P.wash(limb([h(62, y - 3), h(98, y), h(96, y + 5), h(62, y + 9)], [w * .8 * S, w * S * .92, w * S * .85, w * .7 * S]), { tone: sk * 1.08, rough: 1.2, halo: 3, edge: .4 }); nail(h(42, y - 5), h(60, y - 10), h(66, y + 8), h(44, y + 13)); }
  P.wash(limb([h(8, 32), h(44, 48), h(76, 42)], [20 * S, 21 * S, 16 * S]), { tone: sk, rough: 1.5, halo: 3.5, edge: .4 }); nail(h(68, 31), h(92, 30), h(94, 46), h(70, 53));
  P.stroke([h(6, -44), h(40, -54), h(70, -46)], [.6, 4, .6], { erase: .55, dry: .4 });
}

function ghantaArm(P, sh, q, far) {
  const [el, wr] = ik(sh, q.at, GHANTA.upper, GHANTA.fore, q.bend ?? 1), k = far ? .6 : 1, ua = angOf(sh, el), fa = angOf(el, wr), sd = (q.bend ?? 1) > 0 ? 1 : -1;
  const U = frame(sh, ua), F = frame(el, fa), lu = len(sh, el), lf = len(el, wr);
  const up = limb([sh, mix(sh, el, .5), el], [[0, 92], [.45, 88], [.8, 66], [1, 62]], [[0, 88], [.45, 78], [.8, 66], [1, 62]]);
  P.wash(up, { tone: (x, y) => k * (lerp(.62, 1.45, sstep(-80, 10, U.inv(x, y)[1] * sd)) + .15 * noise(x * .02, y * .02)), rough: 3, halo: 6, edge: .3, mott: .3, dryAng: ua, dryF: .12, dry: (x, y) => { const v = U.inv(x, y)[1] * sd; return .3 * sstep(25, 85, v); } });
  const fo = limb([el, mix(el, wr, .4), wr], [[0, 62], [.28, 80], [.65, 62], [1, 46]], [[0, 62], [.28, 72], [.65, 58], [1, 44]]);
  P.wash(fo, { tone: (x, y) => k * (lerp(.55, 1.4, sstep(-70, 5, F.inv(x, y)[1] * sd)) + .15 * noise(x * .02, y * .02)), rough: 3, halo: 5, edge: .4, mott: .3, dryAng: fa, dryF: .12, dry: (x, y) => { const v = F.inv(x, y)[1] * sd; return .5 * sstep(20, 72, v); } });
  P.stroke([U(lu * .2, -42 * sd), U(lu * .55, -46 * sd), U(lu * .85, -26 * sd)], [1, 9, 1], { erase: far ? .3 : .7, dry: [.62, .5, .75], bristle: 13 });
  P.stroke([F(lf * .06, -30 * sd), F(lf * .32, -44 * sd), F(lf * .62, -28 * sd)], [1, 8, 1], { erase: far ? .3 : .7, dry: [.62, .5, .75], bristle: 13 });
  P.stroke([F(-14, 8 * sd), F(18, 22 * sd), F(34, 50 * sd)], [.6, 3.4, .6], { erase: .45, dry: .3 });
  // elbow tuft
  for (let i = 0; i < 5; i++) { const b = F(-20 + i * 12, 56 * sd); P.stroke([b, polar(b, fa + sd * 100, 22), polar(b, fa + sd * 128, 46 + (i * 13) % 20)], [7, 5, .5], { tone: 1.3 * k, dry: [0, .2, .7] }); }
  // mooring rope wound round the forearm
  for (let i = 0; i < (q.wraps ?? 4); i++) { const u = lf * (.56 + i * .105), w = lerp(70, 54, i / 3); rope(P, [F(u - 6, -w), F(u + 4, -w * .5), F(u + 7, 0), F(u + 4, w * .5), F(u - 4, w)], 9.5, { far, butt: true }); }
  const g = q.hand || {}; ghantaHand(P, polar(wr, fa, 14), fa + (g.ang ?? 0), { type: g.type, far, flip: g.flip ?? sd, size: g.size });
  return { el, wr, fist: polar(polar(wr, fa, 14), fa + (g.ang ?? 0), 55) };
}

function ghantaLeg(P, hip, q, far) {
  const [kn, ft] = ik(hip, [q.at[0], q.at[1]], GHANTA.thigh, GHANTA.shin, q.bend ?? -1), k = far ? .62 : 1, sa = angOf(kn, ft), T = frame(hip, angOf(hip, kn)), N = frame(kn, sa), F = frame(ft, q.ang ?? 0);
  P.wash(limb([hip, mix(hip, kn, .5), kn], [[0, 112], [.5, 104], [1, 70]], [[0, 112], [.5, 98], [1, 70]]), { tone: 1.2 * k, rough: 3, halo: 5, edge: .3, mott: .2 });
  P.wash(limb([kn, mix(kn, ft, .5), mix(kn, ft, .9)], [[0, 68], [.35, 66], [.8, 45], [1, 34]], [[0, 68], [.35, 70], [.8, 44], [1, 34]]), { tone: 1.2 * k, rough: 3, halo: 4, edge: .3, mott: .2, dryAng: sa, dryF: .13, dry: (x, y) => .5 * sstep(20, 70, N.inv(x, y)[1]) });
  P.stroke([N(-10, -40), N(40, -44), N(100, -26)], [1, 8, 1], { erase: far ? .3 : .7, dry: [.62, .5, .75], bristle: 13 });
  // cloven hoof
  P.wash(blob([F(-52, -8), F(-40, -34), F(20, -40), F(50, -20), F(64, 30, 1), F(-58, 30, 1), F(-58, 8)]), { tone: 1.45 * k, rough: 1.2, halo: 4, edge: .4 });
  P.wash(blob([F(20, -34), F(58, -26), F(86, 4), F(100, 30, 1), F(42, 30, 1), F(30, 0)]), { tone: 1.5 * k, rough: 1.2, halo: 3.5, edge: .4 });
  P.stroke([F(-34, -18), F(-40, 4), F(-44, 22)], [.6, 4, .6], { erase: .5, dry: .4 }); P.stroke([F(50, -16), F(70, 4), F(78, 20)], [.6, 4, .6], { erase: .6, dry: .3 });
  for (let i = 0; i < 9; i++) { const t = i / 8, b = F(lerp(-54, 50, t), -40 + Math.abs(t - .5) * 6); P.stroke([b, polar(b, 100 - t * 20, 22), polar(b, 112 - t * 44, 40 + (i * 17) % 14)], [[0, 2], [.3, 7.5], [.65, 5], [1, .4]], { tone: [.12 * k, .3 * k, .9 * k], halo: 1.6, dry: [0, .15, .6], rim: .8 }); }
  return { kn, ft };
}

function ghantaHorn(P, pts, w, far) {
  const c = curve(pts, false, 6), n = c.length, k = far ? .7 : 1, p = [[0, w], [.3, w * .88], [.65, w * .6], [.9, w * .24], [1, 1]], pr = prof(p);
  const s = limb(pts, p);
  P.wash(s, { tone: .1 * k, rough: 1.5, halo: 6, edge: .5, edgeR: 7 }); P.clip(s);
  P.stroke(c.map((q, i) => polar(q, angOf(c[Math.max(0, i - 1)], c[Math.min(n - 1, i + 1)]) + 90 * (far ? 1 : -1), pr(i / n) * .5)), [[0, w * .62], [.6, w * .42], [1, 3]], { tone: [.9 * k, 1.15 * k, 1.5 * k], dry: [.15, .2, .1], detail: 1, bristle: 5, rim: .4 });
  for (let i = 0; i < 13; i++) { const t = .05 + i * .057, j = Math.floor(t * n), q = c[j], a = angOf(c[Math.max(0, j - 1)], c[Math.min(n - 1, j + 1)]), r = pr(t) * 1.05; P.stroke([polar(q, a - 90, r), polar(q, a, 7), polar(q, a + 90, r)], [1, 3.6 - i * .15, 1], { tone: 1.2 * k, dry: .12, detail: 1 }); }
  P.stroke(c.slice(Math.floor(n * .72)), [[0, w * .5], [1, 3]], { tone: 1.4 * k, dry: [.75, .1, 0], detail: 1 });
  P.clip(null);
  const e = d => c.map((q, i) => polar(q, angOf(c[Math.max(0, i - 1)], c[Math.min(n - 1, i + 1)]) + d * 90, pr(i / n)));
  P.stroke(e(1), [1.5, 5, 4, 1.5], { tone: 1.45 * k, dry: [.3, 0, .15, 0], detail: 1 }); P.stroke(e(-1), [2, 4.5, 3, 1.5], { tone: 1.4 * k, dry: [0, .2, .3, 0], detail: 1 });
}

function ghantaHead(P, at, ang, o) {
  const S = o.size ?? 1.08, h = frame(at, ang, S, o.flipY ?? 1), op = o.open ?? 0, jaw = frame(h(-30, 30), ang + op * 20 * (o.flipY ?? 1), S, o.flipY ?? 1);
  const hr = o.horn ?? 0, H = frame(h(-30, -54), ang - 24 * (o.flipY ?? 1) + hr, S, o.flipY ?? 1);
  // far horn
  ghantaHorn(P, [H(34, 6), H(84, -56), H(112, -150), H(86, -252), H(24, -322)], 32 * S, true);
  // far ear
  P.wash(blob([h(-20, -58), h(-8, -96), h(24, -122), h(22, -84), h(8, -56)]), { tone: .75, rough: 2, halo: 3 });
  // jaw
  if (op > .1) P.wash(blob([h(40, 20), h(134, 24), jaw(166, 6), jaw(60, 24)]), { tone: 1.6, halo: 0, rough: 1 }); if (op > .1) { P.stroke([jaw(60, 6), jaw(110, -6), jaw(146, -6)], [5, 12 * S, 6], { tone: .35, rim: .5, halo: 1, detail: 1 }); for (let i = 0; i < 4; i++) P.wash(blob([jaw(118 + i * 11, 0, 1), jaw(120 + i * 11, -12), jaw(127 + i * 11, -12), jaw(128 + i * 11, 0, 1)]), { tone: .02, rough: .3, halo: 1.5, detail: 1 }); }
  P.wash(blob([jaw(-46, 0), jaw(40, 2), jaw(120, 0), jaw(158, -6), jaw(164, 12), jaw(132, 27), jaw(70, 28), jaw(10, 40), jaw(-46, 34)]), { tone: 1.05, rough: 2, halo: 3, edge: .3 });
  for (let i = 0; i < 11; i++) { const b = jaw(150 - i * 12, 22 + (i % 2) * 5), a = ang + op * 20 + lerp(70, 112, i / 10); P.stroke([b, polar(b, a, 30), polar(b, a + 14, 66 + (i * 23) % 34)], [[0, 1.5], [.3, 6.5], [.6, 4.5], [1, .4]], { tone: [.06, .12, .6], halo: 1.8, rim: 1.1, dry: [0, .1, .5] }); }
  // skull: one wet mass, dry along the cheek
  const sk = blob([h(-74, -60), h(-22, -78), h(24, -68), h(66, -46), h(112, -44), h(146, -30), h(160, 0), h(148, 28), h(118, 38), h(62, 32), h(20, 50), h(-34, 66), h(-84, 44), h(-104, -8)]);
  P.wash(sk, { tone: (x, y) => 1.22 + .2 * noise(x * .02, y * .02), rough: 2.4, halo: 6, edge: .3, mott: .2, dryAng: ang, dryF: .13, dry: (x, y) => .5 * sstep(20, 62, h.inv(x, y)[1]) * sstep(60, 0, h.inv(x, y)[0]) });
  // muzzle
  const mz = blob([h(104, -46), h(142, -36), h(164, -4), h(154, 28), h(122, 40), h(98, 24), h(94, -14)]);
  P.wash(mz, { tone: .3, rough: 1.4, halo: 2, edge: .6, edgeR: 7 }); P.clip(mz); P.stroke([h(100, 34), h(140, 30), h(164, 4)], [10, 13, 6], { tone: .7, dry: .15, rim: .5, detail: 1 }); P.clip(null);
  P.stroke([h(120, -10), h(128, -24), h(144, -20), h(146, -8), h(136, -4)], [2, 6, 7.5, 5, 1], { tone: 1.7, detail: 1 });
  P.stroke([h(158, 14), h(132, 25), h(98, 22), h(74, 36)], [1, 4, 4.4, 1], { tone: 1.7, detail: 1 }); P.stroke([h(150, 16), h(128, 19), h(100, 15)], [.5, 2, .5], { erase: .6 });
  // light left on the brow and nose bridge
  P.stroke([h(40, -52), h(74, -36), h(98, -34)], [1, 6, 1], { erase: .75, dry: [.3, .3, .6] }); P.stroke([h(-40, 40), h(0, 34), h(52, 14)], [2, 14, 2], { erase: .65, dry: [.65, .5, .75], bristle: 13 });
  for (let i = 0; i < 3; i++) P.stroke([h(66 + i * 11, -40 + i), h(63 + i * 11, -26), h(68 + i * 11, -12)], [.5, 2, .5], { erase: .6, dry: .3 });
  // eye: heavy lid, malachite iris
  P.wash(blob([h(6, -20), h(20, -32), h(38, -28), h(50, -12), h(34, -4), h(16, -6)]), { tone: .02, rough: .3, halo: 2, mott: 0 });
  P.wash(limb([h(31, -17), h(31.5, -17)], 10.5 * S), { ch: 'G', tone: 1.25, rough: 0, halo: 0, edge: .4, edgeR: 3 }); P.wash(limb([h(32, -17), h(32.5, -17)], 5 * S), { tone: 1.9, rough: 0, halo: 0 }); P.wash(limb([h(35, -20), h(35.5, -20)], 2 * S), { tone: 0, rough: 0, halo: 0 });
  P.stroke([h(-8, -24), h(10, -33), h(31, -28.5), h(58, -8)], [2, 9, 10, 2], { tone: 1.8, detail: 1 }); P.stroke([h(-10, -40), h(16, -51), h(42, -40)], [1, 5, 1], { erase: .8, dry: [.3, .2, .5] });
  P.stroke([h(8, -8), h(28, 2), h(48, -5)], [.6, 3, .6], { erase: .6 }); P.stroke([h(12, 4), h(28, 11), h(42, 6)], [.5, 2, .5], { erase: .5 });
  // near ear
  const e = frame(h(-70, -22), ang + 172 * (o.flipY ?? 1) + (o.ear ?? 0), S, -(o.flipY ?? 1)), er = blob([e(-14, -14), e(30, -34), e(86, -32), e(136, 4, 1), e(84, 26), e(26, 22), e(-10, 14)]);
  P.wash(er, { tone: 1.2, rough: 2, halo: 5, edge: .3, dryAng: e.ang, dryF: .14, dry: (x, y) => .55 * sstep(40, 130, e.inv(x, y)[0]) }); P.stroke([e(10, -2), e(60, -6), e(112, 0)], [2, 12, 2], { erase: .7, dry: [.2, .3, .6] }); 
  // near horn: half of the moon
  ghantaHorn(P, [H(-22, 10), H(-92, -24), H(-178, -92), H(-220, -196), H(-196, -310)], 40 * S, false);
  // forelock, gone white
  for (let i = 0; i < 12; i++) { const b = h(-52 + i * 7, -74 + (i % 3) * 4), a = ang + (o.flipY ?? 1) * lerp(96, 24, i / 11); P.stroke([b, polar(b, a, 26), polar(b, a + 12, 50 + (i * 19) % 26)], [[0, 1.5], [.3, 7.5], [.6, 5.5], [1, .4]], { tone: [.05, .1, .6], halo: 1.8, rim: 1.2, dry: [0, .1, .5] }); }
}

function ghanta(P, q) {
  const pe = q.pelvis, B = frame(pe, q.body, 1), S = GHANTA, swing = q.cape ?? 0, st = {};
  const order = q.order || ['tail', 'armF', 'legF', 'torso', 'legN', 'wrap', 'cape', 'armN', 'mantle', 'head', 'bell'];
  const shN = B(262, 26), shF = B(276, 128);
  const drawBell = () => { const b = q.bell; if (!b) return; const src = b.from === 'F' ? st.F : st.N; if (src && b.rope !== 0) rope(P, [src.fist, ...(b.via || []), polar(b.at, b.ang + 180, 14)], 10); bell(P, b.at, b.ang, b); };
  const capeTiers = top => {
    const r = rng(31 + top), back = q.body + 180;
    const tier = (n, u, L, w, t0, lo, hi, v0 = -178, v1 = 118) => { for (let i = 0; i < n; i++) { const t = (i + r() * .9) / n, c = B(u + 26 * Math.sin(t * Math.PI), lerp(v0, v1, t)), a = lerp(lo, hi, t) + swing * (1 - t * .4) + (r() - .5) * 12, l = L * (.78 + r() * .4) * (1 - .25 * t), m = polar(c, a - 14 * (1 - t), l * .4); P.stroke([c, m, polar(m, a + 6, l * .6)], [[0, w * .2], [.12, w * .7], [.45, w], [.8, w * .6], [1, .4]], { tone: [t0 * .5, t0, t0 * 1.6], dry: [.1, .3, .5, .85], halo: i % 3 ? 2.2 : 0, keepHalo: 1, bristle: 4, rough: .1, rim: .7 }); } };
    if (!top) { tier(36, 296, 340, 13, .55, back + 8, back - 40); tier(30, 330, 250, 12, .42, back + 14, back - 46); return; }
    tier(32, 338, 190, 12, .26, back + 20, back - 40, -176, 122); tier(26, 366, 115, 11, .14, back + 26, back - 54, -170, 110);
    rope(P, [B(384, -158), B(380, -80), B(366, 10), B(338, 96), B(306, 140)], 12, { butt: true });
  };
  const part = {
    bell: drawBell, bell0: () => bell(P, q.bell.at, q.bell.ang, q.bell), rope: () => rope(P, [st.N.fist, ...q.bell.via, polar(q.bell.at, q.bell.ang + 180, 14)], 10),
    tail: () => { const a = q.tail ?? 110, o0 = B(-40, -130), p1 = polar(o0, a + 50, 90), p2 = polar(p1, a, 110), p3 = polar(p2, a - 14, 60); P.stroke([o0, p1, p2, p3], [13, 9, 7, 7], { tone: 1.3, halo: 3 }); for (let i = 0; i < 9; i++) P.stroke([p3, polar(p3, a - 40 + i * 9, 44), polar(p3, a - 26 + i * 7, 96 + (i * 31) % 34)], [[0, 4], [.4, 10], [1, .5]], { tone: 1.35, dry: [0, .25, .8], halo: i % 3 ? 0 : 2 }); },
    armF: () => q.armF && (st.F = ghantaArm(P, shF, q.armF, true)), armN: () => q.armN && (st.N = ghantaArm(P, shN, q.armN, false)),
    legF: () => st.lF = ghantaLeg(P, B(6, 82), q.legF, true), legN: () => st.lN = ghantaLeg(P, B(0, -46), q.legN, false),
    torso: () => {
      const b = blob([B(-86, 0), B(-60, -132), B(40, -176), B(170, -212), B(296, -214), B(384, -142), B(410, -20), B(376, 110), B(280, 190), B(160, 214), B(30, 192), B(-62, 120)]);
      P.wash(b, { tone: (x, y) => 1.22 + .25 * noise(x * .012, y * .012), rough: 4, halo: 7, edge: .3, mott: .2, dryAng: q.body, dryF: .1, dry: (x, y) => .55 * sstep(120, 205, B.inv(x, y)[1]) });
      P.stroke([B(300, 60), B(250, 130), B(170, 150)], [2, 26, 2], { erase: .6, dry: [.65, .52, .8], bristle: 16 }); P.stroke([B(160, 90), B(90, 140), B(20, 130)], [2, 24, 2], { erase: .55, dry: [.65, .55, .8], bristle: 16 });
      P.stroke([B(-40, -120), B(100, -180), B(260, -205)], [3, 22, 4], { erase: .5, dry: [.65, .5, .8], bristle: 15 });
    },
    wrap: () => {
      const a = st.lN.kn, c = st.lF.kn, w = 92, hemB = [Math.min(a[0], c[0]) - w - 16, (a[0] < c[0] ? a : c)[1] + 34], hemF = [Math.max(a[0], c[0]) + w * .7, (a[0] < c[0] ? c : a)[1] + 26], mid = mix(hemB, hemF, .5), sw = q.wrapSwing ?? 0;
      const pts = [B(56, -178), B(40, -40), B(46, 100), B(60, 200), mix(B(0, 214), hemF, .4), add(hemF, [2, -34]), add(hemF, [-20, 4]), [mid[0] + 40, Math.max(hemB[1], hemF[1]) + 4], [mid[0] - 40, Math.max(hemB[1], hemF[1]) + 22], [hemB[0] + sw, hemB[1]], mix(B(-20, -200), [hemB[0] + sw, hemB[1]], .5)];
      const s = blob(pts); P.wash(s, { tone: .05, rough: 3, halo: 6, edge: .3, edgeR: 6 }); P.clip(s);
      const o0 = B(48, 0); P.stroke([B(40, -170), mix(B(0, -190), [hemB[0] + sw, hemB[1]], .6), [hemB[0] + sw + 20, hemB[1] + 60]], [16, 34, 40], { tone: [.4, .55, .4], dry: [.2, .1, .4], rim: .5, bristle: 7, detail: 1 });
      for (let i = 0; i < 6; i++) { const t = (i + .6) / 6.4, u = B(44, lerp(-150, 180, t)), v = mix([hemB[0] + sw, hemB[1] + 10], [hemF[0], hemF[1] + 10], t); P.stroke([u, add(mix(u, v, .5), [(i % 2 ? 12 : -14), 0]), add(v, [0, 40])], [1, 4 + (i % 3) * 3, 2], { tone: [1, .8, .5], dry: [.1, .25, .6], detail: 1 }); if (i % 2) P.stroke([add(u, [14, 10]), add(mix(u, v, .6), [30, 0]), add(v, [18, 50])], [4, 16, 14], { tone: [.3, .28, .15], dry: [.1, .3, .6], rim: .5, detail: 1 }); }
      const hem = [[hemB[0] + sw - 6, hemB[1] - 8], [mid[0] - 40, Math.max(hemB[1], hemF[1]) + 8], [mid[0] + 40, Math.max(hemB[1], hemF[1]) - 10], [hemF[0] + 4, hemF[1] - 12]]; P.stroke(hem, 12, { ch: 'G', tone: 1.15, dry: [.1, .2, .35], bristle: 5, detail: 1 });
      P.stroke([add(hemF, [-16, -30]), mix(B(0, 208), hemF, .4), B(60, 196)], [1, 5, 2], { tone: 1.3, dry: .2, detail: 1 }); P.clip(null); P.stroke([B(50, -182), mix(B(-20, -200), [hemB[0] + sw, hemB[1]], .5), [hemB[0] + sw, hemB[1]]], [2, 6, 2], { tone: 1.3, dry: .15, detail: 1 });
      rope(P, [B(62, -180), B(34, -60), B(38, 80), B(64, 210)], 13, { butt: true }); rope(P, [B(88, -186), B(60, -60), B(62, 80), B(90, 216)], 13, { butt: true });
      const kn = B(54, 96); rope(P, [kn, add(kn, [14, 46]), add(kn, [4 + sw * .3, 104])], 10); rope(P, [kn, add(kn, [-14, 40]), add(kn, [-22 + sw * .3, 78])], 10); P.wash(limb([add(kn, [-10, -6]), add(kn, [12, 6])], 19), { tone: .2, rough: 1.5, halo: 3, edge: .9, edgeR: 5 });
    },
    cape: () => capeTiers(0), mantle: () => capeTiers(1),
    head: () => ghantaHead(P, q.head, q.headAng, q),
  };
  for (const n of order) part[n]();
}
