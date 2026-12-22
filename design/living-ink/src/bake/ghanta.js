'use strict';
// Ghanta, the ferrywoman. The open hand and the horns come from the proposal's painter; everything else is painted here.
// Limbs are two rigid parts each, laid along +x from the upper joint, so a thick arm never folds at the elbow.

const GHANTA_PARTS = (() => {
  const G = { ch: 'G' };

  // Twisted straw cord, its half-width a profile. Its ends are round, never cut.
  function twist(P, pts, w, o = {}) {
    const c = curve(pts, false, 2), W = prof(w), cum = [0]; for (let i = 1; i < c.length; i++) cum.push(cum[i - 1] + len(c[i - 1], c[i]));
    const tot = cum[c.length - 1]; P.stroke(pts, w, { tone: o.tone ?? .1, halo: o.halo ?? 3, rough: .05, rim: 6 });
    for (let i = 1, d = 0; i < c.length - 1; i++) { const r = W(cum[i] / tot); d += cum[i] - cum[i - 1]; if (d < r * (o.pitch ?? 1.2) || r < 2) continue; d = 0; const a = angOf(c[i - 1], c[i + 1]); P.stroke([polar(c[i], a - 125, r), polar(c[i], a - 100, r * .25), polar(c[i], a + 50, r)], [.5, o.line ?? 2.2, .5], { tone: 1.25, detail: 1 }); }
  }
  // Short light hairs that give the hide its grain. area: x0, x1, y0, y1.
  const hide = (P, n, seed, [x0, x1, y0, y1], a, L, k = .5) => hairs(P, scatter(n, seed, r => [lerp(x0, x1, r()), lerp(y0, y1, Math.pow(r(), 1.3)), (r() - .5) * 18, .6 + r() * .7]), a, L, { erase: k, w: 1.2 });

  function torso(P) {
    const b = blob([[-86, 0], [-60, -132], [40, -176], [170, -212], [296, -214], [384, -142], [410, -20], [376, 110], [280, 190], [160, 214], [30, 192], [-62, 120]]);
    P.wash(b, { tone: (x, y) => 1.2 + .25 * noise(x * .012, y * .012), rough: 4, halo: 7, edge: .3, mott: .2, dryF: .1, dry: (x, y) => .55 * sstep(120, 205, y) });
    P.clip(b);
    // belly folds, ribs and old rope scars picked out with a dry brush
    for (const [p, w, k] of [[[[300, 60], [250, 130], [170, 150]], 26, .6], [[[160, 90], [90, 140], [20, 130]], 24, .55], [[[-40, -120], [100, -180], [260, -205]], 22, .5], [[[120, 40], [70, 96], [0, 100]], 13, .5], [[[330, 0], [300, 60], [250, 90]], 13, .5]]) P.stroke(p, [2, w, 2], { erase: k, dry: [.65, .52, .8], bristle: 16 });
    for (let i = 0; i < 4; i++) P.stroke([[196 + i * 17, 150 - i * 5], [206 + i * 17, 176 - i * 4], [201 + i * 17, 198 - i * 4]], [.6, 3, .6], { erase: .7, dry: .25 });
    P.clip(null);
  }


  function upperArm(P) {
    const s = limb([[0, 0], [110, 0], [215, 0]], [[0, 90], [.42, 90], [.8, 68], [1, 60]], [[0, 88], [.45, 80], [.8, 66], [1, 60]]);
    P.wash(s, { tone: (x, y) => lerp(.62, 1.45, sstep(-82, 0, y)), rough: 1.6, halo: 5, edge: .5, edgeR: 7, mott: .22 }); P.clip(s);
    P.stroke([[30, -44], [104, -60], [182, -38]], [1, 13, 1], { erase: .62, dry: [.5, .34, .7], bristle: 9 }); P.stroke([[62, 34], [120, 46], [188, 26]], [.8, 4, .8], { erase: .4, dry: .35 });
    hide(P, 26, 3, [20, 180, -74, 10], 8, 26); P.clip(null);
  }

  function forearm(P) {
    // the elbow is at the origin and points to +y; the rope is wound over the wrist
    furEdge(P, [[34, 62], [2, 62], [-36, 46]], 8, 40, 8, -52, { seed: 5, curl: -14 });
    const L = [[0, 60], [.3, 78], [.66, 60], [1, 46]], R = [[0, 60], [.3, 72], [.66, 57], [1, 44]], s = limb([[0, 0], [100, 0], [215, 0]], L, R);
    P.wash(s, { tone: (x, y) => lerp(.58, 1.45, sstep(-72, 0, y)), rough: 1.6, halo: 5, edge: .5, edgeR: 7, mott: .22 }); P.clip(s);
    P.stroke([[4, -30], [66, -54], [124, -40]], [1, 12, 1], { erase: .62, dry: [.5, .34, .7], bristle: 9 }); P.stroke([[-34, 16], [-6, 34], [34, 40]], [.8, 4, .8], { erase: .5, dry: .3 }); P.stroke([[40, 26], [84, 38], [124, 28]], [.8, 3.4, .8], { erase: .4, dry: .35 });
    hide(P, 20, 8, [0, 120, -66, 14], 8, 24); P.clip(null);
    const l = prof(L), r = prof(R);
    for (let i = 0; i < 4; i++) { const u = 134 + i * 20, t = u / 215, a = l(t) + 3, b = r(t) + 3; twist(P, [[u - 9, -a], [u + 3, -a * .5], [u + 7, 0], [u + 3, b * .5], [u - 7, b]], [[0, 7], [.2, 10.5], [.8, 10.5], [1, 7]]); }
    twist(P, [[126, -20], [162, 4], [208, 16]], [[0, 5], [.2, 8], [.8, 8], [1, 5]]);
  }

  function thigh(P) {
    const s = limb([[-10, 0], [90, 0], [185, 0]], [[0, 106], [.5, 100], [1, 68]], [[0, 106], [.5, 96], [1, 68]]);
    P.wash(s, { tone: (x, y) => lerp(.72, 1.4, sstep(-90, -10, y)), rough: 1.6, halo: 5, edge: .4, edgeR: 7, mott: .2 }); P.clip(s);
    P.stroke([[60, -58], [120, -64], [178, -40]], [1, 12, 1], { erase: .6, dry: [.5, .34, .7], bristle: 9 }); hide(P, 18, 12, [70, 180, -76, 20], 6, 26); P.clip(null);
  }

  function shin(P) {
    // hock hair, behind
    furEdge(P, [[112, 40], [132, 38], [150, 34]], 5, 34, 8, 18, { seed: 9, curl: 14 });
    const s = limb([[0, 0], [80, 0], [175, 0]], [[0, 66], [.34, 60], [.7, 40], [.88, 38], [1, 24]], [[0, 66], [.34, 64], [.7, 41], [.88, 38], [1, 24]]);
    P.wash(s, { tone: (x, y) => lerp(.66, 1.42, sstep(-62, -4, y)), rough: 1.4, halo: 5, edge: .5, edgeR: 6, mott: .2 }); P.clip(s);
    P.stroke([[-20, -32], [36, -42], [104, -24]], [1, 10, 1], { erase: .62, dry: [.5, .34, .7], bristle: 8 }); P.stroke([[-14, 10], [6, 26], [2, 44]], [.6, 3.4, .6], { erase: .5, dry: .25 }); hide(P, 14, 15, [10, 110, -48, 16], 6, 22); P.clip(null);
    // bronze anklet: a ring round the shin, so it stays square to the leg whatever the foot does
    const ring = [[101, -45], [108, -29], [111, 0], [108, 29], [101, 45]];
    P.stroke(ring, [[0, 6], [.15, 9], [.5, 10], [.85, 9], [1, 6]], { ch: 'G', tone: [1.3, .8, .7, 1.1, 1.5], halo: 3.4, rough: .04, rim: .9 });
    P.stroke([[99, -33], [104, -12], [105, 10]], [.6, 2.8, .6], { erase: .75 }); P.stroke([[108, -42], [117, -14], [117, 14], [108, 42]], [.8, 2.6, 2.6, .8], { tone: 1.3, detail: 1 });
    for (const y of [-22, 2, 26]) P.wash(limb([[111 - Math.abs(y) * .1, y], [111.5 - Math.abs(y) * .1, y]], 3.4), { tone: 1.3, rough: 0, halo: 0, detail: 1 });
  }

  function hoof(P) {
    // Cloven hoof in a straw sandal. The ankle is the origin, the sole ends at y = 33. The top is round, so the shin can turn on it.
    P.wash(blob([[34, -30], [62, -22], [90, 2], [104, 20, 1], [58, 22, 1], [38, 4]]), { tone: .95, rough: .7, halo: 3, edge: .5, edgeR: 5 });
    P.stroke([[70, -12], [86, 4], [94, 16]], [.6, 3.4, .6], { erase: .6, dry: .2 });
    const near = blob([[-45, -18], [-30, -41], [2, -49], [32, -39], [58, -12], [80, 21, 1], [-48, 21, 1], [-54, 2]]);
    P.wash(near, { tone: 1.4, rough: .8, halo: 4, edge: .4 }); P.clip(near);
    // the horn of the hoof is paler than the hide
    P.wash(blob([[-60, 0], [-20, -7], [24, -14], [56, -20], [96, 30, 1], [-60, 30, 1]]), { tone: x => lerp(.95, .42, sstep(-50, 60, x)), rough: .8, halo: 2.2, edge: .7, edgeR: 5, mott: .2 });
    for (const [x, y, d] of [[-34, 0, -4], [-8, -5, 2], [20, -9, 10], [44, -13, 18]]) P.stroke([[x, y], [x + d * .6, y + 13], [x + d, 22]], [.4, 1.7, .5], { tone: 1.1, detail: 1 });
    P.clip(null);
    for (let i = 0; i < 9; i++) { const t = i / 8, b = [lerp(-50, 46, t), lerp(-12, -26, t) - Math.sin(t * Math.PI) * 9]; P.stroke([b, polar(b, 104 - t * 34, 9), polar(b, 112 - t * 50, 19 + (i * 7) % 6)], [[0, 2], [.35, 6], [1, .4]], { tone: 1.35, dry: [0, 0, .4] }); }
    // sandal: two cords round the top of the hoof, a loop to the toe and one to the heel, then the plaited sole
    twist(P, [[-48, 20], [-55, 4], [-49, -12]], 4.4, { line: 1.5, halo: 2 }); twist(P, [[50, 20], [44, 2], [28, -18]], 4.8, { line: 1.6, halo: 2.2 });
    twist(P, [[-52, -6], [-16, -13], [22, -20], [52, -21]], [[0, 3.5], [.15, 5], [.85, 5], [1, 3.5]], { line: 1.6, halo: 2 }); twist(P, [[-50, -17], [-16, -25], [18, -31], [44, -31]], [[0, 3.5], [.15, 5], [.85, 5], [1, 3.5]], { line: 1.6, halo: 1.4 });
    twist(P, [[-60, 24], [0, 25.5], [70, 25], [107, 18]], [[0, 5], [.08, 7.4], [.86, 7.4], [1, 4]], { line: 2, halo: 2.6 });
    P.wash(limb([[27, -23], [28, -23]], 8), { ch: 'G', tone: (x, y) => .8 + .6 * sstep(-28, -16, y), rough: .3, halo: 2, edge: .7, edgeR: 3 }); P.stroke([[23, -27], [27, -29], [31, -27]], [.4, 1.6, .4], { erase: .85 });
  }

  function fist(P) {
    // the back of a hand closed on a rope: thumb over the top, three fingers with horn on their knuckles
    const S = 1.05, h = frame([0, 0], 0, S), horny = p => P.wash(blob(p.map(([x, y]) => h(x, y))), { tone: .09, rough: .3, halo: 1.6, rim: 1, edge: 1.3, edgeR: 3 });
    P.wash(limb([h(14, -36), h(48, -54), h(84, -48)], [20 * S, 18 * S, 14 * S]), { tone: 1.1, rough: 1, halo: 3.4, edge: .4 }); horny([[76, -60], [94, -59], [100, -46], [80, -38]]);
    for (const [y, w, x] of [[34, 18, 90], [2, 20.5, 98], [-30, 20, 95]]) { P.wash(limb([h(40, y), h(74, y - 2), h(x, y + 3)], [w * S, w * S, w * .82 * S]), { tone: (X, Y) => lerp(.7, 1.45, sstep(y - 16, y + 8, Y)), rough: .8, halo: 3.2, edge: .5, edgeR: 5 }); horny([[x - 15, y - 13], [x + 3, y - 13], [x + 11, y + 1], [x + 2, y + 13], [x - 13, y + 10], [x - 18, y - 2]]); }
    const s = blob([h(-28, -40), h(8, -54), h(44, -50), h(62, -30), h(60, 2), h(56, 38), h(36, 52), h(4, 52), h(-28, 40)]);
    P.wash(s, { tone: (x, y) => lerp(.68, 1.45, sstep(-52, 2, y)), rough: 1.2, halo: 3.6, edge: .5, edgeR: 6, mott: .2 }); P.clip(s);
    for (const [y, d] of [[-28, -6], [2, 0], [30, 6]]) P.stroke([h(-4, y - d), h(26, y - d * .3), h(52, y)], [.6, 4, .8], { erase: .5, dry: [.4, .25, .4] });
    hide(P, 14, 21, [-20, 50, -46, 10], 4, 16); P.clip(null);
  }

  function castBell(P, top, ang, o = {}) {
    const S = o.size ?? 1, f = frame(top, ang, S), L = 270, m = o.mouth ?? .2, my = m * 60, lip = 142;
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
    band(62, 4.5, 1.3, .15); band(74, 1.6, 1.1, .2); band(176, 5, 1.3, .15); band(188, 1.8, 1.1, .2); band(240, 3, 1.2, .15);
    for (let r = 0; r < 3; r++) for (let i = -3; i <= 3; i++) { const u = 94 + r * 30, a = i * 24 * D2R, v = Math.sin(a) * (102 + r * 4), k = u / L * my * .9 * Math.cos(a), w = 8.5 * Math.cos(a) + 2; P.wash(limb([f(u + k - .5, v), f(u + k + .5, v)], w * S), { ch: 'G', tone: 1.7, rough: .4, halo: 1.6, detail: 1 }); P.stroke([f(u + k + 7, v - w * .8), f(u + k + 9, v), f(u + k + 5, v + w)], [.6, 3, .6], { tone: 1.4, detail: 1 }); }
    // river scales cast round the skirt of the bell, the same as on her hem
    for (let i = -4; i <= 4; i++) { const a = i * 19 * D2R, k = my * .72 * Math.cos(a), g = Math.cos(a) * .85 + .15, v = Math.sin(a) * 122; for (const [q, w] of [[17, 3], [10, 2.4], [3.5, 2]]) P.stroke([f(228 + k, v - q * g), f(228 + k - q * .75, v - q * .7 * g), f(228 + k - q * 1.05, v), f(228 + k - q * .75, v + q * .7 * g), f(228 + k, v + q * g)], w, { tone: 1.15, dry: .06, detail: 1 }); }
    
    P.clip(null);
    if (m > .3) { const e = []; for (let i = 0; i < 40; i++) { const a = i / 40 * TAU; e.push(f(L + Math.sin(a) * my * .86, Math.cos(a) * lip * .9)); } P.wash(e, { tone: 1.6, rough: 1, halo: 0, detail: 1 }); P.clip(e); P.stroke([f(L + 1, -lip * .8), f(L - my * .62, 0), f(L + 1, lip * .8)], [1, 5, 1], { ch: 'G', erase: .5, detail: 1 }); P.wash(limb([f(L - 20, 0), f(L + my * .2, 0)], [13 * S, 24 * S]), { ch: 'G', tone: (x, y) => .8 + .7 * sstep(-14, 20, f.inv(x, y)[1]), halo: 2.6, rough: .6, edge: .5, edgeR: 4, detail: 1 }); P.clip(null); }
    // contour
    P.stroke(side.map(p => p), [1.5, 6, 5, 7, 2], { tone: 1.5, dry: [.1, 0, .1, .2], detail: 1 }); P.stroke(side2, [1.5, 4, 3, 5, 1.5], { tone: 1.35, dry: [.3, .2, .4, .1], detail: 1 });
    if (m > 0) P.stroke(lipPts, [2, 5, 7, 5, 2], { tone: 1.5, dry: .1, detail: 1 });
    // the mooring rope is made fast to the crown
    for (const v of [-9, 7]) twist(P, [f(-34, v - 3), f(-16, v + 1), f(8, v + 4)], [[0, 5], [.25, 7.5], [.8, 7.5], [1, 5]], { line: 1.8 });
  }

  // The horn ends in a point, not in a cut.
  function horn(P, pts, w, far) {
    const c = curve(pts, false, 6), n = c.length, a = angOf(c[n - 6], c[n - 1]);
    ghantaHorn(P, pts, w, far); P.stroke([c[Math.floor(n * .86)], c[n - 4], polar(c[n - 1], a, 16)], [[0, w * .24], [.6, w * .13], [1, .3]], { tone: 1.5 * (far ? .8 : 1) });
  }

  function buffaloHead(P, at, ang, o) {
    const S = o.size ?? 1.08, h = frame(at, ang, S, o.flipY ?? 1), op = o.open ?? 0, jaw = frame(h(-30, 30), ang + op * 20 * (o.flipY ?? 1), S, o.flipY ?? 1);
    const hr = o.horn ?? 0, H = frame(h(-30, -54), ang - 24 * (o.flipY ?? 1) + hr, S, o.flipY ?? 1);
    // far horn
    horn(P, [H(34, 6), H(84, -56), H(112, -150), H(86, -252), H(24, -322)], 32 * S, true);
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
    P.stroke([h(40, -52), h(74, -36), h(98, -34)], [1, 6, 1], { erase: .75, dry: [.3, .3, .6] }); P.stroke([h(-40, 40), h(0, 34), h(52, 14)], [1, 9, 1], { erase: .5, dry: [.45, .3, .6], bristle: 5 });
    for (let i = 0; i < 3; i++) P.stroke([h(66 + i * 11, -40 + i), h(63 + i * 11, -26), h(68 + i * 11, -12)], [.5, 2, .5], { erase: .6, dry: .3 });
    // eye: heavy lid, malachite iris
    P.wash(blob([h(3, -20), h(18, -34), h(39, -31), h(56, -12), h(38, -3), h(16, -5)]), { tone: .02, rough: .3, halo: 2, mott: 0 });
    P.wash(limb([h(31, -17), h(31.5, -17)], 10.5 * S), { ch: 'G', tone: 1.25, rough: 0, halo: 0, edge: .4, edgeR: 3 }); P.wash(limb([h(32, -17), h(32.5, -17)], 5 * S), { tone: 1.9, rough: 0, halo: 0 }); P.wash(limb([h(35, -20), h(35.5, -20)], 2 * S), { tone: 0, rough: 0, halo: 0 });
    P.stroke([h(-10, -27), h(9, -35), h(35, -28.5), h(63, -7)], [2, 8, 9.5, 1.8], { tone: 1.8, detail: 1 }); P.stroke([h(-10, -40), h(16, -51), h(42, -40)], [1, 5, 1], { erase: .8, dry: [.3, .2, .5] });
    P.stroke([h(8, -8), h(28, 2), h(48, -5)], [.6, 3, .6], { erase: .6 }); P.stroke([h(12, 4), h(28, 11), h(42, 6)], [.5, 2, .5], { erase: .5 });
    // near ear
    const e = frame(h(-62, -4), ang + 134 * (o.flipY ?? 1) + (o.ear ?? 0), S, -(o.flipY ?? 1)), er = blob([e(-14, -12), e(26, -32), e(78, -34), e(142, 6, 1), e(88, 28), e(30, 24), e(-10, 14)]);
    P.wash(er, { tone: 1.2, rough: 2, halo: 5, edge: .3, dryAng: e.ang, dryF: .14, dry: (x, y) => .3 * sstep(70, 140, e.inv(x, y)[0]) }); P.wash(blob([e(16, -6), e(58, -18), e(116, 2), e(70, 14), e(28, 10)]), { tone: .3, rough: 1, halo: 0, knock: .9, edge: .5, edgeR: 6 }); for (let i = 0; i < 5; i++) P.stroke([e(6 + i * 9, 12 - i * 5), e(40 + i * 12, 4 - i * 3), e(74 + i * 9, 2)], [.8, 4, .4], { tone: 1.3, dry: [0, .1, .5], detail: 1 });
    // near horn: half of the moon
    horn(P, [H(-22, 10), H(-92, -24), H(-178, -92), H(-220, -196), H(-196, -310)], 40 * S, false);
    // forelock, gone white
    for (let i = 0; i < 13; i++) { const b = h(-56 + i * 6.2, -74 + (i % 3) * 4), a = ang + (o.flipY ?? 1) * lerp(100, 34, i / 12); P.stroke([b, polar(b, a, 26), polar(b, a + 12, 52 - i * 1.3 + (i * 19) % 22)], [[0, 1.5], [.3, 7.5], [.6, 5.5], [1, .4]], { tone: [.05, .1, .6], halo: 1.8, rim: 1.2, dry: [0, .1, .5] }); }
  }

  function head(P, o) {
    buffaloHead(P, [0, 0], 0, { open: o.open || 0, ear: o.ear || 0 });
    const S = 1.08, h = (x, y) => [x * S, y * S];
    // drowned-temple ring: out of the nostril, round the lip and back under the muzzle
    P.stroke([h(140, -11), h(156, 0), h(166, 24), h(157, 47), h(140, 52), h(130, 42)], [[0, 2.6], [.2, 5.4], [.6, 6.8], [.85, 5], [1, 1.6]], { ch: 'G', tone: [1.2, .8, 1, 1.4], halo: 2.6, rim: .7 }); P.stroke([h(156, 6), h(161, 22), h(156, 38)], [.5, 2, .5], { erase: .8 });
    // old scar across the bridge
    P.stroke([h(84, -46), h(74, -20), h(82, 8)], [.8, 3.4, .6], { erase: .85, dry: .12 }); for (const y of [-34, -20, -6]) P.stroke([h(70, y), h(88, y - 5)], [.5, 1.8, .5], { erase: .8 });
    if (o.eye) {
      P.wash(blob([h(-14, -40), h(16, -46), h(52, -36), h(64, -8), h(40, 6), h(4, 0)]), { tone: 1.3, rough: 1, halo: 0 });
      if (o.eye === 'pain') P.stroke([h(4, -36), h(46, -18), h(6, -2)], [1.4, 6, 1.4], { erase: .93 }); else P.stroke([h(2, -20), h(26, -10), h(54, -18)], [1.4, 5, 1.4], { erase: .9 });
    }
    // mooring rope lashed round the near horn
    const H = frame(h(-30, -54), -24, S);
    for (const [x, y, r] of [[-130, -49, 38], [-146, -62, 37], [-161, -76, 36]]) { const c = H(x, y), a = -24 + 222; twist(P, [polar(c, a + 90, r), polar(c, a, 9), polar(c, a - 90, r)], [[0, 6], [.2, 9.5], [.8, 9.5], [1, 6]]); }
  }
  const headPart = (name, o) => ({ name, x0: -440, x1: 215, y0: -470, y1: 175, s: 1, draw: P => head(P, o) });

  const straw = (t0, seed) => P => P.stroke([[-6, 0], [110, -6 + seed % 3 * 5], [200, 3], [300, 0]], [[0, 3], [.12, 9], [.45, 13], [.8, 8], [1, .4]], { tone: [t0 * .6, t0, t0 * 1.6], dry: [.08, .26, .45, .85], halo: 2.4, keepHalo: 1, bristle: 4, rough: .1, rim: .8, seed: seed * 7.3 });


  function skirt(P) {
    // unit cloth: x across the belt (back to front), y down to the hem
    const W = 400, H = 246, box = [[0, 0, 1], [W, 0, 1], [W, H - 10, 1], [W * .75, H - 3], [W * .5, H], [W * .25, H - 3], [0, H - 10, 1]];
    P.wash([[-5, 2, 1], [W + 5, 2, 1], [W + 5, H - 5, 1], [W * .75, H + 3], [W * .5, H + 6], [W * .25, H + 3], [-5, H - 5, 1]], { tone: 0, rough: .5, halo: 0 });
    P.wash(box, { tone: x => lerp(.2, .035, sstep(0, 150, x)) + .1 * sstep(330, 400, x), rough: .8, halo: .2, edge: .3, edgeR: 6 }); P.clip(box);
    // pleats: a wet fold line and the shade it throws, closer together toward the back
    for (const [x, q, k] of [[34, -8, 1.3], [84, 6, 1.1], [142, -7, 1], [204, 8, .9], [262, -8, .9], [318, 8, .8], [362, -5, .9]]) {
      P.stroke([[x + 13, -6], [x + 17 + q, 120], [x + 22 + q * .3, 262]], [5, 13, 19], { tone: [.5 * k, .34 * k, .22 * k], dry: [.05, .16, .34], rim: .4, bristle: 6, detail: 1 });
      P.stroke([[x, -4], [x + q, 110], [x + q * .3, 262]], [1.4, 5, 3], { tone: 1.3, dry: [.05, .12, .3], detail: 1 });
    }
    // river scales over a malachite hem
    for (let r = 0; r < 2; r++) for (let i = -1; i < 12; i++) { const x = 18 + i * 36 + r * 18, y = 178 + r * 17; P.wash(limb([[x, y + 13], [x + .5, y + 13]], 18), { tone: .03, rough: .3, halo: 0, detail: 1 }); for (const [q, w] of [[16.5, 2.6], [10, 2.2], [4, 2]]) P.stroke([[x - q, y + 14], [x - q * .7, y + 14 - q * .72], [x, y + 14 - q], [x + q * .7, y + 14 - q * .72], [x + q, y + 14]], w, { ch: 'G', tone: 1.1, dry: .05, detail: 1 }); }
    const hem = [[-4, 212], [W * .5, 221], [W + 4, 212]], low = d => hem.map(([x, y]) => [x, y + d]);
    P.stroke(low(5), 13, { ch: 'G', tone: [1.15, .95, 1.1], dry: [.05, .1, .14], bristle: 5, cover: .95, detail: 1 }); P.stroke(low(-9), 2.2, { tone: 1.2, dry: .08, detail: 1 });
    for (let i = 0; i < 15; i++) { const x = 14 + i * 26.5, y = 217 + 9 * (1 - ((x - 200) / 200) ** 2); P.stroke([[x - 5, y + 4], [x, y - 4], [x + 5, y + 4]], [1.2, 2, 1.2], { erase: .85, detail: 1 }); }
    P.stroke(low(21), [6, 7, 6], { tone: 1.35, dry: .04, detail: 1 });
    P.stroke([[2, -4], [1, 120], [3, H]], [4, 7, 4], { tone: 1.35, dry: .08, detail: 1 }); P.stroke([[W - 1, -4], [W - 1, 120], [W - 2, H]], [2.4, 5, 3], { tone: 1.35, dry: .1, detail: 1 }); P.clip(null);
  }

  function tail(P) {
    P.stroke([[-6, 0], [110, -3], [212, 2]], [14, 9, 7], { tone: 1.3, halo: 3 });
    for (let i = 0; i < 11; i++) { const y = lerp(-1, 1, i / 10); P.stroke([[200, y * 3], [252, y * 17], [300 + (i * 31) % 30, y * 21]], [[0, 4], [.4, 10], [1, .5]], { tone: 1.35, dry: [0, .25, .8], halo: i % 3 ? 0 : 2 }); }
    for (const x of [192, 201]) P.stroke([[x, -9], [x + 2, 0], [x, 9]], 3.4, { ch: 'G', tone: 1.2, halo: 1.4 });
  }


  // Rolled straw at the neck of the raincape, tied off thin at both ends.
  const collar = P => { P.stroke([[-4, 0], [200, 0], [404, 0]], [[0, 5], [.1, 17], [.5, 23], [.9, 17], [1, 5]], { tone: 1.1, halo: 3 }); twist(P, [[0, 0], [200, 0], [400, 0]], [[0, 4], [.1, 14], [.5, 19], [.9, 14], [1, 4]], { halo: .8, line: 2.8, pitch: 1 }); };
  // Two turns of rope round the waist. They thin out where they pass behind her.
  const sash = P => { P.stroke([[0, 0], [430, 0]], [[0, 10], [.07, 28], [.93, 28], [1, 10]], { tone: 1.3, halo: 3 }); for (const y of [13.5, -13.5]) twist(P, [[0, y * .35], [34, y], [215, y], [396, y], [430, y * .35]], [[0, 4], [.07, 12], [.93, 12], [1, 4]], { halo: .8, line: 2.4 }); };
  function cord(P) {
    twist(P, [[-4, 0], [50, 0], [98, 0]], 9, { line: 2 });
    for (let i = 0; i < 9; i++) { const y = lerp(-1, 1, i / 8); P.stroke([[98, y * 5], [122, y * 13], [146 + (i * 5) % 8, y * 15]], [[0, 2.4], [.4, 4.4], [1, .5]], { tone: [.08, .14, .6], halo: 1.6, rim: 1, dry: [0, .05, .3] }); }
    P.stroke([[97, -10], [101, 0], [97, 10]], 5, { ch: 'G', tone: 1.15, halo: 2, rim: .6 });
  }

  function charm(P) {
    // paper strip: mooring debts written in made-up river marks
    P.stroke([[-4, 0], [18, 0]], 2.4, { tone: 1.3, halo: 1.6 });
    const c = [[14, -10, 1], [22, -18, 1], [150, -19, 1], [143, 0, 1], [151, 18, 1], [22, 17, 1], [14, 10, 1]]; P.wash(c, { tone: .035, rough: .5, halo: 3.4, edge: .7, edgeR: 4 });
    P.stroke([[36, -9], [40, 0], [36, 10]], [1, 3, 1], { tone: 1.4, detail: 1 }); P.stroke([[50, -9], [54, 2], [64, -7], [68, 8]], [1.6, 3, 2, .8], { tone: 1.4, detail: 1 }); P.stroke([[78, 0], [100, -3]], [3, 1], { tone: 1.4, detail: 1 }); P.stroke([[88, -11], [86, 11]], [2.6, 1], { tone: 1.4, detail: 1 });
    P.wash([[110, -9], [128, -9], [128, 9], [110, 9]], { ch: 'G', tone: 1.15, rough: .8, halo: 0 }); P.stroke([[114, 0], [124, 0]], 1.6, { erase: .8 });
  }
  function tally(P) {
    // the ferry's wooden tally: one notch for each crossing, and a tassel
    P.stroke([[-4, 0], [22, 0]], 2.4, { tone: 1.3, halo: 1.6 });
    for (let i = 0; i < 5; i++) { const y = (i - 2) / 2; P.stroke([[106, y * 3], [130, y * 9], [150 - Math.abs(y) * 6, y * 11]], [[0, 2], [.4, 4], [1, .4]], { ch: 'G', tone: [1.3, 1, 1.2], halo: 1.8, dry: [0, .05, .3] }); }
    const c = blob([[18, 0], [30, -14, 1], [102, -13, 1], [110, 0], [102, 13, 1], [30, 14, 1]]); P.wash(c, { tone: .95, rough: .6, halo: 3.2, edge: .6, edgeR: 4 }); P.clip(c);
    P.stroke([[26, -7], [64, -9], [104, -6]], [.6, 2.6, .6], { erase: .55, dry: .3 }); for (let i = 0; i < 5; i++) P.stroke([[48 + i * 11, 12], [50 + i * 11, -1]], [2.2, .8], { erase: .92 }); P.wash(limb([[33, 0], [33.5, 0]], 4), { tone: .02, rough: .1, halo: 0 }); P.clip(null);
  }
  const strand = P => P.stroke([[-4, 0], [46, -4], [110, 2]], [[0, 2], [.3, 8], [.6, 5.5], [1, .4]], { tone: [.06, .12, .7], halo: 2, rim: 1.1, dry: [0, .1, .5] });
  function bead(P) { P.wash(limb([[-.5, 0], [.5, 0]], 17), { ch: 'G', tone: (x, y) => .7 + .7 * sstep(-12, 14, y), rough: .6, halo: 3, edge: .8, edgeR: 4 }); P.stroke([[-8, -7], [-1, -11], [6, -9]], [.6, 3, .6], { erase: .9 }); P.stroke([[-15, 4], [-4, 15], [12, 11]], [.8, 3, .8], { tone: 1.2, detail: 1 }); }


  return [
    { name: 'g.torso', x0: -110, x1: 432, y0: -240, y1: 240, s: .9, draw: torso }, { name: 'g.upperArm', x0: -108, x1: 290, y0: -108, y1: 108, s: 1, draw: upperArm }, { name: 'g.forearm', x0: -90, x1: 276, y0: -96, y1: 120, s: 1.1, draw: forearm },
    { name: 'g.thigh', x0: -128, x1: 270, y0: -120, y1: 120, s: .9, draw: thigh }, { name: 'g.shin', x0: -80, x1: 230, y0: -80, y1: 92, s: 1.1, draw: shin }, { name: 'g.hoof', x0: -80, x1: 126, y0: -64, y1: 44, s: 1.4, draw: hoof },
    { name: 'g.fist', x0: -50, x1: 130, y0: -86, y1: 80, s: 1.2, draw: fist }, { name: 'g.open', x0: -50, x1: 200, y0: -130, y1: 130, s: 1.1, draw: P => ghantaHand(P, [0, 0], 0, { type: 'open', size: 1.05 }) },
    headPart('g.head', { open: 0 }), headPart('g.headGrit', { open: .4 }), headPart('g.headRoar', { open: 1, ear: -24 }), headPart('g.headHurt', { open: 1, eye: 'pain', ear: 26 }), headPart('g.headBlink', { eye: 'shut' }),
    ...[.55, .4, .24, .12].flatMap((t, i) => [0, 1].map(j => ({ name: 'g.straw' + i + j, x0: -12, x1: 306, y0: -24, y1: 24, s: 1, draw: straw(t, i * 2 + j + 1) }))),
    { name: 'g.rope', x0: 0, x1: 900, y0: -18, y1: 18, s: 1, draw: P => twist(P, [[-20, 0], [450, 0], [920, 0]], 11) }, { name: 'g.collar', x0: -14, x1: 414, y0: -30, y1: 30, s: 1, draw: collar }, { name: 'g.sash', x0: -30, x1: 460, y0: -36, y1: 36, s: 1, draw: sash }, { name: 'g.cord', x0: -18, x1: 164, y0: -26, y1: 26, s: 1.1, draw: cord },
    { name: 'g.skirt', x0: -14, x1: 414, y0: -10, y1: 262, s: 1, draw: skirt }, { name: 'g.tail', x0: -24, x1: 340, y0: -40, y1: 40, s: 1, draw: tail },
    { name: 'g.charm', x0: -10, x1: 166, y0: -28, y1: 28, s: 1.2, draw: charm }, { name: 'g.tally', x0: -10, x1: 166, y0: -28, y1: 28, s: 1.2, draw: tally }, { name: 'g.strand', x0: -8, x1: 114, y0: -14, y1: 14, s: 1.1, draw: strand }, { name: 'g.bead', x0: -24, x1: 24, y0: -24, y1: 24, s: 1.4, draw: bead },
    { name: 'g.bell', x0: -44, x1: 320, y0: -172, y1: 172, s: 1.1, draw: P => castBell(P, [0, 0], 0, { mouth: .32 }) },
  ].map(p => ({ ...G, ...p }));
})();
