// Key art, 320x400 native pixels at 5x. Usage: node hero.mjs a|b out.png
import { Img, render, rng } from './engine.mjs';
import { MATS } from './palette.mjs';
import { PELL, BOURDON } from './poses.mjs';
import { pell } from './pell.mjs';
import { bourdon } from './bourdon.mjs';
import * as S from './scenery.mjs';
import * as FX from './fx.mjs';
const [, , who, out, K = 5] = process.argv, W = 320, H = 400, im = new Img(W, H);

if (who === 'a') {
  im.grad(0, 330, ['#5a56b0', '#8a68bc', '#c67cb4', '#f2969c', '#ffb98a', '#ffd996', '#fff0bd'], 0.9);
  FX.glow(im, 182, 176, 168, ['#ffd996', '#ffe6a8'], 1.1); im.disc(182, 176, 112, '#fff0bd'); im.disc(182, 176, 106, '#fffbe2');
  S.clouds(im, S.bank(-20, 78, 92, 13, 4), ['#c67cb4', '#e89ab4', '#ffc4b0', '#ffe9cc'], 0.6, -0.5, 104);
  S.clouds(im, S.bank(262, 350, 54, 11, 8), ['#8a68bc', '#c084c4', '#f0a4b8', '#ffd4b8'], -0.6, 0.4, 65);
  const c = { rock0: '#6f62ae', rock1: '#8d78bf', rock2: '#b98fc6', snow0: '#a592d2', snow1: '#dcbbe0', snow2: '#fff1e4' };
  S.peak(im, 268, 196, 0.62, 0.7, 400, c, 5, 52); S.peak(im, 34, 232, 0.8, 0.55, 400, c, 12, 40);
  const c2 = { rock0: '#4b4590', rock1: '#6457a4', rock2: '#8a6cb8', snow0: '#7f74bf', snow1: '#b79ad6', snow2: '#f7cfdc' };
  S.peak(im, 150, 292, 0.95, 0.9, 400, c2, 21, 22); S.belfry(im, 276, 262, 16, { wall: '#5a4f9c', lit: '#b98fc6', dark: '#37306f', bell: '#ffd34d', roof: '#9c1b62', roofL: '#e0306f' }); S.peak(im, 276, 262, 0.7, 0.8, 400, c2, 31, 14);
  S.farKite(im, 292, 112, 8, '#e0306f', '#fff0bd', '#8a68bc'); S.farKite(im, 256, 34, 5, '#159aa8', '#f6fbff', '#5a56b0'); S.farKite(im, 22, 190, 6, '#ffc23c', '#e0306f', '#8a68bc');
  S.clouds(im, S.bank(-20, 350, 338, 26, 14), ['#7a68b8', '#b183c6', '#eea6bd', '#ffd9c4', '#fff6e2']);
  S.clouds(im, S.bank(-20, 350, 378, 22, 24), ['#8d78bf', '#cf97cc', '#ffc2c4', '#ffeeda', '#ffffff']);
  const pc = [['#9c1b62', '#ff6a80'], ['#0e5a86', '#3fcfb8'], ['#7d8cc4', '#ffffff'], ['#a84a22', '#ffc23c']];
  S.pennants(im, -6, 300, 330, 236, 30, 15, 13, pc, '#37306f', 0.5);
  const sc = pell(PELL.hero, { hero: 1 }), r = render(sc.sc, MATS, { scale: 2.2, w: W, h: H, ox: 180, oy: 378, key: [0.55, 0.6, 0.62], rim: [-0.75, 0.45, -0.45], rimT: 0.3, rimW: 2, amb: 0.24 });
  // the line: from her fist through the bridle to the kite eye
  FX.speed(im, 8, 352, -0.42, 90, 70, 9, ['#ffffff', '#ffe9cc'], 5);
  im.blit(r, 0, 0);
  // the line runs from the reel on her hip through her fist to the kite's bridle
  const P = v => [180 + v[0] * 2.2, 378 - v[1] * 2.2], rl = P(sc.joints.reel), fi = P(sc.joints.fist), ky = P([PELL.hero.kite.o[0] - 3, PELL.hero.kite.o[1] + 7]); let pv; const cord = (a, b, dx, dy, over) => { pv = a; for (let k = 1; k <= 90; k++) { const t = k / 90, x = a[0] + (b[0] - a[0]) * t + Math.sin(t * 3.14) * dx, y = a[1] + (b[1] - a[1]) * t + Math.sin(t * 3.14) * dy; if (over || r.solid[Math.round(y) * W + Math.round(x)] < 0) im.line(...pv, x, y, '#9c1b62'); pv = [x, y]; } };
  cord(ky, [fi[0] + 1, fi[1] - 13], -3, 0, true); cord([fi[0], fi[1] + 6], [rl[0] - 9, rl[1] - 9], -13, 14, false);
  S.pennants(im, -10, 366, 340, 398, -6, 10, 22, pc, '#23214f', 0.45);
} else {
  im.grad(0, 340, ['#0b0f33', '#111d4f', '#17346c', '#1f5585', '#348296', '#6bb5a6', '#b5e0bd'], 0.9);
  const R = rng(9); for (let k = 0; k < 90; k++) im.set(R() * W, R() * 190, R() < 0.3 ? '#fffbd0' : '#6bb5a6'); for (const [x, y] of [[292, 40], [252, 88], [150, 22], [306, 128]]) { im.rect(x - 2, y, 5, 1, '#b5e0bd'); im.rect(x, y - 2, 1, 5, '#b5e0bd'); im.set(x, y, '#ffffff'); }
  FX.glow(im, 74, 96, 120, ['#2b2a66', '#5c3260', '#a5442f', '#e8641e'], 0.9); FX.glow(im, 186, 176, 150, ['#1f5585', '#348296'], 1.1); im.disc(186, 176, 118, '#6bb5a6'); im.disc(186, 176, 113, '#b5e0bd'); im.disc(186, 176, 107, '#dcf5d2'); for (const [x, y, r] of [[236, 120, 12], [262, 168, 7], [214, 88, 6], [250, 210, 9], [120, 226, 11]]) { im.disc(x, y, r, '#b5e0bd'); im.disc(x + 1, y + 1, r - 2, '#c9ecc8'); }
  const c = { rock0: '#122a5c', rock1: '#1a3f73', rock2: '#28648c', snow0: '#2f6d94', snow1: '#5aa3ac', snow2: '#c4ead0' };
  S.peak(im, 292, 236, 0.75, 0.8, 400, c, 15, 40); S.peak(im, 22, 218, 0.8, 0.6, 400, c, 22, 44);
  S.belfry(im, 30, 258, 22, { wall: '#0f2350', lit: '#1a3f73', dark: '#080c28', bell: '#ffc84a', roof: '#3a0b2e', roofL: '#a8202f' }); S.belfry(im, 296, 280, 15, { wall: '#0f2350', lit: '#1a3f73', dark: '#080c28', bell: '#ffc84a', roof: '#3a0b2e', roofL: '#a8202f' });
  S.clouds(im, S.bank(-20, 350, 316, 22, 6), ['#122a5c', '#1f5585', '#348296', '#6bb5a6'], 0.2, -0.8);
  S.pennants(im, -4, 210, 130, 296, 14, 8, 10, [['#6e1232', '#dc4530'], ['#a84a22', '#ffc23c'], ['#1d5a62', '#7ccf9d']], '#080c28', 0.2); S.pennants(im, 330, 214, 226, 300, 12, 6, 10, [['#a84a22', '#ffc23c'], ['#1d5a62', '#7ccf9d'], ['#6e1232', '#dc4530']], '#080c28', 0.2);
  S.ledge(im, 0, W, 372, 30, { s0: '#122047', s1: '#1b3360', s2: '#2f5a84', line: '#0a1030', snow0: '#5aa3ac', snow1: '#a9dcc6', snow2: '#f0fff0' }, 3);
  const sc = bourdon(BOURDON.hero, { hero: 1 }), r = render(sc.sc, MATS, { scale: 1.8, w: W, h: H, ox: 173, oy: 374, key: [0.5, 0.62, 0.65], rim: [-0.8, 0.5, -0.3], rimT: 0.3, rimW: 2, amb: 0.22 });
  im.blit(r, 0, 0);
  FX.sparks(im, 74, 84, 44, 96, 30, ['#ffe066', '#ff9a2e', '#fffbd0'], 6);
  for (const s of [-1, 1]) for (let k = 0; k < 4; k++) { const n = sc.joints.H([s * 7, -6, 26]), x = 173 + n[0] * 1.8 + s * (8 + k * 7), y = 374 - n[1] * 1.8 + 5 + k * 3 - k * k * 2.6; FX.glow(im, x, y, 6 + k * 1.6, ['#b5e0bd', '#f0fff0'], 1.25 - k * 0.2); }
  for (let k = 0; k < 120; k++) { const s = R() < 0.18 ? 2 : 1; im.rect(R() * W, R() * H, s, s, R() < 0.5 ? '#ffffff' : '#b5e0bd'); }
}
im.save(out, +K);
