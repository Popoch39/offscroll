// Fighter A: Nettie Twang, 81, power-walker with a resistance band.
import { X, mul, at, map, open, closed, hose, tube, onCurve, ell, cloud, INK, resample, bez } from './ink.mjs';

export const PAL = {
  suit: '#12b3a8', suitS: '#0a7f86', skin: '#ffc79e', skinS: '#f08f78', hair: '#fffaf0', hairS: '#c9b8ea',
  pink: '#ff4d8d', pinkS: '#cf2470', band: '#ffd31c', bandS: '#f29a0c', white: '#fffaf0', whiteS: '#cbbbe4', mouth: '#7a1240', tongue: '#ff6f8f',
};
const P = PAL;

export function band(G, pts, w = 15, { raw = false, ink = 8 } = {}) {
  const c = resample(raw ? pts : open(pts), 4), p = tube(c, w);
  G.blob(p, { fill: P.band, shade: P.bandS, sd: 7, hd: 1, w: ink });
  const top = typeof w === 'number' ? w : 12;
  if (top > 7) G.line(tube(c, w, { o0: -0.45, o1: -0.45 }).slice(0, c.length), { raw: true, w: top * 0.32, color: '#fff6b8', a: 0.1, b: 0.1 });
}

export function hand(G, T, type = 'fist', { fill = P.skin, shade = P.skinS, flip = 1 } = {}) {
  const M = mul(T, X(0, 0, 0, 1, flip)), pt = (a) => map(M, a), o = { fill, shade, sd: 7, hd: 1, w: 7 };
  if (type === 'open' || type === 'claw') {
    const claw = type === 'claw';
    const F = [[-46, 74, 12], [-17, 88, 13], [8, 86, 13], [34, 70, 12]].map(([a, l, w]) => {
      const r = (a * Math.PI) / 180, b = [30 + Math.cos(r) * 22, Math.sin(r) * 26], e = [b[0] + Math.cos(r) * l, b[1] + Math.sin(r) * l];
      const k = claw ? 26 : 9;
      return tube(open(pt([b, [(b[0] + e[0]) / 2 + 4, (b[1] + e[1]) / 2 - k * 0.8], [e[0], e[1] + (claw ? k * 0.8 : 0)]])), [w, w * 1.05, w * 0.95]);
    });
    const thumb = tube(open(pt([[14, 20], [34, 50], [70, 62]])), [15, 14, 12]);
    G.blob([closed(pt([[-10, -20], [22, -36], [56, -30], [66, 0], [56, 28], [22, 34], [-10, 20]])), ...F, thumb], o);
    G.line(pt([[24, 26], [36, 12], [38, -6]]), { w: 5 });
    return;
  }
  const pl = closed(pt([[-12, -21], [16, -40], [54, -46], [84, -34], [90, 4], [80, 38], [44, 46], [10, 34], [-12, 20]]));
  G.blob(pl, { ...o, sd: 9, hd: 1.5 });
  if (type === 'point') G.blob(tube(open(pt([[46, -30], [92, -36], [140, -34]])), [14, 14, 11]), o);
  // curled fingers, stacked, tips tucked back towards the palm
  for (let i = 3; i >= (type === 'point' ? 1 : 0); i--) {
    const y = -31 + i * 20.5, x = i === 0 || i === 3 ? -4 : 0;
    G.blob(tube(open(pt([[84 + x, y], [66, y + 1], [42 + i * 2, y + 2]])), [13.5, 13, 11.5]), { ...o, w: 5.5, sd: 5 });
  }
  G.blob(tube(open(pt([[8, 22], [30, 14], [50, -2], [64, -20]])), [15, 15, 14, 12]), { ...o, w: 6.5, sd: 6 });
}

