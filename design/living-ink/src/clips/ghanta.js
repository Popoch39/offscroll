'use strict';
// Ghanta's motion, as data only. Same units as Zibel's file.
//   p*: pelvis; body: spine direction; nx ny: head offset from the neck, headAng: head tilt; n* / f*: near and far arm,
//   fg: far hand joins the near fist; l* / r*: hooves; bA: bell direction, rl: rope let out, bx by bp: bell planted at a
//   point (bp 1) or hanging from the fist (bp 0), bo: bell behind her; cape: straw lift; tail: tail direction.

const GHANTA_BASE = {
  px: -70, py: -335, body: -68, nx: 130, ny: -15, headAng: 22, nA: 59, nR: .53, nH: -8, nB: 1, fA: 58, fR: .66, fH: 50, fB: 1, fg: 0, lx: -170, ly: -32, la: 0, lb: -1, rx: 90, ry: -32, ra: 0, rb: -1,
  bA: 90, rl: 70, bx: 372, by: -276, bp: 1, bo: 0, cape: 0, tail: 112, rot: 0, sx: 1, sy: 1, yaw: 1, vis: 1, mx: 0, my: 0, face: 'head', nh: 'fist', fh: 'fist',
};
const GHANTA_REST = { px: -70, py: -335, body: -68, nx: 130, ny: -15, headAng: 22, nA: 59, nR: .53, nH: -8, fA: 58, fR: .66, fH: 50, fg: 0, lx: -170, ly: -32, la: 0, rx: 90, ry: -32, ra: 0, bA: 90, rl: 70, bx: 372, by: -276, bp: 1, cape: 0, tail: 112, rot: 0, sx: 1, sy: 1, my: 0, face: 'head' };

