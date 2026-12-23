'use strict';
// Kawara's motion, as data only. Paint units before scaling, degrees (0 forward, 90 down, 180 back, 270 up), ticks at 60 a second.

const K_BASE = {
  px: -24, py: -188, a1: -86, a2: -62, a3: -36, k: -14, hd: 12, jw: 0, tw: 0, br: 1,
  nA: 62, nR: .74, nB: 1, nH: -12, fA: 44, fR: .72, fB: 1, fH: -12, nh: 'open', fh: 'open',
  tA: 158, tB: 52, tC: -46, tS: 1, fl: 0, lt: 0, form: 'body', ro: 0, op: 0,
  lx: 26, ly: 0, la: 0, lb: -1, rx: -74, ry: 0, ra: 0, rb: -1, rot: 0, sx: 1, sy: 1, yaw: 1, mx: 0, my: 0, face: 'head',
};
const K_REST = { px: -24, py: -188, a1: -86, a2: -62, a3: -36, k: -14, hd: 12, jw: 0, tw: 0, br: 1, nA: 62, nR: .74, nB: 1, nH: -12, fA: 44, fR: .72, fB: 1, fH: -12, nh: 'open', fh: 'open', tA: 158, tB: 52, tC: -46, tS: 1, fl: 0, form: 'body', lx: 26, ly: 0, la: 0, rx: -74, ry: 0, ra: 0, rot: 0, sx: 1, sy: 1, face: 'head' };
const K_AIR = { px: -20, py: -200, a1: -78, a2: -52, a3: -30, k: -10, hd: 10, nA: 50, nR: .78, fA: 20, fR: .74, tA: 150, tB: 30, tC: 20, lx: 40, ly: -40, la: 14, rx: -60, ry: -26, ra: 30 };
// folded up, one breath before he is a ball
const K_FOLD = { px: -10, py: -150, a1: -112, a2: -46, a3: 26, k: 78, hd: 112, nA: 96, nR: .44, fA: 84, fR: .44, nh: 'fist', fh: 'fist', tA: 168, tB: -50, tC: -40, tS: 2.4, lx: 14, ly: -10, la: -10, rx: -40, ry: -6, ra: -4, face: 'headShut', fl: .1 };
const BALL_Y = -170, DEG = 57.2958 / (170 * KAWARA_SIZE);
// Rolling without slipping. path: [[tick, distance], ...] from turn r0.
const roll = (path, r0 = 0) => path.map(([t, x, extra = {}]) => [t, { form: 'ball', py: BALL_Y, px: 0, mx: x, ro: r0 + (x - path[0][1]) * DEG, sx: 1, sy: 1, op: 0, ...extra }]);

const KSTEP = { lx: 'rx', ly: 'ry', la: 'ra' };
function kGait({ len: n, v, duty, lift, bias = 0, r = 36 }) {
  const keys = [], A = v * n * duty / 2, st = n * duty, sw = n - st;
  for (let t = 0; t < n; t++) { let x, y, a; if (t < st) { const u = t / st; x = A - v * t; y = 0; a = -10 * (1 - sstep(0, .2, u)) + r * sstep(.6, 1, u) ** 1.3; } else { const u = (t - st) / sw, u2 = u * u, u3 = u2 * u, m = -v * sw; x = (2 * u3 - 3 * u2 + 1) * -A + (u3 - 2 * u2 + u) * m + (3 * u2 - 2 * u3) * A + (u3 - u2) * m; y = -lift * Math.sin(Math.PI * u ** .8) ** 1.1; a = lerp(r, r * 1.6, sstep(0, .3, u)) * (1 - sstep(.3, .88, u)) - 10 * sstep(.75, 1, u); } keys.push([t, { lx: x + bias, ly: y, la: a }]); }
  return keys;
}
const RUN_V = 22;