export function sneaker(G, T) {
  const pt = (a) => map(T, a);
  // sock
  G.blob(closed(pt([[-34, -52, 1], [38, -50, 1], [44, 10, 1], [-40, 10, 1]])), { fill: P.white, shade: P.whiteS, sd: 9, w: 7 });
  G.clip(closed(pt([[-34, -52, 1], [38, -50, 1], [44, 10, 1], [-40, 10, 1]])), () => { G.line(pt([[-60, -34], [0, -28], [60, -34]]), { w: 9, color: P.pink, a: 0, b: 0 }); });
  // upper
  const up = closed(pt([[-46, -16, 1], [-62, 26], [-74, 80, 1], [190, 80, 1], [196, 48], [168, 18], [112, 2], [62, -26, 1], [6, -10]]));
  G.blob(up, { fill: P.pink, shade: P.pinkS, sd: 13, hd: 1.8, w: 9 });
  G.clip(up, () => {
    G.fill(closed(pt([[128, 90, 1], [126, 44], [150, 4, 1], [220, 20, 1], [220, 90, 1]])), P.white);
    G.line(pt([[128, 90], [126, 46], [150, 4]]), { w: 6, a: 0, b: 0 });
    G.fill(closed(pt([[-90, 90, 1], [-90, 20, 1], [-52, 26], [-26, 54], [-20, 90, 1]])), P.suit);
    G.line(pt([[-62, 24], [-30, 48], [-20, 90]]), { w: 6, a: 0, b: 0 });
    G.line(pt([[4, 78], [40, 60], [74, 30]]), { w: 17, color: P.band, a: 0.05, b: 0.5 });
  });
  G.line(pt([[-44, -14], [6, -8], [60, -24]]), { w: 9 });
  // laces
  for (const [x, y] of [[66, -14], [86, -4], [106, 8]]) { G.line(pt([[x - 22, y + 24], [x - 4, y + 8], [x + 8, y - 6]]), { w: 15, a: 0.1, b: 0.1 }); G.line(pt([[x - 20, y + 22], [x - 4, y + 8], [x + 7, y - 5]]), { w: 8, color: P.white, a: 0.1, b: 0.1 }); }
  // chunky wedge sole
  const so = closed(pt([[-82, 60, 1], [-98, 96], [-82, 124], [-20, 128], [46, 116], [110, 126], [176, 122], [212, 92], [208, 60, 1], [150, 74], [60, 80], [-20, 72]]));
  G.blob(so, { fill: P.white, shade: P.whiteS, sd: 12, hd: 1.7, w: 9 });
  G.clip(so, () => { G.line(pt([[-100, 98], [-20, 102], [50, 94], [130, 102], [216, 88]]), { w: 8, color: P.pink, a: 0, b: 0 }); });
  for (const x of [-60, -34, -8, 90, 116, 142, 168]) G.line(pt([[x, 134], [x + 3, 112]]), { w: 6, a: 0.02, b: 0.4 });
}

const MOUTHS = {
  // upper lip (left to right), then lower lip (right to left), in head space
  grin: { up: [[-44, 34], [-6, 52], [50, 56], [98, 40]], lo: [[104, 62], [82, 100], [36, 106], [-14, 82]], teeth: 1, low: 0 },
  mad: { up: [[-42, 40], [0, 46], [54, 44], [106, 30]], lo: [[116, 70], [88, 104], [34, 104], [-22, 82]], teeth: 1, low: 1 },
  yell: { up: [[-36, 36], [2, 42], [54, 42], [104, 28]], lo: [[122, 84], [98, 152], [40, 156], [-16, 100]], teeth: 1, low: 0 },
  smirk: { up: [[-36, 40], [4, 66], [52, 70], [96, 50]], lo: [[92, 66], [70, 86], [30, 86], [-8, 66]], teeth: 1, low: 0 },
  oh: { up: [[30, 54], [44, 40], [72, 36], [96, 48]], lo: [[104, 78], [86, 106], [52, 106], [32, 84]], teeth: 0, low: 0 },
};

