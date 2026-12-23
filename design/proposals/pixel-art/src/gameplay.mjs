// Match frame, 1280x720 native pixels at 2x. Usage: node gameplay.mjs out.png
import { Img, render, rng, hex, inPoly } from './engine.mjs';
import { MATS } from './palette.mjs';
import { PELL, BOURDON } from './poses.mjs';
import { pell } from './pell.mjs';
import { bourdon } from './bourdon.mjs';
import * as S from './scenery.mjs';
import * as FX from './fx.mjs';
const W = 1280, H = 720, im = new Img(W, H), G = 506, R = rng(12);

// ---------- background: pale and low contrast, so both fighters stay the darkest, most saturated shapes ----------
im.grad(0, 600, ['#7f86cf', '#a096d6', '#c9a6d8', '#eab8cf', '#fccfc0', '#ffe3bd', '#fff2d2'], 0.8);
im.disc(905, 292, 122, '#ffedc6'); im.disc(905, 292, 114, '#fff8e2');
S.clouds(im, S.bank(40, 300, 150, 17, 3), ['#c9a6d8', '#e3bbd8', '#f8d2d2', '#fff0de'], 0.5, -0.6, 170); S.clouds(im, S.bank(1040, 1300, 112, 15, 9), ['#a096d6', '#c9a6d8', '#eab8cf', '#fcd6cc'], -0.5, -0.4, 129); S.clouds(im, S.bank(610, 780, 92, 11, 19), ['#a096d6', '#c9a6d8', '#eab8cf', '#fcd6cc'], 0.5, -0.6, 104);
const far = { rock0: '#a79ad4', rock1: '#b7a6d8', rock2: '#d3b6dc', snow0: '#c2b6e4', snow1: '#e6d3ea', snow2: '#fff4ea' }, mid = { rock0: '#8580c2', rock1: '#978dca', rock2: '#b59ed2', snow0: '#a6a2da', snow1: '#cdbde4', snow2: '#f8e2ea' };
S.peak(im, 700, 262, 0.8, 0.75, H, far, 5, 60); S.peak(im, 1130, 214, 0.62, 0.8, H, far, 15, 80); S.peak(im, 420, 300, 0.9, 0.9, H, far, 33, 40);
S.peak(im, 168, 250, 0.7, 0.62, H, mid, 22, 70); S.peak(im, 1010, 392, 1.0, 0.9, H, mid, 41, 26); S.peak(im, 560, 420, 1.1, 1.0, H, mid, 51, 20);
const tw = { wall: '#7a74b8', lit: '#a693cc', dark: '#565198', bell: '#ffd98a', roof: '#a5669c', roofL: '#cf82a4' }; S.belfry(im, 168, 262, 24, tw); S.belfry(im, 214, 336, 17, tw); S.belfry(im, 1130, 226, 18, tw); S.belfry(im, 1190, 330, 22, tw);
const dim = [['#b0749f', '#dc98ac'], ['#7aa6c0', '#a8d6cc'], ['#cdb2a8', '#f6deb0'], ['#a9b0d8', '#e8ecf6']];
S.pennants(im, 180, 238, 640, 330, 40, 26, 11, dim, '#7a74b8'); S.pennants(im, 1130, 208, 720, 300, 34, 24, 11, dim, '#7a74b8');
S.farKite(im, 520, 130, 11, '#d889a4', '#fff0dc', '#a096d6'); S.farKite(im, 330, 92, 8, '#8fc4c8', '#f6fbff', '#a096d6'); S.farKite(im, 1010, 170, 9, '#f3cf8c', '#d889a4', '#a096d6');
S.clouds(im, S.bank(-30, 1310, 560, 34, 14), ['#a896d2', '#c9aedb', '#e9c3d6', '#fbdcd2', '#fff2e2']); S.clouds(im, S.bank(-30, 1310, 640, 40, 24), ['#b9a3d8', '#dbb9dc', '#f6cdd4', '#ffe6d8', '#fffaf0']);

