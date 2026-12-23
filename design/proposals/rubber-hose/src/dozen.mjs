// Fighter B: Big Dozen, night-shift baker whose fists are living dough.
import { X, mul, at, map, open, closed, hose, tube, onCurve, ell, INK, bez, resample, rng } from './ink.mjs';

export const PAL = {
  tee: '#f2432f', teeS: '#b01c38', skin: '#a3a5ee', skinS: '#6a5cc4', dough: '#ffe3ae', doughS: '#f0b268', case: '#fff4df', caseS: '#f5b59a',
  pants: '#6b3d8f', pantsS: '#432461', clog: '#ff8b2b', clogS: '#c9501c', hair: '#3c2456', white: '#fffaf0', mouth: '#6d1038', tongue: '#ff6f7d', lid: '#7f78d6',
};
const P = PAL;

/** Dough fist, origin at its centre, knuckles towards +x. */
function fistMark(G, T, type) {
  const pt = (a) => map(T, a), o = { fill: P.dough, shade: P.doughS, sd: 9 * sc(T) ** 0.5, hd: 1.7, w: 8 * sc(T) ** 0.45 };
  if (type === 'side') {
    for (let i = 3; i >= 0; i--) { const y = -72 + i * 48, x = i === 0 || i === 3 ? -10 : 0; G.blob(tube(open(pt([[98 + x, y], [62, y + 2], [18 + i * 5, y + 4]])), [30 * sc(T), 29 * sc(T), 26 * sc(T)]), o); }
    G.blob(tube(open(pt([[-54, 62], [-4, 44], [40, 6], [58, -44]])), [36 * sc(T), 35 * sc(T), 32 * sc(T), 27 * sc(T)]), { ...o, sd: 15 });
    G.line(pt([[62, -58], [52, -66], [40, -60]]), { w: 5 });
  } else if (type === 'front') {
    for (let i = 0; i < 4; i++) { const x = -76 + i * 50, y = Math.abs(i - 1.4) * 8; G.blob(tube(open(pt([[x, -66 + y], [x + 1, -20 + y], [x + 3, 30]])), [31 * sc(T), 30 * sc(T), 27 * sc(T)]), { ...o, sd: 15 }); G.line(pt([[x - 14, -62 + y], [x, -70 + y], [x + 14, -62 + y]]), { w: 6 }); }
    G.blob(tube(open(pt([[-98, 26], [-70, 66], [-10, 72], [52, 56]])), [34 * sc(T), 36 * sc(T), 35 * sc(T), 29 * sc(T)]), { ...o, sd: 18 });
    G.line(pt([[60, 44], [70, 54], [66, 68]]), { w: 6 });
    for (const [x, y, r] of [[-66, 58, 5], [-50, 74, 3], [84, -14, 4], [74, 6, 2.5], [-22, 8, 3.5]]) G.fill(pt(ell(x, y, r, r * 0.75)), P.doughS);
  }
}
const sc = (T) => Math.hypot(T[0], T[1]);
const FIST = {
  // outlines in fist space
  side: [[-100, -56], [-48, -100], [30, -108], [100, -96], [124, -60], [128, 0], [120, 62], [92, 98], [24, 108], [-48, 96], [-100, 56]],
  front: [[-116, -30], [-96, -88], [-30, -104], [40, -102], [100, -80], [118, -20], [108, 50], [70, 96], [0, 108], [-74, 98], [-114, 44]],
  balloon: [[-86, -70], [-20, -118], [60, -112], [116, -56], [124, 10], [96, 76], [30, 112], [-46, 100], [-94, 50]],
};