export function head(G, T, { mouth = 'grin', look = [6, 2], eye = 1, brow = 0, lid = 0.2, hurt = false } = {}) {
  const pt = (a) => map(T, a), m = MOUTHS[mouth], jaw = Math.max(...m.lo.map((p) => p[1])) - 104;
  // back of the perm
  const puff = map(T, cloud(-48, -84, 142, 132, 13, 0.17, 4, -10));
  G.blob(puff, { fill: P.hair, shade: P.hairS, sd: 24, hd: 1.7, w: 10 });
  for (const [x, y, r, r0] of [[-132, -128, 26, 200], [-72, -166, 27, 230], [-8, -166, 25, 260], [-156, -66, 25, 170], [-98, -92, 26, 210], [-134, -6, 24, 150]])
    G.line(pt(Array.from({ length: 14 }, (_, i) => { const a = ((r0 + i * 34) * Math.PI) / 180, q = r * (1 - i / 19); return [x + Math.cos(a) * q, y + Math.sin(a) * q]; })), { w: 7, a: 0.2, b: 0.4 });
  // face
  const face = closed(pt([[-78, -40], [-50, -96], [20, -108], [76, -84], [92, -42], [92, 8], [100, 40], [116, 74 + jaw * 0.6], [128, 112 + jaw], [98, 138 + jaw], [44, 126 + jaw * 0.9], [-20, 104 + jaw * 0.4], [-66, 56]]));
  G.blob(face, { fill: P.skin, shade: P.skinS, sd: 13, hd: 1.8, w: 9 });
  G.clip(face, () => {
    G.halftone(ell(...at(T, [-14, 26]).slice(0, 2), 34 * Math.hypot(T[0], T[1]), 24 * Math.hypot(T[0], T[1])), P.pink);
  });
  // ear
  G.blob(closed(pt([[-58, -20], [-82, -34], [-96, -10], [-84, 26], [-60, 28]])), { fill: P.skin, shade: P.skinS, sd: 7, hd: 1, w: 7 });
  G.line(pt([[-68, -14], [-84, -10], [-72, 10]]), { w: 5 });
  { const e = ell(-80, 60, 28, 34, 10); for (const [w, color] of [[20, INK], [10, P.band]]) G.line(map(T, [...e, ...e.slice(0, 4)]), { raw: true, w, a: 0, b: 0, color }); }
  // mouth
  const mp = closed(pt([[...m.up[0], 1], ...m.up.slice(1, -1), [...m.up[3], 1], ...m.lo.slice(0)]));
  G.blob(mp, { fill: P.mouth, w: 7 });
  G.clip(mp, () => {
    G.fill(ell(...at(T, [58, 122 + jaw]).slice(0, 2), 62, 40), P.tongue);
    if (m.teeth) {
      const cx = m.up, h = m.low ? 30 : 22;
      const te = closed(pt([[cx[0][0] - 10, cx[0][1] - 14, 1], [110, -4, 1], [122, cx[3][1] + h * 0.8, 1], [cx[2][0], cx[2][1] + h], [cx[1][0] + 4, cx[1][1] + h * 0.8], [cx[0][0], cx[0][1] + 4, 1]]));
      G.blob(te, { fill: P.white, shade: P.whiteS, sd: 4, hd: 1, w: 3.5 });
      for (const x of [2, 26, 50, 74, 94]) G.line(pt([[x, 34], [x + 3, 80]]), { w: 4, a: 0, b: 0.3 });
      if (m.low) { G.blob(closed(pt([[-40, 130, 1], [-24, 70, 1], [30, 78], [84, 76], [130, 62, 1], [130, 130, 1]])), { fill: P.white, w: 3.5 }); for (const x of [6, 32, 58, 82, 102]) G.line(pt([[x, 72], [x - 2, 112]]), { w: 4, a: 0, b: 0 }); }
    }
  });
  // smile creases and age lines
  G.line(pt([[m.up[0][0] - 2, m.up[0][1] - 20], [m.up[0][0] - 17, m.up[0][1] + 2], [m.up[0][0] - 10, m.up[0][1] + 24]]), { w: 8, a: 0.3, b: 0.6 });
  G.line(pt([[-40, 78], [-28, 96], [-10, 104]]), { w: 5, a: 0.4, b: 0.6 });
  G.line(pt([[96, 118 + jaw], [108, 122 + jaw], [116, 114 + jaw]]), { w: 5, a: 0.4, b: 0.4 });
  // eyes: big, close together, one overlapping the other
  const eyeAt = (x, y, rx, ry, far) => {
    const e = map(T, ell(x, y, rx, ry, 7));
    G.blob(e, { fill: '#fffdf6', w: 6.5 });
    G.clip(e, () => {
      if (hurt) return;
      const px = x + look[0] * (far ? 0.8 : 1), py = y + look[1];
      G.fill(map(T, ell(px, py, 13 * eye, 19 * eye, 7)), INK);
      G.fill(map(T, ell(px - 4, py - 8, 4.6 * eye, 6 * eye)), '#fff');
      if (lid) { const ly = y - ry + ry * 2 * lid; G.fill(closed(pt([[x - rx * 1.3, y - ry * 1.4, 1], [x + rx * 1.3, y - ry * 1.4, 1], [x + rx * 1.3, ly + 8 - brow * 12, 1], [x, ly], [x - rx * 1.3, ly - 6 + brow * 12, 1]])), P.pink); G.line(pt([[x - rx * 1.2, ly - 6 + brow * 12], [x, ly], [x + rx * 1.2, ly + 8 - brow * 12]]), { w: 6, a: 0, b: 0 }); }
    });
    if (hurt) { G.line(pt([[x - 16, y - 18], [x + 12, y], [x - 16, y + 18]]), { w: 9 }); }
  };
  eyeAt(78, -30, 25, 38, true);
  eyeAt(26, -26, 32, 45);
  G.line(pt([[-8, -8], [-20, 0], [-34, 0]]), { w: 5, a: 0.2, b: 0.6 }); G.line(pt([[-10, -20], [-24, -18], [-36, -22]]), { w: 5, a: 0.2, b: 0.6 });
  G.line(pt([[4, 14], [24, 22], [44, 16]]), { w: 5, a: 0.4, b: 0.4 });
  // nose: long and sharp, with a bump on the bridge
  const no = closed(pt([[72, -8], [92, -20], [114, -26], [136, -24], [147, -8], [134, 12], [108, 21], [84, 23], [67, 11]]));
  G.blob(no, { fill: P.skin, shade: P.skinS, sd: 10, hd: 1.7, w: 8 });
  G.fill(closed(pt([[126, -28], [150, -24], [152, -6], [136, 2], [124, -10]])), P.pink, 0.0);
  G.line(pt([[92, 12], [99, 1], [110, 3]]), { w: 6 });
  // curls in front of the ear
  G.blob(map(T, cloud(-66, -66, 38, 34, 6, 0.24, 9)), { fill: P.hair, shade: P.hairS, sd: 9, hd: 1.6, w: 7 });
  G.line(pt([[-82, -62], [-74, -84], [-54, -76], [-62, -60]]), { w: 5, b: 0.5 });
  // visor: strap and see-through bill, points where she is facing
  const strap = closed(pt([[-126, -94, 1], [-70, -124], [10, -130], [94, -112, 1], [92, -84, 1], [14, -98], [-66, -92], [-118, -62, 1]]));
  G.blob(strap, { fill: P.pink, shade: P.pinkS, sd: 8, hd: 1, w: 8 });
  const bill = closed(pt([[-24, -100, 1], [10, -134], [80, -160], [162, -168], [234, -150], [264, -116], [248, -92], [204, -96], [140, -94], [70, -84], [10, -88]]));
  G.blob(bill, { fill: '#ff6fa4', shade: P.pink, sd: 11, hd: 1.7, w: 9, op: 0.72, ring: true });
  G.clip(bill, () => {
    G.line(pt([[266, -128], [214, -118], [140, -114], [60, -100], [0, -102]]), { w: 6, a: 0, b: 0.3 });
    G.fill(closed(pt([[50, -104, 1], [76, -190, 1], [112, -196, 1], [90, -110, 1]])), '#ffd9e6'); G.fill(closed(pt([[106, -112, 1], [130, -196, 1], [144, -196, 1], [122, -114, 1]])), '#ffd9e6');
  });
}

