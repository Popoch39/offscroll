'use strict';
// Zibel's motion, as data only. Paint units, degrees (0 forward, 90 down, 180 back, 270 up), ticks at 60 per second.
//   h*: hip position; a1 a2 a3: waist, chest and neck directions; hd: head tilt; n* / f*: near and far arm
//   (A angle, R reach, H hand tilt, B elbow side); l* / r*: near and far foot (x y a, b = knee side);
//   tA..tD: tail directions from root to tip, tk: how hard the tail is driven (0 loose, 1 whip), tl / tw: tail length and width;
//   rot: whole body about the hip; sx sy yaw: squash and turn; mx my: root motion. face, nh, fh: head and hand drawings.

const ZIBEL_BASE = {
  hx: -20, hy: -286, a1: -84, a2: -60, a3: -84, st: 1, hd: 4, nA: 62, nR: .62, nH: -46, nB: 1, fA: 8, fR: .6, fH: -34, fB: 1, lx: -112, ly: -26, la: 0, lb: -1, rx: 92, ry: -26, ra: 0, rb: -1,
  tA: 152, tB: 198, tC: 290, tD: 240, tk: .3, tl: 1, tw: 1, tf: 0, rot: 0, sx: 1, sy: 1, yaw: 1, vis: 1, mx: 0, my: 0, face: 'head', nh: 'claw', fh: 'claw',
};

