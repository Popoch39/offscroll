'use strict';
// Vellum's motion, as data only. Paint units, degrees (0 forward, 90 down, 180 back, 270 up), ticks at 60 per second.
//   h*: hip; a1 a2 a3: waist, chest and neck directions; hd: head tilt; n* / f*: near and far arm (A angle, R reach, H hand tilt),
//   or a fixed hold (G weight, x y place); l* / r*: near and far foot; tA..tC: tail from root to tip, tk: how hard it is driven;
//   tail: 0 once it has been cast off; blank: drawn as an empty skin; dis: how far the paper has crumbled.

// He is painted at one size and brought up to the others here. Every clip is written before scaling.
const VELLUM_SIZE = 1.15;

const V_REST = { hx: -30, hy: -212, a1: -78, a2: -52, a3: -44, st: 1, hd: 8, nA: 58, nR: .62, nH: -40, fA: 22, fR: .62, fH: -30, lx: -128, ly: -24, la: 0, rx: 88, ry: -24, ra: 0, tA: 196, tB: 236, tC: 282, tk: .3, tl: 1, tw: 1, tf: 0, rot: 0, sx: 1, sy: 1, yaw: 1, nG: 0, fG: 0, face: 'head', nh: 'rest', fh: 'rest' };
const V_AIR = { hy: -240, a1: -72, a2: -48, a3: -44, hd: 6, nA: 20, nR: .85, nH: -10, fA: -30, fR: .85, lx: -110, ly: -70, la: 40, rx: 70, ry: -90, ra: 10, tA: 190, tB: 220, tC: 250, tk: .2, nh: 'open', fh: 'open' };

// All fours, diagonal pairs. In the stance each hand and foot goes back at exactly his speed, so nothing slides.
function vellumScuttle({ len: n, v: v0, duty, lift, foot, hand }) {
  const v = v0 / VELLUM_SIZE, keys = [], A = v * n * duty / 2, st = n * duty, sw = n - st, at = (t, c, h, up) => { t = ((t % n) + n) % n; if (t < st) return [c + A - v * t, h, 0]; const u = (t - st) / sw; return [c - A + 2 * A * (u * u * (3 - 2 * u)), h - Math.sin(Math.PI * u) * up, Math.sin(Math.PI * u)]; };
  for (let t = 0; t < n; t++) { const L = at(t, foot, -24, lift), R = at(t + n / 2, foot, -24, lift), N = at(t + n / 2 + 1, hand, -16, lift * .8), F = at(t + 1, hand, -16, lift * .8), w = t / n * TAU; keys.push([t, { lx: L[0], ly: L[1], la: L[2] * 50, rx: R[0], ry: R[1], ra: R[2] * 50, nx: N[0], ny: N[1], fx: F[0], fy: F[1], hy: -148 - 9 * Math.cos(w * 2), a1: -14 + 5 * Math.sin(w), a2: -4 - 5 * Math.sin(w), a3: -26, hd: 6 + 3 * Math.cos(w * 2), tA: 206 + 9 * Math.sin(w), tB: 222 - 14 * Math.sin(w), tC: 236 + 20 * Math.sin(w) }, 'lin']); }
  return keys;
}