const KAWARA_CLIPS = (() => { const C = {
  // Hands together in front of him, like a craftsman waiting for the clay to dry. The tail does the thinking.
  idle: { len: 132, loop: true, keys: [
    [0, { ...K_REST, nh: 'open', fh: 'open' }],
    [28, { br: 1.035, a3: -39, k: -18, hd: 9, nR: .71, tB: 62, tC: -40, fl: .1 }],
    [60, { py: -181, a2: -59, a3: -32, k: -9, hd: 16, br: 1, nA: 66, fA: 48, tA: 154, tB: 44, tC: -56, fl: 0 }],
    [70, { nH: -30, fH: 6 }], [76, { nH: 2, fH: -26 }], [82, { nH: -30, fH: 4 }], [88, { nH: -12, fH: -12, face: 'headShut' }], [93, { face: 'head' }],
    [102, { br: 1.03, a3: -38, k: -20, hd: 6, tA: 162, tB: 60, tC: -20 }],
  ] },

  // A charge on short legs: the head goes first, the tail is held out as a counterweight
  run: { len: 24, loop: true, echo: { shift: 12, map: KSTEP }, keys: [...kGait({ len: 24, v: RUN_V / KAWARA_SIZE, duty: .42, lift: 62, bias: 6, r: 44 }),
    [0, { px: -6, py: -158, a1: -52, a2: -30, a3: -14, k: -10, hd: 10, tw: -.9, nA: 128, nR: .8, nh: 'fist', fA: 20, fR: .72, fh: 'fist', nH: 0, fH: 0, tA: 176, tB: 10, tC: 14, tS: 1.3, fl: .12, face: 'headHard' }],
    [3, { py: -148, a2: -27, hd: 13 }], [8, { py: -178, a2: -34, hd: 5, tB: -8 }],
    [12, { py: -158, tw: .9, nA: 30, nR: .74, fA: 126, fR: .8, hd: 10, tB: 10 }],
    [15, { py: -148, a2: -27, hd: 13 }], [20, { py: -178, a2: -34, hd: 5, tB: -8 }],
  ], fx: [[1, 'dust', .7], [13, 'dust', .7]] },

  jump: { len: 62, keys: [
    [0, {}],
    [4, { py: -128, a1: -70, a2: -38, a3: -10, k: 2, hd: 18, nA: 112, nR: .8, fA: 104, fR: .8, sy: .95, tA: 172, tB: 20, tC: 0, fl: .1, face: 'headHard' }, 'out'],
    [7, { py: -218, a1: -86, a2: -80, a3: -66, k: -50, hd: -22, nA: -30, nR: .8, fA: -50, fR: .84, lx: 0, ly: 0, la: 52, rx: -56, ry: 0, ra: 56, sy: 1.07, my: -30, tA: 110, tB: -16, tC: 0, tS: 1.6, fl: -.05 }, 'out'],
    [14, { lx: 14, ly: -50, la: 40, rx: -58, ry: -30, ra: 60, sy: 1, nA: 4, fA: -20 }],
    [25, { my: -500, a1: -74, a2: -46, a3: -20, k: 0, hd: 14, py: -200, nA: 60, nR: .7, fA: 34, fR: .66, lx: 50, ly: -80, la: 8, rx: -30, ry: -64, ra: 24, tA: 150, tB: 50, tC: 0, tS: 1, fl: .16 }, 'out2'],
    [36, { my: -380, hd: 24, nA: 20, nR: .84, fA: -10, fR: .8, tA: 190, tB: 40, fl: .42 }, 'in2'],
    [45, { my: 0, py: -196, lx: 40, ly: 0, la: 0, rx: -70, ry: 0, ra: 0, fl: .5 }, 'in2'],
    [48.5, { py: -122, a1: -72, a2: -36, a3: -4, k: 6, hd: 28, nA: 74, nR: .8, fA: 64, fR: .78, sy: .93, tA: 178, tB: 10, tC: 0, fl: -.1 }, 'out'],
    [62, { ...K_REST, my: 0 }],
  ], fx: [[5, 'dust', .9], [45, 'land', 1]] },

  // forward tilt: Trowel. The hips turn, then the shoulder, then five kilos of claw
  ftilt: { len: 34, active: [[8, 10]], boxes: [['fist', 84]], keys: [
    [0, {}],
    [5, { px: -52, py: -164, a1: -98, a2: -78, a3: -54, k: -20, hd: 8, tw: 1.3, nA: 168, nR: .84, nB: 1, nH: 26, fA: 30, fR: .8, tA: 188, tB: 40, tC: 10, tS: 1.6, lx: 30, rx: -96, face: 'headHard', fl: .15 }, 'out'],
    [7, { px: -10, a1: -80, a2: -58, a3: -34, tw: .2, nA: 136, nR: .52, nH: 20, lx: 92, ly: -16 }],
    [8.5, { px: 32, py: -152, a1: -66, a2: -40, a3: -18, k: -6, hd: 8, tw: -.7, nA: 40, nR: .94, nH: 14, lx: 104, ly: 0, ra: 22, fA: 120, fR: .7 }],
    [10, { nA: 4, nR: 1.08 }],
    [11.5, { px: 42, tw: -1.4, nA: -26, nR: 1.04, nH: -26, a3: -26, hd: 2 }],
    [15, { px: 42, nA: -48, nR: .96, nH: -44, tA: 150, tB: 20 }],
    [23, { px: 14, py: -166, a1: -80, a2: -56, a3: -34, tw: -.5, nA: 6, nR: .8, nH: -20, lx: 70, ra: 4, tS: 1 }],
    [34, { ...K_REST }],
  ], trail: [{ pt: 'fist', t: [6, 13], w: 66, rate: 2.8 }], fx: [[8.5, 'dust', .6]] },

  // forward smash: Tile Breaker. He coils until his back is to them, plants the tail, and puts all of it behind one straight
  fsmash: { len: 56, active: [[16, 18]], charge: [8, 11], boxes: [['fist', 122]], keys: [
    [0, {}],
    [8, { px: -86, py: -146, a1: -112, a2: -92, a3: -62, k: -22, hd: 14, tw: 1.6, nA: 176, nR: .62, nB: 1, nh: 'fist', nH: 8, fA: 6, fR: .9, fh: 'open', fH: -10, tA: 196, tB: 60, tC: -40, tS: 1.5, lx: 20, rx: -132, face: 'headHard', fl: .75, sy: .97 }, 'out'],
    [12, { px: -94, py: -140, nA: 180, nR: .56, a2: -96, fl: .95, lt: 3 }],
    [14.5, { px: -30, py: -166, a1: -88, a2: -66, a3: -44, tw: .6, nA: 140, nR: .5, lx: 112, ly: -34, la: -14, tA: 176, tB: 30, tC: 10, tS: 2.2, fl: .6 }],
    [16.5, { px: 62, py: -160, a1: -60, a2: -38, a3: -20, k: -8, hd: 4, tw: -1.5, nA: -5, nR: 1.14, nH: 0, fA: 150, fR: .74, lx: 168, ly: 0, la: 0, rx: -128, ra: 40, tA: 168, tB: 6, tC: 26, fl: -.2, sx: 1.05 }, 'in2'],
    [19, { px: 78, py: -154, a1: -54, a2: -32, a3: -16, nA: -4, nR: 1.06, sx: 1 }, 'out'],
    [24, { px: 80, py: -152, nR: 1.02, lt: 0, tS: 1.4 }],
    [32, { px: 70, py: -144, nA: 14, nR: .92, fl: 0 }],
    [44, { px: 8, py: -166, a1: -80, a2: -54, a3: -32, k: -14, hd: 12, tw: 0, nA: 52, nR: .72, fA: 60, fR: .7, lx: 82, ly: -12, rx: -100, ra: 8, tA: 160, tB: 40, tC: -20, tS: 1 }],
    [49, { lx: 26, ly: 0 }],
    [56, { ...K_REST }],
  ], trail: [{ pt: 'fist', t: [13.6, 19], w: 104, dry: .05, rate: 1.9 }], fx: [[8, 'charge', 1, 'fist'], [15.8, 'land', 1], [16.5, 'shock', 1, 'fist']] },

  // up smash: Weathervane. Hands to the floor, and the tail comes over like a mast in a storm
  usmash: { len: 52, active: [[12, 16]], charge: [6, 9], boxes: [['tail', 110], ['tailMid', 90]], keys: [
    [0, {}],
    [6, { px: -40, py: -150, a1: -100, a2: -84, a3: -58, k: -34, hd: -6, nA: 30, nR: .7, fA: 14, fR: .7, tA: 150, tB: 60, tC: -60, tS: 1.6, face: 'headHard', fl: .5, sy: .98 }, 'out'],
    [9, { py: -140, tA: 142, tB: 70, fl: .8, lt: 3 }],
    [11, { px: -6, py: -172, a1: -46, a2: -14, a3: 14, k: 6, hd: 2, nA: 82, nR: .82, fA: 74, fR: .84, tA: 206, tB: 20, tC: 10, tS: 3.4 }],
    [13, { px: 10, py: -206, a1: -6, a2: 16, a3: 30, k: 12, hd: -8, nA: 74, nR: .78, fA: 62, fR: .8, nH: 0, tA: 264, tB: 12, tC: 6, rx: -92, ra: 44, ly: 0, la: 20, fl: .2 }],
    [15, { tA: 292, tB: 24, tC: 10, py: -214 }],
    [18, { px: 14, tA: 312, tB: 44, tC: 20, fl: 0 }],
    [24, { py: -196, tA: 306, tB: 40, tS: 2, lt: 0 }],
    [35, { px: -10, py: -160, a1: -62, a2: -36, a3: -14, k: -4, hd: 10, tA: 206, tB: 40, tC: 0, tS: 1.6, la: 0, ra: 4, rx: -80, nA: 74, fA: 60 }],
    [52, { ...K_REST }],
  ], trail: [{ pt: 'tail', t: [9.6, 19], w: 84, rate: 2.2 }], fx: [[6, 'charge', 1, 'tail'], [12, 'dust', 1]] },

  // down smash: Both Gables. A hop, then fists in front and tail behind on the same frame
  dsmash: { len: 50, active: [[11, 13]], charge: [5, 7], boxes: [['both', 110], ['tail', 100], ['tailMid', 84]], keys: [
    [0, {}],
    [5, { py: -128, a1: -80, a2: -52, a3: -30, nA: 70, nR: .6, fA: 60, fR: .6, nh: 'fist', fh: 'fist', tA: 170, tB: 20, tC: 0, fl: .5, sy: .95, face: 'headHard' }, 'out'],
    [9, { px: -10, py: -196, my: -86, a1: -100, a2: -104, a3: -98, k: -70, hd: -24, nA: -84, nR: .9, fA: -96, fR: .9, nB: -1, fB: -1, tA: 236, tB: 46, tC: 20, tS: 3, lx: 20, ly: -34, la: 30, rx: -60, ry: -30, ra: 34, fl: .9, sy: 1.04, lt: 3 }, 'out2'],
    [11.5, { px: 0, py: -138, my: 0, a1: -52, a2: -14, a3: 18, k: 10, hd: 16, nA: 52, nR: 1.04, fA: 44, fR: 1.04, nH: 20, fH: 20, tA: 186, tB: -8, tC: -4, tS: 3.4, lx: 30, ly: 0, la: 0, rx: -90, ry: 0, ra: 0, fl: -.3, sy: .94, jw: 1 }, 'in2'],
    [14, { py: -130, sy: .97 }, 'out'], [22, { py: -134, sy: 1, jw: 0, fl: 0, lt: 0, tS: 1.6 }],
    [36, { px: -18, py: -168, a1: -80, a2: -52, a3: -26, k: -8, hd: 14, nA: 64, nR: .74, fA: 50, fR: .74, nB: 1, fB: 1, nH: -8, fH: -8, tA: 164, tB: 40, tC: -30, tS: 1 }],
    [50, { ...K_REST, my: 0 }],
  ], trail: [{ pt: 'both', t: [8.6, 12.6], w: 90, rate: 2.6 }, { pt: 'tail', t: [8.6, 12.8], w: 84, rate: 2.4 }], fx: [[5, 'charge', .7, 'body'], [11.5, 'quake', 1]] },

  // neutral air: Hailstone
  nair: { len: 42, air: true, active: [[5, 19]], boxes: [['ball', 200]], keys: [
    [0, { ...K_AIR }], [3, { ...K_FOLD, py: -190, ly: -60, ry: -60 }, 'out'], [4, { form: 'ball', px: 0, py: -200, ro: 0, op: .2 }], [6, { op: 0 }],
    [21, { ro: 640, op: 0 }], [24, { form: 'body', ro: 740, op: .8, ...K_AIR, a1: -60, a2: -20, a3: 14, k: 20, hd: 20, tA: 210, tB: -40, tS: 2, fl: .9 }], [30, { ...K_AIR, fl: .2, tS: 1.2 }], [42, { ...K_AIR, fl: 0 }],
  ], trail: [{ pt: 'tip', t: [4.5, 22], w: 60, rate: 3 }] },

  // forward air: Mallet. Two fists joined behind the head, and the whole back folds behind them
  fair: { len: 46, air: true, active: [[13, 15]], boxes: [['both', 112]], keys: [
    [0, { ...K_AIR }],
    [6, { a1: -98, a2: -104, a3: -104, k: -76, hd: -34, nA: -118, nR: .82, nB: -1, fA: -122, fR: .82, fB: -1, nh: 'fist', fh: 'fist', tA: 130, tB: 40, tC: 40, tS: 1.6, lx: 60, ly: -20, la: 40, rx: -10, ry: -10, ra: 50, face: 'headHard', fl: .5 }, 'out'],
    [10, { a2: -112, a3: -120, k: -88, nA: -136, nR: .72, fA: -140, fR: .72, tA: 104, fl: .8, rot: -8 }],
    [12.4, { a1: -84, a2: -78, a3: -66, k: -46, hd: -12, nA: -74, nR: .94, fA: -80, fR: .94, tA: 150, tS: 2.4, rot: 0 }],
    [14, { a1: -58, a2: -28, a3: -4, k: 2, hd: 12, nA: 6, nR: 1.06, fA: 0, fR: 1.06, nH: 16, fH: 16, tA: 206, tB: 30, fl: 0, jw: 1, lx: 20, ly: -60, rx: -70, ry: -56, ra: 60 }],
    [16.5, { a1: -46, a2: -10, a3: 20, k: 18, hd: 30, nA: 62, nR: 1.02, fA: 56, fR: 1.02, rot: 12, tA: 224, tB: 34 }],
    [21, { nA: 88, nR: .94, fA: 82, fR: .94, rot: 16, jw: 0, a3: 26 }],
    [32, { ...K_AIR, rot: 4, nB: .2, fB: .2, nA: 70, fA: 56, tS: 1.2, nH: 0, fH: 0 }], [46, { ...K_AIR, rot: 0, nB: 1, fB: 1 }],
  ], trail: [{ pt: 'both', t: [10.6, 18.5], w: 96, rate: 2.2 }] },

  // back air: Rafter. He dives forward so that the tail can go straight back
  bair: { len: 40, air: true, active: [[9, 11]], boxes: [['tail', 84], ['tailMid', 84]], keys: [
    [0, { ...K_AIR }],
    [5, { a1: -92, a2: -80, a3: -62, k: -34, hd: 0, tA: 112, tB: -70, tC: -70, tS: 2.6, nA: 40, nR: .6, fA: 30, fR: .6, lx: 50, ly: -90, rx: 0, ry: -70, ra: 10, fl: .3, face: 'headHard' }, 'out'],
    [7.4, { tA: 136, tB: -40, tC: -40 }],
    [9.5, { px: 10, a1: -30, a2: -16, a3: -8, k: -8, hd: 4, tA: 184, tB: -4, tC: 0, tS: 5, nA: 34, nR: .92, fA: 14, fR: .92, lx: -20, ly: -96, la: 60, rx: -80, ry: -110, ra: 74, fl: -.25, sx: 1.05 }, 'in2'],
    [13, { tA: 184, tB: 0, tC: 0, tS: 4, sx: 1.02 }], [18, { tA: 176, tB: 20, tS: 1.8, fl: .1, sx: 1 }], [30, { ...K_AIR, tS: 1 }], [40, { ...K_AIR, fl: 0 }],
  ], trail: [{ pt: 'tail', t: [7.8, 12], w: 62, rate: 3 }] },

  // down air: Dead Weight. Half a turn forward, and the tail arrives under him
  dair: { len: 52, air: true, active: [[16, 18]], boxes: [['tail', 96], ['tailMid', 90]], keys: [
    [0, { ...K_AIR }],
    [7, { a1: -80, a2: -48, a3: -14, k: 10, hd: 24, nA: 90, nR: .5, fA: 80, fR: .5, nh: 'fist', fh: 'fist', tA: 200, tB: 70, tC: 40, tS: 1.8, lx: 40, ly: -80, rx: -10, ry: -70, fl: .5, face: 'headHard' }, 'out'],
    [12, { rot: -16, tA: 230, tB: 60, tC: 30, my: -40, fl: .9 }],
    [15, { rot: -4, tA: 170, tB: 10, tC: 0, tS: 4 }],
    [16.6, { rot: 6, a1: -100, a2: -86, a3: -66, k: -40, hd: 10, tA: 98, tB: -10, tC: 0, tS: 5.4, nA: -40, nR: .86, fA: -120, fR: .86, lx: 80, ly: -100, la: -20, rx: -90, ry: -90, ra: 50, sy: 1.06, fl: -.3 }, 'in2'],
    [20, { tA: 90, tS: 4, sy: 1.02 }], [27, { tA: 100, tB: 10, tS: 1.8, sy: 1, fl: 0 }], [40, { ...K_AIR, rot: 0, tS: 1 }], [52, { ...K_AIR, my: 0 }],
  ], trail: [{ pt: 'tail', t: [14, 19.6], w: 88, rate: 2.2 }] },

  // the pose of the picture and of the character sheet
  hero: { len: 120, loop: true, keys: [[0, { px: -30, py: -196, a1: -98, a2: -80, a3: -50, k: -30, hd: 2, nA: 58, nR: .82, nB: 1, nH: -34, fA: 16, fR: .94, fH: -46, nh: 'open', fh: 'open', tA: 182, tB: 30, tC: 100, tS: 1.4, fl: .34, lt: 1.35, lx: 58, rx: -96, face: 'headHard' }], [60, { br: 1.02 }]] },
  land: { len: 20, keys: [[0, { px: -14, py: -128, a1: -74, a2: -40, a3: -10, k: 0, hd: 24, nA: 76, nR: .84, fA: 60, fR: .82, sy: .93, tA: 178, tB: 10, tC: 0, fl: -.1 }], [6, { py: -140, sy: .98 }], [20, { ...K_REST }]], fx: [[0, 'land', .8]] },
  fall: { len: 60, loop: true, keys: [[0, { ...K_AIR, fl: .35, tA: 196, tB: 40, nA: 20, fA: -10 }], [30, { nA: 28, fA: 0, tA: 204 }]] },

  // neutral special: Storm Shutters. Shut, take it, throw it back
  shutters: { len: 84, active: [[49, 51]], boxes: [['ball', 268]], keys: [
    [0, {}],
    [3, { ...K_FOLD, py: -140, sy: .94, fl: .5 }, 'out'],
    [5, { form: 'ball', py: BALL_Y, px: -6, sx: 1.06, sy: .94, ro: 30, op: .5, fl: 0 }],
    [7, { op: -.12, ro: 0, sx: .98, sy: 1.03 }, 'out'], [10, { sx: 1, sy: 1, op: 0 }],
    [16, { px: -6, lt: 0, ro: 0 }], [17.5, { px: -40, ro: -12, sx: .92, sy: 1.05, op: -.15 }, 'out'], [24, { px: -20, ro: -4, sx: 1, sy: 1, op: 0, lt: 1 }],
    [27, { px: -20 }], [28.5, { px: -58, ro: -18, sx: .92, sy: 1.05, op: -.15 }, 'out'], [35, { px: -30, ro: -4, sx: 1, sy: 1, op: 0, lt: 2 }],
    [42, { px: -30, ro: 0, sx: 1, sy: 1, op: 0 }],
    [46, { sx: 1.08, sy: .86, op: -.25, ro: 10 }, 'out'],
    [48.4, { form: 'ball', sx: 1.12, sy: 1.14, op: 1.15, ro: -14, py: -182 }, 'in2'],
    [50, { form: 'body', px: -10, py: -196, a1: -90, a2: -84, a3: -78, k: -56, hd: -20, nA: -14, nR: 1, fA: -160, fR: .96, nh: 'open', fh: 'open', nH: -10, fH: -10, tA: 196, tB: 60, tC: 20, tS: 2.6, lx: 56, ly: 0, la: 0, rx: -104, ry: 0, ra: 0, sx: 1.04, sy: 1.06, fl: 1.5, jw: 1, face: 'headHard', op: 0 }],
    [54, { px: -14, py: -190, sx: 1, sy: 1, fl: 1.3, nA: -4, fA: -170 }], [62, { jw: 0, fl: .5, py: -170, a2: -72, a3: -50, k: -28, hd: 4, nA: 30, nR: .84, fA: 140, fR: .7, tA: 170 }], [68, { fl: 0, fA: 90 }],
    [84, { ...K_REST, lt: 2 }],
  ], fx: [[7, 'clack', .5], [8, 'dart', 1], [16, 'ping', 1], [19, 'dart', 1], [27, 'ping', 1], [48.4, 'open', 1]] },

  // side special: Rooffall, the roll itself. 'ridge' and 'slam' are its two endings
  rooffall: { len: 62, active: [[14, 62]], boxes: [['ball', 206]], keys: [
    [0, {}],
    [6, { px: -56, py: -140, a1: -100, a2: -84, a3: -56, k: -24, hd: 4, nA: -40, nR: .8, fA: -60, fR: .8, tA: 176, tB: 30, tC: 30, tS: 1.6, face: 'headHard', fl: .4, sy: .97 }, 'out'],
    [9, { px: -30, py: -176, a1: -70, a2: -30, a3: 10, k: 40, hd: 70, nA: 70, nR: .8, fA: 60, fR: .8, my: -30, ly: -20, ry: -10, fl: .1, tA: 170, tB: -20, tS: 2.4 }],
    [12, { ...K_FOLD, px: 20, py: -152, rot: 36, my: -20, mx: 40 }, 'in2'],
    [13, { form: 'ball', rot: 0, my: 0, mx: 70, px: 0, py: BALL_Y, ro: 40, op: .35, sx: 1.05, sy: .95 }, 'lin'],
    ...roll([[14, 100, { op: .2 }], [22, 400], [32, 900, { lt: 1 }], [44, 1640, { lt: 2 }], [54, 2380, { lt: 2.6 }], [62, 3000, { lt: 3 }]], 48),
  ].map(k => k[1].mx !== undefined && k[0] > 13 ? [k[0], k[1], 'lin'] : k), trail: [{ pt: 'top', t: [18, 62], w: 44, rate: 4.4 }, { pt: 'back', t: [30, 62], w: 70, rate: 5, dry: .3 }], fx: [[13, 'land', .8], [24, 'dust', .7], [32, 'row', 1], [36, 'dust', .9], [44, 'row', 1], [48, 'dust', 1], [56, 'dust', 1], [60, 'row', 1]] },
  ridge: { len: 46, active: [[7, 10]], boxes: [['fist', 116]], keys: [
    [0, { form: 'ball', py: BALL_Y, px: 0, ro: 0, op: 0, lt: 3 }], [2, { ro: 60, op: .5, sx: 1.05, sy: .94 }],
    [3, { form: 'body', px: -10, py: -120, a1: -78, a2: -32, a3: 14, k: 24, hd: 34, nA: 112, nR: .7, nB: 1, nh: 'fist', fA: 60, fR: .6, fh: 'fist', nH: 0, tw: 1.2, tA: 176, tB: 20, tC: 0, tS: 2.2, lx: 84, rx: -96, sx: 1, sy: .95, fl: .5, face: 'headHard', mx: 60, op: 0 }],
    [6, { mx: 120, py: -130, nA: 104, nR: .6, tw: 1 }],
    [8, { px: 26, py: -222, a1: -80, a2: -72, a3: -62, k: -48, hd: -24, tw: -1.3, nA: -56, nR: 1.12, nH: 0, fA: 130, fR: .7, mx: 170, sy: 1.08, tA: 122, tB: 10, tC: 20, tS: 2.6, lx: 72, la: 34, rx: -70, ra: 54, fl: -.2, jw: 1 }, 'in2'],
    [11, { py: -240, my: -46, nA: -80, nR: 1.06, mx: 200, ly: -16, ry: -8, a2: -80, a3: -74 }, 'out'],
    [16, { my: -50, lt: 0, nA: -86, nR: .98, fl: .3, sy: 1.02, jw: 0 }], [24, { my: 0, py: -186, ly: 0, ry: 0, la: 0, ra: 0, nA: -60, nR: .84, tA: 150, tB: 30, tS: 1.2, sy: 1, mx: 210 }, 'in2'],
    [28, { py: -150, a1: -76, a2: -48, a3: -20, k: -4, hd: 18, nA: 30, fA: 60, sy: .97, tw: 0 }, 'out'], [46, { ...K_REST, mx: 210 }],
  ], trail: [{ pt: 'fist', t: [5.6, 12.5], w: 100, rate: 2 }], fx: [[3, 'land', 1.1], [8, 'shock', .9, 'fist'], [24, 'dust', .9]] },
  slam: { len: 50, active: [[10, 12]], boxes: [['tail', 120], ['tailMid', 100]], keys: [
    [0, { form: 'ball', py: BALL_Y, px: 0, ro: 0, op: 0, lt: 3 }], [3, { ro: 70, op: .4 }],
    [4, { form: 'body', px: 0, py: -150, a1: -40, a2: 0, a3: 30, k: 30, hd: 30, nA: 80, nR: .82, fA: 70, fR: .84, tA: 200, tB: 0, tC: 0, tS: 3.4, lx: 0, rx: -80, mx: 70, fl: .7, face: 'headHard', op: 0 }],
    [8, { mx: 110, px: 40, py: -226, a1: -30, a2: 10, a3: 48, k: 92, hd: 124, tA: 262, tB: -10, tC: -10, lx: 0, rx: -60, ra: 40, la: 26, nA: 92, nR: .6, fA: 84, fR: .6 }],
    [11, { px: 50, py: -222, a1: -20, a2: 26, a3: 72, k: 128, hd: 162, tA: 352, tB: 30, tC: 14, tS: 5, mx: 130, fl: -.3, sy: .96, la: 40, ra: 56 }, 'in2'],
    [15, { tA: 356, tB: 34, sy: 1 }], [24, { lt: 0, fl: .1, tS: 2.4, px: 60 }], [36, { px: -10, py: -156, a1: -56, a2: -20, a3: 10, k: 10, hd: 20, tA: 226, tB: 20, tC: 0, tS: 1.6, la: 0, ra: 0, nA: 74, nR: .8, fA: 64, fR: .8 }], [50, { ...K_REST, mx: 150 }],
  ], trail: [{ pt: 'tail', t: [5, 12.4], w: 96, rate: 2 }], fx: [[4, 'land', 1], [11, 'quakeF', 1]] },

  // up special: Chimney
  chimney: { len: 92, active: [[9, 20], [23, 27]], boxes: [['ball', 196], ['both', 104]], keys: [
    [0, {}],
    [4, { py: -124, a1: -74, a2: -36, a3: -4, k: 10, hd: 34, nA: 90, nR: .6, fA: 80, fR: .6, tA: 206, tB: 44, tC: 0, tS: 2, sy: .93, fl: .5, face: 'headHard', lt: 3 }, 'out'],
    [7, { ...K_FOLD, py: -132, tA: 120, tB: 0, tC: 0, tS: 3 }, 'in2'],
    [8, { form: 'ball', px: 0, py: BALL_Y, sx: .88, sy: 1.16, op: .2, ro: 0, my: -30 }],
    [20, { my: -860, ro: -560, sx: .94, sy: 1.07, op: 0, lt: 1 }, 'out2'],
    [22, { form: 'body', ro: -640, op: .4, my: -930, nh: 'open', fh: 'open', px: -10, py: -200, a1: -84, a2: -56, a3: -30, k: -10, hd: 6, nA: 70, nR: .6, fA: 60, fR: .6, nB: 1, tA: 110, tB: -30, tC: 0, tS: 2, lx: 20, ly: -70, la: 20, rx: -40, ry: -60, ra: 30, sx: 1, sy: 1, fl: .8 }],
    [24, { my: -1020, a1: -88, a2: -88, a3: -86, k: -78, hd: -58, nA: -72, nR: 1.08, fA: -88, fR: 1.08, nH: -6, fH: -6, sy: 1.1, tA: 94, tB: 0, tC: 10, lx: 0, ly: 4, la: 66, rx: -50, ry: 0, ra: 70, fl: -.2, jw: 1, lt: 0 }],
    [28, { my: -1080, nA: -58, fA: -108, sy: 1.04 }, 'out'], [36, { my: -1110, jw: 0, nA: -30, nR: .9, fA: -150, fR: .9, a2: -74, a3: -56, k: -30, hd: 6, tA: 140, tB: 40, sy: 1, ly: -50, la: 20, ry: -30, ra: 40, tS: 1.2, fl: .5 }, 'out2'],
    [60, { my: 0, nA: -14, fA: -160, fl: .7, hd: 22, tA: 200, ly: 0, ry: 0, la: 0, ra: 0, lx: 30, rx: -74 }, 'in2'],
    [64, { py: -120, a1: -72, a2: -36, a3: -4, k: 6, hd: 28, nA: 74, nR: .8, fA: 64, fR: .78, sy: .93, tA: 178, tB: 10, fl: -.1 }, 'out'], [72, { py: -128 }], [92, { ...K_REST, my: 0 }],
  ], trail: [{ pt: 'heel', t: [8, 21], w: 120, rate: 2.2 }, { pt: 'both', t: [22.4, 28], w: 84, rate: 2.4 }], fx: [[4, 'charge', .8, 'body'], [8, 'quake', .9], [60, 'land', 1.2]] },

  // down special: Under the Eaves
  eaves: { len: 104, active: [[8, 10]], boxes: [['both', 80]], keys: [
    [0, {}],
    [5, { px: -44, py: -156, a1: -96, a2: -80, a3: -58, k: -30, hd: 4, nA: -34, nR: .92, fA: -8, fR: .94, nB: -1, fB: 1, nH: 40, fH: 40, tA: 184, tB: 40, tS: 1.4, fl: .3, face: 'headHard', jw: .7 }, 'out'],
    [9, { px: 40, py: -146, a1: -60, a2: -34, a3: -14, k: -10, hd: 6, nA: 18, nR: .98, fA: 30, fR: .96, nH: 60, fH: 50, lx: 116, rx: -90, ra: 26, tA: 166, tB: 20 }, 'in2'],
    [13, { px: 30, nR: .74, fR: .7, nA: 30, fA: 42, nH: 90, fH: 80 }],
    [18, { px: 20, py: -150, a1: -96, a2: -36, a3: 30, k: 70, hd: 96, nA: 66, nR: .56, fA: 60, fR: .56, tA: 150, tB: -40, tC: -40, tS: 2.4, lx: 60, rx: -50, ra: 0, fl: .4, face: 'headShut', jw: 0 }],
    [20, { ...K_FOLD, px: 40, rot: 30, mx: 30 }, 'in2'],
    [21, { form: 'ball', rot: 0, px: 0, py: BALL_Y, mx: 80, ro: 0, op: .55, sx: 1.08, sy: .97 }, 'lin'],
    ...roll([[24, 170, { op: .3, sx: 1.06, sy: .98 }], [30, 420, { op: .34 }], [36, 720, { op: .3, sx: 1.06, sy: .98 }], [42, 980, { op: .34 }], [46, 1100, { op: .3 }]], 30).map(k => [...k, 'lin']),
    [48, { mx: 1130, op: 1, sx: 1.06, sy: .92, ro: 400 }],
    [49, { form: 'body', px: -30, py: -132, a1: -70, a2: -26, a3: 14, k: 20, hd: 30, nA: 84, nR: .6, fA: 74, fR: .6, nB: 1, fB: 1, nh: 'open', fh: 'open', nH: 0, fH: 0, tA: 160, tB: 40, tC: 0, tS: 2.4, lx: 60, rx: -90, sx: 1, sy: .95, op: 0, fl: .9, face: 'headHard' }],
    [52, { px: 50, py: -156, a1: -58, a2: -38, a3: -24, k: -14, hd: 0, nA: -6, nR: 1.1, fA: 4, fR: 1.1, lx: 128, sy: 1, fl: 0, jw: 1, ra: 34, mx: 1160, tA: 176, tB: 0 }, 'in2'],
    [60, { px: 54, nR: 1, fR: 1, jw: 0, tS: 1.4 }], [76, { px: 0, py: -166, a1: -82, a2: -58, a3: -34, nA: 50, nR: .76, fA: 40, fR: .74, lx: 60, ra: 0 }], [104, { ...K_REST, mx: 1160 }],
  ], trail: [{ pt: 'both', t: [6.4, 11], w: 60, rate: 3.4 }, { pt: 'top', t: [24, 47], w: 46, rate: 4 }, { pt: 'both', t: [49.6, 54], w: 90, rate: 2.6 }], fx: [[9, 'dust', .8], [14, 'clack', .6], [21, 'land', .9], [30, 'dust', .8], [40, 'dust', .8], [49, 'land', 1.1], [52, 'shock', .9, 'both']] },

  // Final Smash: The Whole Roof
  final: { len: 160, active: [[40, 80], [96, 101]], boxes: [['ball', 480], ['tail', 330], ['tailMid', 280]], keys: [
    [0, {}],
    [7, { py: -196, a1: -90, a2: -92, a3: -90, k: -74, hd: -40, nA: -60, nR: 1, fA: -120, fR: 1, tA: 206, tB: 60, tC: 20, tS: 1.6, fl: 1.4, jw: 1, lt: 3, face: 'headHard', sy: 1.04 }, 'out'],
    [15, { fl: 1.7, py: -200 }], [18, { ...K_FOLD, sy: .92, jw: 0, fl: .2 }, 'in2'],
    [19, { form: 'ball', px: 0, py: BALL_Y, op: .6, ro: 0, sx: 1.05, sy: .95 }], [22, { op: 0, sx: 1, sy: 1, ro: -30, mx: 0 }],
    [27, { sx: 1.3, sy: 1.3, op: .5, ro: -60 }], [29, { op: 0 }], [32, { sx: 1.75, sy: 1.75, op: .5, ro: -100, mx: -30 }], [34, { op: 0 }], [38, { sx: 2.5, sy: 2.5, op: .4, ro: -140, mx: -60 }, 'out'],
    [42, { op: 0, ro: -120, mx: 0, my: -110 }, 'in2'], [58, { ro: 20, mx: 900, my: -190 }, 'lin'], [80, { ro: 190, mx: 2000, my: -200, sx: 2.5, sy: 2.5 }, 'lin'],
    // he leaves the floor to open, and comes down with the tail
    [84, { op: .3, ro: 206, mx: 2080, my: -240 }, 'out'], [87, { op: 1, sx: 2.4, sy: 2.2, ro: 216, my: -290 }],
    [88, { form: 'body', op: 0, my: -190, sx: 2.1, sy: 2.1, px: 0, py: -150, a1: -40, a2: 0, a3: 30, k: 30, hd: 30, nA: 80, nR: .82, fA: 70, fR: .84, nh: 'open', fh: 'open', tA: 196, tB: 0, tC: 0, tS: 2.6, lx: 0, ly: 0, la: 0, rx: -80, ry: 0, ra: 0, fl: 1.2, face: 'headHard' }],
    [94, { my: -150, px: 40, py: -226, a1: -30, a2: 10, a3: 48, k: 92, hd: 124, tA: 262, tB: -10, tC: -10, ra: 40, la: 26, nA: 92, nR: .6, fA: 84, fR: .6 }],
    [98, { my: 0, px: 50, py: -222, a1: -20, a2: 26, a3: 72, k: 128, hd: 162, tA: 354, tB: 28, tC: 12, tS: 5, fl: -.3, sy: 2, la: 40, ra: 56 }, 'in2'],
    [104, { tA: 356, tB: 34, sy: 2.1 }], [114, { lt: 3, fl: .2 }], [124, { sx: 1, sy: 1, lt: 0, px: 20, py: -160, a1: -40, a2: 10, a3: 40, k: 40, hd: 50, la: 0, ra: 10, tA: 280, tB: 40, tS: 2, fl: 1.2 }, 'io'], [136, { px: -10, py: -156, a1: -64, a2: -36, a3: -10, k: -4, hd: 10, tA: 206, tB: 40, tC: 0, tS: 1.4, la: 0, ra: 0, fl: 0 }], [160, { ...K_REST, mx: 2080 }],
  ], trail: [{ pt: 'top', t: [44, 82], w: 120, rate: 2.6 }, { pt: 'back', t: [46, 82], w: 170, rate: 3, dry: .2 }, { pt: 'tail', t: [89, 100], w: 200, rate: 1.7 }], fx: [[7, 'charge', 1, 'body'], [19, 'clack', 1], [23, 'gather', 1], [27, 'clack', .8], [32, 'clack', 1], [38, 'quake', 1], [48, 'boulder', 1], [56, 'boulder', 1], [64, 'boulder', 1], [72, 'boulder', 1], [88, 'quake', .8], [98, 'quakeF', 2.2]] },
};
  // He is written at the size of the painting, and stands a little larger.
  for (const n in C) for (const k of C[n].keys) for (const p of ['sx', 'sy']) if (k[1][p] !== undefined) k[1][p] *= KAWARA_SIZE;
  K_BASE.sx = K_BASE.sy = KAWARA_SIZE; return C;
})();

const KAWARA_DEF = { name: 'Kawara', id: 'k', base: K_BASE, clips: KAWARA_CLIPS, create: () => new KawaraRig(), delay: { a3: .4, k: 1, hd: 1.8, nH: .6, fH: .6 }, pigment: 3, gravity: .105, fall: 1.8, tint: 'indigo', body: 84 };
