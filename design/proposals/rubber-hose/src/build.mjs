// Regenerates every picture: node build.mjs [name ...]   (needs chromium in PATH)
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Ink, INK, open, closed, tube, ell, star, cloud } from './ink.mjs';
import { twang, POSES as TW } from './twang.mjs';
import { dozen, POSES as DZ } from './dozen.mjs';
import { C, print, impact, streaks, dust, letter, textWidth } from './fx.mjs';
import { shoot } from './render.mjs';
import { gameplay } from './gameplay.mjs';

const OUT = join(dirname(fileURLToPath(import.meta.url)), '..');
const place = (G, x, y, s, flip = 1) => '<g transform="translate(' + x + ' ' + y + ') scale(' + s * flip + ' ' + s + ')">' + G + '</g>';
const rect = (w, h, c) => '<rect x="-30" y="-30" width="' + (w + 60) + '" height="' + (h + 60) + '" fill="' + c + '"/>';
const ray = (cx, cy, a0, a1, r) => [[cx, cy], [cx + Math.cos(a0) * r, cy + Math.sin(a0) * r], [cx + Math.cos(a1) * r, cy + Math.sin(a1) * r]];

const heroA = () => {
  const B = new Ink({ dot: 22 });
  for (let i = 0; i < 18; i++) B.fill(ray(700, 1060, (i / 18) * 6.283, ((i + 0.5) / 18) * 6.283, 1900), '#7259e4');
  B.halftone(ray(700, 1060, 2.2, 5.6, 1900), '#5438c9');
  B.fill(star(650, 900, 640, 860, 13, 4, 10), C.orange);
  B.fill(star(650, 900, 560, 740, 13, 5, 20), '#ffb23e');
  B.halftone(star(650, 900, 560, 740, 13, 5, 20), C.orange);
  // rooftop and skyline
  B.fill(closed([[-20, 1760, 1], [300, 1748], [900, 1772], [1620, 1744, 1], [1620, 2020, 1], [-20, 2020, 1]]), '#2f1f63');
  B.line([[-20, 1760], [300, 1748], [900, 1772], [1620, 1744]], { w: 16, a: 0, b: 0 });
  for (const [x, y] of [[120, 1850], [980, 1888], [1290, 1830], [330, 1930], [1480, 1920]]) B.line([[x, y], [x + 70, y + 3], [x + 150, y - 2]], { w: 11, color: '#4c37a0' });
  B.fill(closed([[430, 1842], [700, 1812], [1130, 1826], [1180, 1862], [820, 1890], [500, 1880]]), INK);
  const G = new Ink();
  streaks(G, -430, -540, 153, { n: 5, len: 190, spread: 230, w: 13, color: C.cream, seed: 4 });
  twang(G, TW.hero);
  return [1600, 2000, rect(1600, 2000, C.violet) + B + place(G, 700, 1850, 1.24)];
};

const heroB = () => {
  const B = new Ink({ dot: 22 });
  B.halftone([[0, 0], [1600, 0], [1600, 700], [0, 1100]], '#0b5f6d');
  const arch = (m) => closed([[210 - m, 1770, 1], [200 - m, 900], [400 - m * 0.7, 420 - m * 0.6], [800, 270 - m], [1200 + m * 0.7, 420 - m * 0.6], [1400 + m, 900], [1390 + m, 1770, 1]]);
  B.fill(arch(120), '#0a4f5e');
  { const c = open([[150, 1770], [138, 900], [345, 385], [800, 205], [1255, 385], [1462, 900], [1450, 1770]], 40), n = 19; // brick ring
    for (let i = 0; i < n; i++) B.fill(tube(c, 44, { t0: (i + 0.07) / n, t1: (i + 0.93) / n, cap0: false, cap1: false }), i % 3 ? '#14808a' : '#1f9ba0'); }
  B.fill(arch(0), C.orange); B.fill(arch(-70), '#ffb23e'); B.halftone(arch(-70), C.orange); B.fill(arch(-190), C.yellow);
  B.fill(closed([[-20, 1764, 1], [500, 1776], [1100, 1758], [1620, 1770, 1], [1620, 2020, 1], [-20, 2020, 1]]), '#083c4c');
  B.line([[-20, 1764], [500, 1776], [1100, 1758], [1620, 1770]], { w: 16, a: 0, b: 0 });
  for (const [x, y] of [[60, 1950], [1180, 1945], [1380, 1850], [760, 1960]]) B.line([[x, y], [x + 80, y + 3], [x + 170, y - 2]], { w: 11, color: '#14707c' });
  B.fill(closed([[80, 1872], [500, 1838], [1300, 1840], [1390, 1872], [900, 1910], [260, 1912]]), INK);
  const G = new Ink();
  for (const [x, y, s, q] of [[-545, -62, 0.95, 3], [20, -30, 0.8, 7]]) dust(G, x, y, s, { seed: q });
  dozen(G, DZ.hero);
  dust(G, -440, 8, 0.9, { seed: 5 });
  // flour falling from the raised fist
  for (const [x, y, z] of [[470, -1010, 11], [520, -930, 7], [170, -1130, 9], [130, -1210, 6], [500, -1130, 6], [440, -900, 6]]) G.fill(ell(x, y, z), C.cream);
  return [1600, 2000, rect(1600, 2000, '#0e7480') + B + place(G, 800, 1868, 1.2)];
};