const VELLUM_CLIPS = {
  // Weight from one foot to the other, fingers testing the air. Geckos have no eyelids: he licks his eye clean.
  idle: { len: 236, loop: true, keys: [
    [0, { ...V_REST }],
    [30, { hx: -20, hy: -200, a1: -74, a2: -48, hd: 11, nA: 66, nR: .66, fA: 30, fR: .66, tA: 192, tB: 228, tC: 268 }],
    [44, { nH: -18 }], [52, { nH: -56 }], [60, { nH: -30 }],
    [64, { hx: -36, hy: -214, a1: -80, a2: -54, hd: 5, nA: 54, nR: .6, fA: 16, fR: .6, tA: 200, tB: 246, tC: 300 }],
    [96, { hx: -20, hy: -202, a1: -74, a2: -50, hd: 9, nA: 62, nR: .66, fA: 26, fR: .64, fH: -50, tA: 194, tB: 230, tC: 270 }],
    [122, { hd: -4, a3: -52, tA: 200, tB: 240, tC: 292 }], [126, { face: 'headLick', hd: -10 }], [146, { face: 'head', hd: 10 }],
    [160, { hx: -32, hy: -213, a1: -79, a2: -53, a3: -44, nA: 56, nR: .6, fH: -30 }], [198, { hx: -22, hy: -201, a1: -74, a2: -49, hd: 10, nA: 66, nR: .66, fA: 28, fR: .65, tA: 192, tB: 230, tC: 266 }],
  ] },

  run: { len: 14, loop: true, keys: [[0, { hx: -70, nG: 1, fG: 1, tk: .35, tw: .8, face: 'headFocus', nh: 'open', fh: 'open', nH: -20, fH: -20 }], ...vellumScuttle({ len: 14, v: 38, duty: .44, lift: 70, foot: -96, hand: 150 })] },

  jump: { len: 72, keys: [
    [0, { my: 0 }],
    [3, { hx: -36, hy: -118, a1: -50, a2: -26, a3: -40, hd: 14, nA: 130, nR: .8, fA: 120, fR: .7, sy: .92, sx: 1.05, tA: 186, tB: 206, tC: 226, tk: .6, face: 'headFocus' }, 'out'],
    [6, { hx: -10, hy: -270, a1: -84, a2: -78, a3: -70, hd: -14, nA: -74, nR: 1, nH: 0, fA: -58, fR: 1, lx: -60, ly: -10, la: 66, rx: -10, ry: 4, ra: 70, sy: 1.12, sx: .94, tA: 128, tB: 104, tC: 92, nh: 'open', fh: 'open' }, 'out'],
    [20, { hy: -240, a1: -70, a2: -50, a3: -44, hd: 2, nA: -34, nR: .95, fA: -64, fR: .95, lx: -120, ly: -120, la: 60, rx: 60, ry: -130, ra: 20, sy: 1, sx: 1, tA: 160, tB: 146, tC: 150, tk: .2 }],
    [30, { my: -640, nA: 10, fA: -20, lx: -110, ly: -90, rx: 90, ry: -110, tA: 190, tB: 220, tC: 244, face: 'headWide' }, 'out2'],
    [44, { nA: -40, fA: -70, nR: 1, fR: 1, lx: -100, ly: -40, la: 20, rx: 70, ry: -40, ra: 0, tA: 220, tB: 264, tC: 290, face: 'headFocus' }],
    [52, { my: 0, hy: -230, lx: -128, ly: -24, la: 0, rx: 88, ry: -24, ra: 0, sy: 1.05, sx: .97 }, 'in2'],
    [55, { hx: -36, hy: -112, a1: -52, a2: -24, a3: -36, hd: 16, nA: 78, nR: .8, nH: 0, fA: 50, fR: .9, sy: .91, sx: 1.07, tA: 214, tB: 258, tC: 300, tk: .3 }, 'out'],
    [72, { ...V_REST }],
  ], fx: [[3, 'dust', .8], [52, 'dust', 1.1]] },
  land: { len: 20, keys: [
    [0, { hx: -36, hy: -150, a1: -56, a2: -30, a3: -40, hd: 12, nA: 80, nR: .85, fA: 50, fR: .9, sy: .95 }], [4, { hy: -112, sy: .91, sx: 1.06, tA: 214, tB: 252, tC: 296 }, 'out'], [20, { ...V_REST }],
  ], fx: [[0, 'dust', 1]] },

  // An open hand the length of his whole body. The pad stays glued a moment, and peels off last.
  ftilt: { len: 34, active: [[6, 8]], keys: [
    [0, {}],
    [4, { hx: -64, hy: -196, a1: -102, a2: -92, a3: -62, hd: 4, nA: 196, nR: .95, nH: 40, fA: 24, fR: .8, rx: 70, tA: 176, tB: 170, tC: 160, tk: .8, nh: 'open', face: 'headFocus' }, 'out'],
    [5, { nA: 262, nR: .62 }, 'in2'],
    [6, { hx: 40, hy: -186, a1: -58, a2: -24, a3: -36, hd: 2, nA: 334, nR: 1, nH: -20, fA: 150, fR: .8, rx: 190, tA: 188, tB: 180, tC: 172, nh: 'press', face: 'headGrin' }, 'in2'],
    [8, { hx: 66, a1: -50, a2: -14, a3: -32, nA: 354, nR: 1.24, nH: 6, tA: 186, tB: 196, tC: 214 }, 'out'],
    [14, { hx: 56, nA: 352, nR: 1.2, a2: -20 }],
    [19, { hx: 20, hy: -204, nA: 356, nR: 1.16, a1: -70, a2: -44, fA: 60, rx: 150, face: 'headFocus' }],
    [23, { nA: 400, nR: .7, nH: -60, nh: 'rest' }, 'out'],
    [34, { ...V_REST, nA: 418 }],
  ], trail: [{ pt: 'near', t: [4, 9], w: 44 }], boxes: [['near', 62]] },

  // The leaf is pulled over his head like a page marker.
  utilt: { len: 34, active: [[5, 9]], keys: [
    [0, {}],
    [4, { hx: -20, hy: -150, a1: -56, a2: -28, a3: -36, hd: 12, nA: 90, nR: .8, fA: 60, fR: .8, tA: 172, tB: 158, tC: 150, tk: .9, face: 'headFocus' }, 'out'],
    [6, { hx: -10, hy: -230, a1: -74, a2: -60, tA: 236, tB: 214, tC: 196, tf: 1, tk: 1, tl: 1.1 }, 'in2'],
    [9, { hx: 0, hy: -236, a1: -92, a2: -88, a3: -70, hd: -14, nA: 110, nR: .9, fA: 90, fR: .9, tA: 306, tB: 300, tC: 294, tl: 1.12, face: 'headGrin' }, 'lin'],
    [13, { tA: 330, tB: 344, tC: 368, tl: 1 }, 'out'], [18, { tA: 322, tB: 336, tC: 352, tk: .7 }],
    [26, { tA: 250, tB: 270, tC: 300, tf: 0, tk: .5, hy: -208 }], [34, { ...V_REST }],
  ], trail: [{ pt: 'tail', t: [4.5, 13], w: 70 }], boxes: [['tail', 76], ['tailMid', 60]] },

  // A printing press: he arches back with both plates raised, then his whole weight goes through his palms.
  fsmash: { len: 52, active: [[15, 17]], charge: [7, 11], keys: [
    [0, {}],
    [7, { hx: -84, hy: -178, a1: -116, a2: -124, a3: -84, hd: 2, nA: 212, nR: .84, nH: 60, fA: 226, fR: .84, fH: 60, lx: -150, rx: 40, tA: 172, tB: 160, tC: 150, tk: .8, nh: 'press', fh: 'press', sy: .96, face: 'headFocus' }, 'out'],
    [11, { hx: -94, hy: -170, a1: -120, a2: -130, nA: 208, fA: 222, tA: 170, tB: 156, tC: 142 }],
    [13, { hx: -10, hy: -216, a1: -84, a2: -70, a3: -50, nA: 250, nR: .9, fA: 262, fR: .9, rx: 160, ry: -80, ra: -16, tA: 176, tB: 168, tC: 150, tk: 1, sy: 1.05, face: 'headGrin' }, 'in2'],
    [15, { hx: 96, hy: -172, a1: -38, a2: -4, a3: -20, hd: -2, nA: 356, nR: 1.1, nH: 6, fA: 346, fR: 1.16, fH: 6, rx: 262, ry: -24, ra: 0, la: 34, ly: -40, sy: .96, sx: 1.05 }, 'in2'],
    [18, { hx: 122, a1: -32, a2: 2, nR: 1.24, fR: 1.24, tA: 184, tB: 186, tC: 190 }, 'out'],
    [28, { hx: 112, hy: -168, a1: -36, a2: -2, nR: 1.18, fR: 1.18, tA: 190, tB: 206, tC: 224, sy: 1, sx: 1, tk: .6, face: 'headFocus' }],
    [38, { hx: 40, hy: -196, a1: -66, a2: -36, nA: 400, nR: .8, fA: 380, fR: .8, rx: 200, la: 0, ly: -24, nH: -30, fH: -30, nh: 'rest', fh: 'rest', tk: .4 }],
    [44, { rx: 120, ry: -60 }], [52, { ...V_REST, nA: 418, fA: 382 }],
  ], trail: [{ pt: 'near', t: [12.4, 18], w: 58 }, { pt: 'far', t: [12.8, 18], w: 40 }], fx: [[7, 'charge', 1, 'near'], [15, 'dust', 1.3], [15, 'plate', 1]], boxes: [['near', 78], ['far', 66]] },

  // Handstand. The hips go over the hands and the leaf goes over everything.
  usmash: { len: 50, active: [[9, 13]], charge: [4, 7], keys: [
    [0, {}],
    [5, { hx: -40, hy: -136, a1: -40, a2: -6, a3: -10, hd: 16, nG: 1, nx: 118, ny: -16, fG: 1, fx: 170, fy: -16, nh: 'open', fh: 'open', nH: -20, fH: -20, tA: 168, tB: 150, tC: 130, tk: .8, sy: .95, face: 'headFocus' }, 'out'],
    [7, { hx: -40, hy: -130, a1: -36, tA: 164, tB: 144, tC: 122 }],
    [10, { hx: 60, hy: -330, a1: 62, a2: 84, a3: 60, hd: 20, lx: -120, ly: -400, la: 130, rx: -40, ry: -330, ra: 110, tA: 226, tB: 214, tC: 204, tk: 1, tf: 1, tl: 1.12, sy: 1.05, face: 'headGrin' }, 'in2'],
    [13, { hx: 118, hy: -344, a1: 84, a2: 92, a3: 50, lx: 20, ly: -560, la: 200, rx: 130, ry: -500, ra: 170, tA: 304, tB: 300, tC: 296 }, 'lin'],
    [17, { hx: 130, hy: -330, tA: 338, tB: 354, tC: 374, lx: 70, ly: -540, rx: 190, ry: -470, tl: 1 }, 'out'],
    [25, { hx: 118, hy: -336, a1: 88, a2: 92, tA: 330, tB: 340, tC: 350, tk: .6, lx: 40, ly: -556, rx: 170, ry: -500 }],
    [33, { hx: 10, hy: -210, a1: 20, a2: 40, a3: 10, hd: 10, lx: -110, ly: -90, la: 60, rx: 0, ry: -110, ra: 40, tA: 250, tB: 262, tC: 280, tf: 0, tk: .4, face: 'headFocus' }, 'io'],
    [37, { hx: -36, hy: -140, a1: -44, a2: -16, a3: -26, lx: -128, ly: -24, la: 0, rx: 88, ry: -24, ra: 0, nG: .3, fG: .3 }, 'in2'],
    [50, { ...V_REST }],
  ], trail: [{ pt: 'tail', t: [8, 17], w: 78 }], fx: [[4, 'charge', 1, 'tailMid'], [6, 'dust', .9], [37, 'dust', 1]], boxes: [['tail', 84], ['tailMid', 64]] },

  // A flat spin on his palms: legs in front, then legs behind, the leaf always on the other side.
  dsmash: { len: 50, active: [[6, 8], [13, 15]], charge: [3, 5], keys: [
    [0, {}],
    [4, { hx: -50, hy: -104, a1: -60, a2: -30, a3: -30, hd: 10, nA: 70, nR: .8, fA: 40, fR: .8, sy: .93, tA: 190, tB: 200, tC: 206, tk: .8, face: 'headFocus', nh: 'open', fh: 'open' }, 'out'],
    [6, { hx: 0, hy: -112, a1: -150, a2: -160, a3: -140, hd: -26, nG: 1, nx: -120, ny: -16, fG: 1, fx: -170, fy: -16, lx: 296, ly: -40, la: -30, rx: 250, ry: -80, ra: -30, tA: 178, tB: 180, tC: 182, tk: 1, sy: 1, face: 'headGrin' }, 'in2'],
    [8.5, { yaw: 1, lx: 304, ly: -54, tA: 178 }, 'out'],
    [11, { yaw: -.15, hy: -124, lx: 220, ly: -90, rx: 180 }, 'in2'],
    [13, { yaw: -1, hy: -112, lx: 304, ly: -40, rx: 262, ry: -80, tA: 182, tB: 180, tC: 178 }, 'out'],
    [16, { yaw: -1, lx: 308, ly: -50 }],
    [21, { yaw: .15, lx: 200, ly: -60, rx: 160 }, 'io'], [25, { yaw: 1, hx: -20, hy: -120, lx: 40, ly: -24, la: 0, rx: 110, ry: -24, ra: 0, a1: -90, a2: -80, a3: -60, hd: 0, tk: .5 }, 'out'],
    [34, { lx: -60, ly: -50, nG: 0, fG: 0, nA: 90, fA: 60 }], [50, { ...V_REST }],
  ], trail: [{ pt: 'foot', t: [4.6, 16.5], w: 54 }], fx: [[3, 'charge', 1, 'foot'], [6, 'dust', 1], [13, 'dust', 1]], boxes: [['foot', 70], ['farFoot', 56]] },

  // Every pad open, flat against the page.
  nair: { len: 40, active: [[4, 17]], keys: [
    [0, { ...V_AIR }],
    [3, { hy: -210, a1: -60, a2: -20, a3: -10, hd: 20, nA: 90, nR: .4, fA: 60, fR: .4, lx: -60, ly: -130, la: 30, rx: 10, ry: -140, ra: 20, tA: 210, tB: 280, tC: 340, tk: .8, face: 'headFocus' }, 'out'],
    [5, { hy: -250, a1: -86, a2: -80, a3: -60, hd: -6, nA: 214, nR: 1.16, nH: 0, fA: -22, fR: 1.2, fH: 0, lx: -176, ly: -34, la: 60, rx: 180, ry: -130, ra: -30, tA: 200, tB: 200, tC: 200, tk: 1, tw: 1.15, face: 'headGrin' }, 'out'],
    [17, { rot: 14, nR: 1.08, fR: 1.12, tA: 196, tB: 206, tC: 214, tk: .7 }],
    [26, { nR: .9, fR: .9, rot: 6, tw: 1, face: 'headFocus' }], [40, { ...V_AIR, rot: 0, ly: -40, ry: -40, la: 10 }, 'in2'],
  ], trail: [{ pt: 'near', t: [3, 6.5], w: 26, rate: 4 }, { pt: 'far', t: [3, 6.5], w: 26, rate: 4 }, { pt: 'foot', t: [3, 6.5], w: 26, rate: 4 }, { pt: 'farFoot', t: [3, 6.5], w: 26, rate: 4 }], boxes: [['near', 56], ['far', 56], ['foot', 56], ['farFoot', 56], ['body', 70]] },

  // A forward somersault. The leaf folds over the top, like the corner of a page, and cracks down in front.
  fair: { len: 40, active: [[8, 11]], keys: [
    [0, { ...V_AIR, rot: 0 }],
    [5, { hy: -230, a1: -90, a2: -92, a3: -70, hd: -4, rot: -24, nA: -60, nR: .8, fA: -80, fR: .8, lx: -80, ly: -90, rx: 60, ry: -110, tA: 206, tB: 186, tC: 160, tk: .9, face: 'headFocus' }, 'out'],
    [8, { rot: 100, a1: -56, a2: -10, a3: 10, hd: 26, nA: 60, nR: .5, fA: 40, fR: .5, lx: -30, ly: -130, la: 40, rx: 30, ry: -120, ra: 30, tA: 184, tB: 168, tC: 150, tl: 1.12, tk: 1, tf: 1, face: 'headGrin' }, 'in2'],
    [11, { rot: 228, tA: 186, tB: 180, tC: 172 }, 'lin'],
    [16, { rot: 316, a1: -66, a2: -30, a3: -20, tA: 180, tB: 196, tC: 214, tl: 1, nA: 40, nR: .7, fA: 0, fR: .8 }, 'out'],
    [26, { rot: 360, tf: 0, tk: .4, a1: -72, a2: -48, a3: -44, hd: 6, tA: 196, tB: 226, tC: 256, face: 'headFocus' }, 'out2'], [40, { ...V_AIR, rot: 360, ly: -40, ry: -40, la: 10 }],
  ], trail: [{ pt: 'tail', t: [6, 14], w: 74 }], boxes: [['tail', 84], ['tailMid', 66]] },

  // Down special, first press: he hunches, splits down the back, and hops out backwards. The skin keeps the pose.
  shed: { len: 40, keys: [
    [0, {}],
    [5, { hx: -10, hy: -150, a1: -56, a2: -14, a3: 6, hd: 30, nA: 110, nR: .5, nH: 60, fA: 90, fR: .5, fH: 60, tA: 190, tB: 200, tC: 204, tk: .7, sy: .93, sx: 1.04, face: 'headFocus' }, 'out'],
    [7, { sx: .95 }], [8, { sx: 1.05 }], [9, { sx: .95, hy: -146, mx: 0, my: 0, rot: 0 }],
    [12, { hx: -30, hy: -250, a1: -100, a2: -116, a3: -100, hd: -20, nA: -40, nR: 1.1, nH: 0, fA: -20, fR: 1.1, fH: 0, lx: -60, ly: -60, la: 50, rx: 120, ry: -60, ra: -30, sx: 1, sy: 1.08, mx: -130, my: -120, tA: 150, tB: 120, tC: 100, nh: 'open', fh: 'open', face: 'headGrin' }, 'in2'],
    [18, { mx: -430, my: -230, sy: 1, a1: -80, a2: -60, a3: -50, hd: 4, rot: -20, lx: -80, ly: -120, rx: 70, ry: -140, tA: 170, tB: 170, tC: 180, tk: .3 }, 'out2'],
    [26, { mx: -690, my: 0, rot: 0, lx: -140, ly: -24, la: 0, rx: 100, ry: -24, ra: 0, nA: 0, fA: -20 }, 'in2'],
    [29, { mx: -700, hy: -120, a1: -54, a2: -28, a3: -40, hd: 12, nA: 40, nR: .9, fA: 20, fR: .9, sy: .92, sx: 1.05, tA: 210, tB: 250, tC: 290, face: 'headFocus' }, 'out'],
    [40, { ...V_REST, mx: -700, my: 0 }],
  ], fx: [[9.2, 'tear', 1], [26, 'dust', 1]] },

  // Second press. Both bodies go through exactly the same poses, both blank, while they change places.
  tradeOut: { len: 5, keys: [[0, {}], [3, { hy: -140, a1: -52, a2: -20, a3: -20, hd: 18, nA: 40, nR: .5, nH: -80, fA: 34, fR: .54, fH: -80, sy: .92, tA: 200, tB: 250, tC: 320, tk: .8, nh: 'open', fh: 'open', face: 'headFocus' }, 'out'], [2.9, { blank: 0 }], [3, { blank: 1 }, 'hold'], [5, { sx: .3, sy: 1.12, blank: 1 }, 'in2']] },
  tradeIn: { len: 26, keys: [
    [0, { hy: -140, a1: -52, a2: -20, a3: -20, hd: 18, nA: 40, nR: .5, nH: -80, fA: 34, fR: .54, fH: -80, sx: .3, sy: 1.12, blank: 1, tA: 200, tB: 250, tC: 320, tk: .8, nh: 'open', fh: 'open', face: 'headFocus' }],
    [3, { sx: 1.08, sy: .94, blank: 1 }, 'out'], [3.1, { blank: 0 }, 'hold'],
    [7, { hx: -10, hy: -226, a1: -88, a2: -76, a3: -56, hd: -6, nA: -30, nR: 1, nH: 0, fA: 10, fR: 1, fH: 0, sx: 1, sy: 1.04, tA: 170, tB: 160, tC: 170, face: 'headGrin' }, 'out'], [26, { ...V_REST }],
  ] },

  // Neutral special: the tail comes round into his hand, one twist, and it flies.
  cast: { len: 44, keys: [
    [0, {}],
    [7, { hx: -50, hy: -190, a1: -100, a2: -104, a3: -70, hd: 24, nA: 168, nR: .74, nH: 20, fA: 40, fR: .8, tA: 206, tB: 246, tC: 300, tk: .9, nh: 'open', face: 'headFocus' }, 'out'],
    [10, { hx: -56, hy: -182, nA: 176, nR: .8, a2: -110, tA: 214, tB: 262, tC: 320, tail: 1 }],
    [12.4, { hx: 0, hy: -210, a1: -82, a2: -66, nA: 270, nR: 1, tA: 290, tB: 300, tC: 310, tl: .9, face: 'headGrin' }, 'in2'], [12.6, { tail: 0 }, 'hold'],
    [16, { hx: 46, hy: -180, a1: -56, a2: -22, a3: -30, hd: 4, nA: 384, nR: 1.16, nH: 10, fA: 160, fR: .8, rx: 170, tA: 200, tB: 200, tC: 200 }, 'out'],
    [24, { hx: 40, nA: 410, nR: 1, tail: 0, face: 'headFocus' }], [44, { ...V_REST, nA: 418, tail: 0 }],
  ], trail: [{ pt: 'near', t: [11, 16], w: 30, ink: 1, rate: 4 }], fx: [[12.6, 'snap', 1]] },
  bare: { len: 118, loop: true, keys: [[0, { ...V_REST, tail: 0 }], [30, { hx: -20, hy: -200, a1: -74, a2: -48, hd: 11, nA: 66, nR: .66, fA: 30, fR: .66 }], [59, { hx: -34, hy: -214, a1: -80, a2: -54, hd: 5 }], [88, { hx: -20, hy: -200, a1: -74, a2: -48, hd: 11 }]] },

  // Side special. One pair of palms pushes. Two pairs close like a book.
  close: { len: 52, active: [[13, 23]], keys: [
    [0, {}],
    [9, { hx: -76, hy: -140, a1: -76, a2: -60, a3: -50, hd: 4, nA: 168, nR: 1, nH: 20, fA: 196, fR: 1, fH: 20, lx: -190, rx: 60, tA: 184, tB: 196, tC: 214, tk: .8, nh: 'open', fh: 'open', sy: .94, face: 'headFocus' }, 'out'],
    [12, { hx: -84, hy: -134, a1: -78 }],
    [14, { hx: 0, hy: -190, a1: -30, a2: -10, a3: -20, hd: 0, nA: 110, nR: 1, fA: 250, fR: 1, lx: -230, ly: -60, la: 60, rx: -60, ry: -70, ra: 50, sx: 1.08, sy: .95, tA: 182, tB: 180, tC: 178, tk: 1, face: 'headGrin' }, 'in2'],
    [20, { nA: 12, nR: 1.12, nH: -6, fA: 332, fR: 1.12, fH: 20, nh: 'press', fh: 'press', sx: 1 }, 'in2'],
    [23, { nA: -4, nR: 1.2, fA: 350, fR: 1.2, fH: 6 }, 'out'],
    [28, { hx: 30, hy: -170, a1: -50, a2: -20, a3: -30, lx: -100, ly: -24, la: 0, rx: 190, ry: -24, ra: 0, tA: 190, tB: 210, tC: 236, tk: .5 }, 'out'],
    [38, { nA: 20, nR: .9, fA: 370, fR: .9, hx: 10, hy: -190, a1: -66, a2: -38, face: 'headFocus', rx: 140 }], [52, { ...V_REST, fA: 382 }],
  ], trail: [{ pt: 'near', t: [14, 23], w: 50 }, { pt: 'far', t: [14, 23], w: 34 }], fx: [[13, 'dust', 1.2]], boxes: [['near', 74], ['far', 66]] },

  // Up special: the page is a wall like any other.
  climb: { len: 112, active: [[8, 11]], keys: [
    [0, { my: 0, mx: 0, rot: 0 }],
    [6, { hx: -40, hy: -110, a1: -56, a2: -40, a3: -50, hd: -6, nA: 100, nR: .8, fA: 80, fR: .8, sy: .91, sx: 1.05, tA: 190, tB: 210, tC: 220, tk: .7, face: 'headFocus', nh: 'open', fh: 'open' }, 'out'],
    ...(() => { const out = [], n = 7, g = vellumScuttle({ len: n, v: 46, duty: .5, lift: 40, foot: -110, hand: 160 }); for (let t = 9; t <= 28; t++) { const p = { ...g[(t - 9) % n][1] }, u = (t - 9) / 19; out.push([t, { ...p, hx: -70, nG: 1, fG: 1, nH: -10, fH: -10, rot: -64, mx: 420 * EASE.out2(u), my: -120 - 860 * EASE.out2(u), sx: 1, sy: 1, tk: .5, tw: .8 }, 'lin']); } return out; })(),
    // stuck: everything spreads, then he slips by an inch
    [32, { mx: 430, my: -1000, hx: -40, hy: -170, a1: -30, a2: -16, a3: -20, hd: 0, nG: 1, nx: 190, ny: -330, fG: 1, fx: 260, fy: -20, lx: -200, ly: -300, la: -70, rx: -190, ry: -10, ra: 30, tA: 190, tB: 176, tC: 170, tk: .3, tw: 1, face: 'headWide' }, 'out'],
    [40, { my: -990, hd: 26 }], [47, { my: -984, hd: -30, face: 'headLick' }], [54, { my: -968, hd: 4, face: 'headFocus' }],
    [58, { hy: -120, hx: -30, a1: -50, a2: -30, rot: -84, my: -966, nx: 130, fx: 170, lx: -120, ly: -160, rx: -110, ry: -30 }, 'out'],
    [62, { mx: 520, my: -1080, rot: 20, hy: -240, a1: -70, a2: -60, a3: -50, hd: 0, nG: 0, fG: 0, nA: -30, nR: 1.1, fA: -60, fR: 1.1, lx: -170, ly: -60, la: 60, rx: -60, ry: -40, ra: 50, tA: 180, tB: 176, tC: 172, tk: .6, face: 'headGrin' }, 'in2'],
    [74, { mx: 760, my: -1010, rot: 200, a1: -60, a2: -20, a3: -10, hd: 20, nA: 70, nR: .6, fA: 50, fR: .6, lx: -60, ly: -120, rx: 40, ry: -130 }, 'out2'],
    [84, { mx: 880, my: -640, rot: 360, a1: -72, a2: -48, a3: -44, hd: 8, nA: -30, nR: 1, fA: -60, fR: 1, lx: -120, ly: -50, la: 10, rx: 80, ry: -50, ra: 0, tA: 214, tB: 250, tC: 280, tk: .2, face: 'headFocus' }, 'in2'],
    [93, { mx: 950, my: 0, lx: -128, ly: -24, la: 0, rx: 88, ry: -24 }, 'in'],
    [96, { hx: -36, hy: -108, a1: -50, a2: -22, a3: -36, hd: 16, nA: 80, nR: .85, fA: 50, fR: .9, sy: .9, sx: 1.07, tA: 216, tB: 260, tC: 304 }, 'out'], [112, { ...V_REST, rot: 360, mx: 950, my: 0 }],
  ], fx: [[6, 'dust', 1.2], ...[10, 13, 16, 19, 22, 25, 28].map((t, i) => [t, 'print', 1, i % 2 ? 'far' : 'near']), [11, 'print', 1, 'foot'], [18, 'print', 1, 'foot'], [25, 'print', 1, 'farFoot'], [32.5, 'print', 1.3, 'near'], [32.6, 'print', 1.3, 'far'], [93, 'dust', 1.2]], trail: [{ pt: 'near', t: [7.5, 12], w: 34 }], boxes: [['near', 66]] },

  // Final Smash. The dash is his own; what follows belongs to the scene.
  dash: { len: 30, active: [[9, 25]], keys: [
    [0, {}],
    [8, { hx: -84, hy: -128, a1: -70, a2: -50, a3: -46, nA: 176, nR: 1, fA: 200, fR: 1, lx: -200, rx: 40, tA: 180, tB: 190, tC: 200, tk: .8, nh: 'open', fh: 'open', face: 'headFocus', sy: .93 }, 'out'],
    [11, { hx: 0, hy: -180, a1: -22, a2: -4, a3: -16, nA: 0, nR: 1.24, nH: 4, fA: 176, fR: 1, lx: -240, ly: -70, la: 66, rx: -120, ry: -60, ra: 56, tA: 180, tB: 180, tC: 180, tk: 1, sx: 1.12, sy: .93, nh: 'press', face: 'headGrin' }, 'in2'], [30, { sx: 1.04 }],
  ], trail: [{ pt: 'near', t: [9, 24], w: 60 }, { pt: 'foot', t: [9, 24], w: 26, ink: 1 }], fx: [[9, 'dust', 1.6]], boxes: [['near', 90]] },
  spin: { len: 26, keys: [
    [0, { hy: -190, a1: -50, a2: -40, nA: 0, nR: 1.1, nh: 'open', fh: 'open', face: 'headGrin', yaw: 1, my: 0, mx: 0 }], [3, { yaw: -1, hy: -150, a1: -80, a2: -70, nA: 90, nR: .5, fA: 60, fR: .5, tk: .7 }, 'io'], [6, { yaw: 1, my: -200 }, 'io'], [9, { yaw: -1, my: -460 }, 'io'], [12, { yaw: 1, my: -700, hy: -230, nA: -40, nR: 1.1, fA: -140, fR: 1.1, tA: 200, tB: 230, tC: 260 }, 'io'], [26, { my: -780, nA: -20, fA: -160, tA: 190, tB: 200, tC: 210, lx: -110, ly: -60, rx: 70, ry: -80 }, 'out2'],
  ] },
  plunge: { len: 34, keys: [
    [0, { ...V_AIR, nA: -60, nR: 1.1, fA: -80, fR: 1.1, my: 0, face: 'headFocus' }], [8, { my: -60, rot: -14, hy: -210, lx: -60, ly: -130, rx: 40, ry: -150 }, 'out'], [14, { rot: 84, a1: -70, a2: -64, a3: -50, nA: -70, nR: 1.2, nH: 0, fA: -58, fR: 1.2, fH: 0, nh: 'press', fh: 'press', lx: -90, ly: 0, la: 60, rx: 0, ry: 10, ra: 60, tA: 186, tB: 184, tC: 182, tk: 1, my: 500, face: 'headGrin' }, 'in2'], [34, { my: 510 }],
  ], trail: [{ pt: 'near', t: [9, 14.5], w: 80 }, { pt: 'far', t: [9, 14.5], w: 60 }] },
  // While the copies work, he hangs on the page above them and cleans his eye.
  watch: { len: 96, loop: true, keys: [
    [0, { rot: -90, hx: -40, hy: -170, a1: -8, a2: -4, a3: -30, hd: 34, nG: 1, nx: 190, ny: -330, fG: 1, fx: 250, fy: -10, lx: -210, ly: -300, la: -70, rx: -190, ry: -10, ra: 30, tA: 190, tB: 170, tC: 160, tk: .2, nh: 'open', fh: 'open', nH: -10, fH: -10, face: 'headFocus' }],
    [24, { hd: 58, tB: 196, tC: 210 }], [44, { hd: 40, face: 'headLick' }], [62, { hd: 66, face: 'headFocus', tB: 168, tC: 150 }], [80, { hd: 44 }],
  ] },
  bow: { len: 70, keys: [[0, { ...V_REST, hy: -120, a1: -54, a2: -26, sy: .92 }], [14, { ...V_REST }, 'out2'], [26, { hx: -50, hy: -196, a1: -36, a2: 2, a3: 14, hd: 34, nA: 104, nR: .5, nH: 120, fA: 176, fR: 1, fH: 0, fh: 'open', rx: 130, tA: 206, tB: 236, tC: 262, face: 'headFocus' }, 'io'], [50, { hx: -52, a2: 6 }], [70, { ...V_REST }]] },
  flinch: { len: 22, keys: [[0, { hx: -56, hy: -200, a1: -112, a2: -124, a3: -110, hd: -26, nA: 20, nR: .95, fA: -10, fR: .95, tA: 170, tB: 140, tC: 120, tk: .5, face: 'headHurt', nh: 'open', fh: 'open' }], [8, { hx: -66, hy: -190 }], [22, { ...V_REST }]] },
  launch: { len: 26, loop: true, keys: [[0, { hy: -240, a1: -104, a2: -130, a3: -150, hd: -40, nA: -10, nR: 1, fA: 30, fR: .95, lx: 110, ly: -200, la: -30, rx: 150, ry: -260, ra: -40, tA: 90, tB: 50, tC: 10, tk: .1, face: 'headHurt', nh: 'open', fh: 'open' }], [13, { a2: -140, nA: 16, fA: 54, lx: 140, ly: -170, rx: 120, ry: -280 }]] },
};