export function arm(G, sh, A) {
  const S = A.s || 1, [b1, b2] = A.bend || [0, 0], c = hose(sh, A.f, b1, b2), len = c.length * 4, ty = A.t || 'side';
  const T = X(A.f[0], A.f[1], A.r ?? onCurve(c, 1).a, S, S * (A.flip || 1)), rnd = rng((A.seed || 3) * 991);
  const thin = Math.min(1, Math.max(0.6, 330 / len)), up = (t) => 66 * (1 - (1 - thin) * Math.sin(t * Math.PI) ** 0.8);
  // bare upper arm
  G.blob(tube(c, up, { t1: 0.6, cap0: true }), { fill: P.skin, shade: P.skinS, sd: 18, hd: 1.7, w: 10 });
  // T-shirt sleeve
  const sl = Math.min(0.3, 95 / len), st = tube(c, (t) => up(t) + 12 + 60 * t, { t1: sl, cap0: true, cap1: false });
  if (!A.noSleeve) G.blob(st, { fill: P.tee, shade: P.teeS, sd: 16, hd: 1.7, w: 10 });
  // dough forearm, swelling into the fist, with drips running back up the arm
  const t0 = A.t0 ?? 0.46, dw = (t) => { const u = Math.max(0, (t - t0) / (1 - t0)); return (up(t) + 10) * (1 - u ** 1.5) + (ty === 'balloon' ? 96 : 84) * S * u ** 1.5; };
  const parts = [tube(c, dw, { t0, cap0: false })];
  for (let i = 0; i < 4; i++) {
    const o0 = -1 + i * 0.5, o1 = o0 + 0.5, back = ((14 + rnd() * 50) * (A.drip ?? 1)) / len, ts = Math.max(0.02, t0 - back), q = onCurve(c, ts), h = dw(ts), m = ((o0 + o1) / 2) * h;
    parts.push(tube(c, dw, { t0: ts, t1: Math.min(1, t0 + 0.1), o0: o0 * 1.02, o1: o1 * 1.02 }), ell(q.p[0] + q.n[0] * m, q.p[1] + q.n[1] * m, h * 0.25));
  }
  parts.push(closed(map(T, FIST[ty])));
  if (ty === 'balloon') for (const [x, y, r] of [[70, -112, 30], [122, -66, 32], [140, -4, 32], [122, 58, 30], [10, -128, 30]]) parts.push(map(T, ell(x, y, r)));
  G.blob(parts, { fill: P.dough, shade: P.doughS, sd: 24 * Math.min(1.5, S), hd: 1.6, w: 11 * Math.max(1, S) ** 0.4 });
  // folds and air bubbles in the dough
  const pt = (a) => map(T, a);
  if (ty === 'balloon') { G.line(pt([[-40, -78], [10, -92], [52, -78]]), { w: 16, color: P.white }); G.line(pt([[76, -58], [84, -46]]), { w: 12, color: P.white }); }
  if (ty !== 'front') {
    const q = onCurve(c, t0 + (1 - t0) * 0.4), h = dw(t0 + (1 - t0) * 0.4), r = onCurve(c, t0 + (1 - t0) * 0.4 + 16 / len);
    G.line([[q.p[0] + q.n[0] * h * 0.96, q.p[1] + q.n[1] * h * 0.96], [r.p[0] + q.n[0] * h * 0.6, r.p[1] + q.n[1] * h * 0.6], [q.p[0] + q.n[0] * h * 0.15, q.p[1] + q.n[1] * h * 0.15]], { w: 8, a: 0.05, b: 0.7 });
    for (const [t, o, z] of [[t0 + 0.07, 0.1, 10], [t0 + 0.13, -0.45, 6], [t0 + (1 - t0) * 0.33, -0.4, 13]]) { const k = onCurve(c, t), g = dw(t); G.fill(ell(k.p[0] + k.n[0] * g * o, k.p[1] + k.n[1] * g * o, z, z * 0.75, k.a), P.doughS); }
  }
  fistMark(G, T, ty);
}

