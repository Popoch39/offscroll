// Mock-up of a match frame: Nettie's forward smash launches Big Dozen on the Elbow Street stage.
import { Ink, INK, X, map, open, closed, ell, star, cloud, tube, rng } from './ink.mjs';
import { twang, POSES as TW, head as twangHead, sneaker } from './twang.mjs';
import { dozen, POSES as DZ, PAL as DP, head as dozenHead } from './dozen.mjs';
import { C, impact, dust, letter, textWidth } from './fx.mjs';

const g = (body, x, y, s, flip = 1, extra = '') => '<g transform="translate(' + x + ' ' + y + ') scale(' + s * flip + ' ' + s + ')" ' + extra + '>' + body + '</g>';

function backdrop() {
  const B = new Ink({ dot: 16 });
  B.fill([[-30, -30], [2590, -30], [2590, 1470], [-30, 1470]], '#ffdca6');
  B.fill(ell(1700, 560, 470), '#ffeec6'); B.halftone(ell(1740, 640, 430), '#ffdca6');
  for (const [x, y, s, q] of [[320, 210, 2.2, 3], [2250, 170, 1.9, 5], [1150, 130, 1.5, 8]]) B.fill(cloud(x, y, 95 * s, 42 * s, 7, 0.3, q), '#fff0cf');
  const house = (x, w, top, lean, c1, c2, seed, roof) => {
    const r = rng(seed * 991), b = 1330, P = (u, v) => [x + u * w + lean * v + Math.sin(v * 3.1) * lean * 0.35, b - (b - top) * v];
    const side = (u) => Array.from({ length: 9 }, (_, i) => P(u, i / 8));
    const rf = roof === 0 ? [P(1.06, 1), [x + w * 0.5 + lean * 1.25, top - w * 0.55], P(-0.06, 1)] : roof === 1 ? [P(1.05, 1), P(1.05, 1.06), P(-0.05, 1.06), P(-0.05, 1)] : [P(1.04, 1), P(0.9, 1.18), P(0.1, 1.18), P(-0.04, 1)];
    B.fill([...side(0), ...rf.slice().reverse(), ...side(1).reverse()], c1);
    B.halftone([P(0.62, 0), P(0.62, 1), P(1, 1), P(1, 0)], c2);
    const nx = Math.max(2, Math.round(w / 95)), ny = Math.round((b - top) / 130);
    for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) { const u = (i + 0.28) / nx, v = 0.94 - j / ny - 0.02, du = 0.46 / nx, dv = 0.5 / ny; if (v - dv < 0) continue; B.fill(closed([[...P(u, v - dv), 1], P(u, v), P(u + du / 2, v + dv * 0.16), P(u + du, v), [...P(u + du, v - dv), 1]]), r() < 0.35 ? '#ffeec6' : c2); }
  };
  for (const a of [[-60, 250, 560, 30, 2, 0], [230, 180, 690, -20, 3, 1], [440, 230, 480, 26, 4, 2], [720, 170, 640, 10, 5, 0], [930, 260, 740, -24, 6, 1], [1230, 190, 600, 18, 7, 2], [1460, 220, 760, -14, 8, 0], [1720, 200, 650, 24, 9, 1], [1950, 240, 520, -22, 10, 0], [2220, 190, 640, 16, 11, 2], [2430, 220, 500, -26, 12, 1]]) house(a[0], a[1], a[2], a[3], '#fbc894', '#f5b888', a[4], a[5]);
  for (const a of [[-90, 330, 760, 40, 21, 1], [300, 280, 880, -26, 22, 0], [2010, 300, 850, 30, 24, 2], [2330, 340, 740, -36, 25, 0]]) house(a[0], a[1], a[2], a[3], '#f2aa86', '#e79a80', a[4], a[5]);
  // washing lines and bunting between the houses
  for (const [x0, y0, x1, y1, sag, n] of [[180, 700, 640, 560, 90, 6], [1980, 600, 2480, 660, 100, 6]]) {
    const c = open([[x0, y0], [(x0 + x1) / 2, (y0 + y1) / 2 + sag], [x1, y1]], 30); B.line(c, { raw: true, w: 5, color: '#d98a78', a: 0, b: 0 });
    for (let i = 1; i < n; i++) { const p = c[Math.round((i / n) * (c.length - 1))]; B.fill(closed([[p[0] - 24, p[1], 1], [p[0] + 24, p[1] + 2, 1], [p[0] + 28, p[1] + 58 + (i % 3) * 14, 1], [p[0] - 20, p[1] + 54 + (i % 3) * 14, 1]]), ['#fff0cf', '#e79a80', '#f7c06a'][i % 3]); }
  }
  B.fill(closed([[-30, 1240, 1], [500, 1215], [1300, 1235], [2000, 1210], [2590, 1240, 1], [2590, 1480, 1], [-30, 1480, 1]]), '#e2907c');
  return B;
}