// ---------- stage: the top storey of a broken belfry ----------
const st = { s0: '#3a3a7c', s1: '#4c4d94', s2: '#5d62aa', line: '#26245a', snow0: '#8f9fd8', snow1: '#d5e2f6', snow2: '#ffffff' };
const L = 236, Rr = 1044, lay = new Img(W, H); S.ledge(lay, L - 8, Rr + 8, G, 190, st, 7, false);
const under = [[L, G], [Rr, G], [Rr, G + 34], [Rr - 34, G + 46], [Rr - 74, G + 92], [Rr - 190, G + 104], [Rr - 216, G + 150], [700, G + 168], [580, G + 168], [L + 216, G + 150], [L + 190, G + 104], [L + 74, G + 92], [L + 34, G + 46], [L, G + 34]];
im.each(L - 2, G, Rr + 2, G + 172, (x, y) => inPoly(under, x + 0.5, y + 0.5) ? 0 : null);
for (let y = G; y < G + 170; y++) for (let x = L - 2; x < Rr + 2; x++) { const a = inPoly(under, x + 0.5, y + 0.5); if (a) { let c = lay.get(x, y); const d = y - G; if (d > 60 && c === hex(st.s2)) c = hex(st.s1); if (d > 96 && c === hex(st.s1)) c = hex(st.s0); const e = !inPoly(under, x + 0.5, y + 2.5) || !inPoly(under, x - 1.5, y + 0.5) || !inPoly(under, x + 2.5, y + 0.5); im.set(x, y, e ? hex(st.line) : c); } }
// arches with hanging bells
for (const [x, w] of [[430, 26], [640, 40], [850, 26]]) { const y = G + 40, f = (i, j) => (i - x) * (i - x) + Math.min(0, j - y - w * 0.4) ** 2 < w * w && j < y + w * 1.25; im.each(x - w - 5, y - w, x + w + 5, y + w * 1.25 + 4, (i, j) => f(i, j) ? '#1c1a48' : f(i - 3, j) || f(i + 3, j) || f(i, j + 3) ? '#8f9fd8' : null); const b = w * 0.42; im.rect(x - 1, y - w * 0.55, 2, w * 0.5, '#6d74b8'); im.poly([[x - b * 0.55, y - b * 0.4], [x + b * 0.55, y - b * 0.4], [x + b * 0.7, y + b * 0.7], [x + b, y + b * 1.3], [x - b, y + b * 1.3], [x - b * 0.7, y + b * 0.7]], (i) => i > x + b * 0.3 ? '#ffc84a' : i > x - b * 0.2 ? '#dd8a26' : '#a54a26'); im.disc(x, y + b * 1.5, b * 0.22, '#a54a26'); }
{ const s2 = new Img(W, H); S.ledge(s2, L - 6, Rr + 6, G, 13, st, 17, true); for (let i = 0; i < s2.px.length; i++) if (s2.px[i]) im.px[i] = s2.px[i]; im.rect(L - 6, G + 13, Rr - L + 12, 1, st.line); }
for (const x of [L - 6, Rr - 2]) { im.rect(x, G - 26, 8, 28, '#26245a'); im.rect(x + 1, G - 26, 6, 27, '#a35a38'); im.rect(x + 5, G - 26, 2, 27, '#d8934a'); im.poly([[x - 1, G - 26], [x + 9, G - 26], [x + 4, G - 34]], '#e0306f'); }
S.pennants(im, L + 40, G + 48, 400, G + 40, 12, 6, 12, [['#9c1b62', '#ff6a80'], ['#0e5a86', '#3fcfb8'], ['#a84a22', '#ffc23c']], '#26245a', 0.2); S.pennants(im, 880, G + 40, Rr - 40, G + 48, 12, 6, 12, [['#0e5a86', '#3fcfb8'], ['#a84a22', '#ffc23c'], ['#9c1b62', '#ff6a80']], '#26245a', 0.2);
// ---------- three floating platforms: plank decks slung with a counterweight bell ----------
for (const [x, y, w] of [[262, 384, 158], [860, 384, 158], [561, 246, 158]]) {
  im.poly([[x + 14, y + 8], [x + w - 14, y + 8], [x + w / 2 + 8, y + 24], [x + w / 2 - 8, y + 24]], '#3a1830'); im.poly([[x + 20, y + 9], [x + w - 20, y + 9], [x + w / 2 + 6, y + 21], [x + w / 2 - 6, y + 21]], (i) => i > x + w / 2 ? '#a35a38' : '#6b2f33');
  im.rect(x - 1, y - 1, w + 2, 11, '#3a1830'); for (let i = 0; i < w; i += 1) { const k = Math.floor(i / 19); im.rect(x + i, y, 1, 9, i % 19 === 18 ? '#3a1830' : ['#a35a38', '#b96a3e', '#96503a'][k % 3]); } im.rect(x, y, w, 2, '#f7cf7c'); im.rect(x, y + 2, w, 1, '#d8934a'); for (let i = 9; i < w; i += 19) im.rect(x + i, y + 5, 2, 2, '#3a1830');
  im.each(x, y - 3, x + w, y + 5, (i, j) => { const t = Math.sin(i * 0.21 + x) + Math.sin(i * 0.083 + y); return j < y + t * 1.7 ? (j < y - 1 ? '#ffffff' : '#d5e2f6') : null; });
  const cx = x + w / 2; im.poly([[cx - 5, y + 23], [cx + 5, y + 23], [cx + 7, y + 32], [cx + 10, y + 37], [cx - 10, y + 37], [cx - 7, y + 32]], '#33122f'); im.poly([[cx - 4, y + 24], [cx + 4, y + 24], [cx + 6, y + 32], [cx + 8, y + 36], [cx - 8, y + 36], [cx - 6, y + 32]], (i) => i > cx + 1 ? '#ffc84a' : i > cx - 3 ? '#dd8a26' : '#a54a26'); im.disc(cx, y + 38, 2, '#dd8a26');
}