export function leg(G, hip, A) {
  const S = A.s || 1, T = X(A.f[0], A.f[1], A.r || 0, S), pt = (a) => map(T, a);
  G.blob(closed(pt([[-44, -40, 1], [44, -40, 1], [48, 30, 1], [-48, 30, 1]])), { fill: P.white, shade: P.caseS, sd: 10, w: 8 });
  // clog
  const up = closed(pt([[-56, 0, 1], [-20, 10], [22, -2, 1], [70, -14], [134, 6], [170, 44], [172, 80, 1], [-96, 80, 1], [-92, 30]]));
  G.blob(up, { fill: P.clog, shade: P.clogS, sd: 15, hd: 1.8, w: 10 });
  G.line(pt([[22, -2], [34, 26], [28, 56]]), { w: 8 }); for (const [x, y] of [[74, 14], [102, 22], [80, 38], [110, 46]]) G.fill(pt(ell(x, y, 7)), INK);
  G.line(pt([[-90, 34], [-40, 40], [6, 28]]), { w: 15, color: INK, a: 0.02, b: 0.1 }); G.line(pt([[-88, 34], [-40, 40], [4, 28]]), { w: 7, color: P.white, a: 0.02, b: 0.1 });
  G.blob(closed(pt([[-104, 72, 1], [-100, 104, 1], [-30, 104, 1], [-16, 92, 1], [40, 92, 1], [56, 104, 1], [168, 104, 1], [190, 70, 1]])), { fill: P.white, shade: P.caseS, sd: 9, w: 9 });
  const e = at(T, [0, -18]), u = at(T, [0, -118]), D = Math.hypot(e[0] - hip[0], e[1] - hip[1]), ul = 100 * S, [b1, b2] = A.bend || [0, 0], dx = (e[0] - hip[0]) / D, dy = (e[1] - hip[1]) / D;
  const c = resample(bez(hip, [hip[0] + dx * D * 0.35 - dy * b1, hip[1] + dy * D * 0.35 + dx * b1], [e[0] + ((u[0] - e[0]) / ul) * D * 0.4 - dy * b2, e[1] + ((u[1] - e[1]) / ul) * D * 0.4 + dx * b2], e), 4);
  const k = Math.min(1, Math.max(0.7, 200 / (c.length * 4))), w = (t) => 86 * (1 - t) + 60 * S * t - 40 * (1 - k) * Math.sin(t * Math.PI), p = tube(c, w, { cap1: false });
  G.blob(p, { fill: P.pants, shade: P.pantsS, sd: 17, hd: 1, w: 10 });
  G.clip(p, () => { // baker's check
    for (let i = 0; i < 6; i++) if (i % 2) G.fill(tube(c, w, { o0: -1 + i / 3, o1: -1 + (i + 1) / 3 }), P.white, 0.35);
    const n = Math.round(c.length / 8); for (let i = 0; i < n; i += 2) G.fill(tube(c, w, { t0: i / n, t1: Math.min(1, (i + 1) / n), o0: -1.01, o1: 1.01 }), INK, 0.38);
  });
}