// What only the empty skin does: it stands up, hangs there, folds shut, tears.
const LIMP = { hx: -24, hy: -224, a1: -82, a2: -58, a3: -30, hd: 20, nA: 80, nR: .9, nH: 10, fA: 66, fR: .9, fH: 10, tA: 176, tB: 150, tC: 120, tk: .2, lx: -120, rx: 84 };
const MOULT_CLIPS = {
  ...Object.fromEntries(Object.entries(VELLUM_CLIPS).map(([n, c]) => [n, { ...c, trail: (c.trail || []).map(t => ({ ...t, w: t.w * .62, ink: 1, rate: (t.rate || 1.9) * 1.5 })), fx: (c.fx || []).filter(f => f[1] === 'dust').map(f => [f[0], f[1], f[2] * .5]) }])),
  gone: { len: 60, loop: true, keys: [[0, { vis: 0 }], [30, { vis: 0 }]] },
  born: { len: 26, keys: [[0, { hx: -10, hy: -146, a1: -56, a2: -14, a3: 6, hd: 30, nA: 110, nR: .5, nH: 60, fA: 90, fR: .5, fH: 60, tA: 190, tB: 200, tC: 204, sy: .93 }], [5, { sx: 1.16, sy: .86, hy: -130 }, 'out'], [12, { hy: -236, a1: -88, a2: -70, a3: -40, hd: 6, sx: .92, sy: 1.08, nA: 70, nR: .8, fA: 50, fR: .8, nH: 0 }, 'out'], [26, { ...LIMP, sx: 1, sy: 1 }]] },
  shell: { len: 150, loop: true, keys: [[0, { ...LIMP }], [40, { hx: -18, a1: -79, a2: -54, hd: 24, nA: 86, fA: 72, tA: 180, tB: 158, tC: 130 }], [96, { hx: -28, a1: -84, a2: -61, hd: 16, nA: 76, fA: 60, tA: 174, tB: 146, tC: 112 }]] },
  crumble: { len: 34, keys: [[0, { ...LIMP, dis: 0 }], [6, { sx: .8, sy: 1.04, dis: .15 }, 'out'], [34, { sx: .6, sy: .8, hy: -190, a1: -60, a2: -20, a3: 10, hd: 50, dis: 1 }, 'in2']] },
};