function stage() {
  const S = new Ink({ dot: 12 }), L = 470, Rr = 2090, Y = 1020;
  // body of the bakery rooftop, tapering underneath
  const body = closed([[L + 26, Y + 20, 1], [L + 48, Y + 118, 1], [L + 150, Y + 132, 1], [L + 172, Y + 188, 1], [L + 300, Y + 202, 1], [L + 330, Y + 252, 1], [Rr - 330, Y + 252, 1], [Rr - 300, Y + 202, 1], [Rr - 172, Y + 188, 1], [Rr - 150, Y + 132, 1], [Rr - 48, Y + 118, 1], [Rr - 26, Y + 20, 1]]);
  S.blob(body, { fill: '#5b45b8', shade: '#3a2a86', sd: 34, hd: 1.7, w: 9 });
  S.clip(body, () => {
    for (let r = 0; r < 6; r++) for (let i = 0; i < 24; i++) if ((i * 7 + r * 5) % 11 < 4) S.fill(closed([[L + 20 + i * 72 + (r % 2) * 36, Y + 62 + r * 36, 1], [L + 78 + i * 72 + (r % 2) * 36, Y + 60 + r * 36, 1], [L + 79 + i * 72 + (r % 2) * 36, Y + 84 + r * 36, 1], [L + 21 + i * 72 + (r % 2) * 36, Y + 86 + r * 36, 1]]), '#6f58cf');
    for (const x of [760, 1280, 1800]) { const o = closed([[x - 74, Y + 206, 1], [x - 72, Y + 130], [x, Y + 88], [x + 72, Y + 130], [x + 74, Y + 206, 1]]); S.blob(o, { fill: C.orange, w: 7 }); S.fill(closed([[x - 48, Y + 206, 1], [x - 46, Y + 146], [x, Y + 118], [x + 46, Y + 146], [x + 48, Y + 206, 1]]), C.yellow); S.line([[x - 78, Y + 208], [x + 78, Y + 207]], { w: 12, a: 0, b: 0 }); for (const k of [-24, 0, 24]) S.line([[x + k, Y + 116], [x + k, Y + 206]], { w: 5, a: 0, b: 0 }); }
  });
  // scalloped awning along the rim
  const n = 27, dx = (Rr - L) / n;
  for (let i = 0; i < n; i++) { const x = L + i * dx; S.blob(closed([[x, Y + 14, 1], [x + dx, Y + 14, 1], [x + dx, Y + 44, 1], [x + dx * 0.8, Y + 62], [x + dx * 0.2, Y + 62], [x, Y + 44, 1]]), { fill: i % 2 ? '#fff0d0' : '#7d64e0', w: 4.5 }); }
  S.blob(closed([[L - 14, Y, 1], [1280, Y - 3], [Rr + 14, Y, 1], [Rr + 10, Y + 26, 1], [L - 10, Y + 26, 1]]), { fill: '#fff6e2', shade: '#d9c2e8', sd: 9, hd: 1, w: 7 });
  // three floating stall awnings
  for (const [x, y, c, cs] of [[700, 752, C.teal, '#0a7f86'], [1860, 752, C.teal, '#0a7f86'], [1280, 480, C.pink, '#cf2470']]) {
    const w = 165, k = 7, e = (w * 2 - 20) / k;
    for (let i = 0; i < k; i++) { const q = x - w + 10 + i * e; S.blob(closed([[q, y + 10, 1], [q + e, y + 10, 1], [q + e, y + 32, 1], [q + e * 0.8, y + 47], [q + e * 0.2, y + 47], [q, y + 32, 1]]), { fill: i % 2 ? '#fff0d0' : c, w: 4.5 }); }
    S.blob(closed([[x - w, y, 1], [x, y - 2], [x + w, y, 1], [x + w - 4, y + 19, 1], [x - w + 4, y + 19, 1]]), { fill: '#fff6e2', shade: '#d9c2e8', sd: 6, hd: 1, w: 6 });
  }
  return S;
}

