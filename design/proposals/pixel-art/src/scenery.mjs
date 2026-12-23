import { rng, bayer, inPoly } from './engine.mjs';

// Cumulus bank: overlapping spheres, each lit from (lx, ly), quantised to the given tones (dark to light).
export function clouds(img, puffs, cols, lx = 0.45, ly = -0.75, floor = 1e9) {
  let x0 = 1e9, x1 = -1e9, y0 = 1e9; for (const [x, y, r] of puffs) { x0 = Math.min(x0, x - r); x1 = Math.max(x1, x + r); y0 = Math.min(y0, y - r); }
  const yb = Math.min(img.h, floor);
  img.each(x0, y0, x1, yb, (i, j) => { if (floor < 1e9 && j > yb - 3 + Math.sin(i * 0.13) * 1.6 + Math.sin(i * 0.31) * 1.2) return null; let bz = -1e9, l = 0, hit = false, under = false; for (const [x, y, r, z = 0] of puffs) { const dx = (i + 0.5 - x) / r, dy = (j + 0.5 - y) / r, d = dx * dx + dy * dy; if (d < 1) { const zz = Math.sqrt(1 - d) * r + z; if (zz > bz) { bz = zz; hit = true; const f = Math.max(0, Math.min(1, (0.55 - dy) / 0.9)); l = (dx * lx * 0.9 + dy * ly + Math.sqrt(1 - d) * 0.3) * f - (1 - f) * 0.22; } } else if (j > y && Math.abs(dx) < 0.96) under = true; }
    if (!hit) return under ? cols[0] : null; const n = cols.length; return cols[Math.max(0, Math.min(n - 1, Math.floor((l * 0.62 + 0.42) * n + (bayer(i, j) - 0.5) * 0.35)))]; });
}
// Three staggered rows: small crests behind, broad bellies in front.
export function bank(x0, x1, y, r, seed) { return [...puffRow(x0, x1, y - r * 0.75, r * 0.62, seed, 1.5, 1.5).map(p => [p[0], p[1], p[2], -r * 0.4]), ...puffRow(x0, x1, y, r, seed + 1, 1.15, 0.7), ...puffRow(x0, x1, y + r * 0.85, r * 0.9, seed + 2, 1.0, 0.7).map(p => [p[0], p[1], p[2], r * 0.35])]; }
export function puffRow(x0, x1, y, r, seed, step = 0.7, jag = 0.6) { const R = rng(seed), out = []; for (let x = x0; x < x1; x += r * step * (0.7 + R() * 0.6)) { const s = r * (0.6 + R() * 0.75); out.push([x, y - (R() - 0.3) * r * jag, s, R() * 3]); } return out; }

// Faceted peak: a crooked ridge splits lit and shaded flanks, snow lies above a ragged line.
export function peak(img, px, py, sl, sr, base, c, seed, snow = 40) {
  const R = rng(seed), kn = Array.from({ length: 40 }, () => R() - 0.5), kz = (y, f, o) => { const t = y / f + o, k = Math.floor(t), u = t - k; return kn[((k % 40) + 40) % 40] * (1 - u) + kn[(((k + 1) % 40) + 40) % 40] * u; };
  img.each(px - (base - py) * sl - 4, py, px + (base - py) * sr + 4, base, (i, j) => { const d = j - py, x = i - px, e = kz(j, 7, 0) * 5; if (x < -d * sl + e * Math.min(1, d / 9) || x > d * sr + kz(j, 6, 9) * 5 * Math.min(1, d / 9)) return null;
    const ridge = kz(j, 13, 3) * Math.min(26, d * 0.55) + d * (sr - sl) * 0.12, lit = x > ridge, sn = d < snow + kz(x, 5, 20) * snow * 0.8 + (lit ? 5 : -7);
    const sub = lit ? x > ridge + d * sr * 0.42 + kz(j, 9, 14) * 14 : x > ridge - d * sl * 0.45 + kz(j, 8, 25) * 14;
    if (sn) return lit ? (sub ? c.snow1 : c.snow2) : (sub ? c.snow1 : c.snow0); return lit ? (sub ? c.rock1 : c.rock2) : (sub ? c.rock1 : c.rock0); });
}

// Slim belfry on a crag; s is the wall width.
export function belfry(img, x, y, s, c) {
  const h = s * 2.1; img.rect(x - s / 2, y - h, s, h + 60, c.wall); img.rect(x + s * 0.12, y - h, s * 0.38, h + 60, c.lit); const r = Math.max(2, Math.round(s * 0.24)); img.rect(x - r, y - h * 0.86, r * 2, h * 0.5, c.dark); img.disc(x, y - h * 0.86, r, c.dark);
  img.disc(x, y - h * 0.62, r * 0.62, c.bell, r * 0.75); img.poly([[x - s * 0.95, y - h], [x + s * 0.95, y - h], [x + s * 0.2, y - h - s * 0.95], [x, y - h - s * 1.5], [x - s * 0.2, y - h - s * 0.95]], (i) => i > x ? c.roofL : c.roof); img.rect(x - s * 0.95, y - h, s * 1.9, Math.max(1, s * 0.12), c.dark);
}