function sleeve(G, c, w) {
  const poly = tube(c, w, { cap1: false });
  G.blob(poly, { fill: P.suit, shade: P.suitS, sd: 9, hd: 1.7, w: 8 });
  G.clip(poly, () => G.fill(tube(c, w, { o0: -0.45, o1: 0.08 }), P.white));
}

export function leg(G, hip, A) {
  const S = A.s || 1, T = X(A.f[0], A.f[1], A.r || 0, S, S * (A.sy || 1));
  sneaker(G, T);
  const e = at(T, [2, -26]), up = at(T, [2, -126]), D = Math.hypot(e[0] - hip[0], e[1] - hip[1]), ul = Math.hypot(up[0] - e[0], up[1] - e[1]);
  const [b1, b2] = A.bend || [0, 0], dx = (e[0] - hip[0]) / D, dy = (e[1] - hip[1]) / D, q1 = 0.35 * D, q2 = (A.e ?? 0.4) * D;
  // the leg always enters the shoe along the shoe's own axis
  const c = resample(bez(hip, [hip[0] + dx * q1 - dy * b1, hip[1] + dy * q1 + dx * b1], [e[0] + ((up[0] - e[0]) / ul) * q2 - dy * b2, e[1] + ((up[1] - e[1]) / ul) * q2 + dx * b2], e), 4), len = c.length * 4;
  const k = A.w ?? Math.min(1, Math.max(0.5, 300 / len));
  const w = (t) => 34 * (1 - (1 - k * 0.72) * Math.sin(Math.min(1, t * 1.06) * Math.PI) ** 0.7) + 14 * S * t ** 9 + (S - 1) * 26 * t ** 2;
  sleeve(G, c, w);
  const tt = 1 - 16 / len, q = onCurve(c, tt), h = w(tt);
  G.line([[q.p[0] - q.n[0] * h, q.p[1] - q.n[1] * h], [q.p[0] + q.n[0] * h, q.p[1] + q.n[1] * h]], { w: 5, a: 0, b: 0 });
}
export function arm(G, sh, A) {
  const S = A.s || 1, [b1, b2] = A.bend || [0, 0];
  let c = hose(sh, A.h, b1, b2);
  if (A.pull) { // the arm swings out and comes back into the fist along its own axis: elbow behind the hand
    const r = ((A.r || 0) * Math.PI) / 180, D = A.pull;
    c = resample(bez(sh, [sh[0] + b1, sh[1] + b2], [A.h[0] - Math.cos(r) * D, A.h[1] - Math.sin(r) * D], A.h), 4);
  }
  const e = onCurve(c, 1), len = c.length * 4;
  const k = A.w ?? Math.min(1, Math.max(0.5, 220 / len));
  if (A.t !== 'none') hand(G, X(e.p[0], e.p[1], A.r ?? e.a, S), A.t, { flip: A.flip || 1 });
  const w = (t) => 23 * (1 - (1 - k * 0.8) * Math.sin(t * Math.PI) ** 0.7) + (S - 1) * 16 * t * t;
  sleeve(G, c, w);
  G.blob(tube(c, (t) => w(t) + 5, { t0: 1 - (30 * S) / len, cap0: false, cap1: false }), { fill: P.white, shade: P.whiteS, sd: 6, hd: 1, w: 7 });
}

