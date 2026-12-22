// Writes the outlines, widths and kerning of Offscroll Brush as JSON, for font.py.
import { writeFileSync } from 'node:fs';
import { letter, LETTERS, ACCENTS } from './letters.mjs';
import { bounds, move } from './brush.mjs';
import { trace } from './trace.mjs';

const SCALE = .7, SIDE = 26, ROWS = 40, glyphs = {}, sides = {};
const put = (name, code, polys, body = polys) => {
  const [l, , r] = bounds(body), at = p => [(p[0] - l) * SCALE + SIDE, (1000 - p[1]) * SCALE];
  const { paths } = trace({ ink: move(polys, ([x, y]) => [x, y]) }, { px: 1100, speck: 6 });
  glyphs[name] = { code, path: paths.ink, left: l, width: Math.round((r - l) * SCALE + 2 * SIDE) };
  // furthest ink on each side, row by row
  const L = Array(ROWS).fill(1e9), R = Array(ROWS).fill(-1e9);
  for (const p of move(body, at)) for (const [x, y] of p) { const i = Math.floor(y / 700 * ROWS); if (i >= 0 && i < ROWS) { L[i] = Math.min(L[i], x); R[i] = Math.max(R[i], x); } }
  sides[name] = { L, R, w: glyphs[name].width };
};
const NAMES = { ' ': 'space', '.': 'period', ',': 'comma', ':': 'colon', '!': 'exclam', '?': 'question', "'": 'quotesingle', '-': 'hyphen', '+': 'plus', '/': 'slash', '%': 'percent', '&': 'ampersand', ...Object.fromEntries(['zero', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine'].map((n, i) => [i, n])) };
let seed = 1;
for (const c of Object.keys(LETTERS)) {
  const name = NAMES[c] ?? c; put(name, c.charCodeAt(0), letter(c, seed += 13));
  if (/[A-Z]/.test(c)) put(name + '.alt', null, letter(c, seed += 13));
}
for (const [base, list] of Object.entries({ A: { grave: 'À', acute: 'Á', circumflex: 'Â', dieresis: 'Ä' }, E: { grave: 'È', acute: 'É', circumflex: 'Ê', dieresis: 'Ë' }, I: { circumflex: 'Î', dieresis: 'Ï' }, O: { acute: 'Ó', circumflex: 'Ô', dieresis: 'Ö' }, U: { grave: 'Ù', acute: 'Ú', circumflex: 'Û', dieresis: 'Ü' }, C: { cedilla: 'Ç' } }))
  for (const [mark, c] of Object.entries(list)) {
    const body = letter(base, seed += 13), m = letter(null, seed, { strokes: ACCENTS[mark] }), [a, , b] = bounds(body), [p, , q] = bounds(m), dx = mark === 'cedilla' ? 0 : (a + b) / 2 + 40 - (p + q) / 2;
    put(base + mark, c.charCodeAt(0), [...body, ...move(m, v => [v[0] + dx, v[1]])], body);
  }
// Kerning: bring every pair to the same average gap, without letting them touch.
const kern = [], caps = Object.keys(sides).filter(n => /^[A-Z]$/.test(n) || ['period', 'comma', 'exclam', 'question'].includes(n));
for (const a of caps) for (const b of caps) {
  const gaps = sides[a].R.map((r, i) => r < -1e8 || sides[b].L[i] > 1e8 ? 170 : sides[a].w - r + sides[b].L[i]), min = Math.min(...gaps), mean = gaps.reduce((s, g) => s + Math.min(g, min + 150), 0) / ROWS;
  const k = Math.round(Math.max(24 - min, Math.min(40, 92 - mean))); if (Math.abs(k) > 6) kern.push([a, b, k]);
}
writeFileSync(process.argv[2], JSON.stringify({ glyphs, kern, scale: SCALE, side: SIDE }));
