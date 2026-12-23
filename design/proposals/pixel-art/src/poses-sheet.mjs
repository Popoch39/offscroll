// Four poses side by side, 600x250 native pixels at 4x. Usage: node poses-sheet.mjs a|b out.png
import { Img, render } from './engine.mjs';
import { MATS } from './palette.mjs';
import { PELL, BOURDON } from './poses.mjs';
import { pell } from './pell.mjs';
import { bourdon } from './bourdon.mjs';
import * as S from './scenery.mjs';
import * as FX from './fx.mjs';
const [, , who, out, K = 4] = process.argv, W = 600, H = 250, G = 224, a = who === 'a', SC = a ? 1.12 : 1.0, im = new Img(W, H);
const T = a ? { bg: ['#4b4590', '#5a56b0'], disc: ['#8a68bc', '#c67cb4'], floor: '#37306f', lip: '#f2969c', ink: '#fff0bd' } : { bg: ['#0f1c4a', '#14285c'], disc: ['#1f5585', '#348296'], floor: '#0a1030', lip: '#6bb5a6', ink: '#dcf5d2' };
const COOL = ['#0e5a86', '#159aa8', '#3fcfb8', '#a6f5cf', '#ffffff'], HOT = ['#a8202f', '#e8641e', '#ffa02e', '#ffe066', '#fffbd0'];
const panels = a ? [
  { n: 'idle', t: 'IDLE', w: 134, ox: 82, y: 0 },
  { n: 'fsmash', t: 'FORWARD SMASH', w: 226, ox: 82, y: 0, back: (p, u) => { FX.smear(im, ...p(8, 60), 62 * u, 100 * u, 150, 0, COOL, { lanes: 10 }); FX.speed(im, ...p(-72, 30), 0, 60, 60, 7, ['#f2969c', '#c67cb4'], 3); }, front: (p, u) => { const [x, y] = p(103, 73); FX.burst(im, x, y, 27, 9, ['#ff6a80', '#ffe066', '#ffffff'], { rot: 0.2, step: 0.28 }); FX.sparks(im, x, y, 20, 34, 12, ['#ffffff', '#ffe066'], 5); FX.dust(im, ...p(-46, 0), -1, 6, ['#37306f', '#c67cb4', '#ffd996']); } },
  { n: 'dair', t: 'DOWN AIR', w: 112, ox: 57, y: 8, back: (p, u) => { FX.streaks(im, ...p(8, 20), 0, 1, [[-24, 120, 2, '#159aa8'], [-16, 168, 2.5, '#3fcfb8'], [17, 150, 2.5, '#3fcfb8'], [25, 100, 2, '#159aa8'], [-9, 120, 2, '#a6f5cf'], [10, 96, 2, '#ffffff']]); }, front: (p) => { const [x, y] = p(5, 0); FX.burst(im, x, y, 24, 9, ['#ff6a80', '#ffe066', '#ffffff'], { sy: 0.6, step: 0.28, rot: 0.4 }); FX.dust(im, x + 14, y + 7, 1, 5, ['#37306f', '#c67cb4', '#ffd996'], 5); FX.dust(im, x - 14, y + 7, -1, 5, ['#37306f', '#c67cb4', '#ffd996'], 6); } },
  { n: 'upb', t: 'UP SPECIAL', w: 128, ox: 62, y: 2, back: (p, u) => { FX.streaks(im, ...p(0, 60), 0, -1, [[-42, 60, 2, '#8a68bc', -20], [-34, 84, 3, '#159aa8', 14], [-25, 70, 2, '#3fcfb8', -6], [34, 92, 3, '#159aa8', 6], [26, 64, 2, '#a6f5cf', 22], [44, 66, 2, '#8a68bc', -18], [-14, 62, 2, '#3fcfb8', -28], [12, 66, 2, '#3fcfb8', -30]]); FX.smear(im, ...p(4, 128), 38 * u, 56 * u, 200, 340, ['#159aa8', '#3fcfb8', '#a6f5cf'], { squash: 0.5, lanes: 6 }); } },
] : [
  { n: 'idle', t: 'IDLE', w: 144, ox: 62, y: 0 },
  { n: 'fsmash', t: 'FORWARD SMASH', w: 208, ox: 63, y: 0, back: (p, u) => { FX.smear(im, ...p(6, 66), 40 * u, 92 * u, 215, 355, ['#6e1232', ...HOT.slice(0, 4)], { squash: 0.62, lanes: 9 }); }, front: (p, u) => { const [x, y] = p(116, 53); FX.burst(im, x + 4, y, 30, 9, ['#e8641e', '#ffe066', '#ffffff'], { sx: 0.8, sy: 1.25, step: 0.28, rot: 0.1 }); for (const [d, h, w, c, e] of [[4, 40, 7, '#ffffff', '#ffe066'], [13, 52, 6, '#ffe066', '#ffa02e'], [22, 62, 5, '#ffa02e', '#e8641e']]) FX.ring(im, x + d - 8, y, 17, h, w, c, { col2: e, n: 1, gap: 0.5, ph: 0.75 }); FX.dust(im, ...p(-44, 0), -1, 6, ['#0a1030', '#6bb5a6', '#dcf5d2']); } },
  { n: 'dair', t: 'DOWN AIR', w: 128, ox: 54, y: 8, back: (p, u) => { FX.streaks(im, ...p(16, 40), 0, 1, [[-52, 120, 3, '#e8641e'], [-42, 150, 3, '#ffa02e'], [-26, 160, 4, '#e8641e'], [36, 120, 3, '#e8641e'], [26, 165, 3, '#ffa02e'], [6, 165, 3, '#ffe066']]); }, front: (p, u) => { const [x, y] = p(17, -2); FX.burst(im, x, y, 30, 9, ['#e8641e', '#ffe066', '#ffffff'], { sy: 0.45, step: 0.28 }); FX.ring(im, x, y, 54, 11, 4, '#ffffff', { col2: '#ffa02e', n: 3, gap: 0.14 }); } },
  { n: 'upb', t: 'UP SPECIAL', w: 120, ox: 56, y: 0, back: (p, u) => { FX.smear(im, ...p(2, 98), 38 * u, 62 * u, 265, 410, ['#6e1232', ...HOT.slice(0, 4)], { lanes: 7 }); } },
];
let x0 = 0;
panels.forEach((P, i) => {
  im.rect(x0, 0, P.w, H, T.bg[i % 2]); const cx = x0 + P.w / 2, u = SC, oy = G - P.y * SC, p = (x, y) => [x0 + P.ox + x * SC, oy - y * SC];
  im.disc(cx, 122, Math.min(92, P.w * 0.47), (x, y) => T.disc[(y + ((x & 1) ^ (y & 1)) * 3) > 150 ? 1 : 0]);
  im.rect(x0, G, P.w, H - G, T.floor); im.rect(x0, G, P.w, 1, T.lip); if (i) im.rect(x0, 0, 1, H, T.floor);
  x0 += P.w;
});
x0 = 0; const jobs = panels.map(P => { const j = { P, x: x0 }; x0 += P.w; return j; });
for (const { P, x } of jobs) {
  const oy = G - P.y * SC, p = (u, v) => [x + P.ox + u * SC, oy - v * SC]; im.c0 = x + 1; im.c1 = x + P.w; if (P.back) P.back(p, SC); im.c0 = im.c1 = 0;
  const { sc } = (a ? pell : bourdon)((a ? PELL : BOURDON)[P.n], {}), pad = 60, r = render(sc, MATS, { scale: SC, w: P.w + pad * 2, h: H, ox: P.ox + pad, oy, key: [0.5, 0.65, 0.65], rim: [-0.75, 0.5, -0.4], rimT: 0.35, amb: 0.23 });
  im.blit(r, x - pad, 0); im.c0 = x + 1; im.c1 = x + P.w; if (P.front) P.front(p, SC); im.c0 = im.c1 = 0;
  S.text(im, P.t, x + 6, H - 14, T.ink);
}
im.save(out, +K);