/** Draws the whole fighter. Coordinates are in fighter space: ground at y = 0, facing right, about 900 tall. */
export function twang(G, p) {
  const { hip, chest, tb = [0, 0] } = p;
  const tc = hose(hip, chest, ...tb), top = onCurve(tc, 1), hp = onCurve(tc, 0);
  const off = (q, x, y) => [q.p[0] + q.n[0] * x - q.n[1] * -y, q.p[1] + q.n[1] * x + q.n[0] * -y];
  const side = (q, x) => [q.p[0] + q.n[0] * x, q.p[1] + q.n[1] * x];
  const shF = p.shF || side(onCurve(tc, 0.86), 34), shN = p.shN || side(onCurve(tc, 0.84), -26);
  const hiF = p.hiF || side(onCurve(tc, 0.06), 26), hiN = p.hiN || side(onCurve(tc, 0.06), -18);
  p.back?.(G);
  if (!p.armF.front) arm(G, shF, p.armF);
  if (!p.legF.front) leg(G, hiF, p.legF);
  G.blob(ell(...at(X(...hp.p, hp.a), [-16, 4]).slice(0, 2), 44, 52, hp.a), { fill: P.suit, shade: P.suitS, sd: 14, w: 9 });
  if (!p.legN.front) leg(G, hiN, p.legN);
  p.mid?.(G);
  // jacket
  const tw = p.tw || [58, 66, 60, 40], jk = tube(tc, tw, { cap0: false });
  G.blob([jk], { fill: P.suit, shade: P.suitS, sd: 17, hd: 1.8, w: 10 });
  G.clip(jk, () => {
    const st = tube(tc, tw, { o0: 0.36, o1: 0.36 }).slice(0, tc.length);
    G.line(st, { raw: true, w: 6, a: 0, b: 0 });
    G.fill(tube(tc, tw, { t0: 0, t1: 0.13, cap0: false, cap1: false }), P.white);
    G.line([side(onCurve(tc, 0.15), -90), side(onCurve(tc, 0.13), 0), side(onCurve(tc, 0.15), 90)], { w: 7, a: 0, b: 0 });
    G.line([side(onCurve(tc, 0.62), -70), side(onCurve(tc, 0.56), 0), side(onCurve(tc, 0.62), 80)], { w: 26, color: P.white, a: 0, b: 0 });
  });
  if (p.legN.front) leg(G, hiN, p.legN);
  if (p.legF.front) leg(G, hiF, p.legF);
  // waist bag
  const bg = X(...side(onCurve(tc, 0.13), 34), hp.a + 90 + (p.bagR || 0));
  G.line([side(onCurve(tc, 0.16), -62), side(onCurve(tc, 0.1), 0), side(onCurve(tc, 0.16), 62)], { w: 19, a: 0, b: 0 });
  G.blob(closed(map(bg, [[-48, -22], [0, -30], [48, -22], [56, 6], [38, 34], [-38, 34], [-56, 6]])), { fill: P.pink, shade: P.pinkS, sd: 9, hd: 1.7, w: 8 });
  G.line(map(bg, [[-36, -6], [0, -12], [36, -6]]), { w: 6 }); G.line(map(bg, [[30, -6], [40, 6], [36, 18]]), { w: 6, color: INK });
  // neck and popped collar
  const H = X(p.head.p[0], p.head.p[1], p.head.r || 0, p.head.s || 1, (p.head.s || 1) * (p.head.q || 1));
  const nk = at(H, [-6, 84]);
  G.blob(tube(hose(top.p, nk, 0, 0), [24, 20]), { fill: P.skin, shade: P.skinS, sd: 10, w: 8 });
  const cl = X(top.p[0], top.p[1], top.a + 90);
  G.blob(closed(map(cl, [[-46, 24, 1], [-56, -34, 1], [-10, -12], [16, 2], [48, -26, 1], [44, 22, 1], [0, 38]])), { fill: P.suit, shade: P.suitS, sd: 9, hd: 1, w: 8 });
  G.line(map(cl, [[16, 2], [18, 22], [14, 36]]), { w: 6 });
  if (p.armN.back) arm(G, shN, p.armN);
  p.preHead?.(G);
  if (p.armF.front === 1) arm(G, shF, p.armF);
  head(G, H, p.head);
  if (p.armF.front === 2) arm(G, shF, p.armF);
  p.pre?.(G);
  if (!p.armN.back) arm(G, shN, p.armN);
  p.front?.(G);
}

