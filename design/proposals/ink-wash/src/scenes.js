'use strict';
const SCENES = {
  sheet(z, q) {
    const b = q.get('who') === 'b', set = b ? GHANTA_POSES : SABET_POSES, names = Object.keys(set), W = 1900, H = 1500, P = new Ink(W, H);
    names.forEach((n, i) => { P.set(.5, 330 + (i % 3) * 630, (i < 3 ? 690 : 1420)); (b ? ghanta : sabet)(P, set[n]); });
    return P.finish();
  },
  // Debug: one pose on blank paper. ?who=a&pose=idle&w=&h=&s=&x=&y=
  pose(z, q) {
    const n = (k, d) => +(q.get(k) || d), W = n('w', 1000) * z, H = n('h', 1000) * z, P = new Ink(W, H, { sil: q.get('sil') });
    P.set(n('s', .85) * z, n('x', 450) * z, n('y', 950) * z);
    (q.get('who') === 'b' ? ghanta : sabet)(P, (q.get('who') === 'b' ? GHANTA_POSES : SABET_POSES)[q.get('pose')]);
    return P.finish();
  },
  heroA(z) {
    const W = 1600 * z, H = 2000 * z, P = new Ink(W, H, { grain: z }), s = 1.2 * z, X = 800 * z, Y = 1770 * z; P.set(s, X, Y);
    // moon disc and far gorge
    P.wash(limb([[110, -930], [111, -930]], 380), { tone: (x, y) => .07 + .13 * sstep(-1300, -560, y), knock: 0, halo: 0, rough: 2.5, edge: .12, edgeR: 8, mott: .8, grain: .6 });
    ridge(P, [[-1000, -360], [-560, -470], [-470, -400], [-330, -560], [-190, -380], [-40, -300], [140, -330], [300, -420], [420, -340], [1000, -520]], 330, .2); ridge(P, [[-1000, -230], [-500, -260], [-300, -170], [0, -140], [260, -190], [450, -150], [1000, -270]], 210, .3);
    // the kick, written as one stroke
    sweep(P, [[-330, 10], [40, 46], [420, -90], [560, -420], [500, -760], [330, -1080], [60, -1250]], [[0, 26], [.2, 78], [.55, 92], [.8, 60], [1, 22]], { ch: 'V', tone: [1.1, 1, .95, .9], dry: [.25, .1, .22, .5, .92], bristle: 16 });
    groundStroke(P, -420, 330, 16, 26);
    P.splat([360, -930], -70, { ch: 'V', n: 90, spread: 70, from: 60, dist: 330, size: 13, seed: 12 });
    sabet(P, SABET_POSES.hero);
    P.splat([-60, 10], 200, { n: 40, spread: 26, from: 60, dist: 300, size: 9, seed: 6 });
    P.set(z, 0, 0); brushText(P, 'SABET', 110, 250, 118, { w: .08 }); seal(P, 162, 340, 48, 'V', 'a');
    return P.finish();
  },
  heroB(z) {
    const W = 1600 * z, H = 2000 * z, P = new Ink(W, H, { grain: z }), s = 1.02 * z, X = 846 * z, Y = 1790 * z; P.set(s, X, Y);
    ridge(P, [[-1100, -560], [-600, -640], [-430, -560], [-250, -820], [-80, -700], [120, -940], [330, -1180], [480, -1000], [620, -1060], [1100, -800]], 700, .2); ridge(P, [[-1100, -300], [-560, -340], [-300, -250], [0, -210], [350, -300], [560, -420], [1100, -360]], 300, .28);
    // the bell's path
    sweep(P, [[330, -20], [-60, 40], [-430, -60], [-660, -380], [-690, -760], [-560, -1100], [-250, -1370], [120, -1450]], [[0, 30], [.25, 105], [.55, 125], [.8, 84], [1, 20]], { ch: 'G', tone: [.9, .85, .8, .7], dry: [.4, .16, .2, .5, .94], bristle: 18 });
    groundStroke(P, -560, 600, 12, 34, { seed: 5 });
    ghanta(P, GHANTA_POSES.hero);
    for (const [x, w] of [[-250, 170], [180, 190]]) for (const d of [1, 1.6]) P.stroke([[x - w * d, 14 + d * 12], [x, 26 + d * 22], [x + w * d, 12 + d * 12]], [.5, 5, .5], { tone: .9, dry: [.3, .2, .6] });
    P.splat([-560, -1190], -130, { ch: 'G', n: 60, spread: 80, from: 40, dist: 190, size: 13, seed: 12 }); P.splat([-250, 0], 200, { n: 60, spread: 28, from: 60, dist: 330, size: 12, seed: 6 }); P.splat([200, 0], -20, { n: 50, spread: 26, from: 60, dist: 330, size: 12, seed: 9 });
    P.set(z, 0, 0); brushText(P, 'GHANTA', 1490, 250, 118, { w: .085, align: 'right' }); seal(P, 1436, 340, 48, 'G', 'b');
    return P.finish();
  },
  posesA(z) {
    const P = new Ink(2400 * z, 1000 * z, { grain: z }), s = .55 * z, S = SABET_POSES, X = [218, 817, 1578, 2106], at = (i, y = 865) => P.set(s, X[i] * z, y * z);
    at(0); groundStroke(P, -260, 260, 14, 14); sabet(P, S.idle);
    at(1); sweep(P, [[-300, -250], [-100, -370], [180, -490], [430, -548]], [[0, 10], [.4, 56], [.8, 78], [1, 60]], { ch: 'V', dry: [.8, .45, .2, .42], tone: 1 }); groundStroke(P, -330, 200, 14, 14); burst(P, [590, -566], 0, 205, { seed: 4 }); sabet(P, S.fsmash);
    at(2, 742); sweep(P, [[10, -1010], [30, -640], [40, -300], [44, -60]], [[0, 16], [.4, 56], [.85, 84], [1, 60]], { ch: 'V', dry: [.9, .55, .25, .42], tone: 1 }); burst(P, [48, 70], 90, 190, { seed: 9 }); sabet(P, S.dair);
    at(3, 780); sweep(P, [[-250, 170], [60, 190], [300, 60], [270, -120], [20, -190], [-270, -250], [-360, -420], [-200, -560], [120, -600], [350, -700], [390, -900], [250, -1080], [60, -1150]], [[0, 12], [.3, 44], [.6, 50], [1, 12]], { ch: 'V', dry: [.5, .2, .3, .5, .9], tone: 1 }); sabet(P, S.upb);
    P.set(z, 0, 0); ['IDLE', 'FORWARD SMASH', 'DOWN AIR', 'UP SPECIAL'].forEach((t, i) => brushText(P, t, [218, 830, 1600, 2110][i], 970, 22, { align: 'center', w: .08, gap: .26, slant: .06, dry: 0 }));
    return P.finish();
  },
  posesB(z) {
    const P = new Ink(2400 * z, 1000 * z, { grain: z }), s = .545 * z, S = GHANTA_POSES, X = [250, 845, 1778, 2196], at = (i, y = 865, k = 1) => P.set(s * k, X[i] * z, y * z);
    at(0); groundStroke(P, -330, 460, 14, 16); ghanta(P, S.idle);
    at(1); sweep(P, [[-330, -760], [40, -980], [520, -900], [860, -620], [900, -330]], [[0, 12], [.4, 90], [.8, 130], [1, 90]], { ch: 'G', dry: [.85, .5, .25, .3], tone: .9, bristle: 17 }); groundStroke(P, -450, 420, 14, 18); burst(P, [1040, -330], 0, 230, { ch: 'G', seed: 4 }); ghanta(P, S.fsmash);
    at(2, 738); sweep(P, [[0, -1150], [20, -700], [30, -300], [30, 0]], [[0, 30], [.4, 110], [.85, 140], [1, 120]], { ch: 'G', dry: [.9, .6, .4, .4], tone: .8, bristle: 18 }); burst(P, [30, 70], 90, 230, { ch: 'G', seed: 9 }); ghanta(P, S.dair);
    at(3, 850, .92); sweep(P, [[-60, 130], [-170, -300], [0, -800], [130, -1330]], [[0, 20], [.4, 90], [.85, 110], [1, 60]], { ch: 'G', dry: [.85, .5, .3, .5], tone: .8, bristle: 17 }); ghanta(P, S.upb);
    P.set(z, 0, 0); ['IDLE', 'FORWARD SMASH', 'DOWN AIR', 'UP SPECIAL'].forEach((t, i) => brushText(P, t, [250, 930, 1795, 2215][i], 970, 22, { align: 'center', w: .08, gap: .26, slant: .06, dry: 0 }));
    return P.finish();
  },
  silhouettes(z) {
    const P = new Ink(1600 * z, 900 * z, { sil: true }), at = (x, y, k = 1) => P.set(.365 * k * z, x * z, y * z);
    at(420, 428); sabet(P, SABET_POSES.idle); at(1000, 428); sabet(P, SABET_POSES.fsmash); at(420, 868); ghanta(P, GHANTA_POSES.idle); at(960, 868); ghanta(P, GHANTA_POSES.fsmash);
    return P.finish({ vig: 0 });
  },
  gameplay(z) {
    const W = 2560 * z, H = 1440 * z, P = new Ink(W, H, { grain: z }), px = () => P.set(z, 0, 0); px();
    // distance: pale sun, three planes of gorge, a drowned temple
    P.wash(limb([[1830, 330], [1831, 330]], 170), { ch: 'V', tone: .1, knock: 0, halo: 0, rough: 3, edge: .05, mott: .6, grain: .6 });
    ridge(P, [[-60, 560], [160, 420], [300, 500], [470, 250], [600, 180], [720, 330], [900, 460], [1150, 520], [1500, 480], [1750, 540], [1960, 380], [2110, 230], [2230, 300], [2400, 180], [2640, 320]], 720, .13);
    ridge(P, [[-60, 760], [130, 640], [300, 700], [480, 820], [800, 900], [1300, 930], [1800, 880], [2100, 740], [2320, 620], [2460, 680], [2640, 600]], 520, .17);
    { const roof = (x, y, w) => { P.stroke([[x - w, y + 9], [x - w * .55, y - 2], [x, y - w * .42], [x + w * .55, y - 2], [x + w, y + 9]], [1, 6, 8, 6, 1], { tone: .32, dry: .15, fx: 1 }); P.wash([[x - w * .5, y], [x + w * .5, y], [x + w * .46, y + w * .5], [x - w * .46, y + w * .5]], { tone: .13, knock: 0, halo: 0, fx: 1 }); }; roof(330, 1010, 74); roof(330, 956, 56); roof(330, 908, 40); }
    for (const [x, y, w] of [[260, 1130, 380], [2280, 1100, 420], [2050, 1180, 300], [480, 1210, 420]]) P.stroke([[x - w, y], [x - w * .3, y - 8], [x + w * .3, y + 5], [x + w, y]], [3, 15, 12, 2], { tone: .14, dry: [.3, .3, .5, .8], bristle: 10, fx: 1 });
    // main platform: a slab of cliff whose right end the painter never finished
    const top = 970, slab = blob([[560, top + 10, 1], [2010, top + 10, 1], [2022, top + 22, 1], [1960, top + 46], [1870, top + 66], [1770, top + 116], [1640, top + 134], [1540, top + 176], [1420, top + 166], [1290, top + 208], [1160, top + 192], [1040, top + 170], [930, top + 178], [800, top + 118], [700, top + 98], [610, top + 54], [552, top + 28, 1]]);
    P.wash(slab, { tone: (x, y) => lerp(.95, .12, sstep(1300, 1960, x)) * lerp(1, .55, sstep(top + 40, top + 280, y)), rough: 4, halo: 4, edge: .35, edgeR: 10, mott: .5, dryAng: 78, dryF: .09, dry: (x, y) => .34 * sstep(top + 30, top + 180, y) });
    P.clip(slab); { const r = rng(14); for (let i = 0; i < 70; i++) { const x = 580 + r() * 1400, y = top + 34 + r() * 150, L = 40 + r() * 90, k = lerp(1, .4, sstep(1300, 1960, x)); P.stroke([[x, y], [x + 10 - r() * 20, y + L * .5], [x - 14 + r() * 10, y + L]], [2, 5 + r() * 9, 1], i % 3 ? { tone: 1.2 * k, dry: [.2, .45, .8], bristle: 5 } : { erase: .5, dry: [.45, .5, .8], bristle: 8 }); } } P.clip(null);
    const deck = (x0, x1, y, w, s) => { P.stroke([[x0, y + w], [lerp(x0, x1, .3), y + w], [lerp(x0, x1, .7), y + w], [x1, y + w]], w, { tone: [1.5, 1.45, 1.4, 1.2], dry: [.05, .1, .2, .5], bristle: 7, rough: .05, halo: 3, butt: true, seed: s }); };
    deck(548, 2026, top, 10, 3); P.stroke([[570, top + 27], [1000, top + 29], [1500, top + 26], [1980, top + 28]], [1, 2.4, 2, .6], { erase: .7, dry: [.2, .4, .6] });
    // three floating platforms: one horizontal stroke each, hard top edge, dripping
    for (const [x, y, w, s] of [[740, 690, 165, 5], [1870, 690, 165, 6], [1300, 440, 165, 7]]) { P.stroke([[x - w, y + 15], [x - w * .3, y + 15], [x + w * .3, y + 15], [x + w, y + 15]], [15, 15, 14, 13], { tone: [1.3, 1.1, 1.05, .9], dry: [.08, .2, .3, .62], bristle: 8, rough: .06, halo: 4, butt: true, seed: s }); P.stroke([[x - w, y + 2], [x + w * .2, y + 2], [x + w, y + 2]], [2.6, 2.6, 2], { tone: 1.5, dry: [0, .1, .3] }); const r = rng(s); for (let i = 0; i < 6; i++) { const X = x - w * .85 + r() * w * 1.5, L = 14 + r() * 40; P.stroke([[X, y + 26], [X + 1, y + 26 + L * .6], [X, y + 26 + L]], [3, 1.6, 2.6], { tone: .9, dry: .05 }); } }
    // the exchange: Sabet's forward smash launches Ghanta
    const a = [1060, top], s = .27, cx = a[0] + 500 * s, cy = a[1] - 566 * s, b = [1650, 720];
    sweep(P, [[cx + 30, cy - 8], [1340, 800], [1480, 700], [1590, 622]], [[0, 10], [.3, 30], [.75, 52], [1, 40]], { tone: [.55, .5, .45], dry: [.75, .5, .4, .45], bristle: 15, cover: .3 });
    sweep(P, [[cx + 20, cy + 6], [1350, 822], [1490, 735], [1600, 660]], [[0, 4], [.4, 13], [.8, 18], [1, 10]], { ch: 'V', tone: .95, dry: [.4, .3, .4, .6], bristle: 9 });
    for (const [x, y, r0] of [[1335, 800, 26], [1450, 716, 36]]) P.stroke(Array.from({ length: 15 }, (_, i) => { const f = frame([x, y], -40), t = i / 14 * 300 * D2R; return f(Math.cos(t) * r0 * .42, Math.sin(t) * r0 * 1.5); }), [1, 4.5, 3.5, .6], { tone: 1.1, dry: [.1, .2, .5], halo: 2 });
    px(); burst(P, [cx + 30, cy - 2], -30, 135, { seed: 4, n: 34, drops: 70 });
    P.set(s * z, a[0] * z, a[1] * z); sweep(P, [[-330, -290], [-120, -390], [180, -500], [420, -548]], [[0, 8], [.4, 50], [.8, 70], [1, 50]], { ch: 'V', dry: [.85, .5, .25, .4] }); sabet(P, SABET_POSES.fsmash);
    P.set(.25 * z, b[0] * z, b[1] * z, -1); ghanta(P, GHANTA_POSES.hurt);
    P.set(z, 0, 0); P.splat([a[0] - 40, top - 2], 200, { n: 26, spread: 20, from: 10, dist: 90, size: 5, seed: 5 });
    // HUD: brush plates, heads, percent, stocks as pressed seals
    const plate = (x, ch, who, pct, name, stocks, hot) => {
      P.stroke([[x - 60, 1322], [x + 90, 1312], [x + 300, 1320], [x + 470, 1310]], [40, 54, 50, 34], { tone: .16, dry: [.2, .1, .3, .75], bristle: 14, rough: .04, butt: true, cover: .75, edgeDry: .3 });
      P.stroke([[x - 60, 1376], [x + 120, 1381], [x + 460, 1374]], [3, 6, 2], { ch, tone: 1.1, dry: [.1, .15, .7] });
      brushText(P, String(pct), x + 130, 1356, 86, { w: .1, tone: 1.6, ch: 'K', gap: .1, halo: 2 }); const w = String(pct).length * 66; if (hot) P.k = 1; brushText(P, '%', x + 142 + w, 1354, 40, { w: .09, ch, tone: 1.2 });
      brushText(P, name, x + 130, 1412, 25, { w: .09, gap: .24, slant: .06 });
      for (let i = 0; i < 3; i++) { const X = x + 330 + i * 38; if (i < stocks) seal(P, X, 1400, 14, ch, who); else P.stroke([[X - 11, 1389], [X + 11, 1389], [X + 11, 1411], [X - 11, 1411], [X - 11, 1389]], 1.4, { tone: .5, dry: .3 }); }
      if (who === 'a') { P.set(.72 * z, (x + 14) * z, 1330 * z); sabetHead(P, [0, 0], 4, { lid: .5, crest: { ang: 196, spread: 24, bend: 10, len: 120 } }); } else { P.set(.33 * z, (x + 8) * z, 1350 * z); ghantaHead(P, [0, 0], 16, {}); } px();
    };
    plate(690, 'V', 'a', 47, 'SABET', 3); plate(1450, 'G', 'b', 128, 'GHANTA', 2, 1);
    brushText(P, '3:42', 1280, 104, 62, { align: 'center', w: .1, gap: .14, tone: 1.5 });
    return P.finish({ vig: .08 });
  },
};
