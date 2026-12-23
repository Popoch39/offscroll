'use strict';
// Scenery and effect marks. Stage units are screen pixels at 2560x1440, stage surface at y = 0, centre x = 0.

const WORLD_PARTS = (() => {
  const range = (pts, depth, tone, o) => P => ridge(P, pts, depth, tone, o);
  const far = [[-1700, 60], [-1400, -80], [-1180, -10], [-960, -260], [-800, -330], [-660, -180], [-450, -40], [-160, 20], [240, -20], [520, 40], [740, -120], [900, -270], [1030, -200], [1220, -330], [1500, -170], [1700, -240]];
  const near = [[-1700, 150], [-1300, 20], [-1080, 90], [-860, 220], [-480, 310], [60, 340], [620, 280], [940, 130], [1180, 10], [1330, 70], [1700, -30]];

  function temple(P) {
    const roof = (x, y, w) => { P.stroke([[x - w, y + 9], [x - w * .55, y - 2], [x, y - w * .42], [x + w * .55, y - 2], [x + w, y + 9]], [1, 6, 8, 6, 1], { tone: .4, dry: .15, fx: 1 }); P.wash([[x - w * .5, y], [x + w * .5, y], [x + w * .46, y + w * .5], [x - w * .46, y + w * .5]], { tone: .16, knock: 0, halo: 0, fx: 1 }); for (const k of [-.28, 0, .28]) P.stroke([[x + w * k, y + 4], [x + w * k, y + w * .46]], 2, { tone: .3, dry: .3, fx: 1 }); };
    roof(0, 0, 80); roof(0, -56, 60); roof(0, -106, 44); P.stroke([[0, -168], [0, -124]], [1, 3], { tone: .5, fx: 1 });
    for (let i = 0; i < 6; i++) P.stroke([[-110 + i * 9, 48 + i * 8], [0, 52 + i * 8], [110 - i * 12, 47 + i * 8]], [.6, 3, .6], { tone: .2 - i * .02, dry: .4, fx: 1 });
  }

  function slab(P) {
    const s = blob([[-740, 10, 1], [710, 10, 1], [724, 22, 1], [660, 46], [570, 66], [470, 116], [340, 134], [240, 176], [120, 166], [-10, 208], [-140, 192], [-260, 170], [-370, 178], [-500, 118], [-600, 98], [-690, 54], [-748, 28, 1]]);
    P.wash(s, { tone: (x, y) => lerp(1, .14, sstep(0, 680, x)) * lerp(1, .55, sstep(40, 280, y)), rough: 4, halo: 4, edge: .35, edgeR: 10, mott: .5, dryAng: 78, dryF: .09, dry: (x, y) => .34 * sstep(30, 180, y) });
    P.clip(s); const r = rng(14);
    for (let i = 0; i < 90; i++) { const x = -720 + r() * 1400, y = 34 + r() * 150, L = 40 + r() * 90, k = lerp(1, .4, sstep(0, 660, x)); P.stroke([[x, y], [x + 10 - r() * 20, y + L * .5], [x - 14 + r() * 10, y + L]], [2, 5 + r() * 9, 1], i % 3 ? { tone: 1.2 * k, dry: [.2, .45, .8], bristle: 5 } : { erase: .5, dry: [.45, .5, .8], bristle: 8 }); }
    P.clip(null);
    P.stroke([[-752, 10], [-300, 10], [300, 10], [728, 10]], 10, { tone: [1.5, 1.45, 1.4, 1.2], dry: [.05, .1, .2, .5], bristle: 7, rough: .05, halo: 3, butt: true, seed: 3 }); P.stroke([[-730, 27], [-300, 29], [200, 26], [680, 28]], [1, 2.4, 2, .6], { erase: .7, dry: [.2, .4, .6] });
    // roots, reeds and a mooring post on the finished end
    for (const [x, L, b] of [[-700, 96, 24], [-684, 130, 10], [-668, 84, -14], [-560, 60, 16], [-548, 84, 4]]) P.stroke([[x, 2], [x + b * .4, -L * .5], [x + b, -L]], [2.6, 2, .4], { tone: 1.1, dry: [0, .1, .4], halo: 1 });
    for (const [x, y] of [[-624, 40], [-420, 60], [-180, 70]]) P.stroke([[x, y], [x - 16, y + 70], [x + 8, y + 120], [x - 6, y + 170]], [3.4, 2.6, 2, .4], { tone: 1.2, dry: [0, .2, .5] });
  }
  function platform(P) {
    const w = 165; P.stroke([[-w, 15], [-w * .3, 15], [w * .3, 15], [w, 15]], [15, 15, 14, 13], { tone: [1.3, 1.1, 1.05, .9], dry: [.08, .2, .3, .62], bristle: 8, rough: .06, halo: 4, butt: true, seed: 5 }); P.stroke([[-w, 2], [w * .2, 2], [w, 2]], [2.6, 2.6, 2], { tone: 1.5, dry: [0, .1, .3] });
    const r = rng(5); for (let i = 0; i < 7; i++) { const X = -w * .85 + r() * w * 1.5, L = 14 + r() * 40; P.stroke([[X, 26], [X + 1, 26 + L * .6], [X, 26 + L]], [3, 1.6, 2.6], { tone: .9, dry: .05 }); }
  }
  const sun = P => P.wash(limb([[0, 0], [1, 0]], 170), { ch: 'V', tone: .12, knock: 0, halo: 0, rough: 3, edge: .06, mott: .6, grain: .6 });
  const water = P => { for (const [x, y, w] of [[-900, 0, 380], [900, -26, 420], [640, 58, 300], [-700, 88, 420]]) P.stroke([[x - w, y], [x - w * .3, y - 8], [x + w * .3, y + 5], [x + w, y]], [3, 15, 12, 2], { tone: .16, dry: [.3, .3, .5, .8], bristle: 10, fx: 1 }); };

  // ink-only effect marks; the shader can turn any of them into pigment
  const spike = seed => P => P.stroke([[0, 0], [100, 0], [260, 0]], [[0, 5], [.2, 15], [.55, 9], [1, .4]], { tone: 1.4, dry: [.02, .18, .6], bristle: 4, seed });
  const blot = seed => P => { const r = rng(seed), p = []; for (let i = 0; i < 26; i++) p.push(polar([0, 0], i / 26 * 360, 38 * (.8 + r() * .3) * (i % 5 === 0 ? 1.12 + r() * .45 : 1))); P.wash(blob(p), { tone: 1.3, rough: 2, knock: 0, edge: .3, edgeR: 4, mott: .3 }); P.splat([0, 0], 0, { n: 26, spread: 180, from: 40, dist: 60, size: 9, seed: seed + 3, tone: 1.3 }); };
  const dust = seed => P => P.stroke([[-60, 8], [-20, -14], [24, -16], [52, 6], [30, 22], [2, 16]], [[0, 2], [.4, 13], [.8, 10], [1, 1]], { tone: [.9, .7, .5], dry: [.2, .35, .7], bristle: 6, seed });
  const ground = P => groundStroke(P, -300, 300, 0, 15);

  // brush lettering for the damage plates
  Object.assign(GLYPH, { Z: [[[.06, .05], [.92, .02]], [[.9, .02], [.08, .95]], [[.06, .97], [.96, .92]]], V: [[[0, 0], [.48, 1]], [[.48, 1], [1, -.03]]], K: [[[.1, 0], [.12, 1.03]], [[.88, 0], [.14, .56]], [[.3, .46], [.94, 1.02]]], Y: [[[.02, 0], [.5, .5]], [[.98, 0], [.5, .5], [.46, 1.03]]], J: [[[.2, .02], [.98, 0]], [[.7, 0], [.72, .7], [.5, 1.02], [.08, .86]]], Q: [[[.5, 0], [.03, .3], [.12, .9], [.6, 1], [.97, .6], [.85, .1], [.45, 0]], [[.56, .7], [1.05, 1.12]]], X: [[[.05, 0], [.95, 1.02]], [[.93, 0], [.05, 1]]] });
  const text = (s, h, o) => P => brushText(P, s, 0, 0, h, { w: .1, gap: .16, ...o });
  const brushSeal = P => { P.wash([[-48, -46], [46, -48], [48, 46], [-46, 48]], { ch: 'V', tone: 1.15, rough: 2.2, halo: 0, mott: .7, grain: .9, edge: .3, dry: .12, dryF: .3 }); const e = (p, w) => P.stroke(p, w, { erase: .97, rough: .15, dry: .08 }); e([[-26, 26], [4, 12], [20, -8], [14, -34]], [3, 6, 10, 1]); e([[-30, 34], [-12, 30]], [2, 4]); e([[-18, -26], [-6, -18]], [2, 3]); e([[-30, -14], [-14, -8]], [2, 3]); };
  const plate = P => P.stroke([[-240, 8], [-80, -4], [120, 5], [260, -4]], [42, 54, 50, 34], { tone: 1.7, dry: [.14, .02, .08, .5], bristle: 14, rough: .04, butt: true, halo: 0, edgeDry: .3 });

  // The damage plate of the game: a slab of solid ink with clean edges, so that numbers stand out on it.
  const card = P => P.wash([[-246, -66], [286, -66], [262, 66], [-270, 66]], { tone: 1.9, rough: .9, halo: 0, mott: .06, edge: 0 });

  const all = [
    { name: 'w.card', x0: -280, x1: 296, y0: -74, y1: 74, s: 1, draw: card },
    { name: 'w.plate', x0: -280, x1: 310, y0: -66, y1: 70, s: 1, draw: plate }, { name: 'n.z', x0: -14, x1: 300, y0: -66, y1: 14, s: 1, draw: text('ZIBEL', 50) }, { name: 'n.g', x0: -14, x1: 360, y0: -66, y1: 14, s: 1, draw: text('GHANTA', 50) }, { name: 'n.sealz', x0: -56, x1: 56, y0: -56, y1: 56, s: 1, draw: brushSeal }, { name: 'n.sealg', x0: -56, x1: 56, y0: -56, y1: 56, s: 1, draw: P => seal(P, 0, 0, 48, 'V', 'b') },
    ...[...'0123456789%'].map(d => ({ name: 'd.' + d, x0: -56, x1: 56, y0: -104, y1: 18, s: 1, draw: P => brushText(P, d, 0, 0, 86, { align: 'center', w: .11, halo: 3, tone: 1.6 }) })),
    { name: 'w.far', x0: -1700, x1: 1700, y0: -360, y1: 560, s: .5, draw: range(far, 720, .15, { tex: 80 }) }, { name: 'w.near', x0: -1700, x1: 1700, y0: -70, y1: 700, s: .5, draw: range(near, 480, .2, { tex: 80 }) }, { name: 'w.sun', x0: -190, x1: 190, y0: -190, y1: 190, s: .7, draw: sun },
    { name: 'w.temple', x0: -130, x1: 130, y0: -180, y1: 110, s: 1, draw: temple }, { name: 'w.water', x0: -1330, x1: 1340, y0: -60, y1: 120, s: .6, draw: water }, { name: 'w.slab', x0: -770, x1: 750, y0: -140, y1: 250, s: 1, draw: slab }, { name: 'w.plat', x0: -180, x1: 180, y0: -8, y1: 90, s: 1, draw: platform },
    { name: 'f.ground', x0: -330, x1: 330, y0: -26, y1: 30, s: .8, draw: ground },
  ];
  for (let i = 0; i < 4; i++) all.push({ name: 'f.spike' + i, x0: -10, x1: 266, y0: -20, y1: 20, s: 1, draw: spike(i * 3 + 1) }, { name: 'f.blot' + i, x0: -112, x1: 112, y0: -112, y1: 112, s: 1, draw: blot(i * 9 + 2) }, { name: 'f.dust' + i, x0: -78, x1: 78, y0: -40, y1: 46, s: 1, draw: dust(i * 4 + 2) });
  return all.map(p => ({ ch: 'V', ...p }));
})();