/** Fighter-space position of a point on a posed shoe. */
export const onShoe = (L, p) => at(X(L.f[0], L.f[1], L.r || 0, L.s || 1, (L.s || 1) * (L.sy || 1)), p).slice(0, 2);
const mk = (p) => p;

const idle = mk({
  hip: [-40, -350], chest: [18, -540], tb: [-40, -4], head: { p: [88, -690], r: 3, mouth: 'grin', lid: 0.2, look: [10, 2] },
  legN: { f: [-170, -128], bend: [-30, 0], r: 0 }, legF: { f: [92, -128], bend: [-50, 0], r: 0 },
  armF: { h: [226, -520], bend: [70, 60], t: 'fist', r: -60, front: 0 }, armN: { h: [-170, -470], bend: [-30, -100], t: 'fist', r: -160, flip: -1 },
  back: (G) => band(G, [[-216, -474], [-120, -545], [30, -575], [170, -560], [258, -560]], (u) => 13, {}),
  front: () => {},
});

const smash = mk({
  hip: [-90, -390], chest: [-226, -520], tb: [30, 20], head: { p: [-232, -676], r: -12, mouth: 'yell', lid: 0.12, look: [11, 4], s: 1.05 },
  legF: { f: [-200, -128], bend: [-90, 0], r: -4 },
  legN: { f: [420, -470], bend: [60, 0], r: -78, s: 1.6, front: 1, e: 0.3 },
  armF: { h: [-462, -770], bend: [-60, 40], t: 'open', r: -128 }, armN: { h: [-430, -430], pull: 260, bend: [-190, -60], t: 'fist', r: 2, s: 1.1 },
});
smash.back = (G) => band(G, [[-370, -440], [40, -520], onShoe(smash.legN, [70, 112])], (u) => 11 + 5 * Math.abs(2 * u - 1));
smash.pre = (G) => band(G, [[-370, -428], [-10, -420], onShoe(smash.legN, [20, 60]), onShoe(smash.legN, [24, 117])], (u) => 11 + 5 * Math.abs(2 * u - 1));