const ZIBEL_CLIPS = {
  idle: { len: 96, loop: true, keys: [
    [0, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, nH: -46, fA: 6, fR: .58, tA: 150, tB: 200, tC: 296, tD: 236, face: 'head' }],
    [34, { tA: 158, tB: 190, tC: 276, tD: 282 }],
    [48, { hx: -12, hy: -270, a1: -80, a2: -56, a3: -88, hd: 8, nA: 68, nR: .66, nH: -38, fA: 14, fR: .63 }],
    [62, { face: 'headBlink' }], [67, { face: 'head' }],
    [70, { tA: 148, tB: 206, tC: 304, tD: 218 }],
  ] },

  run: { len: 18, loop: true, echo: { shift: 9, map: { lx: 'rx', ly: 'ry', la: 'ra' } }, keys: [
    [0, { hx: -10, hy: -222, a1: -40, a2: -20, a3: -36, hd: 3, nA: 166, nR: .9, nH: 6, fA: 188, fR: .84, fH: 6, lx: 176, ly: -32, la: -16, tA: 204, tB: 158, tC: 206, tD: 168, tk: .35, face: 'headFocus' }],
    [3, { lx: 30, ly: -26, la: 0 }],
    [4.5, { hy: -246, a1: -44, a2: -24, hd: 0, nA: 172, fA: 180 }],
    [6.5, { lx: -160, ly: -46, la: 34 }],
    [9, { hy: -222, a1: -40, a2: -20, hd: 3, nA: 176, fA: 176, lx: -236, ly: -146, la: 78, tA: 162, tB: 204, tC: 158, tD: 200 }],
    [12, { lx: -90, ly: -186, la: 58 }],
    [13.5, { hy: -246, a1: -44, a2: -24, hd: 0, nA: 170, fA: 184 }],
    [15.5, { lx: 120, ly: -128, la: 4 }],
  ] },

  skid: { len: 26, keys: [
    [0, { hx: -20, hy: -226, a1: -70, a2: -50, a3: -60, lx: 60, ly: -26, rx: 160, ry: -26, ra: 0, mx: 0, yaw: 1, face: 'headFocus' }],
    [18, { mx: 290 }, 'out'],
    [5, { hx: -92, hy: -196, a1: -124, a2: -106, a3: -74, hd: 10, nA: 20, nR: .9, nH: -10, fA: -36, fR: .95, lx: 40, ly: -26, la: -4, rx: 190, ry: -30, ra: -20, tA: 186, tB: 238, tC: 316, tD: 368, tk: .5, sy: .95 }, 'out'],
    [16, { hx: -84, hy: -206, a1: -118, a2: -100, tA: 180, tB: 222, tC: 296, tD: 330 }],
    [22, { yaw: 1 }],
    [26, { hx: -30, hy: -250, a1: -96, a2: -74, a3: -80, hd: 4, sy: 1, lx: -60, rx: 120, ra: 0, ry: -26, yaw: .12, mx: 300 }, 'in2'],
  ], fx: [[1, 'dust', 1], [6, 'dust', 1.3], [12, 'dust', .8]] },

  jump: { len: 76, keys: [
    [0, { my: 0, sy: 1, sx: 1 }],
    [3, { hx: -20, hy: -176, a1: -64, a2: -28, a3: -58, hd: 12, nA: 150, nR: .8, fA: 160, fR: .7, sy: .9, sx: 1.06, my: 0, tA: 166, tB: 190, tC: 246, tD: 216, tk: .6, face: 'headFocus' }, 'out'],
    [6, { hx: 0, hy: -350, a1: -88, a2: -80, a3: -84, hd: -14, nA: -70, nR: .95, nH: 0, fA: -96, fR: .95, lx: -60, ly: -30, la: 74, rx: -20, ry: 10, ra: 84, sy: 1.14, sx: .93, tA: 120, tB: 92, tC: 68, tD: 104 }, 'out'],
    [14, { hy: -330, a1: -84, a2: -58, a3: -70, hd: 0, nA: -20, nR: .8, fA: -50, lx: -80, ly: -130, la: 60, rx: 60, ry: -170, ra: 20, sy: 1, sx: 1, tA: 142, tB: 114, tC: 90, tD: 124, tk: .2 }],
    [21, { my: -560, hy: -300, a1: -70, a2: -30, a3: -40, nA: 60, nR: .6, fA: 40, lx: -20, ly: -170, rx: 40, ry: -190, tA: 156, tB: 190, tC: 236, tD: 200, rot: 0 }, 'out2'],
    [23, { my: -548, hy: -250, a1: -66, a2: -14, a3: -20, hd: 22, lx: -30, ly: -120, la: 40, rx: 40, ry: -150, ra: 30, sy: .9, sx: 1.05, rot: 0, tk: .7 }, 'out'],
    [27, { sy: 1.08, sx: .96 }, 'out'],
    [36, { rot: 330, hy: -300, a1: -62, a2: 6, a3: 10, nA: 100, nR: .5, fA: 90, fR: .5, lx: 20, ly: -190, la: 30, rx: 60, ry: -210, ra: 20, tA: 190, tB: 240, tC: 296, tD: 330, sy: 1, sx: 1, face: 'headFocus' }, 'out2'],
    [42, { my: -1060, rot: 360, a1: -84, a2: -62, a3: -80, hd: 2, nA: -34, nR: .95, nH: -20, fA: -60, fR: .95, lx: -70, ly: -120, la: 50, rx: 60, ry: -140, ra: 20, tA: 178, tB: 222, tC: 276, tD: 250, tk: .2, face: 'headWide' }, 'out2'],
    [54, { hy: -310, nA: -66, fA: -92, nR: 1, fR: 1, lx: -50, ly: -60, la: 34, rx: 50, ry: -40, ra: 20, hd: 12, tA: 210, tB: 268, tC: 304, tD: 254, face: 'headFocus' }],
    [62, { my: 0, hy: -290, lx: -96, ly: -26, la: 0, rx: 92, ry: -26, ra: 0, sy: 1.06, sx: .97 }, 'in2'],
    [65, { hx: -26, hy: -160, a1: -66, a2: -30, a3: -70, hd: 16, nA: 96, nR: .9, fA: 60, fR: .9, sy: .9, sx: 1.08, tA: 200, tB: 256, tC: 310, tD: 270, tk: .3 }, 'out'],
    [76, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, fA: 6, fR: .58, sy: 1, sx: 1, rot: 360, tA: 150, tB: 200, tC: 296, tD: 236, face: 'head' }],
  ], fx: [[3, 'dust', 1], [23, 'puddle', 1], [62, 'dust', 1.3]] },

  // three hits: far claw, near claw, tail
  jab: { len: 60, active: [[4, 5], [14, 15], [28, 30]], keys: [
    [0, {}],
    [2, { hx: -34, fA: 150, fR: .46, a1: -92, a2: -74, nA: 80, nR: .5 }, 'out'],
    [4, { hx: 26, hy: -262, a1: -66, a2: -36, a3: -62, hd: 0, fA: -6, fR: 1.22, fH: 4, fh: 'fist', rx: 150, face: 'headFierce', tA: 178, tB: 196, tC: 206, tD: 210, tk: .5 }, 'out'],
    [8, { hx: 28, fR: 1.08 }],
    [11, { hx: 10, nA: 196, nR: .56, a2: -50, fA: 40, fR: .7, fh: 'claw' }, 'io'],
    [14, { hx: 74, hy: -250, a1: -56, a2: -26, a3: -52, nA: -4, nR: 1.26, nH: 10, fA: 140, fR: .6, lx: -60, rx: 190 }, 'out'],
    [18, { hx: 74, nR: 1.12, face: 'headFocus' }],
    [23, { hx: 40, hy: -214, a1: -104, a2: -88, a3: -70, hd: 8, nA: 120, nR: .7, fA: 110, fR: .6, tA: 176, tB: 206, tC: 250, tD: 280, tk: .9 }, 'io'],
    [28, { hx: 90, hy: -262, a1: -44, a2: -4, a3: -30, hd: -6, nA: 170, nR: .9, fA: 190, fR: .9, tA: 318, tB: 346, tC: 366, tD: 380, tk: 1, tf: 1, tl: 1.08, tw: 1.1, face: 'headFierce' }, 'in2'],
    [34, { hx: 96, hy: -240, a2: 4, tA: 324, tB: 356, tC: 382, tD: 396, tl: 1 }, 'out'],
    [40, { tf: 1, tA: 316, tB: 340, tC: 372, tD: 390, face: 'headFocus' }],
    [54, { tf: 0, tA: 190, tB: 232, tC: 284, tD: 300, tk: .55, hx: 0 }],
    [60, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, nH: -46, fA: 6, fR: .58, fH: -34, lx: -112, rx: 92, tA: 150, tB: 200, tC: 296, tD: 236, tw: 1, face: 'head' }],
  ], trail: [{ pt: 'far', t: [2.5, 5.5], w: 18, ink: 1, rate: 5 }, { pt: 'near', t: [12, 15.5], w: 22, ink: 1, rate: 5 }, { pt: 'tail', t: [24.5, 31], w: 62 }] },

  // forward smash: a somersault that writes a full circle and lands the brush in front
  fsmash: { len: 62, lift: true, active: [[17, 19]], charge: [7, 12], keys: [
    [0, {}],
    [7, { hx: -76, hy: -196, a1: -116, a2: -98, a3: -76, hd: 10, nA: 128, nR: .8, fA: 40, fR: .7, lx: -120, rx: 60, tA: 186, tB: 224, tC: 282, tD: 326, tk: .8, face: 'headFocus', sy: .97 }, 'out'],
    [12, { hx: -84, hy: -186, a1: -120, a2: -102, tA: 184, tB: 218, tC: 274, tD: 318, rot: 0, my: 0 }],
    [14, { hx: -10, hy: -330, a1: -80, a2: -70, a3: -80, rot: 60, sy: 1.08, nA: -70, nR: 1, fA: -84, fR: 1, lx: -60, ly: -80, la: 50, rx: 40, ry: -110, ra: 30, tA: 170, tB: 176, tC: 186, tD: 190, tk: 1, tf: 1, face: 'headFierce' }, 'in2'],
    [17, { hx: 90, hy: -440, a1: -92, a2: -86, a3: -88, rot: 205, nA: -86, fA: -96, lx: -30, ly: -170, rx: 60, ry: -190, tA: 164, tB: 170, tC: 174, tD: 172, tl: 1.12, tw: 1.2 }, 'lin'],
    [21, { hx: 120, hy: -330, rot: 330, tA: 46, tB: 44, tC: 46, tD: 40, tl: 1.04 }, 'lin'],
    [24, { hx: 100, hy: -188, rot: 360, a1: -62, a2: -22, a3: -56, hd: 6, nA: 60, nR: 1.02, fA: 24, fR: .96, lx: -30, ly: -26, la: 0, rx: 220, ry: -26, ra: 0, tA: -24, tB: 4, tC: 22, tD: 2, tl: 1, tw: 1.05, sy: .92 }, 'out'],
    [36, { hx: 98, hy: -196, a2: -26, tA: -28, tB: 2, tC: 26, tD: -8, sy: 1, tk: .7, face: 'headFocus', tf: 1 }],
    [48, { hx: 40, hy: -250, tA: -96, tB: -84, tC: -60, tD: -40, tf: 0 }],
    [62, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, nH: -46, fA: 6, fR: .58, lx: -112, rx: 92, tA: -210, tB: -160, tC: -64, tD: -124, tk: .4, tw: 1, face: 'head' }],
  ], trail: [{ pt: 'tail', t: [11.5, 23], w: 86 }], fx: [[7, 'charge', 1], [12.5, 'dust', 1], [24, 'dust', 1.2]] },

  // up smash: backflip, the tail cuts a crescent overhead
  usmash: { len: 54, active: [[11, 15]], charge: [5, 8], keys: [
    [0, {}],
    [6, { hx: -20, hy: -166, a1: -58, a2: -20, a3: -50, hd: 14, nA: 140, nR: .8, fA: 120, fR: .7, tA: 26, tB: 4, tC: -8, tD: -26, tk: .8, tf: 1, tl: .9, sy: .94, face: 'headFocus' }, 'out'],
    [8, { hy: -160, my: 0, rot: 0 }],
    [10, { hy: -330, a1: -96, a2: -104, a3: -110, hd: -20, rot: -46, my: -60, sy: 1.1, nA: -100, nR: 1, fA: -120, fR: 1, lx: -30, ly: -60, la: 50, rx: 60, ry: -90, ra: 30, tA: 44, tB: 34, tC: 28, tD: 20, tk: 1, tf: 1, face: 'headFierce' }, 'in2'],
    [15, { my: -250, rot: -232, a1: -100, a2: -112, a3: -118, sy: 1, lx: 30, ly: -150, rx: 90, ry: -180, tA: 122, tB: 112, tC: 104, tD: 100, tl: 1.12, tw: 1.15 }, 'lin'],
    [21, { my: -190, rot: -345, a1: -84, a2: -64, a3: -80, lx: -60, ly: -90, la: 30, rx: 70, ry: -80, ra: 20, nA: -10, fA: -40, tA: 164, tB: 150, tC: 140, tD: 130, tl: 1, tf: 0 }, 'out2'],
    [27, { my: 0, rot: -360, lx: -112, ly: -26, la: 0, rx: 92, ry: -26, ra: 0, hy: -270 }, 'in2'],
    [30, { hy: -176, a1: -68, a2: -34, a3: -74, hd: 12, nA: 90, nR: .9, fA: 50, fR: .9, sy: .9, sx: 1.06, tA: 176, tB: 206, tC: 250, tD: 210, tk: .4, face: 'headFocus' }, 'out'],
    [54, { rot: -360, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, fA: 6, fR: .58, sy: 1, sx: 1, tA: 150, tB: 200, tC: 296, tD: 236, tw: 1, face: 'head' }],
  ], trail: [{ pt: 'tail', t: [8.5, 19], w: 78 }], fx: [[9, 'dust', 1], [27, 'dust', 1]] },

  // down air: the tail coils like a spring, then stamps a full stop. Spike.
  dair: { len: 50, air: true, active: [[14, 16]], keys: [
    [0, { my: 0, hy: -300, lx: -60, ly: -110, la: 40, rx: 50, ry: -130, ra: 30, nA: -30, nR: .9, fA: -60, fR: .9, tA: 160, tB: 196, tC: 254, tD: 220, face: 'headFocus' }],
    [9, { my: -70, hy: -330, a1: -62, a2: -20, a3: -4, hd: 48, nA: -70, nR: .8, nH: -30, fA: -100, fR: .8, lx: -50, ly: -230, la: 50, rx: 70, ry: -250, ra: 30, tA: 30, tB: 186, tC: 10, tD: 150, tk: .8, tl: .72, tw: 1.15, sy: .94 }, 'out'],
    [12, { my: -76, tA: 24, tB: 196, tC: 0, tD: 160, tl: .66 }],
    [14, { my: 40, hy: -330, a1: -78, a2: -52, a3: -30, hd: 56, nA: -118, nR: 1.05, fA: -50, fR: 1.05, lx: -90, ly: -190, la: 70, rx: 110, ry: -220, ra: 10, tA: 88, tB: 90, tC: 90, tD: 90, tk: 1, tl: 1.34, tw: 1.2, tf: 1, sy: 1.1, face: 'headFierce' }, 'in2'],
    [20, { my: 64, tl: 1.16, sy: 1 }, 'out'],
    [30, { my: 40, a1: -84, a2: -64, a3: -70, hd: 16, nA: -20, fA: -50, tA: 122, tB: 100, tC: 130, tD: 176, tk: .3, tl: 1, tw: 1, tf: 0, face: 'headFocus' }],
    [50, { my: 330, lx: -80, ly: -40, la: 20, rx: 80, ry: -40, ra: 10, tA: 206, tB: 258, tC: 294, tD: 250 }, 'in2'],
  ], trail: [{ pt: 'tail', t: [12.5, 16.5], w: 74 }] },

  // side special: she becomes the line. The stroke only cuts when the brush leaves the paper.
  slip: { len: 84, active: [[40, 41]], keys: [
    [0, { mx: 0 }],
    [8, { hx: -80, hy: -164, a1: -46, a2: -10, a3: -34, hd: 6, nA: 120, nR: .74, nH: -20, fA: 60, fR: .8, lx: -210, ly: -26, rx: 130, ry: -26, tA: 178, tB: 184, tC: 186, tD: 182, tk: .8, sy: .97, face: 'headFocus' }, 'out'],
    [14, { hx: -100, hy: -154, a1: -42, a2: -4, tA: 176, tB: 180, tC: 184, tD: 180, vis: 1, mx: 0 }],
    [15.5, { hx: 40, a1: -14, a2: 4, a3: -6, st: 1.35, sy: .78, sx: 1.25, vis: 0, tl: 1.2 }, 'in'],
    [20, { mx: 1560, vis: 0 }, 'out'],
    [21, { vis: 1, st: 1, hx: -60, hy: -168, a1: -116, a2: -94, a3: -66, hd: 14, nA: 24, nR: .95, nH: 0, fA: 160, fR: .8, lx: -150, rx: 190, tA: 198, tB: 172, tC: 158, tD: 190, sy: .94, sx: 1.05, tl: 1, tk: .7 }, 'out'],
    [27, { mx: 1640, hx: -50, sy: 1, sx: 1, face: 'headBlink' }, 'out'],
    [38, { mx: 1646, hx: -46, hy: -176, tA: 180, tB: 190, tC: 226, tD: 254 }],
    [40, { tA: 160, tB: 146, tC: 140, tD: 150, tk: 1, hy: -170, a2: -84, face: 'headBlink' }, 'out'],
    [58, { hy: -190, tA: 172, tB: 150, tC: 170, tD: 206, tk: .4, face: 'headBlink' }],
    [66, { face: 'head' }],
    [84, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, nH: -46, fA: 6, fR: .58, lx: -112, rx: 92, tA: 150, tB: 200, tC: 296, tD: 236, face: 'head' }],
  ], fx: [[14.6, 'slip', 1], [21, 'dust', 1.4], [40, 'cut', 1]] },

  // up special: three turns up the page
  flourish: { len: 78, active: [[8, 28]], keys: [
    [0, { my: 0, rot: 0 }],
    [6, { hy: -160, a1: -56, a2: -16, a3: -46, hd: 16, nA: 150, nR: .8, fA: 130, fR: .7, tA: 160, tB: 130, tC: 100, tD: 80, tk: .8, sy: .9, sx: 1.05, my: 0, rot: 0, face: 'headFocus' }, 'out'],
    [9, { hy: -330, a1: -88, a2: -76, a3: -84, hd: -16, nA: -84, nR: 1.05, fA: -98, fR: 1.05, lx: -30, ly: -40, la: 80, rx: 10, ry: -20, ra: 84, sy: 1.12, sx: .94, rot: 40, tA: 110, tB: 100, tC: 92, tD: 86, tk: 1, tf: 1, face: 'headFierce' }, 'in2'],
    [32, { my: -1240, rot: 1080, sy: 1, sx: 1, tl: .82, tA: 150, tB: 132, tC: 116, tD: 100, lx: -30, ly: -120, rx: 40, ry: -140, tw: .9 }, 'out2'],
    [40, { my: -1270, rot: 1080, a1: -84, a2: -70, a3: -84, hd: -4, nA: -24, nR: 1, nH: -10, fA: -150, fR: 1, lx: -90, ly: -110, la: 60, rx: 50, ry: -170, ra: 20, tA: 160, tB: 208, tC: 276, tD: 244, tl: 1, tk: .3, tf: 0, tw: 1, face: 'head' }, 'out'],
    [62, { my: 0, nA: -66, fA: -92, lx: -96, ly: -26, la: 0, rx: 92, ry: -26, ra: 0, tA: 216, tB: 270, tC: 304, tD: 256, face: 'headFocus' }, 'in2'],
    [65, { hx: -26, hy: -160, a1: -66, a2: -30, a3: -70, hd: 16, nA: 96, nR: .9, fA: 60, fR: .9, sy: .9, sx: 1.08 }, 'out'],
    [78, { hx: -20, hy: -288, rot: 1080, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, fA: 6, fR: .58, sy: 1, sx: 1, tA: 150, tB: 200, tC: 296, tD: 236, face: 'head' }],
  ], trail: [{ pt: 'tail', t: [8, 33], w: 54 }], fx: [[8, 'dust', 1.4], [62, 'dust', 1.3]] },

  flinch: { len: 26, keys: [
    [0, { hx: -50, hy: -270, a1: -110, a2: -128, a3: -120, hd: -30, nA: 30, nR: .9, fA: -20, fR: .9, tA: 140, tB: 100, tC: 70, tD: 50, tk: .6, face: 'headHurt' }],
    [10, { hx: -70, hy: -250, a1: -112, a2: -120, a3: -100, hd: -14, nA: 50, fA: 10 }],
    [26, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, fA: 6, fR: .58, tA: 150, tB: 200, tC: 296, tD: 236, face: 'head' }],
  ] },
  launch: { len: 26, loop: true, keys: [
    [0, { hx: 0, hy: -300, a1: -104, a2: -138, a3: -160, hd: -58, nA: -20, nR: .95, nH: 20, fA: 24, fR: .9, lx: 120, ly: -210, la: -30, rx: 180, ry: -270, ra: -40, tA: 84, tB: 40, tC: -14, tD: 34, tk: .1, face: 'headHurt' }],
    [13, { a1: -112, a2: -148, nA: 6, fA: 50, lx: 160, ly: -180, rx: 140, ry: -300 }],
  ] },
  // face down, then a kip-up
  down: { len: 60, lift: true, keys: [
    [0, { hx: -40, hy: -70, a1: -176, a2: -184, a3: -190, hd: -168, nA: 200, nR: .9, nH: 0, fA: 170, fR: .9, lx: 170, ly: -40, la: -70, rx: 210, ry: -50, ra: -76, tA: 24, tB: 4, tC: -6, tD: -44, tk: .2, sy: .86, face: 'headHurt' }],
    [5, { hy: -58, sy: 1 }], [20, { hy: -56, nR: .7, lx: 170, ly: -40, rx: 210 }],
    [30, { hy: -120, a1: -160, a2: -176, a3: -190, nA: 230, lx: -40, ly: -330, la: -150, rx: 20, ry: -350, ra: -140, face: 'headFocus', my: 0, rot: 0 }, 'io'],
    [40, { my: -120, hy: -260, a1: -130, a2: -110, a3: -90, hd: -20, nA: 150, fA: 130, lx: 80, ly: -60, la: 10, rx: 160, ry: -90, ra: -10 }, 'out2'],
    [47, { my: 0, hy: -180, a1: -70, a2: -36, a3: -70, hd: 12, lx: -90, ly: -26, la: 0, rx: 110, ry: -26, ra: 0, nA: 90, fA: 50, tA: 164, tB: 188, tC: 230, tD: 250 }, 'in2'],
    [60, { hx: -20, hy: -288, a1: -85, a2: -61, a3: -84, hd: 3, nA: 60, nR: .6, nH: -46, fA: 6, fR: .58, lx: -112, rx: 92, tA: 150, tB: 200, tC: 296, tD: 236, face: 'head' }],
  ], fx: [[0, 'dust', 1.2], [47, 'dust', 1]] },
};