for (const set of [VELLUM_CLIPS, Object.fromEntries(['born', 'shell', 'crumble'].map(n => [n, MOULT_CLIPS[n]])), LEAF_CLIPS]) for (const c of Object.values(set)) for (const k of c.keys) for (const p of ['sx', 'sy']) if (k[1][p] !== undefined) k[1] = { ...k[1], [p]: k[1][p] * VELLUM_SIZE };
VELLUM_BASE.sx = VELLUM_BASE.sy = LEAF_BASE.sx = LEAF_BASE.sy = VELLUM_SIZE;

const VELLUM_DELAY = { a2: .5, a3: 1, hd: 1.4, nH: .7, fH: .7, fA: .4 };
const VELLUM_DEF = { name: 'Vellum', id: 'v', base: VELLUM_BASE, clips: VELLUM_CLIPS, create: () => new VellumRig(false), delay: VELLUM_DELAY, pigment: 3, gravity: .1, fall: 1.7, body: 46 };
const MOULT_DEF = { ...VELLUM_DEF, name: 'Moult', id: 'm', clips: MOULT_CLIPS, create: () => new VellumRig(true) };
const LEAF_DEF = { name: 'Loose tail', id: 't', base: LEAF_BASE, clips: LEAF_CLIPS, create: () => new LeafRig(), delay: {}, pigment: 3, gravity: .1, fall: 1.7, body: 40 };