const dair = mk({
  hip: [-40, -640], chest: [-14, -820], tb: [-46, -30], head: { p: [52, -950], r: 24, mouth: 'mad', lid: 0.24, look: [8, 13], s: 1.05 },
  legN: { f: [44, -226], bend: [44, 0], r: 0, s: 1.85, e: 0.22, front: 1 }, legF: { f: [-190, -540], bend: [-130, 30], r: 48, s: 0.95, e: 0.5 },
  armF: { h: [246, -1090], bend: [60, 60], t: 'fist', r: -80 }, armN: { h: [-210, -1080], bend: [-50, -50], t: 'fist', r: -100, flip: -1 },
});
dair.back = (G) => band(G, [[250, -1140], [252, -600], onShoe(dair.legN, [118, 112])], (u) => 11 + 6 * Math.abs(2 * u - 1));
dair.pre = (G) => band(G, [[-214, -1130], [-140, -600], onShoe(dair.legN, [-10, 60]), onShoe(dair.legN, [2, 117])], (u) => 11 + 7 * Math.abs(2 * u - 1));

const rise = mk({
  hip: [-90, -500], chest: [0, -760], tb: [34, 10], head: { p: [20, -912], r: -22, mouth: 'yell', lid: 0.08, look: [9, -8] },
  legF: { f: [-190, -190], bend: [-80, 40], r: 50, s: 1, e: 0.5 }, legN: { f: [-360, -270], bend: [60, 60], r: 76, s: 1.12, e: 0.5 },
  armF: { h: [250, -1130], bend: [30, 20], t: 'fist', r: -60 }, armN: { h: [226, -1040], bend: [110, 50], t: 'fist', r: -60, back: 1 },
  back: (G) => { band(G, [[210, -1010], [280, -1180], [350, -1340]], (u) => 15 - 5 * u); band(G, [[226, -1020], [250, -900], [200, -820], [262, -730], [230, -660]], (u) => 13 - 6 * u); clip(G, X(354, -1350, -64)); },
});

/** Carabiner on the end of the band. */
export function clip(G, T) {
  const o = map(T, ell(26, 0, 46, 27)), i = map(T, ell(28, 0, 29, 12));
  G.blob(o, { fill: P.pink, shade: P.pinkS, sd: 6, hd: 1, w: 8 });
  if (!G.flat) G.blob(i, { fill: G.hole || '#fff', w: 0 }), G.line([...i, i[0]], { raw: true, w: 7, a: 0, b: 0 });
  G.line(map(T, [[14, 20], [48, 17]]), { w: 9, color: P.band });
}

const hero = mk({
  hip: [-10, -570], chest: [-150, -745], tb: [50, 30], head: { p: [-140, -912], r: -13, mouth: 'grin', lid: 0.17, look: [12, -2], s: 1.14 },
  legF: { f: [-90, -128], bend: [-170, 20], r: 0, s: 1.2, e: 0.4 },
  legN: { f: [240, -1000], bend: [140, 10], r: -46, s: 1.85, front: 1, e: 0.3 },
  armF: { h: [330, -560], bend: [-70, -60], t: 'point', r: -14, s: 1.3 }, armN: { h: [-330, -470], pull: 330, bend: [-260, -40], t: 'fist', r: -26, s: 1.35 },
});
hero.back = (G) => band(G, [[-250, -520], [20, -720], onShoe(hero.legN, [96, 112])], (u) => 14 + 5 * Math.abs(2 * u - 1));
hero.pre = (G) => band(G, [[-250, -505], [20, -660], onShoe(hero.legN, [14, 66]), onShoe(hero.legN, [34, 117])], (u) => 14 + 5 * Math.abs(2 * u - 1));

export const POSES = { idle, smash, dair, rise, hero };