const label = (G, s, x, y) => letter(G, s, x - textWidth(s, 26) / 2, y, 26, { color: INK, out: 0, w: 15, jig: 2 });
const sheet = (cells, bg, spots) => {
  const B = new Ink({ dot: 14 });
  let art = '';
  B.fill(closed([[-20, 868, 1], [700, 876], [1600, 862], [2420, 872, 1], [2420, 1020, 1], [-20, 1020, 1]]), spots[4]);
  cells.forEach((c, i) => { const b = cloud(c.cx, c.cy, c.rx, c.ry, 9, 0.12, i + 3); B.fill(b, spots[i]); B.halftone(cloud(c.cx + 30, c.cy + 50, c.rx * 0.8, c.ry * 0.72, 9, 0.12, i + 3), spots[(i + 1) % 4]); });
  for (const c of cells) { if (c.ground) B.fill(ell(c.x + (c.gx || 0), 892, c.ground, 17), INK); const G = new Ink(); c.draw(G); art += place(G, c.x, c.y ?? 880, c.s); }
  const L = new Ink();
  cells.forEach((c) => label(L, c.label, c.lx ?? c.cx, 942));
  return [2400, 1000, rect(2400, 1000, bg) + B + art + L];
};

const posesA = () => sheet([
  { label: 'IDLE', x: 225, cx: 230, cy: 520, rx: 190, ry: 300, s: 0.64, ground: 200, draw: (G) => twang(G, TW.idle) },
  { label: 'FORWARD SMASH', x: 868, cx: 860, cy: 520, rx: 320, ry: 300, s: 0.62, ground: 105, gx: -90, draw: (G) => {
    impact(G, 600, -440, 250, { seed: 3, sx: 0.8 }); streaks(G, 360, -470, 0, { n: 5, len: 330, spread: 250, w: 13, seed: 2 }); twang(G, TW.smash); } },
  { label: 'DOWN AIR', x: 1606, cx: 1625, cy: 490, rx: 210, ry: 320, s: 0.58, y: 812, draw: (G) => {
    impact(G, 96, 20, 230, { seed: 6, rot: 90, sx: 0.62 }); streaks(G, 130, -420, 90, { n: 5, len: 420, spread: 330, w: 13, seed: 5 }); twang(G, TW.dair); } },
  { label: 'UP SPECIAL', x: 2156, cx: 2150, cy: 500, rx: 205, ry: 320, s: 0.56, y: 862, draw: (G) => {
    streaks(G, -250, -120, -66, { n: 5, len: 260, spread: 330, w: 13, seed: 8 }); twang(G, TW.rise); } },
], C.paper, ['#ffe08a', '#d9cdfb', '#ffd0b0', '#d9cdfb', '#eed5b4']);

const posesB = () => sheet([
  { label: 'IDLE', x: 265, cx: 290, cy: 540, rx: 230, ry: 290, s: 0.53, ground: 270, gx: 20, draw: (G) => dozen(G, DZ.idle) },
  { label: 'FORWARD SMASH', x: 880, cx: 940, cy: 520, rx: 340, ry: 300, s: 0.5, ground: 200, gx: -90, draw: (G) => {
    impact(G, 850, -420, 330, { seed: 9, sx: 0.8, n: 13 }); streaks(G, 420, -430, 0, { n: 6, len: 420, spread: 480, w: 16, seed: 3 }); dozen(G, DZ.smash); } },
  { label: 'DOWN AIR', x: 1690, cx: 1670, cy: 490, rx: 230, ry: 320, s: 0.47, y: 806, draw: (G) => {
    impact(G, 230, -20, 380, { seed: 12, rot: 90, sx: 0.55, n: 13 }); streaks(G, 230, -500, 90, { n: 6, len: 420, spread: 560, w: 16, seed: 4 }); dozen(G, DZ.dair); } },
  { label: 'UP SPECIAL', x: 2162, cx: 2162, cy: 500, rx: 175, ry: 320, s: 0.47, y: 850, draw: (G) => {
    dozen(G, DZ.rise); for (const [x, y] of [[-70, -20], [90, -10], [10, 10]]) G.line([[x, y - 40], [x + 6, y], [x - 4, y + 34]], { w: 13, a: 0.1, b: 0.6 }); } },
], C.paper, ['#ffd0b0', '#d9cdfb', '#ffe08a', '#bfe6dc', '#eed5b4']);

const silhouettes = () => {
  const B = new Ink({ dot: 14 }), L = new Ink();
  let art = '';
  const add = (fn, p, x, y, s) => { const G = new Ink({ flat: '#0c0814' }); fn(G, p); art += place(G, x, y, s); };
  add(twang, TW.idle, 400, 402, 0.38); add(twang, TW.smash, 1080, 402, 0.38);
  add(dozen, DZ.idle, 370, 846, 0.345); add(dozen, DZ.smash, 1070, 846, 0.345);
  for (const y of [406, 850]) L.line([[60, y], [500, y + 2], [1000, y - 1], [1540, y + 1]], { w: 5, a: 0.02, b: 0.02 });
  return [1600, 900, rect(1600, 900, C.paper) + art + L];
};

const jobs = { 'hero-a': [heroA, 2.4], 'hero-b': [heroB, 2.4], 'poses-a': [posesA, 1.4], 'poses-b': [posesB, 1.4], silhouettes: [silhouettes, 0, 0], gameplay: [gameplay, 0.9, 0.12] };
const want = process.argv.slice(2);
for (const [name, [fn, wobble, grain]] of Object.entries(jobs)) {
  if (want.length && !want.includes(name)) continue;
  const [w, h, art] = fn();
  shoot(name, w, h, print(w, h, art, { wobble, grain }), join(OUT, name + '.png'));
  console.log(name);
}