function panel(x, col, colS, name, pct, pcol, face, stock, n) {
  const H = new Ink({ dots: false }), y = 1330;
  H.blob(closed([[x - 210, y - 66, 1], [x + 30, y - 78], [x + 268, y - 62, 1], [x + 250, y + 62, 1], [x, y + 72], [x - 232, y + 58, 1]]), { fill: col, shade: colS, sd: 12, w: 8 });
  letter(H, name, x - 62, y + 30, 24, { color: C.cream, out: 0, w: 17, jig: 2 });
  const k = pct.length - 1; let s = '';
  letter(H, pct.slice(0, k), x - 66, y - 112, 108, { color: pcol, out: 15, w: 20, shadow: 6, jig: 5, seed: k + 3 });
  letter(H, '%', x - 66 + textWidth(pct.slice(0, k), 108) + 20, y - 58, 48, { color: pcol, out: 16, w: 20, shadow: 4 });
  const F = new Ink({ dots: false, mul: 1.5 }); face(F);
  s += H + g(F, x - 158, y - 22, 0.62);
  for (let i = 0; i < n; i++) { const I = new Ink({ dots: false, mul: 1.6 }); stock(I); s += g(I, x + 226 - (n - 1 - i) * 42, y + 48, 0.165); }
  return s;
}

export function gameplay() {
  const k = 0.255, ax = 1080, ay = 1020, bx = 1580, by = 880;
  const bg = backdrop(), st = stage(), FX = new Ink({ dots: false }), T = new Ink({ dots: false });
  FX.fill(ell(ax - 50, 1024, 62, 8), INK, 0.85); FX.fill(ell(bx - 40, 1024, 80, 7), INK, 0.35);
  // launch trail: puffs plus misprinted afterimages of the victim
  const path = [[1262, 912], [1370, 880], [1480, 800], [1560, 720]];
  for (const [w, c] of [[118, INK], [104, C.pink], [66, C.yellow], [26, C.cream]]) T.line(path, { w, color: c, a: 0.75, b: 0.05 });
  for (const [x, y, s, q] of [[1385, 962, 0.5, 6], [1462, 905, 0.38, 9]]) dust(T, x, y, s, { seed: q, w: 4 });
  const ghost = (c, o, dx, dy) => { const G = new Ink({ flat: c }); dozen(G, DZ.hurt); return g(G, bx + dx, by + dy, k, -1, 'opacity="' + o + '"'); };
  const A = new Ink({ mul: 1.45, dots: false }), B = new Ink({ mul: 1.45, dots: false });
  twang(A, TW.smash); dozen(B, DZ.hurt);
  const HIT = new Ink({ dots: false }), HL = new Ink({ dots: false });
  impact(HIT, 1262, 912, 118, { seed: 3, n: 12, rot: -14 });
  for (let i = 0; i < 16; i++) { const a = (i / 16) * 360 + 8; if ((a > 130 && a < 235) || a > 285) continue; HL.line(map(X(1262, 912, a), [[122, 0], [160 + (i % 3) * 22, 0]]), { w: 9, a: 0.1, b: 0.6 }); }
  dust(HL, ax - 150, 1008, 0.42, { seed: 2, w: 4 });
  let hud = panel(900, '#0e9a94', '#0a6f78', 'NETTIE TWANG', '42%', C.cream, (F) => twangHead(F, X(0, 0, 0, 0.62), { mouth: 'grin' }), (I) => sneaker(I, X(-30, -60, 0, 0.85)), 2);
  hud += panel(1640, C.red, '#a81a36', 'BIG DOZEN', '118%', '#ffb23e', (F) => dozenHead(F, X(0, 16, 0, 0.6), { mouth: 'flat', lid: [0.6, 0.54], brow: -0.4 }), (I) => { I.blob(ell(0, -40, 84), { fill: DP.clog, w: 10 }); I.line([[-40, -62], [-24, -80], [-24, 0]], { w: 13, a: 0, b: 0 }); I.line([[6, -74], [36, -78], [42, -56], [18, -44], [48, -30], [36, -2], [4, -4]], { w: 11, a: 0, b: 0 }); }, 3);
  const TM = new Ink(); letter(TM, '2:41', 2235, 60, 72, { color: C.cream, out: 15, w: 20, shadow: 5 });
  return [2560, 1440, bg + '' + st + FX + T + ghost(C.yellow, 1, -92, 60) + ghost(C.pink, 1, -46, 30) + HIT + g(A, ax, ay, k) + g(B, bx, by, k, -1) + HL + hud + TM];
}