export function head(G, T, { mouth = 'flat', lid = 0.55, look = [8, 6], J = 0, brow = 0, puff = 0, pop = 0 } = {}) {
  const pt = (a) => map(T, a), k = sc(T);
  // hair packed in a net
  const hair = closed(pt([[-122, -64], [-176, -136], [-168, -222], [-86, -284], [30, -288], [122, -236], [148, -154], [112, -82], [0, -104]]));
  G.blob(hair, { fill: P.hair, w: 10 });
  G.clip(hair, () => { for (let i = -4; i < 9; i++) { G.line(pt([[-200 + i * 42, -20], [-140 + i * 46, -160], [-20 + i * 40, -300]]), { w: 4.5, color: '#ff9f8e', a: 0, b: 0 }); G.line(pt([[40 + i * 42 - 120, -20], [-20 + i * 46 - 70, -160], [-110 + i * 40, -300]]), { w: 4.5, color: '#ff9f8e', a: 0, b: 0 }); } });
  G.line(pt([[-140, -170], [-92, -232], [-20, -250]]), { w: 13, color: '#8d62b8', a: 0.3, b: 0.7 });
  G.blob(closed(pt([[-104, 0], [-136, -20], [-158, 10], [-146, 56], [-108, 62]])), { fill: P.skin, shade: P.skinS, sd: 9, w: 9 });
  G.line(pt([[-116, 8], [-138, 10], [-124, 40]]), { w: 6 });
  const q = puff * 34;
  const face = closed(pt([[-116, -40], [-104, -104], [-20, -130], [76, -124], [114, -70], [118 + q * 0.4, 6], [138 + q, 66 + J * 0.4], [120 + q, 132 + J], [36, 158 + J * 1.08], [-66, 142 + J * 0.9], [-122 - q * 0.3, 92 + J * 0.35], [-130 - q * 0.2, 28]]));
  G.blob(face, { fill: P.skin, shade: P.skinS, sd: 20, hd: 1.6, w: 11 });
  G.clip(face, () => { G.push('opacity=".55"'); G.halftone(closed(pt([[-150, 60], [-60, 92 + J * 0.2], [20, 130 + J], [160, 90 + J * 0.4], [150, 220 + J], [0, 240 + J], [-160, 200]])), '#3f2f8c'); G.pop(); });
  // mouth
  if (mouth === 'flat') {
    G.line(pt([[-22, 98], [26, 88], [76, 88], [116, 96]]), { w: 10, a: 0.1, b: 0.1 });
    G.line(pt([[30, 114], [60, 120], [88, 112]]), { w: 6 }); G.line(pt([[-30, 84], [-34, 98], [-26, 110]]), { w: 7 });
  } else if (mouth === 'puff') {
    G.blob(closed(pt([[82, 84], [104, 78], [120, 90], [108, 108], [86, 106]])), { fill: P.mouth, w: 7 });
    G.line(pt([[66, 74], [60, 94], [70, 112]]), { w: 7 }); G.line(pt([[-46, 70], [-66, 96], [-50, 122]]), { w: 7 });
    G.halftone(pt(ell(2, 92, 44, 34)), '#ff6f7d');
  } else {
    const yawn = mouth === 'yawn';
    const mp = closed(pt(yawn ? [[0, 78], [34, 64], [84, 66], [116, 84], [124, 110 + J * 0.5], [98, 130 + J], [44, 136 + J], [2, 118 + J * 0.8], [-12, 96 + J * 0.3]] : [[-46, 72, 1], [20, 74], [84, 66], [128, 54, 1], [138, 90 + J * 0.4], [110, 124 + J], [40, 136 + J], [-24, 118 + J * 0.8]]));
    G.blob(mp, { fill: P.mouth, w: 9 });
    G.clip(mp, () => {
      G.fill(pt(ell(56, 150 + J, 66, 30 + J * 0.32)), P.tongue); G.line(pt([[56, 126 + J * 0.8], [58, 160 + J]]), { w: 6, color: P.mouth });
      if (yawn) { G.blob(pt([...ell(62, 88 + J * 0.14, 9, 20)]), { fill: P.tongue, w: 4 }); G.blob(closed(pt([[8, 40, 1], [120, 44, 1], [116, 86, 1], [92, 84], [62, 80], [30, 84], [8, 92, 1]])), { fill: P.white, w: 4 }); G.line(pt([[62, 60], [62, 84]]), { w: 5, a: 0, b: 0.2 }); G.line(pt([[34, 60], [34, 86]]), { w: 5, a: 0, b: 0.2 }); G.line(pt([[90, 60], [90, 86]]), { w: 5, a: 0, b: 0.2 }); }
      else {
        G.blob(closed(pt([[-60, 40, 1], [150, 20, 1], [150, 86, 1], [90, 98], [20, 104], [-40, 98, 1]])), { fill: P.white, w: 4 }); for (const x of [-14, 18, 50, 82, 110]) G.line(pt([[x, 60], [x + 2, 108]]), { w: 5, a: 0, b: 0.2 });
        G.blob(closed(pt([[-40, 180 + J, 1], [-20, 104 + J * 0.82, 1], [40, 116 + J], [104, 104 + J, 1], [140, 180 + J, 1]])), { fill: P.white, w: 4 }); for (const x of [8, 36, 64, 90]) G.line(pt([[x, 100 + J * 0.9], [x, 150 + J]]), { w: 5, a: 0, b: 0 });
      }
    });
    G.line(pt([[-30 - (yawn ? 0 : 26), 56], [-44 - (yawn ? 0 : 26), 80 + J * 0.2], [-30 - (yawn ? 0 : 20), 108 + J * 0.4]]), { w: 9, a: 0.3, b: 0.5 });
  }
  // flour on the cheek
  G.fill(closed(pt([[-94, 34], [-60, 22], [-38, 34], [-50, 50], [-82, 54]])), P.white, 0.9); G.fill(pt(ell(-28, 52, 7)), P.white, 0.9); G.fill(pt(ell(-98, 64, 6)), P.white, 0.9);
  const eyeAt = (x, y, rx, ry, l, f) => {
    const e = pt(ell(x, y, rx, ry)), ly = y - ry + 2 * ry * l;
    if (l >= 1) { G.blob(e, { fill: P.lid, w: 6 }); G.line(pt([[x - rx, y + 2], [x, y + ry * 0.62], [x + rx, y]]), { w: 9 }); return; }
    G.blob(e, { fill: '#fffdf6', w: 7 });
    G.clip(e, () => {
      G.fill(pt(ell(x + look[0] * f, y + look[1], 13, 15)), INK); G.fill(pt(ell(x + look[0] * f - 4, y + look[1] - 5, 4.5)), '#fff');
      if (l > 0) { G.fill(closed(pt([[x - 60, y - 60, 1], [x + 60, y - 60, 1], [x + 60, ly + 3 - brow * 8, 1], [x, ly - 2], [x - 60, ly + 3 + brow * 8, 1]])), P.lid); G.line(pt([[x - rx * 1.2, ly + 2 + brow * 6], [x, ly - 2], [x + rx * 1.2, ly + 2 - brow * 6]]), { w: 9, a: 0, b: 0 }); }
    });
  };
  const L2 = Array.isArray(lid) ? lid : [lid, lid];
  if (pop) for (const [x, y, rx, ry] of [[104, -58, 34, 58], [20, -56, 44, 68]]) { G.blob(pt(ell(x, y, rx, ry, 8)), { fill: '#fffdf6', shade: '#cfc4f2', sd: 8, w: 8 }); G.fill(pt(ell(x + 12, y + 8, 8, 9)), INK); }
  else { eyeAt(92, -22, 28, 33, L2[1], 0.8); eyeAt(20, -14, 36, 35, L2[0], 1); }
  // bags under the eyes
  G.line(pt([[-14, 22], [16, 34], [48, 26]]), { w: 6, a: 0.3, b: 0.4 }); G.line(pt([[-6, 36], [18, 45], [40, 40]]), { w: 5, a: 0.4, b: 0.5 }); G.line(pt([[112, 18], [122, 14], [124, 4]]), { w: 5 });
  // nose
  G.blob(closed(pt([[56, 32], [66, 4], [94, -10], [126, 0], [146, 22], [142, 48], [114, 62], [76, 58]])), { fill: P.skin, shade: P.skinS, sd: 11, hd: 1.6, w: 9 });
  G.line(pt([[80, 48], [88, 38], [100, 46]]), { w: 7 });
  if (pop) return;
  const by = -66 - (brow < 0 ? -brow * 16 : 0);
  G.line(pt([[-20, by + 6 - brow * 14], [16, by - 6], [52, by + 4 + brow * 16]]), { w: 21, a: 0.25, b: 0.12 }); G.line(pt([[72, by + 2 + brow * 14], [96, by - 6], [122, by + 4 - brow * 8]]), { w: 18, a: 0.12, b: 0.3 });
  // net elastic
  const el = tube(open(pt([[-132, -62], [-84, -106], [0, -127], [76, -121], [122, -84]])), 13 * k);
  G.blob(el, { fill: P.case, shade: P.caseS, sd: 6, hd: 1, w: 8 });
  for (let i = 0; i < 9; i++) { const c = onCurve(open(pt([[-132, -62], [-84, -106], [0, -127], [76, -121], [122, -84]])), 0.08 + i * 0.105); G.line([[c.p[0] - c.n[0] * 9 * k, c.p[1] - c.n[1] * 9 * k], [c.p[0] + c.n[0] * 9 * k, c.p[1] + c.n[1] * 9 * k]], { w: 4, a: 0.1, b: 0.1 }); }
}

