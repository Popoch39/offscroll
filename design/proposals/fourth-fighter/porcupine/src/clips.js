'use strict';
// Istra's motion, as data only. Paint units, degrees (0 forward, 90 down, 180 back, 270 up), ticks at 60 per second.
//   h*: hip; a1 a2 a3: waist, chest and neck directions; hd: head tilt; n* / f*: near and far arm (A angle, R reach, H hand tilt, B elbow side);
//   l* / r*: near and far foot, 0 is the floor; rot sx sy yaw mx my: whole body. Crest and held quill: see rig.js.

const ISTRA_BASE = {
  hx: -14, hy: -200, a1: -96, a2: -72, a3: -56, st: 1, hd: 4, nA: 66, nR: .74, nH: -40, nB: 1, fA: 34, fR: .78, fH: -20, fB: 1, lx: -72, ly: 0, la: 0, lb: -1, rx: 58, ry: 0, ra: 0, rb: -1,
  qu: .3, qs: .8, ql: 1, qk: 0, qa: 0, nq: 0, rot: 0, sx: 1, sy: 1, yaw: 1, vis: 1, mx: 0, my: 0, face: 'head', nh: 'point', fh: 'fist', nd: 'off',
};
const ISTRA_REST = { hx: -14, hy: -200, a1: -96, a2: -72, a3: -56, st: 1, hd: 4, nA: 66, nR: .74, nH: -40, fA: 34, fR: .78, fH: -20, lx: -72, ly: 0, la: 0, rx: 58, ry: 0, ra: 0, qu: .3, qs: .8, ql: 1, qk: 0, qa: 0, rot: 0, sx: 1, sy: 1, yaw: 1, face: 'head', nh: 'point', fh: 'fist', nd: 'off' };
const ISTRA_AIR = { hx: -10, hy: -230, a1: -92, a2: -66, a3: -52, hd: 4, nA: 40, nR: .8, fA: 8, fR: .8, lx: -56, ly: -64, la: 34, rx: 50, ry: -90, ra: 12, qu: .5, qs: .9 };

// A step measured on the ground: during the stance the foot moves back at exactly her speed, so it never slides.
const istraGait = ({ len: n, v, duty, lift, bias = 0, roll = 34 }) => { const K = [], st = n * duty, A = v * st / 2, sw = n - st; for (let t = 0; t < n; t++) { let x, y, a; if (t <= st) { const u = t / st; x = bias + A - v * t; y = 0; a = -12 * (1 - sstep(0, .2, u)) + roll * sstep(.6, 1, u) ** 1.4; } else { const u = (t - st) / sw; x = bias + lerp(-A, A, u - Math.sin(TAU * u) * .1); y = -lift * Math.sin(Math.PI * u ** .8); a = lerp(roll + 26, -12, sstep(0, .85, u)); } K.push([t, { lx: x, ly: y, la: a }, 'lin']); } return K; };