// A message line: a sagging cord hung with paper pennants.
export function pennants(img, x0, y0, x1, y1, sag, n, size, cols, cord, wind = 0.35) {
  const P = t => [x0 + (x1 - x0) * t, y0 + (y1 - y0) * t + sag * 4 * t * (1 - t)]; let prev = P(0); const N = Math.round(Math.hypot(x1 - x0, y1 - y0)); for (let i = 1; i <= N; i++) { const p = P(i / N); img.line(prev[0], prev[1], p[0], p[1], cord); prev = p; }
  for (let i = 0; i < n; i++) { const t = (i + 0.5) / n, a = P(t - size / N / 2.3), b = P(t + size / N / 2.3), c = cols[i % cols.length], sw = Math.sin(i * 2.1) * size * 0.16; img.poly([[a[0], a[1] + 1], [b[0], b[1] + 1], [(a[0] + b[0]) / 2 - wind * size + sw, (a[1] + b[1]) / 2 + size * 1.25]], (x) => x > (a[0] + b[0]) / 2 - wind * size * 0.4 + size * 0.12 ? c[1] : c[0]); }
}
export function farKite(img, x, y, s, a, b, tail) { img.poly([[x, y - s], [x + s * 0.75, y - s * 0.2], [x, y + s * 1.1], [x - s * 0.75, y - s * 0.2]], (i, j) => (i > x) === (j > y - s * 0.2) ? a : b); for (let k = 0; k < s * 2.2; k++) img.set(x + Math.sin(k * 0.55) * 1.6 - k * 0.35, y + s * 1.1 + k, tail); }

// Stone ledge seen side-on, with coursed blocks and a snow lip.
export function ledge(img, x0, x1, y, h, c, seed, snow = true) {
  const R = rng(seed), H = 15; img.rect(x0, y, x1 - x0, h, c.s1);
  for (let r = 0, yy = y; yy < y + h; r++, yy += H) { let x = x0 - (r % 2) * 13 - R() * 8; while (x < x1) { const w = 22 + R() * 22, a = Math.max(x0, x), b = Math.min(x1, x + w), v = R(); if (b - a > 1) { const f = Math.min(1, (yy - y) / h * 1.25), body = v < 0.3 + f * 0.5 ? c.s0 : v < 0.82 ? c.s1 : c.s2; img.rect(a, yy, b - a, H, body); img.rect(a + 1, yy + 1, b - a - 2, 1, f > 0.75 ? c.s1 : c.s2); img.rect(a, yy + H - 1, b - a, 1, c.line); img.rect(b - 1, yy, 1, H, c.line); for (let k = 0; k < 4; k++) { const px = a + 3 + R() * (b - a - 7), py = yy + 3 + R() * (H - 7); img.rect(px, py, 2 + R() * 3, 1, R() < 0.5 ? c.s0 : c.s2); } } x += w; } }
  if (snow) { const n = []; for (let i = 0; i < 80; i++) n.push(R()); img.each(x0 - 3, y - 5, x1 + 3, y + 14, (i, j) => { const t = i / 9, k = Math.floor(t), u = t - k, s = u * u * (3 - 2 * u), a = n[((k % 80) + 80) % 80] * (1 - s) + n[(((k + 1) % 80) + 80) % 80] * s, top = y - 1 - a * 2.6, bot = y + 2 + n[(((k * 7) % 80) + 80) % 80] * 1 + a * a * 9; if (j < top || j > bot) return null; return j > bot - 1.6 ? c.snow0 : j > top + 2 + a * 2 ? c.snow1 : c.snow2; }); }
}

// Pixel font: 5x7 capitals and digits.
const F = { A: '01110100011000111111100011000110001', B: '11110100011000111110100011000111110', C: '01111100001000010000100001000001111', D: '11110100011000110001100011000111110', E: '11111100001000011110100001000011111', F: '11111100001000011110100001000010000', G: '01111100001000010011100011000101111', H: '10001100011000111111100011000110001', I: '11111001000010000100001000010011111', J: '00111000100001000010000101001001100', K: '10001100101010011000101001001010001', L: '10000100001000010000100001000011111', M: '10001110111010110101100011000110001', N: '10001110011010110011100011000110001', O: '01110100011000110001100011000101110', P: '11110100011000111110100001000010000', Q: '01110100011000110001101011001001101', R: '11110100011000111110101001001010001', S: '01111100001000001110000010000111110', T: '11111001000010000100001000010000100', U: '10001100011000110001100011000101110', V: '10001100011000110001010100101000100', W: '10001100011000110101101011101110001', X: '10001100010101000100010101000110001', Y: '10001100010101000100001000010000100', Z: '11111000010001000100010001000011111', '0': '01110100011001110101110011000101110', '1': '00100011000010000100001000010001110', '2': '01110100010000100110010001000011111', '3': '11110000010000101110000010000111110', '4': '00010001100101010010111110001000010', '5': '11111100001111000001000011000101110', '6': '01110100001000011110100011000101110', '7': '11111000010001000100010000100001000', '8': '01110100011000101110100011000101110', '9': '01110100011000101111000010000101110', '%': '11001110100001000100010000101110011', '.': '00000000000000000000000000110001100', ':': '00000011000110000000011000110000000', '-': '00000000000000011111000000000000000', ' ': '0'.repeat(35) };
export function text(img, s, x, y, c, k = 1, shadow, slant = 0) { const put = (dx, dy, col) => { let cx = x + dx; for (const ch of s) { const g = F[ch] || F[' ']; for (let j = 0; j < 7; j++) for (let i = 0; i < 5; i++) if (g[j * 5 + i] === '1') img.rect(cx + i * k + Math.round((6 - j) * k * slant), y + dy + j * k, k, k, typeof col === 'function' ? col(j) : col); cx += 6 * k; } }; if (shadow) for (const [a, b] of [[-1, 0], [1, 0], [0, -1], [0, 1], [1, 1], [-1, 1], [1, -1], [-1, -1], [1, 2], [0, 2], [2, 2]]) put(a, b, shadow); put(0, 0, c); return s.length * 6 * k; }