// ---------- fighters and hit ----------
const PX = 468, SC = 1.06, hit = [PX + 101 * SC, G - 74 * SC], BX = 742, BY = 452, COOL = ['#0e5a86', '#159aa8', '#3fcfb8', '#a6f5cf', '#ffffff'];
im.disc(PX + 4, G + 2, 50, (x, y) => (x + y) & 1 && y > G ? '#6d74b8' : null, 5);
// launch trail: a tapering ribbon of hot air with torn edges, then shed smoke
const tr = t => [hit[0] + (BX - hit[0]) * t, hit[1] + (BY - 82 - hit[1]) * t - Math.sin(t * 3.14) * 10];
im.each(hit[0] - 10, 280, BX + 20, 480, (x, y) => { const t = (x - hit[0]) / (BX - hit[0]); if (t < 0 || t > 1) return null; const c = tr(t)[1], w = 7 + t * 44, d = (y - c) / w, k = Math.sin(Math.floor((d + 1) * 8) * 7.3) * 0.5 + 0.5; if (Math.abs(d) > 1 || t < k * 0.34) return null; const v = 1 - Math.abs(d) - (1 - t) * 0.12 + (k - 0.5) * 0.3; return v > 0.72 ? '#fffbd0' : v > 0.48 ? '#ffe066' : v > 0.24 ? '#ffa02e' : '#e8641e'; });
for (let k = 0; k < 15; k++) { const t = 0.12 + k * 0.058, p = tr(t), s = (k % 2 ? 1 : -1) * (12 + t * 42), r = 4 + t * 9 * (0.6 + R() * 0.6); im.disc(p[0], p[1] + s, r, '#b9a3d8'); im.disc(p[0] + r * 0.2, p[1] + s - r * 0.2, r * 0.78, '#f6cdd4'); im.disc(p[0] + r * 0.3, p[1] + s - r * 0.35, r * 0.42, '#fffaf0'); }
FX.smear(im, PX + 8 * SC, G - 60 * SC, 62 * SC, 102 * SC, 150, 0, COOL, { lanes: 10 });
const b = bourdon(BOURDON.hurt, {}), br = render(b.sc, MATS, { scale: SC, w: 240, h: 230, ox: 110, oy: 200, key: [-0.5, 0.65, 0.65], rim: [0.75, 0.4, -0.4], rimT: 0.35, amb: 0.25 });
im.blit(br, BX - 130, BY - 200, { flip: 1 });
const a = pell(PELL.fsmash, {}), ar = render(a.sc, MATS, { scale: SC, w: 300, h: 240, ox: 110, oy: 220, key: [0.5, 0.65, 0.65], rim: [-0.75, 0.5, -0.4], rimT: 0.35, amb: 0.25 });
im.blit(ar, PX - 110, G - 220);
FX.dust(im, PX - 48, G, -1, 9, ['#8f86c4', '#d5c6ea', '#ffffff'], 3); FX.dust(im, PX + 40, G, 1, 5, ['#8f86c4', '#d5c6ea', '#ffffff'], 8);
FX.burst(im, hit[0] + 6, hit[1], 46, 11, ['#9c1b62', '#ff6a80', '#ffe066', '#ffffff'], { rot: 0.25, step: 0.17, seed: 5 });
FX.ring(im, hit[0] + 6, hit[1], 62, 62, 3.4, '#ffffff', { col2: '#ff6a80', n: 3, gap: 0.22, ph: 0.12 }); FX.sparks(im, hit[0] + 6, hit[1], 44, 82, 26, ['#ffffff', '#ffe066', '#ff6a80'], 6);