/** Draws the whole fighter. Ground at y = 0, facing right, about 1050 tall. */
export function dozen(G, p) {
  const M = X(p.hip[0], p.hip[1], p.lean || 0, p.sx || 1, p.sy || 1), pt = (a) => map(M, a);
  const shN = at(M, p.shN || [-225, -420]).slice(0, 2), shF = at(M, p.shF || [262, -410]).slice(0, 2);
  const hiN = at(M, p.hiN || [-84, -10]).slice(0, 2), hiF = at(M, p.hiF || [84, -10]).slice(0, 2);
  const H = X(p.head.p[0], p.head.p[1], p.head.r || 0, p.head.s || 1, (p.head.s || 1) * (p.head.q || 1));
  p.back?.(G);
  if (!p.armF.front) arm(G, shF, { seed: 5, ...p.armF });
  leg(G, hiF, p.legF); leg(G, hiN, p.legN);
  p.mid?.(G);
  // muffin-top body
  const tee = closed(pt([[-170, -170], [-300, -206], [-366, -310], [-346, -440], [-240, -540], [-70, -588], [120, -574], [278, -500], [360, -378], [350, -262], [250, -190], [40, -160]]));
  G.blob(tee, { fill: P.tee, shade: P.teeS, sd: 36, hd: 1.55, w: 13 });
  G.line(pt([[-250, -500], [-320, -430], [-336, -350]]), { w: 16, color: '#ff8a6b', a: 0.3, b: 0.6 });
  // pleated apron, cut like a cupcake case
  const n = 11, top = [], bot = [];
  for (let i = 0; i <= n * 2; i++) { const u = i / (n * 2), x = -1 + 2 * u; top.push([x * 292, -226 + (i % 2 ? -30 : 0) + 30 * (1 - x * x), 1]); bot.push([x * 182, 8 + 34 * (1 - x * x) + (i % 2 ? 0 : 7), 1]); }
  const cs = closed(pt([...top, ...bot.slice().reverse()]));
  G.blob(cs, { fill: P.case, w: 12 });
  G.clip(cs, () => {
    for (let i = 1; i < n * 2; i += 2) G.fill(pt([top[i], top[i + 1], bot[i + 1], bot[i]]), P.caseS);
    G.halftone(closed(pt([[60, 80], [150, -80], [170, -260], [330, -260], [330, 80]])), P.tee);
    for (let i = 1; i < n * 2; i++) G.line(pt([top[i], bot[i]]), { w: i % 2 ? 5 : 8, a: 0, b: 0.35 });
  });
  // number 13 badge
  const B = mul(M, X(p.badge?.[0] ?? 40, p.badge?.[1] ?? -92, 4)), bp = (a) => map(B, a);
  G.blob(bp(ell(0, 0, 66, 60)), { fill: P.clog, shade: P.clogS, sd: 9, hd: 1.6, w: 10 });
  G.line(bp([[-34, -16], [-20, -30], [-20, 30]]), { w: 17, a: 0.02, b: 0.02 }); G.line(bp([[2, -24], [28, -30], [34, -12], [14, -2]]), { w: 15, a: 0.05, b: 0.05 }); G.line(bp([[14, -2], [40, 6], [32, 30], [0, 26]]), { w: 15, a: 0.05, b: 0.05 });
  if (p.armN.mid) arm(G, shN, p.armN);
  G.blob(tube(open(map(H, [[-128, -10], [-150, 60], [-124, 138], [-40, 184], [60, 188], [134, 146], [156, 80]])), 17), { fill: P.teeS, w: 9 });
  head(G, H, p.head);
  if (p.armF.front) arm(G, shF, { seed: 5, ...p.armF });
  p.pre?.(G);
  if (!p.armN.mid) arm(G, shN, p.armN);
  p.front?.(G);
}

