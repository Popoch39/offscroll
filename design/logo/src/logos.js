'use strict';
// Logo studies, painted with the ink engine and brush alphabet of the ink-wash proposal.

GLYPH.K = [[[.1, 0], [.12, 1.03]], [[.92, 0], [.14, .56]], [[.3, .44], [.98, 1.02]]];

// One letter in a box centred on (x, y), so it can tilt, stretch and change pigment on its own.
function letter(P, c, x, y, w, h, o = {}) {
  const f = frame([x, y], o.rot ?? 0), b = (o.w ?? .1) * (o.unit ?? h), slant = o.slant ?? .1;
  (o.strokes || GLYPH[c]).forEach((s, i) => P.stroke(s.map(p => f((p[0] - .5) * w - (p[1] - .5) * h * slant, (p[1] - .5) * h)),
    s.length > 2 ? [b * .85, b * 1.2, b, b * .7] : [b * 1.2, b * .9, b, b * .5],
    { ch: o.ch, tone: o.tone ?? 1.5, dry: o.dry ?? [.08, .1, .25, .5], rough: .13, bristle: 7, butt: !o.wet, edgeDry: o.wet ? 0 : .2, cover: 1, seed: (o.seed ?? 1) + i * 2.3 }));
}

// A run of wet ink with a bead at its end.
function drip(P, x, y, L, w, ch) {
  P.stroke([[x, y], [x + w * .2, y + L * .5], [x, y + L]], [[0, w * 1.5], [.15, w * .7], [.75, w * .5], [.93, w * 1.15], [1, w * .8]], { ch, tone: 1.2, dry: 0, rough: .05, cover: 1 });
}

const LOGOS = {
  // The word dries from left to right in reverse: the first letter is nearly dry, the last one still runs.
  undried(P) {
    const word = 'UNDRIED', w = 158, h = 300, gap = 46; let x = 90;
    [...word].forEach((c, i) => {
      const a = c === 'I' ? 60 : w, t = i / 6, last = i === 6;
      letter(P, c, x + a / 2, 330, a, h, { ch: last ? 'V' : 'K', wet: last, tone: last ? 1.2 : 1.5, w: last ? .125 : .1, dry: last ? 0 : [.62 - t * .6, .56 - t * .5, .66 - t * .5, .8 - t * .5], seed: i * 5 + 2 });
      x += a + gap + (i === 5 ? 34 : 0);
    });
    drip(P, 1318, 462, 165, 12, 'V'); drip(P, 1362, 466, 78, 9, 'V'); drip(P, 1402, 446, 122, 10, 'V');
    P.splat([1322, 640], 90, { ch: 'V', n: 10, spread: 50, from: 10, dist: 60, size: 9, seed: 4 });
  },
  undriedIcon(P) {
    P.wash(blob([[70, 90], [300, 58], [535, 84], [548, 300], [528, 532], [300, 548], [72, 526], [54, 300]]), { tone: 1.7, rough: 7, halo: 0, edge: .3, mott: .2 });
    letter(P, 'D', 305, 270, 215, 300, { ch: 'V', wet: true, tone: 1.1, w: .13, dry: 0, seed: 32 });
    drip(P, 238, 405, 112, 14, 'V'); drip(P, 290, 402, 62, 11, 'V'); drip(P, 340, 385, 92, 11, 'V');
  },

  // The two last letters fall out of the word, each one further.
  inkfall(P) {
    const h = 270, w = 160, gap = 50, y = 230; let x = 125;
    [...'INKFA'].forEach((c, i) => { const a = c === 'I' ? 56 : w; letter(P, c, x + a / 2, y, a, h, { seed: i * 4 + 3 }); x += a + gap; });
    [[360, 'K', 1.5], [480, 'V', 1.15]].forEach(([L, ch, tone], i) => {
      const X = x + 24, top = y - h / 2 + 4;
      P.stroke([[X, top], [X - 6, top + L * .5], [X - 2, top + L]], [30, 25, 27, 20], { ch, tone, cover: 1, dry: [.55, .3, .1, .08], rough: .1, bristle: 9, butt: true, edgeDry: .25, seed: 21 + i * 6 });
      P.stroke([[X - 22, top + L - 14], [X + 70, top + L - 18], [X + 145, top + L - 26]], [27, 24, 11], { ch, tone, cover: 1, dry: [.05, .15, .5], rough: .12, bristle: 7, butt: true, edgeDry: .2, seed: 41 + i * 6 });
      if (i) P.splat([X + 40, top + L + 8], 90, { ch, n: 26, spread: 60, from: 12, dist: 85, size: 10, seed: 8 });
      x += w + gap;
    });
  },
  inkfallIcon(P) {
    [[165, 'K', 330, 40], [300, 'V', 455, 46], [432, 'K', 230, 38]].forEach(([x, ch, L, w], i) =>
      sweep(P, [[x, 62], [x - 5, 62 + L * .5], [x + 1, 62 + L]], [w, w * .92, w * .75], { ch, dry: [.04, .1, .3, .8], tone: ch === 'V' ? 1.1 : 1.5, seed: 5 + i * 3 }));
    P.splat([301, 500], 90, { ch: 'V', n: 22, spread: 45, from: 10, dist: 70, size: 13, seed: 3 });
  },

  // The last letter has just been hit off the page.
  offscroll(P) {
    const h = 235, w = 126, gap = 32, y = 430; let x = 70;
    sweep(P, [[1290, 560], [1370, 480], [1425, 385], [1452, 290]], [[0, 12], [.45, 44], [1, 30]], { ch: 'V', dry: [.5, .25, .2, .3], tone: 1.05, seed: 6 });
    [...'OFFSCROL'].forEach((c, i) => { letter(P, c, x + w / 2, y, w, h, { ch: 'K', seed: i * 3 + 2, w: .105 }); x += w + gap; });
    letter(P, 'L', 1472, 150, w, h * .92, { rot: 17, seed: 51, w: .115 });
    P.stroke([[60, 590], [500, 580], [900, 588], [1300, 578]], [15, 22, 18, 9], { tone: 1.4, dry: [.3, .12, .3, .8], bristle: 9, butt: true, edgeDry: .3, rough: .08, seed: 9 });
    P.splat([1310, 520], -40, { ch: 'V', n: 34, spread: 50, from: 30, dist: 190, size: 12, seed: 13 });
    P.splat([1310, 520], -50, { n: 20, spread: 70, from: 30, dist: 160, size: 10, seed: 17 });
  },
  offscrollIcon(P) {
    const ring = []; for (let i = 0; i <= 16; i++) ring.push(polar([275, 330], -20 + i * 19.6, 185));
    sweep(P, ring, [[0, 28], [.3, 46], [.75, 38], [1, 14]], { tone: 1.5, dry: [.05, .1, .35, .8], seed: 4 });
    sweep(P, [[250, 370], [370, 285], [470, 180], [548, 62]], [[0, 12], [.5, 42], [1, 30]], { ch: 'V', dry: [.45, .12, .1, .25], tone: 1.1, halo: 10, seed: 7 });
    P.splat([500, 130], -50, { ch: 'V', n: 16, spread: 40, from: 20, dist: 90, size: 10, seed: 2 });
  },
};

function paint(name) {
  const icon = name.endsWith('Icon'), P = new Ink(icon ? 600 : 1600, icon ? 600 : 700);
  LOGOS[name](P);
  return P.finish({ vig: 0 });
}