// ---------- HUD ----------
// Glyphs are enlarged with an edge-aware doubling so that big digits stay crisp on the native grid.
const grow = g => { const h = g.length, w = g[0].length, at = (y, x) => y >= 0 && x >= 0 && y < h && x < w ? g[y][x] : 0, o = Array.from({ length: h * 2 }, () => new Array(w * 2).fill(0)); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const p = g[y][x], A = at(y - 1, x), B = at(y, x + 1), C = at(y, x - 1), Dn = at(y + 1, x); o[y * 2][x * 2] = C === A && C !== Dn && A !== B ? A : p; o[y * 2][x * 2 + 1] = A === B && A !== C && B !== Dn ? B : p; o[y * 2 + 1][x * 2] = Dn === C && Dn !== B && C !== A ? C : p; o[y * 2 + 1][x * 2 + 1] = B === Dn && B !== A && Dn !== C ? Dn : p; } return o; };
const big = (s, x, y, n, cols, line, sl = 0.18) => { for (const pass of [0, 1]) { let cx = x; for (const ch of s) { const t = new Img(5, 7); S.text(t, ch, 0, 0, '#ffffff'); let g = Array.from({ length: 7 }, (_, j) => Array.from({ length: 5 }, (_, i) => t.px[j * 5 + i] ? 1 : 0)); const k = ch === '%' ? n - 1 : n; for (let q = 0; q < k; q++) g = grow(g); const h = g.length, off = (7 << n) - h; g.forEach((r, j) => r.forEach((v, i) => { if (!v) return; const X = cx + i + Math.round((h - j) * sl), Y = y + j + off; if (!pass) for (let a = -3; a <= 3; a++) for (let c = -3; c <= 4; c++) im.set(X + a, Y + c, line); else im.set(X, Y, cols[Math.min(cols.length - 1, Math.floor(j / h * cols.length))]); })); cx += (6 << k) - (k > 1 ? 2 : 0); } } };
const kiteIcon = (x, y) => { im.poly([[x, y - 9], [x + 9, y - 2], [x, y + 11], [x - 9, y - 2]], '#131338'); im.poly([[x, y - 7], [x + 7, y - 2], [x, y + 8], [x - 7, y - 2]], (i, j) => (i >= x) === (j < y - 2) ? '#3fcfb8' : i >= x ? '#ff6a80' : '#f6fbff'); };
const bellIcon = (x, y) => { im.poly([[x - 5, y - 8], [x + 5, y - 8], [x + 7, y + 3], [x + 10, y + 9], [x - 10, y + 9], [x - 7, y + 3]], '#1e0a22'); im.poly([[x - 3, y - 6], [x + 3, y - 6], [x + 5, y + 3], [x + 8, y + 7], [x - 8, y + 7], [x - 5, y + 3]], (i, j) => j > y + 4 ? '#7ccf9d' : i > x ? '#ffc84a' : '#dd8a26'); im.disc(x, y + 9, 2, '#ffc84a'); };
const head = (m, P, hs, c, x, y, w, h, flip) => { const { sc, joints } = m, r = render(sc, MATS, { scale: hs, w, h, ox: w / 2 - joints.head[0] * hs + P[0], oy: h / 2 + joints.head[1] * hs + P[1], key: [0.5, 0.65, 0.65], rim: [-0.75, 0.5, -0.4], rimT: 0.35, amb: 0.25 }); const x0 = c < 400 && x < 400 ? 350 : 700; for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const v = r.px[j * w + i], X = x + i, Y = y + j; if (v && Y < 697 && X > x0 + 16 - (Y - 627) * 0.171 && (Y < 627 || X < x0 + 84 - (Y - 627) * 0.186)) im.set(X, Y, v); } };
const plate = (x, c0, c1, c2) => { im.poly([[x + 14, 624], [x + 232, 624], [x + 218, 700], [x, 700]], '#131338'); im.poly([[x + 16, 627], [x + 228, 627], [x + 215, 697], [x + 4, 697]], c0); im.poly([[x + 16, 627], [x + 84, 627], [x + 71, 697], [x + 4, 697]], c1); im.poly([[x + 84, 627], [x + 88, 627], [x + 75, 697], [x + 71, 697]], c2); };
plate(350, '#1e2354', '#159aa8', '#ff6a80'); plate(700, '#46203b', '#a8202f', '#ffc84a');
head(pell({ ...PELL.idle, kite: null, braid: [[-12, 104, -14], [-18, 92, -14], [-20, 80, -14]] }, { hero: 1 }), [4, 6], 1.85, 4, 354, 603, 84, 94); head(bourdon({ ...BOURDON.idle, headR: [40, 6, 0] }, {}), [-1, 14], 0.86, -4, 700, 599, 92, 98);
big('PELL', 450, 630, 1, ['#a6f5cf', '#3fcfb8'], '#131338', 0); big('BOURDON', 798, 630, 1, ['#ffe066', '#ffa02e'], '#22061f', 0);
big('38', 446, 648, 2, ['#ffffff', '#fff6d6', '#ffe9b0'], '#131338'); big('%', 494, 648, 2, ['#fff6d6', '#ffe9b0'], '#131338'); big('117', 794, 648, 2, ['#ffd34d', '#ff8748', '#e8412e'], '#22061f'); big('%', 864, 648, 2, ['#ff8748', '#e8412e'], '#22061f');
for (let k = 0; k < 3; k++) kiteIcon(460 + k * 24, 686 - 0); for (let k = 0; k < 2; k++) bellIcon(810 + k * 26, 685);
im.poly([[588, 16], [692, 16], [684, 50], [596, 50]], '#131338'); im.poly([[591, 18], [689, 18], [682, 48], [598, 48]], '#1e2354'); big('2:41', 595, 20, 2, ['#ffffff', '#d5e2f6'], '#131338', 0);
im.save(process.argv[2], +(process.argv[3] || 2));