const idle = {
  hip: [0, -190], lean: 5, head: { p: [150, -690], r: 7, mouth: 'flat', lid: [0.6, 0.54], look: [8, 9], brow: -0.4 },
  legN: { f: [-120, -104], r: 0 }, legF: { f: [120, -104], r: 0 },
  armN: { f: [-310, -140], s: 1.25, r: 92, bend: [90, 60], flip: -1 }, armF: { f: [440, -150], s: 1.1, r: 84, bend: [-70, -60] },
};
const smash = {
  hip: [-190, -240], lean: 24, sx: 1.05, sy: 0.96, head: { p: [150, -836], r: 6, mouth: 'roar', J: 46, lid: 0.06, look: [12, 4], brow: 1, s: 1.08 },
  legN: { f: [-450, -112], r: 12, bend: [30, 0] }, legF: { f: [90, -104], r: 0, bend: [-40, 0] },
  armN: { f: [600, -420], s: 2.1, r: -3, bend: [80, 40], t0: 0.34 }, armF: { f: [-520, -580], s: 1, r: 205, bend: [120, 60], flip: -1 },
};
const dair = {
  hip: [-190, -700], lean: 38, sx: 1, sy: 0.96, head: { p: [226, -1010], r: 30, mouth: 'roar', J: 34, lid: 0.08, look: [8, 14], brow: 1 },
  legN: { f: [-490, -700], r: 74, bend: [30, 0] }, legF: { f: [-430, -520], r: 64, bend: [20, 0] },
  armF: { f: [330, -230], s: 1.6, r: 94, bend: [-50, -30], t0: 0.34 }, armN: { f: [130, -210], s: 1.85, r: 86, bend: [50, 40], t0: 0.38, flip: -1 },
};
const rise = {
  hip: [0, -390], lean: -3, sx: 0.93, sy: 1.08, head: { p: [80, -880], r: -6, mouth: 'puff', puff: 1, lid: 0.1, look: [6, -10], brow: -1 },
  legN: { f: [-130, -200], r: 36, bend: [0, 0] }, legF: { f: [100, -190], r: 50 },
  armN: { f: [-215, -1270], s: 1.75, r: -98, t: 'balloon', bend: [60, 40], t0: 0.42 }, armF: { f: [215, -1240], s: 1.6, r: -80, t: 'balloon', bend: [-60, -40], t0: 0.42, flip: -1 },
};
const hero = {
  hip: [40, -196], lean: -8, head: { p: [80, -790], r: -14, mouth: 'yawn', J: 96, lid: [1, 0.5], look: [6, 6], brow: -0.8, s: 1.12 },
  legN: { f: [-60, -104], r: 0, s: 1.1 }, legF: { f: [220, -104], r: 0, s: 1.05 },
  armN: { f: [-330, -240], s: 2.15, r: 5, t: 'front', bend: [170, 90], t0: 0.52, drip: 0.45 }, armF: { f: [330, -1250], s: 1.5, r: -100, bend: [-170, -60], t0: 0.42 },
};
/** Launched backwards by a hit: body folded, limbs dragged behind. */
const hurt = {
  hip: [40, -420], lean: -30, sx: 0.96, sy: 1.02, head: { p: [-90, -960], r: -22, mouth: 'roar', J: 70, pop: 1, s: 1.05 },
  legN: { f: [330, -190], r: -42, bend: [20, 0] }, legF: { f: [400, -330], r: -58, bend: [20, 0] },
  armN: { f: [330, -610], s: 1.3, r: 18, bend: [90, 50], t0: 0.42 }, armF: { f: [430, -930], s: 1.15, r: -14, bend: [-60, -30], t0: 0.42 },
};
export const POSES = { hurt, idle, smash, dair, rise, hero };