const GHANTA_CLIPS = {
  idle: { len: 120, loop: true, keys: [
    [0, { py: -337, body: -69, nx: 130, ny: -18, headAng: 21, nR: .52, fR: .65, cape: -2, tail: 108, sy: 1, face: 'head' }],
    [40, { tail: 128 }],
    [60, { px: -64, py: -322, body: -65, nx: 134, ny: -4, headAng: 26, nR: .5, fR: .62, cape: 5, sy: .992 }],
    [78, { face: 'headBlink' }], [85, { face: 'head' }], [96, { tail: 100 }],
  ] },

  // the bell rides on her back; every hoof lands like a drum
  run: { len: 30, loop: true, echo: { shift: 15, map: { lx: 'rx', ly: 'ry', la: 'ra' } }, keys: [
    [0, { px: -40, py: -292, body: -44, nx: 140, ny: -52, headAng: 16, nA: -34, nR: .4, nH: -60, fA: 62, fR: .7, fH: 20, bp: 0, bo: 1, rl: 330, bA: 158, cape: 20, tail: 160, lx: 170, ly: -38, la: -12, face: 'headGrit' }],
    [3, { py: -278, sy: .97, ny: -34, lx: 110, ly: -32, la: 0 }],
    [8, { py: -316, sy: 1.02, ny: -62, body: -48, fA: 88 }],
    [12, { lx: -190, ly: -40, la: 26 }],
    [15, { py: -292, body: -44, ny: -52, lx: -250, ly: -90, la: 60, tail: 140, bA: 164, fA: 112 }],
    [18, { py: -278, sy: .97, ny: -34 }], [20, { lx: -120, ly: -146, la: 40 }],
    [23, { py: -316, sy: 1.02, ny: -62, body: -48, fA: 88 }], [26, { lx: 90, ly: -118, la: -6 }],
  ], fx: [[1, 'dust', .7], [16, 'dust', .7]] },

  // forward smash: Temple Gate
  fsmash: { len: 84, active: [[32, 35]], charge: [20, 27], boxes: [['bell', 175]], keys: [
    [0, {}],
    [9, { px: -40, py: -290, body: -48, nx: 130, ny: 0, headAng: 34, nA: 70, nR: .6, fg: 0, bA: 96, bp: 1, sy: .96, face: 'headGrit' }, 'out'],
    [20, { px: -150, py: -336, body: -100, nx: 104, ny: -46, headAng: 8, nA: 216, nR: .96, nH: 6, nB: -1, fA: -30, fR: .9, fH: -18, fh: 'open', bp: 0, bA: 226, rl: 80, cape: 18, tail: 150, lx: -250, rx: 90, sy: 1.02 }],
    [27, { px: -166, py: -326, body: -104, nA: 222, bA: 238, headAng: 4, cape: 22, face: 'headGrit' }],
    [29.5, { px: -70, py: -372, body: -78, nx: 120, ny: -60, headAng: -4, nA: 268, nR: 1.02, nB: 0, fA: -60, bA: 262, rl: 96, sy: 1.05, fh: 'fist', rx: 130, ry: -110, ra: -18, face: 'headRoar' }, 'in2'],
    [32, { px: 20, py: -302, body: -30, nx: 80, ny: -100, headAng: 10, nA: 366, nR: 1.06, nB: 1, fA: 16, fR: .96, fH: 4, fg: 1, bA: 358, rl: 118, cape: 58, tail: 176, rx: 250, ry: -32, ra: 0, sy: .97 }, 'lin'],
    [36, { px: 26, py: -262, body: -22, headAng: 18, nA: 384, nR: 1, bA: 392, rl: 100, cape: 40, sy: .94 }, 'out'],
    [48, { px: 22, py: -266, nA: 382, bA: 396, rl: 96, sy: 1, cape: 8, face: 'headGrit' }],
    [66, { px: -30, py: -320, body: -56, nx: 130, ny: -20, headAng: 26, nA: 400, nR: .7, fg: 0, bA: 440, rl: 80, bp: .2, rx: 160, lx: -220 }],
    [84, { ...GHANTA_REST, nA: 419, bA: 450 }],
  ], trail: [{ pt: 'bell', t: [27.2, 36], w: 128, dry: .1 }], fx: [[20, 'charge', 1], [32.6, 'dust', 1.2], [35, 'ring', 1]] },

  // up smash: Moonrise, both horns under the target
  usmash: { len: 66, active: [[15, 20]], charge: [9, 12], boxes: [['horn', 150], ['hornN', 120]], keys: [
    [0, {}],
    [9, { px: -90, py: -272, body: -38, nx: 116, ny: 96, headAng: 70, nA: 40, nR: .7, fA: 60, fR: .4, sy: .94, cape: 14, tail: 150, face: 'headGrit' }, 'out'],
    [12, { px: -96, py: -266, headAng: 74, ny: 104 }],
    [15, { px: -20, py: -400, body: -78, nx: 120, ny: -70, headAng: -6, nA: 40, nR: .8, fA: -40, fR: .9, fh: 'open', sy: 1.07, my: 0, lx: -150, ly: -50, la: 24, rx: 70, ry: -56, ra: 24, face: 'headRoar' }, 'in2'],
    [20, { px: -40, py: -410, body: -96, nx: 70, ny: -96, headAng: -78, my: -90, cape: -34, tail: 60, fA: -90, ly: -30, la: 40, ry: -20, ra: 40 }, 'lin'],
    [28, { my: 0, px: -60, py: -350, body: -90, nx: 100, ny: -50, headAng: -44, sy: 1, ly: -32, la: 0, ry: -32, ra: 0 }, 'in2'],
    [33, { py: -286, sy: .94, headAng: -10, body: -78, cape: 26, fA: 20, face: 'headGrit' }, 'out'],
    [66, { ...GHANTA_REST, fh: 'fist' }],
  ], trail: [{ pt: 'horn', t: [12.6, 21], w: 62 }, { pt: 'hornN', t: [12.6, 21], w: 40, ink: 1 }], fx: [[14, 'dust', .8], [28, 'dust', 1.2]] },

  // down air: Drowning, she rides the bell down
  dair: { len: 74, air: true, active: [[16, 27]], boxes: [['bellLip', 165]], keys: [
    [0, { px: -60, py: -400, body: -80, nA: -20, nR: .9, fA: -50, fR: .9, bp: 0, bA: 60, rl: 90, lx: -160, ly: -120, la: 30, rx: 80, ry: -150, ra: 20, my: 0, tail: 130, face: 'headGrit' }],
    [10, { px: -40, py: -560, body: -84, nx: 110, ny: -50, headAng: 30, nA: -62, nR: .96, fA: -44, fR: .96, fg: 1, bA: -60, rl: 90, lx: -120, ly: -330, la: 30, rx: 60, ry: -350, ra: 20, my: -110, cape: -10 }, 'out'],
    [15, { px: -40, py: -520, body: -76, nx: 116, ny: -10, headAng: 50, nA: 40, nR: .5, fg: 0, fA: 56, fR: .5, bp: 1, bx: 26, by: -262, bA: 90, bo: 1, lx: -76, ly: -300, la: 6, rx: 78, ry: -300, ra: 0, my: -120 }, 'io'],
    [27, { my: 1000, cape: 78, tail: -110, py: -500, face: 'headRoar' }, 'in'],
    [30, { py: -420, sy: .92, body: -62, headAng: 40, cape: 24, tail: 120 }, 'out'],
    [40, { py: -500, sy: 1, body: -72, lx: -76, ly: -300, rx: 78, ry: -300, my: 1000, face: 'headGrit' }],
    [50, { px: -170, py: -470, my: 1000, lx: -260, ly: -190, la: 10, rx: -70, ry: -250, ra: 10, bo: 0, cape: -12 }],
    [58, { px: -150, py: -290, lx: -260, ly: -32, la: 0, rx: 0, ry: -32, ra: 0, sy: .95, cape: 20 }, 'in2'],
    [74, { ...GHANTA_REST, my: 1000, bx: 372, nR: .53 }],
  ], trail: [{ pt: 'bellLip', t: [16, 27.2], w: 150, dry: .25 }], fx: [[27.2, 'dust', 2], [27.4, 'ring', 1], [58, 'dust', .8]] },

  // neutral special: Toll
  toll: { len: 74, active: [[22, 28]], boxes: [['bell', 330]], keys: [
    [0, {}],
    [8, { px: -96, py: -300, body: -62, nA: 84, nR: .6, fA: 80, fR: .6, sy: .96, face: 'headGrit' }, 'out'],
    [17, { px: -110, py: -372, body: -96, nx: 100, ny: -56, headAng: -16, nA: -92, nR: .98, nH: 0, fA: -74, fR: .98, fH: 0, sy: 1.04, cape: -16, tail: 70, bx: 330 }],
    [19, { nA: -98, fA: -80 }],
    [22, { px: -20, py: -286, body: -34, nx: 116, ny: -20, headAng: 44, nA: 34, nR: .72, fA: 26, fR: .74, sy: .94, cape: 60, tail: 160, face: 'headRoar' }, 'in2'],
    [28, { py: -278, nA: 38, fA: 30, cape: 34, sy: .97 }, 'out'],
    [46, { py: -290, cape: 6, face: 'headGrit' }],
    [74, { ...GHANTA_REST }],
  ], fx: [[22.1, 'toll', 1]] },

  // side special: Mooring Line
  mooring: { len: 88, active: [[19, 26]], boxes: [['bell', 170]], keys: [
    [0, {}],
    [12, { px: -150, py: -320, body: -96, nx: 110, ny: -40, headAng: 14, nA: 196, nR: .9, nB: -1, fA: -10, fR: .9, fh: 'open', fH: -10, bp: 0, bA: 168, rl: 90, lx: -250, cape: 12, face: 'headGrit' }],
    [15, { px: -156, nA: 204, bA: 186 }],
    [19, { px: 10, py: -290, body: -38, nx: 96, ny: -84, nA: 356, nR: 1.06, nB: 1, bA: 352, rl: 330, fA: 70, fR: .5, rx: 230, cape: 52, tail: 170, face: 'headRoar' }, 'in2'],
    [25, { px: 24, rl: 860, bA: 360, nA: 358 }, 'out'],
    [30, { rl: 850, bA: 364, cape: 20 }],
    [34, { px: -30, body: -60, nA: 352, nR: 1, rl: 800, face: 'headGrit' }],
    [44, { px: -190, py: -300, body: -106, nx: 104, ny: -40, headAng: 10, nA: 384, nR: .5, fA: 12, fR: .7, fg: 1, rl: 210, bA: 378, cape: -30, sy: .98, lx: -290, rx: 120 }, 'in2'],
    [52, { px: -176, rl: 130, bA: 430, cape: 16 }, 'out'],
    [88, { ...GHANTA_REST, nA: 419, bA: 450, fh: 'fist' }],
  ], trail: [{ pt: 'bell', t: [15.6, 25.5], w: 104, dry: .2 }], fx: [[18, 'dust', .9], [25, 'ring', 1], [44, 'dust', .8]] },

  jump: { len: 84, keys: [
    [0, { my: 0 }],
    [6, { px: -70, py: -252, body: -54, ny: 10, headAng: 30, sy: .92, nA: 66, nR: .6, face: 'headGrit', my: 0 }, 'out'],
    [10, { py: -372, body: -80, ny: -40, headAng: 0, sy: 1.07, nA: -30, nR: .9, fA: -60, fR: .9, bp: 0, bA: 80, rl: 84, lx: -190, ly: 10, la: 50, rx: 30, ry: 20, ra: 50, cape: 36, tail: 60 }, 'out'],
    [30, { my: -560, py: -350, body: -72, headAng: 16, sy: 1, nA: 10, fA: -20, bA: 66, lx: -160, ly: -110, la: 24, rx: 90, ry: -150, ra: 6, cape: -4, tail: 110 }, 'out2'],
    [50, { my: 0, cape: -52, tail: 40, nA: -44, fA: -70, bA: 20, lx: -190, ly: -32, la: 0, rx: 110, ry: -32, ra: 0, headAng: 30 }, 'in2'],
    [54, { py: -240, body: -50, ny: 24, headAng: 38, sy: .9, sx: 1.04, nA: 40, nR: .8, fA: 50, bA: 84, bp: .6, cape: 40, tail: 150 }, 'out'],
    [84, { ...GHANTA_REST }],
  ], fx: [[6, 'dust', .8], [50, 'dust', 1.8], [51, 'ring', .6]] },

  flinch: { len: 28, keys: [
    [0, { px: -120, py: -330, body: -94, nx: 80, ny: -70, headAng: -26, nA: 40, nR: .7, fA: -10, fR: .8, fh: 'open', cape: -28, tail: 60, face: 'headHurt' }],
    [9, { px: -138, body: -96, headAng: -16 }],
    [28, { ...GHANTA_REST, fh: 'fist' }],
  ] },
  launch: { len: 30, loop: true, keys: [
    [0, { px: -20, py: -420, body: -118, nx: 20, ny: -96, headAng: -52, nA: -40, nR: .85, nH: 20, nh: 'open', fA: 20, fR: .9, bp: 0, bA: 40, rl: 170, lx: 150, ly: -210, la: -50, rx: 240, ry: -330, ra: -60, cape: -46, tail: 40, face: 'headHurt' }],
    [15, { body: -124, nA: -20, fA: 40, lx: 190, ly: -240, rx: 210, ry: -300, bA: 70, headAng: -44 }],
  ] },
  down: { len: 66, lift: true, keys: [
    [0, { px: -60, py: -150, body: -172, nx: -80, ny: 24, headAng: -52, nA: 176, nR: .9, nh: 'open', fA: 30, fR: .8, bp: 0, bA: 20, rl: 150, lx: 240, ly: -60, la: -80, rx: 270, ry: -110, ra: -70, cape: -30, tail: 20, sy: .86, face: 'headHurt' }],
    [6, { sy: 1 }], [22, { py: -146, body: -170, headAng: -46 }],
    [40, { px: -110, py: -230, body: -96, nx: 110, ny: 0, headAng: 20, nA: 80, nR: .8, nh: 'fist', fA: 90, fR: .7, bA: 70, lx: -210, ly: -32, la: 0, rx: 110, ry: -32, ra: 0, cape: 20, tail: 110, face: 'headGrit' }],
    [66, { ...GHANTA_REST }],
  ], fx: [[0, 'dust', 1.6]] },
};