const ISTRA_CLIPS = {
  // She waits like a doctor in a corridor: weight on the back foot, two fingers ready, the crest breathing.
  idle: { len: 110, loop: true, keys: [
    [0, { hx: -16, hy: -202, a1: -97, a2: -74, a3: -57, hd: 3, nA: 66, nR: .74, nH: -40, fA: 34, fR: .78, qu: .28, qs: .8, sy: 1, face: 'head' }],
    [52, { hx: -8, hy: -190, a1: -93, a2: -68, a3: -61, hd: 8, nA: 72, nR: .78, nH: -32, fA: 40, fR: .82, qu: .4, qs: .88, sy: .992 }],
    [66, { face: 'headBlink' }], [71, { face: 'head' }],
    [82, { hd: 1, nA: 69, nH: -52 }],
  ] },

  run: { len: 16, loop: true, echo: { shift: 8, map: { lx: 'rx', ly: 'ry', la: 'ra' } }, keys: [
    ...istraGait({ len: 16, v: 28, duty: .5, lift: 62, bias: -14 }),
    [0, { hx: -6, hy: -186, a1: -70, a2: -40, a3: -30, hd: -4, nA: 150, nR: .7, nH: -10, fA: 60, fR: .74, qu: .06, qs: .62, rot: 0, face: 'headHard', nh: 'fist' }],
    [4, { hy: -204, a1: -73, a2: -45, a3: -33, hd: 0 }],
    [8, { hy: -186, a1: -70, a2: -40, a3: -30, hd: -4, nA: 60, fA: 150, qu: .14 }],
    [12, { hy: -204, a1: -73, a2: -45, a3: -33, hd: 0 }],
  ] },

  jump: { len: 58, keys: [
    [0, { my: 0 }],
    [4, { hx: -20, hy: -128, a1: -72, a2: -36, a3: -36, hd: 10, nA: 130, nR: .8, fA: 120, fR: .8, sy: .92, sx: 1.05, my: 0, qu: 0, qs: .7, qk: .5, face: 'headHard' }, 'out'],
    [7, { hx: 0, hy: -238, a1: -90, a2: -80, a3: -66, hd: -10, nA: -40, nR: .95, fA: -70, fR: .95, lx: -40, ly: 0, la: 62, rx: 10, ry: 4, ra: 66, sy: 1.12, sx: .94 }, 'out'],
    [16, { sy: 1, sx: 1, qk: 0, nA: 10, fA: -30, lx: -64, ly: -86, la: 46, rx: 44, ry: -120, ra: 14, hy: -226 }],
    [24, { my: -620, a1: -88, a2: -58, a3: -50, hd: 6, qu: .9, qs: 1.15, nA: 28, fA: -6, lx: -40, ly: -110, rx: 60, ry: -126, face: 'head' }, 'out2'],
    [30, { my: -600, qu: 1 }],
    [42, { my: 0, hy: -214, lx: -76, ly: 0, la: 0, rx: 62, ry: 0, ra: 0, nA: -20, fA: -40, nR: .9, fR: .9, hd: 12 }, 'in2'],
    [45, { hx: -18, hy: -124, a1: -76, a2: -44, a3: -52, hd: 14, nA: 96, fA: 60, sy: .92, sx: 1.06, qu: .1, qs: 1 }, 'out'],
    [58, { ...ISTRA_REST }],
  ], fx: [[4, 'dust', 1], [42, 'dust', 1.3]] },

  // Lancet: a fencer's thrust with one quill.
  ftilt: { len: 31, active: [[8, 10]], keys: [
    [0, {}],
    [2, { nd: 'on', nh: 'fist' }],
    [5, { hx: -52, hy: -184, a1: -106, a2: -94, a3: -66, hd: 10, nA: 158, nR: .62, nH: 0, nq: -6, fA: -14, fR: .92, qu: .5, qk: .4, lx: -92, rx: 40, face: 'headHard' }, 'out'],
    [8, { hx: 58, hy: -168, a1: -72, a2: -40, a3: -36, hd: -2, nA: -4, nR: 1.14, nq: 1, fA: 158, fR: .9, lx: -108, la: 22, rx: 168, qu: 0, qs: .6, face: 'headFierce' }, 'in2'],
    [11, { hx: 66, nR: 1.08, nq: 0 }, 'out'],
    [16, { hx: 58, nA: 4, nR: 1, nq: 8, face: 'headHard' }],
    [24, { hx: 14, hy: -190, nA: 40, nR: .84, nq: 50, a2: -60, fA: 60, qk: 0, rx: 96, la: 0 }],
    [27, { nd: 'off', nh: 'point' }],
    [31, { ...ISTRA_REST }],
  ], boxes: [['tip', 44], ['mid', 44], ['near', 40]], trail: [{ pt: 'tip', t: [6, 11], w: 22, rate: 4 }], fx: [[8, 'dust', .7]] },

  // Second Opinion: she turns her back, opens the crest so everybody sees it, then rams it home.
  fsmash: { len: 53, active: [[16, 18]], charge: [9, 12], keys: [
    [0, { mx: 0 }],
    [3, { yaw: .55 }, 'in'], [3.9, { yaw: -.55 }, 'hold'],
    [4, { hx: -10, hy: -178, a2: -60, hd: 14, nA: 90, fA: 80, nR: .7, fR: .7, lx: -40, rx: 40, face: 'headHard', nh: 'fist' }, 'in2'],
    [8, { yaw: -1, mx: -46, hx: 6, hy: -154, a1: -84, a2: -66, a3: -74, hd: -6, qu: 1, qs: 1.25, qa: -14, qk: .8, ql: .92, nA: 110, nR: .74, fA: 70, lx: -104, rx: 96, face: 'headBlink' }, 'out'],
    [12.5, { mx: -58, hx: 14, hy: -146, a1: -78, a2: -58, qs: 1.35, qk: .9, face: 'headBlink' }],
    [16, { mx: 170, hx: -48, hy: -166, a1: -60, a2: -26, a3: -14, hd: 6, qu: 0, qs: .62, qa: -30, ql: 1.24, qk: 1, nA: 30, nR: 1, fA: 10, fR: 1, lx: -150, la: 0, rx: 92, ra: 34, face: 'headFierce', sx: 1.05 }, 'in'],
    [20, { mx: 196, ql: 1.12, qs: .74, sx: 1 }, 'out'],
    [30, { mx: 196, hx: -34, a1: -70, a2: -40, a3: -40, qk: .5, qs: .8, ql: 1, nA: 60, nR: .8, fA: 40, face: 'headHard' }],
    [38, { yaw: -1, mx: 186, lx: -100, rx: 60, ra: 0, hy: -180 }], [40, { yaw: -.55 }, 'in'], [41, { yaw: .55 }, 'hold'],
    [44, { yaw: 1, mx: 150, qk: .2, qa: 0, qu: .5 }, 'out'],
    [53, { ...ISTRA_REST, mx: 130 }],
  ], boxes: [['back', 92], ['fan', 78], ['low', 78]], trail: [{ pt: 'back', t: [12.5, 18.5], w: 74 }, { pt: 'fan', t: [13.5, 18.5], w: 34, ink: 1 }], fx: [[8, 'charge', 1], [10, 'rattle', 1], [13.4, 'dust', 1.4], [17, 'dust', 1.2]] },

  // Full Crest: a deep bow, then the whole fan at once.
  usmash: { len: 47, active: [[11, 15]], charge: [6, 8], keys: [
    [0, {}],
    [6, { hx: -30, hy: -122, a1: -84, a2: -46, a3: -30, hd: 16, nA: 120, nR: .7, fA: 100, fR: .7, qu: 0, qs: .5, ql: .82, qk: .8, sy: .94, sx: 1.04, face: 'headHard', nh: 'fist', lx: -96, rx: 84 }, 'out'],
    [8.5, { hy: -114, ql: .78 }],
    [11, { hx: 10, hy: -206, a1: -66, a2: -22, a3: 6, hd: 20, nA: 150, nR: 1, fA: 30, fR: 1, qu: 1, qs: 1.34, qa: 20, ql: 1.2, qk: 1, sy: 1.08, sx: .97, la: 26, face: 'headFierce' }, 'in2'],
    [16, { hy: -198, qs: 1.44, ql: 1.12, sy: 1, sx: 1 }, 'out'],
    [26, { hy: -170, a1: -74, a2: -36, a3: -16, qk: .5, qs: 1.2, ql: 1, la: 0, nA: 110, nR: .8, fA: 60, face: 'headHard' }],
    [47, { ...ISTRA_REST }],
  ], boxes: [['crest', 84], ['fan', 92], ['back', 92], ['low', 80]], trail: [{ pt: 'crest', t: [8.8, 15], w: 34 }, { pt: 'fan', t: [8.8, 15], w: 46 }, { pt: 'back', t: [8.8, 15], w: 46, ink: 1 }, { pt: 'low', t: [8.8, 15], w: 34 }], fx: [[6, 'charge', 1], [10, 'dust', 1.2]] },

  // Pins and Needles: a low turn on the heel, the crest sweeping the floor in front, then behind.
  dsmash: { len: 47, active: [[9, 11], [15, 17]], charge: [4, 6], keys: [
    [0, {}],
    [5, { hx: -10, hy: -132, a1: -84, a2: -52, a3: -40, hd: 8, qu: .8, qs: .9, qk: .7, nA: 20, fA: -10, nR: .9, fR: .9, lx: -92, rx: 86, sy: .96, face: 'headHard', nh: 'fist' }, 'out'],
    [6, { yaw: 1 }], [7, { yaw: .6 }, 'in'], [7.9, { yaw: -.6 }, 'hold'],
    [9, { yaw: -1, hx: -10, hy: -112, a1: -72, a2: -34, a3: -22, hd: 0, qu: 0, qs: .5, qa: -48, ql: 1.16, qk: 1, nA: -20, nR: 1, fA: -30, fR: 1, face: 'headFierce' }, 'in2'],
    [12, { yaw: -1, qs: .56 }], [13, { yaw: -.6 }, 'in'], [13.9, { yaw: .6 }, 'hold'],
    [15, { yaw: 1, hy: -108, ql: 1.18, qa: -48 }, 'out'],
    [18, { qs: .62, ql: 1.1 }, 'out'],
    [28, { hy: -134, qk: .5, qa: -20, a1: -80, a2: -50, a3: -40, nA: 50, nR: .8, fA: 30, fR: .8, face: 'headHard' }],
    [47, { ...ISTRA_REST }],
  ], boxes: [['back', 74], ['low', 66], ['fan', 66]], trail: [{ pt: 'back', t: [7, 18], w: 54 }, { pt: 'low', t: [7, 18], w: 26, ink: 1 }], fx: [[4, 'charge', 1], [9, 'dust', 1.2], [15, 'dust', 1.2]] },

  // Bristle: a tuck and a full turn with every quill standing.
  nair: { len: 42, active: [[6, 19]], keys: [
    [0, { ...ISTRA_AIR }],
    [4, { hy: -226, a1: -70, a2: -26, a3: 6, hd: 24, nA: 90, nR: .5, fA: 80, fR: .5, lx: -10, ly: -110, rx: 40, ry: -120, la: 10, ra: 0, qu: 0, qs: .6, ql: .8, qk: .8, rot: -14, face: 'headBlink' }, 'out'],
    [7, { qu: .5, qs: 2.5, ql: 1.02, qk: 1, rot: 50, sx: 1.04, sy: 1.04 }, 'out'],
    [20, { rot: 352, qs: 2.5, ql: .98, sx: 1, sy: 1 }, 'out2'],
    [28, { rot: 360, qs: 1.3, qk: .4, ql: 1, a1: -84, a2: -54, a3: -40, nA: 30, nR: .9, fA: -10, fR: .9, face: 'headHard' }],
    [42, { ...ISTRA_AIR, rot: 360, qk: 0, face: 'head' }],
  ], boxes: [['body', 120], ['crest', 60], ['fan', 60], ['back', 60], ['low', 60]], trail: [{ pt: 'back', t: [5.5, 20], w: 34 }, { pt: 'crest', t: [5.5, 20], w: 24, ink: 1 }] },

  // Cross-Stitch: a quill held like a scalpel, from behind the ear to the knee.
  fair: { len: 38, active: [[8, 11]], keys: [
    [0, { ...ISTRA_AIR, nh: 'fist' }], [1, { nd: 'on' }],
    [6, { a1: -104, a2: -98, a3: -74, hd: -4, nA: -128, nR: .9, nq: -158, nB: 1, fA: 14, fR: .95, lx: -20, ly: -60, la: 40, rx: 70, ry: -120, ra: 0, qu: .7, qk: .5, rot: -8, face: 'headHard' }, 'out'],
    [8, { nA: -60, nR: 1.06, nq: -74, a1: -84, a2: -62, a3: -48, rot: 2, face: 'headFierce' }, 'in2'],
    [11.5, { nA: 44, nR: 1.06, nq: 62, a1: -70, a2: -30, a3: -26, hd: 8, fA: 170, fR: .9, lx: -90, ly: -80, la: 60, rx: 10, ry: -60, ra: 40, qu: .1, qs: .7, rot: 12 }, 'lin'],
    [16, { nA: 74, nR: .96, nq: 104 }, 'out'],
    [26, { nA: 70, nR: .84, nq: 96, rot: 4, a2: -50, face: 'headHard' }], [30, { nd: 'off' }],
    [38, { ...ISTRA_AIR, rot: 0, qk: 0, nh: 'point', face: 'head' }],
  ], boxes: [['tip', 52], ['mid', 52], ['near', 44]], trail: [{ pt: 'tip', t: [6.6, 13], w: 46 }] },

  // Turned Back: she curls away, then throws her whole back behind her.
  bair: { len: 40, active: [[9, 12]], keys: [
    [0, { ...ISTRA_AIR, mx: 0 }],
    [6, { hx: 26, a1: -100, a2: -92, a3: -60, hd: -8, nA: 30, nR: .6, fA: 20, fR: .6, lx: 40, ly: -130, la: -10, rx: 90, ry: -140, ra: -14, qu: .9, qs: 1.1, qk: .7, ql: .86, rot: 14, mx: 26, face: 'headHard' }, 'out'],
    [9, { hx: -44, a1: -66, a2: -28, a3: -10, hd: 2, nA: 6, nR: 1.02, fA: -14, fR: 1.02, lx: 70, ly: -60, la: -30, rx: 130, ry: -90, ra: -36, qu: 0, qs: .62, qa: -30, ql: 1.24, qk: 1, rot: -4, mx: -64, face: 'headFierce' }, 'in2'],
    [13, { ql: 1.14, qs: .72, mx: -70 }, 'out'],
    [24, { qk: .4, ql: 1, qa: -8, a1: -84, a2: -54, a3: -40, nA: 30, nR: .84, fA: 10, fR: .84, rot: 0, face: 'headHard' }],
    [40, { ...ISTRA_AIR, qa: 0, qk: 0, face: 'head' }],
  ], boxes: [['back', 88], ['fan', 74], ['low', 74]], trail: [{ pt: 'back', t: [6.8, 12.5], w: 70 }, { pt: 'low', t: [7.4, 12.5], w: 28, ink: 1 }] },

  // Deep Point: both hands, one quill, straight down.
  dair: { len: 50, active: [[15, 17]], keys: [
    [0, { ...ISTRA_AIR, nh: 'fist', my: 0 }], [2, { nd: 'on' }],
    [11, { my: -56, a1: -98, a2: -92, a3: -80, hd: 26, nA: -72, nR: .96, nq: 90, fA: -58, fR: .92, lx: -50, ly: -150, la: 50, rx: 56, ry: -170, ra: 30, qu: 1, qs: 1.2, qk: .5, sy: 1.04, face: 'headHard' }, 'out'],
    [13, { my: -62 }],
    [15, { my: 26, a1: -80, a2: -44, a3: -20, hd: 40, nA: 74, nR: 1.02, nq: 90, fA: 60, fR: .92, lx: -80, ly: -170, la: 70, rx: 30, ry: -190, ra: 60, qu: .7, qs: .6, qa: 34, ql: 1.1, qk: 1, sy: 1.08, face: 'headFierce' }, 'in2'],
    [22, { my: 44, sy: 1 }, 'out'],
    [36, { nR: .8, qk: .2, qa: 0, a2: -56, hd: 12, face: 'headHard' }], [40, { nd: 'off' }],
    [50, { ...ISTRA_AIR, my: 200, qk: 0, nh: 'point', face: 'head' }, 'in2'],
  ], boxes: [['tip', 48], ['mid', 44]], trail: [{ pt: 'tip', t: [13.4, 18], w: 40 }] },
  land: { len: 22, keys: [[0, { hx: -18, hy: -126, a1: -76, a2: -44, a3: -52, hd: 14, nA: 96, nR: .8, fA: 60, sy: .93, sx: 1.05, qu: .1, qs: 1 }], [22, { ...ISTRA_REST }]], fx: [[0, 'dust', 1.2]] },

  // Loose Stitch: over the shoulder, a pluck, a flick of the wrist.
  stitch: { len: 38, keys: [
    [0, {}],
    [5, { hx: -30, a1: -102, a2: -86, a3: -62, hd: 6, nA: -142, nR: .74, nH: 10, nq: -140, fA: 10, fR: .8, qu: .6, qk: .3, face: 'headHard' }, 'out'],
    [6, { nd: 'on', nh: 'fist' }],
    [10, { hx: -46, hy: -190, a1: -108, a2: -100, a3: -70, nA: -158, nR: .94, nq: -28, fA: -6, fR: .96, lx: -84, qu: .75 }],
    [13, { hx: 40, hy: -178, a1: -78, a2: -48, a3: -42, hd: 0, nA: -14, nR: 1.12, nH: 0, nq: 6, fA: 110, fR: .7, la: 26, rx: 128, qu: 0, qs: .7, qk: .7, face: 'headFierce' }, 'in2'],
    [13.4, { nd: 'off', nh: 'open' }],
    [18, { hx: 46, nA: 26, nR: 1.02, nH: 10, fA: 96, fR: .76 }, 'out'],
    [27, { hx: 20, nA: 48, nR: .88, a2: -60, fA: 60, qk: 0, face: 'headHard', la: 0, rx: 90 }],
    [38, { ...ISTRA_REST }],
  ], trail: [{ pt: 'near', t: [10.5, 14.5], w: 20, ink: 1, rate: 5 }], fx: [[13, 'flick', 1, 'near']].map(([a, b, c, d]) => [a, b, c, d]) },

  // House Call: bows, then she is already past you.
  housecall: { len: 47, active: [[12, 16]], keys: [
    [0, { mx: 0 }],
    [5, { hx: -40, hy: -170, a1: -96, a2: -78, a3: -52, nA: -146, nR: .72, nq: -120, fA: -120, fR: .7, qu: .7, qk: .4, face: 'headHard' }, 'out'],
    [6, { nd: 'on', nh: 'fist' }],
    [10, { hx: -62, hy: -128, a1: -76, a2: -40, a3: -26, hd: -4, nA: 164, nR: .84, nq: 4, fA: 150, fR: .8, lx: -128, rx: 62, qu: 0, qs: .5, qk: .6, mx: 0, sy: .97 }, 'out'],
    [12.5, { hx: 40, hy: -120, a1: -52, a2: -18, a3: -10, hd: -6, nA: -10, nR: 1.12, nq: -2, fA: 6, fR: 1.1, lx: -170, la: 40, rx: 170, mx: 230, sx: 1.1, sy: .94, qs: .42, face: 'headFierce' }, 'in2'],
    [13.6, { nd: 'off', nh: 'open' }],
    [19, { mx: 700, hx: 20, hy: -126, nA: 120, nR: 1, fA: 160, fR: 1, sx: 1.03 }, 'out'],
    [26, { mx: 846, hx: -40, hy: -142, a1: -98, a2: -72, a3: -48, hd: 4, lx: -120, la: 0, rx: 104, ra: -10, sx: 1, sy: 1, qk: .2, qu: .8, qs: 1.1, nA: 70, nR: .7, fA: 150, fR: .8, face: 'headBlink' }, 'out'],
    [36, { mx: 856, ra: 0, hy: -176, hd: 10, nA: -34, nR: .66, nH: -24, nh: 'point', face: 'headBlink' }],
    [41, { face: 'head' }],
    [47, { ...ISTRA_REST, mx: 860 }],
  ], boxes: [['near', 62], ['far', 62], ['body', 90]], trail: [{ pt: 'near', t: [10.8, 19], w: 40 }, { pt: 'far', t: [11.4, 19], w: 18, ink: 1 }], fx: [[10.5, 'dust', 1.5], [20, 'dust', 1], [26, 'rattle', 1]] },

  // Lifeline: the quill first, then the doctor.
  lifeline: { len: 84, active: [[15, 28]], keys: [
    [0, { my: 0, mx: 0 }],
    [4, { hx: -26, hy: -132, a1: -86, a2: -66, a3: -58, hd: -14, nA: 150, nR: .8, nq: -70, nd: 'on', nh: 'fist', fA: 60, fR: .7, qu: .1, qk: .5, sy: .94, face: 'headHard' }, 'out'],
    [8, { hx: 0, hy: -212, a1: -92, a2: -86, a3: -80, hd: -34, nA: -72, nR: 1.12, nq: -70, fA: 40, fR: .7, la: 26, sy: 1.05, qu: .4 }, 'in2'],
    [8.4, { nd: 'off', nh: 'open' }],
    [13.5, { my: 0, mx: 0, hy: -150, a1: -84, a2: -62, a3: -62, hd: -24, nA: -66, nR: .94, fA: -58, fR: .9, la: 0, sy: .95, nh: 'fist' }],
    [17, { my: -150, mx: 50, hx: 0, hy: -236, a1: -74, a2: -70, a3: -70, hd: -6, nA: -70, nR: 1.14, fA: -72, fR: 1.16, lx: -66, ly: 26, la: 78, rx: -16, ry: 44, ra: 80, qu: 0, qs: .4, ql: 1.08, qk: 1, sy: 1.12, sx: .94, face: 'headFierce' }, 'in2'],
    [29, { my: -760, mx: 250, sy: 1.04, sx: .98 }, 'out2'],
    [36, { my: -850, mx: 300, a1: -80, a2: -44, a3: -20, hd: 12, nA: 20, nR: 1, fA: -10, fR: 1, lx: -50, ly: -120, la: 40, rx: 50, ry: -150, ra: 20, rot: 60, qu: .8, qs: 1.4, qk: .5, ql: 1, sy: 1, sx: 1, face: 'headHard' }, 'out2'],
    [48, { my: -700, mx: 360, rot: 360, a1: -90, a2: -64, a3: -50, hd: 4, nA: -20, nR: .95, fA: -50, fR: .95, qs: 1.1, qk: 0, face: 'head' }],
    [66, { my: 0, mx: 400, rot: 360, hy: -214, lx: -76, ly: 0, la: 0, rx: 62, ry: 0, ra: 0, nA: -44, fA: -64, hd: 12, qu: 1 }, 'in2'],
    [69, { hx: -18, hy: -122, a1: -76, a2: -44, a3: -52, hd: 14, nA: 96, nR: .8, fA: 60, fR: .8, sy: .92, sx: 1.06, qu: .1 }, 'out'],
    [84, { ...ISTRA_REST, rot: 360, mx: 400 }],
  ], boxes: [['body', 110], ['head', 80]], trail: [{ pt: 'body', t: [15, 30], w: 56 }], fx: [[8, 'flick', 1, 'near'], [15, 'dust', 1.5], [66, 'dust', 1.3]] },

  // Pull the Thread: winds it once, twice, and yanks with her whole back.
  pull: { len: 36, active: [[10, 24]], keys: [
    [0, {}],
    [3, { hx: 10, hy: -180, a1: -84, a2: -52, a3: -40, hd: 6, nA: 26, nR: .74, fA: -8, fR: .86, nh: 'fist', nH: 0, fH: 0, qu: .1, qk: .4, face: 'headHard' }, 'out'],
    [5.5, { nA: -14, nR: .9, fA: 34, fR: .7 }],
    [8, { hx: 34, hy: -164, a1: -74, a2: -38, a3: -30, nA: 22, nR: 1, fA: -2, fR: 1.02, rx: 110, lx: -86, sy: .97, face: 'headHard' }],
    [11, { hx: -66, hy: -156, a1: -112, a2: -118, a3: -96, hd: 12, nA: 196, nR: .74, fA: -150, fR: .72, fB: 1, rx: 96, ra: -22, lx: -122, qu: 1, qs: 1.3, qk: .9, ql: 1.06, sy: 1.02, face: 'headFierce' }, 'in2'],
    [16, { hx: -74, hy: -150, a2: -122, fA: -156, nA: 200 }, 'out'],
    [23, { hx: -56, a1: -106, a2: -98, a3: -76, hd: 6, qk: .7, qs: 1.2, face: 'headHard', ra: 0 }],
    [27, { qu: .15, qs: .7, ql: 1, hy: -168 }, 'out'],
    [36, { ...ISTRA_REST }],
  ], boxes: [['far', 1]], trail: [{ pt: 'far', t: [8.5, 13], w: 30 }, { pt: 'near', t: [8.5, 13], w: 14, ink: 1 }], fx: [[10.4, 'tug', 1], [11, 'dust', 1.2]] },

  // The Hundred Points: a hand on the patient, the whole crest in the air, one thread.
  final: { len: 190, active: [[13, 19]], keys: [
    [0, { mx: 0 }],
    [8, { hx: -56, hy: -160, a1: -100, a2: -86, a3: -60, nA: 164, nR: .8, fA: 20, fR: .8, qu: .1, qs: .5, qk: .5, face: 'headBlink', nh: 'point' }, 'out'],
    [13, { hx: 66, hy: -170, a1: -74, a2: -44, a3: -40, hd: 0, nA: -8, nR: 1.12, nH: 0, fA: 150, fR: .8, rx: 156, lx: -112, la: 24, mx: 90, face: 'headFierce' }, 'in2'],
    [22, { mx: 94, nR: 1.06 }],
    [32, { hx: -16, hy: -158, a1: -98, a2: -80, a3: -64, hd: 6, nA: 70, nR: .6, fA: 50, fR: .6, rx: 80, lx: -90, la: 0, qu: 0, qs: .5, ql: .82, qk: .9, face: 'headBlink', mx: 40 }, 'io'],
    [40, { hy: -144, sy: .96 }],
    [45, { hy: -212, a1: -88, a2: -66, a3: -58, hd: -12, nA: -40, nR: 1.08, nH: 0, fA: -120, fR: 1.06, nh: 'open', fh: 'open', qu: 1, qs: 1.7, ql: 1.3, qk: 1, sy: 1.06, face: 'headFierce' }, 'in2'],
    [60, { qs: 1.6, ql: 1.14, sy: 1 }, 'out'],
    [84, { ql: 1, qs: 1.3, qk: .4, nA: -34, fA: -110, face: 'headHard' }],
    [102, { hy: -190, a1: -96, a2: -74, a3: -58, hd: -4, nA: -10, nR: .72, nH: -20, nh: 'point', fA: -26, fR: .9, fh: 'fist', qu: .4, qs: .8, face: 'headBlink' }],
    [124, { nA: -14, nR: .76, fA: -20, fR: .94, hd: -8, face: 'headBlink' }],
    [130, { hx: 10, face: 'headHard' }],
    [134, { hx: -76, hy: -156, a1: -112, a2: -116, a3: -92, hd: 12, nA: 190, nR: .8, fA: -152, fR: .8, rx: 92, ra: -20, lx: -124, qu: 1, qs: 1.3, qk: .9, ql: 1.06, face: 'headFierce', nh: 'fist' }, 'in2'],
    [152, { hx: -70, qk: .6 }],
    [166, { qu: .2, ra: 0, a2: -90, a3: -66, face: 'headBlink' }],
    [190, { ...ISTRA_REST, mx: 40 }],
  ], boxes: [['near', 70], ['body', 60]], trail: [{ pt: 'near', t: [10.5, 14.5], w: 46 }, { pt: 'far', t: [131, 136], w: 34 }], fx: [[13, 'dust', 1], [40, 'charge', 1], [45, 'dust', 1.6], [45, 'whirl', 1], [134, 'tug', 1]] },
};
