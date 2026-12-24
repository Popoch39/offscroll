'use strict';
// Brame's motion, as data only. Paint units, degrees (0 forward, 90 down, 180 back, 270 up), ticks at 60 per second.
//   px py: pelvis; a1 a2 a3: lumbar, middle and chest directions; k1 k2: neck; hd: skull tilt; jw: jaw (0 shut, 1 bellow); ear: 1 pinned back;
//   tw: chest twist (1 opens towards us); br: breath; wd: wind on the mantle;
//   nA nR nB: near arm (angle, reach, elbow side); fA fR fB fH: far arm when it is free, fg: how firmly it holds the hilt;
//   sA: sword direction; az: turn of arm and sword around him (0 in front, 90 towards us, 180 behind, 270 away from us); aw: how much further the wrist turns the blade: it trails the hands, then overtakes them; sp: how far the gold lets its three pieces apart; gp: near hand from guard (0) to pommel (1); fo: far hand from the near one;
//   gd: the sword stays above the ground; a swing that would dig into it comes towards us instead, so the blade shortens;
//   pl: the point of the sword is stuck in the ground at plx, and both hands follow it; sb: sword drawn behind the body; lo: he hardly holds the sword any more, which hangs and drags under its own weight;
//   lx ly la / rx ry ra: near and far sole and its pitch; lb rb: knee side; rot sx sy yaw mx my: whole body.

// He is drawn at the size of the painting; this brings him between Zibel and Ghanta. Every clip is written before scaling.
const BRAME_SIZE = .93;

const BRAME_BASE = {
  px: -30, py: -312, a1: -86, a2: -76, a3: -68, k1: -60, k2: -52, hd: 16, jw: 0, ear: 0, tw: -.35, br: 1, wd: 0, gd: 0,
  nA: 44, nR: .8, nB: 1, fA: 154, fR: .84, fB: 1, fH: 0, fg: 0, sA: -44, az: 0, aw: 0, sp: 0, gp: 0, fo: -46, pl: 0, plx: 178, sb: 0, lo: 0,
  lx: 112, ly: 0, la: 0, lb: -1, rx: -152, ry: 0, ra: 6, rb: -1, rot: 0, sx: 1, sy: 1, yaw: 1, vis: 1, mx: 0, my: 0, face: 'head', fh: 'open',
};
// His guard, where every move starts and ends: a fencer's. Hooves wide apart, knees bent, the sword shoulder forward with the
// point up at whoever faces him, and the free hand behind for balance.
const BRAME_REST = { px: -30, py: -312, a1: -86, a2: -76, a3: -68, k1: -60, k2: -52, hd: 16, jw: 0, ear: 0, tw: -.35, br: 1, wd: 0, nA: 44, nR: .8, sA: -44, az: 0, aw: 0, sp: 0, gp: 0, fo: -46, pl: 0, fg: 0, fA: 154, fR: .84, fH: 0, lx: 112, ly: 0, la: 0, rx: -152, ry: 0, ra: 6, rot: 0, sx: 1, sy: 1, yaw: 1, face: 'head' };
// In the air: knees up, one hoof higher than the other, the free hand out.
//
// Every cut below follows one rule. The sword shoulder is back when the blade is behind him (tw above 0) and comes forward with
// it (tw below 0). Hips go first, then the shoulder, the hand and the blade. The free arm flies the other way. The blade then
// goes on round his body and stays there long enough to be seen.
// The same in the air, one hand on the hilt and the other free for balance.
const BRAME_AIR = { px: -20, py: -380, a1: -84, a2: -72, a3: -62, k1: -52, k2: -44, hd: 16, tw: -.2, sp: 0, jw: 0, pl: 0, gp: 0, fg: 0, nA: 44, nR: .82, sA: -46, fA: 150, fR: .74, lx: 78, ly: -96, la: 18, rx: -104, ry: -36, ra: 40 };
const BRAME_AIM = { ...BRAME_AIR, py: -384, face: 'headHard', ear: .5 };

// His crouch: the same guard, folded over the front knee.
const BRAME_CROUCH = { px: -34, py: -222, a1: -72, a2: -52, a3: -40, k1: -42, k2: -36, hd: 18, tw: -.3, pl: 0, gp: 0, fg: 0, nA: 56, nR: .74, sA: -26, fA: 158, fR: .84, lx: 128, ly: 0, rx: -156, ry: 0, ra: 16 };

// A step measured on the ground: during the stance the hoof moves back at exactly his speed, so it never slides.
// len: ticks for two steps, v: speed per tick, duty: share of the cycle on the ground, lift: hoof height, bias: how far ahead he steps.
function brameGait({ len: n, v, duty, lift, bias = 0, roll = 40 }) {
  const keys = [], A = v * n * duty / 2, st = n * duty, sw = n - st;
  for (let t = 0; t < n; t++) {
    let x, y, a; if (t < st) { const u = t / st; x = A - v * t; y = 0; a = -10 * (1 - sstep(0, .16, u)) + roll * sstep(.62, 1, u) ** 1.3; }
    else { const u = (t - st) / sw, u2 = u * u, u3 = u2 * u, m = -v * sw; x = (2 * u3 - 3 * u2 + 1) * -A + (u3 - 2 * u2 + u) * m + (3 * u2 - 2 * u3) * A + (u3 - u2) * m; y = -lift * Math.sin(Math.PI * u ** .8) ** 1.15; a = lerp(roll, roll * 1.7, sstep(0, .3, u)) * (1 - sstep(.3, .88, u)) - 10 * sstep(.75, 1, u); }
    keys.push([t, { lx: x + bias, ly: y, la: a }]);
  }
  return keys;
}
const STEP = { lx: 'rx', ly: 'ry', la: 'ra' };

const BRAME_CLIPS = {
  // The king in guard. The point of the sword hangs a breath behind his chest.
  idle: { len: 156, loop: true, keys: [
    [0, { ...BRAME_REST }],
    // He breathes from the hips: they sink, the chest folds after them, the sword and the free hand last.
    [22, { px: -26, py: -305, a1: -85, br: 1.03 }], [28, { a2: -73, a3: -64, k1: -56, tw: -.5 }], [36, { nA: 48, sA: -36, fA: 146, k2: -47, hd: 19 }],
    [40, { px: -20, py: -293, a1: -82, br: 1.035 }], [46, { a2: -70, a3: -60, k1: -53 }], [52, { nA: 52, nR: .78, sA: -33, fA: 142, fR: .8 }],
    [62, { px: -28, py: -308, a1: -86, br: 1 }], [70, { a2: -77, a3: -69, k1: -61, tw: -.25 }], [78, { nA: 43, nR: .81, sA: -47, fA: 157, fR: .86, k2: -53, hd: 14 }],
    [84, { px: -36, py: -315, a1: -88 }], [92, { ear: 0 }], [95, { ear: 1 }], [100, { ear: -.3 }], [106, { ear: 0 }],
    [104, { px: -34, py: -309, br: 1.02 }], [110, { a2: -75, a3: -66, k1: -58, face: 'headShut' }], [115, { face: 'head' }],
    [120, { px: -27, py: -296, a1: -84, br: 1.035 }], [126, { a2: -72, a3: -62, k1: -55, tw: -.45 }], [132, { nA: 50, nR: .78, sA: -38, fA: 147, k2: -48, hd: 18 }],
    [142, { px: -30, py: -309, br: 1.01 }], [148, { nA: 45, sA: -44, fA: 153 }],
  ] },

  walk: { len: 50, loop: true, echo: { shift: 25, map: STEP }, keys: [...brameGait({ len: 50, v: 11 / BRAME_SIZE, duty: .62, lift: 34, bias: -6 }),
    // Each step runs up his back: the hips first, the antlers last.
    [0.5, { hd: 8 }], [4, { px: -8 }], [5, { a1: -79 }], [7.5, { a2: -71 }],
    [10, { a3: -59 }], [12, { k1: -46 }], [14, { k2: -35 }], [15, { a1: -88 }],
    [15.5, { hd: 23 }], [16, { px: -20 }], [17.5, { a2: -86 }], [20, { a3: -78 }],
    [22, { k1: -62 }], [24, { k2: -52 }], [25.5, { hd: 8 }], [29, { px: -8 }],
    [30, { a1: -79 }], [32.5, { a2: -71 }], [35, { a3: -59 }], [37, { k1: -46 }],
    [39, { k2: -35 }], [40, { a1: -88 }], [40.5, { hd: 23 }], [41, { px: -20 }],
    [42.5, { a2: -86 }], [45, { a3: -78 }], [47, { k1: -62 }], [49, { k2: -52 }],
    [0, { py: -352, tw: -.4, pl: 0, gp: 0, fg: 1, fo: -46, nA: 50, nR: .9, nB: 1, sA: -50, fA: 74, fR: .86, fH: 10, fh: 'open' }],
    [6, { py: -343 }], [16, { py: -371 }],
    [25, { py: -352, tw: .4, nA: 44, sA: -57, fA: 112 }],
    [31, { py: -343 }], [41, { py: -371 }],
  ], fx: [[1, 'dust', .3], [26, 'dust', .3]] },

  // full charge, blade dragged behind him
  run: { len: 28, loop: true, echo: { shift: 14, map: STEP }, keys: [...brameGait({ len: 28, v: 34 / BRAME_SIZE, duty: .34, lift: 92, bias: 26, roll: 46 }),
    [0, { px: 4, py: -330, a1: -62, a2: -52, a3: -44, k1: -28, k2: -18, hd: 13, tw: -1, ear: .9, wd: .3, pl: 0, gp: 0, fg: 0, nA: 146, nR: .93, nB: 1, sA: -162, fA: 28, fR: .66, fB: 1, fH: -20, fh: 'open', face: 'headHard' }],
    [4, { py: -314, a2: -48, hd: 15 }], [10, { py: -350, a2: -56, hd: 9 }],
    [14, { py: -330, tw: 1, nA: 138, sA: -154, fA: 142, fR: .74, hd: 13 }],
    [18, { py: -314, a2: -48, hd: 15 }], [24, { py: -350, a2: -56, hd: 9 }],
  ], fx: [[1, 'dust', .8], [15, 'dust', .8]] },

  // The two gaits of the game, at the speeds of data/fighters/brame.ron: 1.05 and 1.85 units per tick, 36 paint units each.
  stride: { len: 22, loop: true, echo: { shift: 11, map: STEP }, keys: [...brameGait({ len: 22, v: 37.8 / BRAME_SIZE, duty: .44, lift: 74, bias: -2, roll: 46 }),
    // Shoulders turn against the hips, and the sword sways a beat after the arm that carries it.
    // Each step runs up his back too.
    [0.4, { k2: -52 }], [1.4, { hd: 8 }], [2.6, { a1: -75 }], [3.6, { a2: -62 }],
    [4.6, { a3: -49 }], [5.6, { k1: -42 }], [6.4, { k2: -32 }], [7, { a1: -85 }],
    [7.4, { hd: 25 }], [8.2, { a2: -80 }], [9.4, { a3: -70 }], [10.4, { k1: -60 }],
    [11.4, { k2: -52 }], [12.4, { hd: 8 }], [13.6, { a1: -75 }], [14.6, { a2: -62 }],
    [15.6, { a3: -49 }], [16.6, { k1: -42 }], [17.4, { k2: -32 }], [18, { a1: -85 }],
    [18.4, { hd: 25 }], [19.2, { a2: -80 }], [20.4, { a3: -70 }], [21.4, { k1: -60 }],
    [0, { px: -8, py: -322, tw: .35, pl: 0, gp: 0, fg: 0, nR: .78, nB: 1, fR: .8, fH: 10, fh: 'open', nA: 62, fA: 62 }],
    [2.6, { py: -306 }], [7, { py: -343 }],
    [3, { sA: -30 }], [14, { sA: -50 }],
    [11, { py: -322, tw: -.75, nA: 36, fA: 146 }],
    [13.6, { py: -306 }], [18, { py: -343 }],
  ] },
  gallop: { len: 22, loop: true, echo: { shift: 11, map: STEP }, keys: [...brameGait({ len: 22, v: 66.6 / BRAME_SIZE, duty: .235, lift: 132, bias: 26, roll: 54 }),
    // The back folds on every landing and opens on every push. The sword is dragged behind, and bounces after him.
    [2.6, { a1: -49 }], [3.2, { a2: -27 }], [3.4, { k1: -32 }], [3.8, { a3: -14 }],
    [5, { k2: -11 }], [5.2, { hd: 19 }], [7.5, { a1: -63 }], [8.3, { a2: -54 }],
    [8.4, { k1: -17 }], [9.1, { a3: -46 }], [10, { k2: -26, hd: 4 }], [13.6, { a1: -49 }],
    [14.2, { a2: -27 }], [14.4, { k1: -32 }], [14.8, { a3: -14 }], [16, { k2: -11 }],
    [16.2, { hd: 19 }], [18.5, { a1: -63 }], [19.3, { a2: -54 }], [19.4, { k1: -17 }],
    [20.1, { a3: -46 }], [21, { k2: -26, hd: 4 }],
    [0, { px: 0, py: -300, tw: .75, ear: .9, wd: .3, pl: 0, gp: 0, fg: 0, nA: 158, nR: .9, nB: 1, sA: -170, fA: 14, fR: .8, fB: 1, fH: -20, fh: 'open', face: 'headHard' }],
    [2.6, { py: -280 }], [4.5, { sA: -160, nA: 150 }], [7.5, { py: -340 }], [9.5, { sA: -178, nA: 164 }],
    [11, { py: -300, tw: .1, fA: 128, fR: .7 }],
    [13.6, { py: -280 }], [15.5, { sA: -162, nA: 150 }], [18.5, { py: -340 }], [20.5, { sA: -177, nA: 163 }],
  ], fx: [[1, 'dust', .8], [12, 'dust', .8]] },

  jump: { len: 66, keys: [
    [0, {}],
    [4, { px: -30, py: -268, a1: -76, a2: -58, a3: -44, k1: -40, k2: -32, hd: 18, pl: 0, gp: 0, fg: 0, nA: 80, nR: .8, sA: -20, fA: 118, fR: .8, sy: .96, my: 0, wd: 0, face: 'headHard' }, 'out'],
    [8, { px: -20, py: -420, a1: -88, a2: -88, a3: -86, k1: -76, k2: -72, hd: -12, nA: 90, nR: .92, sA: 6, fA: -30, fR: .95, fH: -10, lx: 0, ly: 6, la: 58, rx: -60, ry: 2, ra: 62, sy: 1.05, my: -40, ear: .8 }, 'out'],
    [16, { lx: 20, ly: -84, la: 40, rx: -70, ry: -50, ra: 60, sy: 1, a3: -76 }],
    [26, { my: -600, py: -392, a2: -78, a3: -64, k1: -56, k2: -44, hd: 12, nA: 70, sA: -30, fA: 6, lx: 60, ly: -170, la: 24, rx: -40, ry: -120, ra: 46, ear: 0 }, 'out2'],
    [36, { my: -470, hd: 22, nA: 52, sA: -46, fA: -20, lx: 48, ly: -90, la: 12, rx: -70, ry: -70, ra: 24 }, 'in2'],
    [46, { my: 0, py: -384, lx: 50, ly: 0, la: 0, rx: -86, ry: 0, ra: 0, a3: -70, nA: 46, sA: -52, fA: -34 }, 'in2'],
    [50, { px: -26, py: -262, a1: -74, a2: -54, a3: -42, k1: -44, k2: -36, hd: 26, nA: 66, nR: .74, sA: -30, fA: 64, fR: .7, sy: .96 }, 'out'],
    [66, { ...BRAME_REST, my: 0 }],
  ], fx: [[5, 'dust', 1], [46, 'dust', 1.5]] },

  // rising cut, falling cut, then a thrust that the gold makes longer
  jab: { len: 60, active: [[5, 6], [15, 17], [28, 30]], keys: [
    [0, { gd: 1, sA: 306 }],
    [3, { px: -58, py: -342, a1: -92, a2: -82, a3: -66, k1: -52, hd: 14, tw: -1, pl: 0, gp: 0, fo: -46, nA: 62, nR: .66, sA: 122, face: 'headHard', ear: .6 }, 'out'],
    [5, { px: 4, py: -346, a1: -84, a2: -76, a3: -62, k1: -50, k2: -40, hd: 10, tw: .5, nA: 16, nR: .98, sA: 22, lx: 96 }, 'in2'],
    [7, { px: 12, a3: -72, tw: 1, nA: -34, nR: .98, sA: -48 }, 'out'],
    [11, { px: -6, py: -356, a1: -92, a2: -92, a3: -84, k1: -66, k2: -52, hd: 12, nA: -72, nR: .84, sA: -112, tw: .6 }],
    [15, { px: 44, py: -326, a1: -76, a2: -62, a3: -48, k1: -40, k2: -32, hd: 14, nA: -4, nR: 1, sA: 6, tw: -.6, rx: -60, lx: 130 }, 'in2'],
    [18, { py: -316, nA: 38, nR: .94, sA: 52, tw: -1 }, 'out'],
    [24, { px: -30, py: -322, a1: -94, a2: -86, a3: -70, k1: -54, k2: -40, hd: 16, nA: 104, nR: .5, nB: 1, sA: 6, tw: -1.2, rx: -110, lx: 110 }, 'io'],
    [28, { px: 86, py: -306, a1: -66, a2: -48, a3: -34, k1: -26, k2: -18, hd: 6, nA: 4, nR: 1.02, sA: 1, tw: .8, sp: 1, lx: 210, rx: -110, ra: 30, jw: .5 }, 'in2'],
    [32, { px: 90, sp: .55, py: -300 }], [38, { px: 80, sp: 0, jw: 0, nR: .92 }, 'in2'],
    [50, { px: -10, py: -350, a1: -90, a2: -80, a3: -68, k1: -54, k2: -44, hd: 18, nA: 26, nR: .78, sA: -20, pl: 0, tw: 0, lx: 60, ly: 0, ra: 0 }],
    [60, { ...BRAME_REST }],
  ], trail: [{ pt: 'blade', t: [3.2, 7.4], w: 74, rate: 4 }, { pt: 'blade', t: [12, 18], w: 84, rate: 3 }, { pt: 'tip', t: [26, 29], w: 34, rate: 3.4 }], fx: [[15, 'dust', .6], [28, 'dust', .9]] },

  // forward tilt: one hand, one step, a clean rising diagonal
  // forward tilt: the front hoof leaves the ground, the free hand aims, and one arm throws the whole blade down through them
  ftilt: { len: 35, active: [[8, 11]], keys: [
    [0, { gd: 1 }],
    [3.6, { px: -62, py: -306, a1: -96, a2: -92, a3: -88, k1: -66, k2: -50, hd: 12, tw: 1.2, fA: 4, fR: .94, fH: 0, nA: -142, nR: .66, sA: -206, lx: 126, ly: -96, la: -16, rx: -140, ra: 0, face: 'headHard', ear: .6 }, 'out'],
    [5, { px: -52, fA: 8, nR: .64, sA: -212 }],
    [6.6, { px: 0, py: -322, a1: -84, a2: -78, a3: -74, k1: -58, tw: .7, nA: -100, nR: .86, sA: -176, lx: 196, ly: -52, fA: 40, fR: .8, ra: 20 }],
    [8, { px: 46, py: -290, a1: -72, a2: -58, a3: -46, k1: -42, k2: -34, hd: 12, tw: -.1, nA: -38, nR: 1.02, sA: -60, lx: 226, ly: 0, la: 0, rx: -176, ra: 36, fA: 110, fR: .8 }],
    [9.4, { nA: 0, nR: 1.04, sA: 2, tw: -.7 }],
    [11, { px: 62, py: -268, a1: -66, a2: -48, a3: -32, k1: -34, k2: -28, hd: 16, tw: -1.2, nA: 40, nR: .98, sA: 66, fA: 172, fR: .96 }],
    [13.5, { px: 66, py: -262, nA: 72, nR: .74, sA: 142, tw: -1.4, a3: -28 }, 'out2'],
    [21, { px: 60, py: -268, nA: 80, nR: .66, sA: 168, fA: 176, fR: .9, a3: -34, k1: -40 }],
    [27, { px: 14, py: -296, a1: -80, a2: -68, a3: -58, k1: -52, tw: -.9, nA: 62, nR: .66, sA: 78, lx: 176, ly: -18, rx: -160, ra: 12, fA: 150 }],
    [35, { ...BRAME_REST }],
  ], trail: [{ pt: 'blade', t: [6.2, 12.4], w: 100, rate: 2.6 }], fx: [[8, 'dust', .8]] },

  // up tilt: the blade draws his own antlers, from in front of him to behind his back
  // up tilt: from the floor in front of him, over the antlers, to the floor behind his back
  utilt: { len: 36, active: [[6, 12]], keys: [
    [0, { gd: 1 }],
    [3.5, { px: -20, py: -258, a1: -74, a2: -54, a3: -40, k1: -40, k2: -34, hd: 20, tw: -1.1, nA: 84, nR: .68, sA: 70, fA: 190, fR: .84, lx: 136, rx: -176, ra: 10, face: 'headHard', ear: .5 }, 'out'],
    [5, { py: -284, a1: -80, a2: -68, a3: -56, nA: 40, nR: .86, sA: 48, tw: -.7 }],
    [6, { px: -18, py: -322, a2: -78, a3: -70, k1: -58, k2: -54, hd: 0, nA: -2, nR: .97, sA: 12, tw: -.4, fA: 150 }],
    [7.5, { py: -350, nA: -50, nR: 1.04, sA: -46, sy: 1.03, la: 14, ra: 24, tw: 0 }],
    [9, { px: -30, py: -352, a1: -96, a2: -102, a3: -106, k1: -88, k2: -82, hd: -18, tw: .4, nA: -90, nR: 1.04, sA: -98, fA: 60, fR: .84, la: 12, ra: 18 }],
    [10.5, { px: -44, py: -334, nA: -124, nR: 1.02, sA: -142, tw: .9 }],
    [12, { px: -56, py: -306, a1: -100, a2: -112, a3: -118, k1: -96, k2: -84, tw: 1.2, hd: -10, nA: -152, nR: .98, sA: -178, fA: 18, fR: .94, lx: 100, rx: -210, la: 0, ra: 0, sy: 1 }],
    [14.5, { px: -60, py: -292, nA: -172, nR: .92, sA: -204 }, 'out2'],
    [21, { px: -56, py: -296, a2: -108, a3: -112, nA: -174, nR: .88, sA: -206, hd: 0, fA: 14 }],
    [28, { px: -40, py: -304, a1: -92, a2: -86, a3: -80, k1: -68, k2: -56, hd: 12, nA: -104, nR: .62, sA: -146, tw: .3, fA: 60, fR: .7 }],
    [36, { ...BRAME_REST }],
  ], trail: [{ pt: 'blade', t: [4.2, 13], w: 100, rate: 2.4 }] },

  // down tilt: a low thrust under everything
  // down tilt: from a crouch, a lunge as long as he is, the blade along the floor
  dtilt: { len: 25, active: [[7, 8]], keys: [
    [0, { ...BRAME_CROUCH, gd: 1, face: 'headHard' }],
    [3.6, { px: -76, py: -226, a1: -80, a2: -62, a3: -50, k1: -44, k2: -36, hd: 18, tw: 1.2, fA: 6, fR: .92, nA: 156, nR: .72, sA: 4, lx: 116, rx: -176, ra: 8 }, 'out'],
    [5.4, { px: -20, py: -214, a1: -66, a2: -46, a3: -34, tw: .4, nA: 104, nR: .6, sA: 8, lx: 180, ly: -16, fA: 60, fR: .8 }],
    [7, { px: 56, py: -198, a1: -54, a2: -34, a3: -20, k1: -26, k2: -20, hd: 12, tw: -1.2, nA: 40, nR: 1.04, sA: 12, lx: 214, ly: 0, rx: -206, ra: 46, fA: 176, fR: .98 }],
    [9.5, { px: 62, py: -196, nA: 41, nR: 1.02, sA: 14 }],
    [15, { px: 50, py: -204, nA: 52, nR: .9, sA: 8, fA: 168 }],
    [25, { ...BRAME_CROUCH }],
  ], trail: [{ pt: 'tip', t: [4.8, 8.4], w: 36, rate: 3 }], fx: [[7, 'dust', .9]] },


  // forward smash: Verdict. A short wind-up over the shoulder, one great step, and everything he has goes into the edge
  fsmash: { len: 54, active: [[13, 15]], charge: [5, 7], keys: [
    [0, { gd: 1 }],
    // Coiled over the back leg, both hands behind the hip and the blade high: this is the pose of the charge.
    [5, { px: -92, py: -250, a1: -88, a2: -74, a3: -62, k1: -52, k2: -42, hd: 14, tw: 1.3, fo: -46, nA: 164, nR: .62, sA: -118, fg: 1, lx: 104, ly: 0, rx: -178, ra: 0, face: 'headHard', ear: .7 }, 'out'],
    [8, { px: -100, py: -242, a3: -58, nR: .64, sA: -126 }],
    // Up on the back leg, knee high, the sword laid out behind him.
    [10.2, { px: -26, py: -336, a1: -98, a2: -104, a3: -106, k1: -80, k2: -62, hd: 6, tw: 1, nA: 236, nR: .8, sA: -196, lx: 166, ly: -132, la: -20, rx: -150, ra: 26, jw: .4, sp: .1 }],
    [11.8, { px: 30, py: -342, a1: -84, a2: -82, a3: -78, k1: -58, k2: -44, tw: .4, nA: 282, nR: .96, sA: -146, lx: 236, ly: -70 }],
    [13, { px: 84, py: -288, a1: -70, a2: -54, a3: -40, k1: -36, k2: -26, hd: 12, tw: -.4, nA: 332, nR: 1.04, sA: -38, sp: 1, lx: 262, ly: 0, la: 0, rx: -176, ra: 38, jw: 1 }],
    [14, { px: 96, py: -268, nA: 360, nR: 1.06, sA: 8 }],
    [15, { px: 104, py: -248, a1: -60, a2: -40, a3: -22, k1: -24, k2: -14, hd: 18, tw: -1, nA: 388, nR: 1.02, sA: 44, sp: .8, rx: -190, ra: 44 }],
    [17, { px: 112, py: -228, a1: -56, a2: -32, a3: -10, k1: -14, k2: -6, hd: 24, tw: -1.4, nA: 414, nR: .92, sA: 96, sp: .3, jw: .3 }],
    // The blade goes on past his knee and stays there: he has to pay for this one.
    [19.5, { px: 110, py: -222, nA: 436, nR: .68, sA: 160, sp: 0 }, 'out2'],
    [23, { py: -234, a3: -16, k1: -24, k2: -16, hd: 18, jw: 0 }],
    [31, { px: 104, py: -230, a3: -14, nA: 440, nR: .64, sA: 171 }],
    [36, { px: 96, py: -238, a2: -38, a3: -22, ra: 40 }],
    [44, { px: 30, py: -290, a1: -80, a2: -66, a3: -54, k1: -48, k2: -40, hd: 16, tw: -.9, nA: 422, nR: .68, sA: 78, lx: 196, ly: -26, rx: -164, ra: 14, fg: .6 }],
    [54, { ...BRAME_REST, nA: 404, sA: -44 }],
  ], trail: [{ pt: 'blade', t: [10.6, 17.4], w: 132, dry: .06, rate: 1.8 }, { pt: 'tip', t: [11, 16.6], w: 34, ink: true, rate: 2.2 }], fx: [[5, 'charge', 1], [13, 'dust', 1.8]] },


  // up smash: Crown. The sword goes straight up, opens, and the gold flares between the pieces
  usmash: { len: 58, active: [[12, 13], [15, 15], [17, 17], [19, 19], [22, 24]], charge: [6, 8], boxes: [['tip', 110], ['blade', 100]], keys: [
    [0, { gd: 1 }],
    // Folded over the hilt with both hands on it, then straight up through his whole body, on the tips of his hooves.
    [6, { px: -40, py: -232, a1: -76, a2: -54, a3: -38, k1: -40, k2: -34, hd: 20, tw: 1.1, pl: 0, gp: 0, fo: -46, fg: 1, nA: 96, nR: .62, sA: -80, lx: 126, rx: -178, ra: 4, face: 'headHard', ear: 1, sy: .97 }, 'out'],
    [9, { py: -224, a3: -34, sA: -84 }],
    [12, { px: -8, py: -372, a1: -90, a2: -92, a3: -94, k1: -80, k2: -74, hd: -22, tw: -.7, fg: 0, fA: 52, fR: 1.02, nA: -82, nR: 1.02, sA: -90, sp: .5, lx: 74, la: 26, rx: -118, ra: 38, jw: .8, sy: 1.03 }, 'in2'],
    [15, { sp: .2, nA: -84, sA: -85, fA: 4, fR: 1 }], [17, { sp: .7, sA: -94, fA: -22 }], [19, { sp: .3, sA: -86, py: -376, fA: -30 }],
    [22, { sp: 1.25, sA: -90, nR: 1.04, py: -390, a3: -98, k2: -80, jw: 1, hd: -30, la: 34, ra: 46, fA: -48, fR: .96, sy: 1.05 }, 'in2'],
    [27, { sp: .9, py: -382, fA: -30, sy: 1.02 }],
    [35, { sp: 0, px: -26, py: -300, a2: -84, a3: -78, la: 0, ra: 8, lx: 104, rx: -150, jw: 0, nA: -64, nR: .84, sA: -100, hd: 4, k1: -66, k2: -56, tw: -.5, fA: 70, fR: .8, sy: .98 }, 'io'],
    [46, { px: -34, py: -302, a1: -86, a2: -74, a3: -64, k1: -56, k2: -46, hd: 18, nA: 10, nR: .74, sA: -72, fA: 136, fR: .74, sy: 1 }],
    [58, { ...BRAME_REST }],
  ], trail: [{ pt: 'tip', t: [9.6, 13], w: 60, rate: 3 }], fx: [[6, 'charge', 1], [12, 'dust', .9], [12, 'burst', .7, 'blade'], [15, 'burst', .6, 'tip'], [17, 'burst', .7, 'blade'], [19, 'burst', .7, 'tip'], [22, 'burst', 1.5, 'tip']] },

  // down smash: he mows in front, then behind, without ever turning his back to anyone
  dsmash: { len: 58, active: [[6, 7], [21, 23]], charge: [3, 4], keys: [
    [0, { gd: 1 }],
    [3, { px: -44, py: -256, a1: -90, a2: -80, a3: -70, k1: -56, k2: -42, hd: 20, tw: 1.2, fg: 0, fA: 8, fR: .88, nA: 34, nR: .78, sA: 2, az: 140, aw: 30, lx: 120, rx: -172, face: 'headHard', ear: .8 }, 'out'],
    [4.6, { px: 0, a1: -76, a2: -60, a3: -46, tw: .6, nR: .9, sA: 12, az: 92, aw: 44, lx: 176, ly: -14, fA: 50 }],
    [6, { px: 48, py: -226, a1: -60, a2: -42, a3: -28, k1: -32, k2: -22, hd: 22, tw: -.2, nA: 44, nR: 1.02, sA: 14, az: 26, aw: 10, lx: 210, ly: 0, rx: -186, ra: 34, sp: .4, fA: 130, fR: .9 }],
    [8.5, { px: 54, tw: -1.2, nR: .98, az: -34, aw: -14, sp: 0, fA: 178, fR: .96 }],
    [12, { px: 48, nR: .86, az: -48, aw: -24 }],
    [16, { px: 4, py: -258, a1: -84, a2: -78, a3: -70, k1: -60, k2: -48, hd: 16, tw: -.9, nA: 40, nR: .78, az: -38, aw: -26, fA: 160, fR: .8 }],
    [19, { px: -46, py: -240, a1: -96, a2: -100, a3: -100, tw: .1, nR: .92, az: 76, aw: -34, fA: 90 }],
    [21, { px: -84, py: -226, a1: -104, a2: -118, a3: -126, k1: -108, k2: -92, hd: 10, tw: 1.2, nA: 44, nR: 1.03, sA: 10, az: 158, aw: 2, rx: -246, ra: 0, lx: 116, sp: .8, jw: .5, fA: 4, fR: .96 }],
    [23, { az: 180, aw: 18, sp: .6 }],
    [26, { px: -94, py: -220, nR: .96, az: 198, aw: 28, sp: 0 }],
    [35, { px: -90, py: -226, nR: .9, az: 202, aw: 26, jw: 0 }],
    [47, { px: -40, py: -296, a1: -88, a2: -80, a3: -72, k1: -62, k2: -52, hd: 16, nA: 40, nR: .74, sA: -30, az: 338, aw: 0, tw: .2, rx: -170, lx: 112, fA: 70, fR: .7 }],
    [58, { ...BRAME_REST, az: 360 }],
  ], trail: [{ pt: 'blade', t: [3.6, 9], w: 96, rate: 2.6 }, { pt: 'blade', t: [17.6, 25], w: 110, rate: 2.2 }], fx: [[3, 'charge', .7], [6, 'dust', 1], [21, 'dust', 1.3]] },

  // up throw: he drops his head under them and tosses
  uthrow: { len: 62, active: [[13, 17]], charge: [7, 10], boxes: [['antler', 130], ['antlerLow', 110]], keys: [
    [0, {}],
    [7, { px: -40, py: -286, a1: -80, a2: -52, a3: -30, k1: -4, k2: 24, hd: 66, ear: 1, tw: -.4, face: 'headHard', sy: .97 }, 'out'],
    [10, { py: -280, k2: 28, hd: 70 }],
    [12.4, { px: 0, py: -350, a1: -78, a2: -66, a3: -52, k1: -34, k2: -20, hd: 30, sy: 1.03, jw: .5 }, 'in2'],
    [15, { px: -6, py: -424, a1: -92, a2: -98, a3: -102, k1: -100, k2: -112, hd: -50, la: 40, lx: 34, ra: 42, rx: -96, sy: 1.05, jw: 1, tw: .3 }, 'lin'],
    [19, { px: -20, py: -414, a2: -104, a3: -112, k1: -116, k2: -132, hd: -72 }, 'out'],
    [27, { px: -34, py: -350, a1: -94, a2: -92, a3: -86, k1: -76, k2: -72, hd: -18, la: 0, lx: 40, rx: -92, ra: 0, sy: .985, jw: .2 }],
    [36, { py: -340, a3: -70, k1: -54, k2: -40, hd: 22, jw: 0 }],
    [62, { ...BRAME_REST }],
  ], trail: [{ pt: 'antler', t: [10.6, 18], w: 64 }, { pt: 'antlerLow', t: [10.8, 17], w: 40, ink: 1 }], fx: [[7, 'charge', 1, 'antler'], [14, 'dust', .9], [27, 'dust', 1]] },


  // neutral air: Rings. A cut across the front carries him round, and the blade comes back in one full ring at arm's length
  nair: { len: 48, air: true, active: [[6, 7], [15, 20]], keys: [
    [0, { ...BRAME_AIM }],
    [3.8, { px: -30, a1: -94, a2: -90, a3: -82, k1: -68, k2: -54, hd: 12, tw: 1.2, nA: 18, nR: .84, sA: -6, az: 134, aw: 32, fA: 0, fR: .92, lx: 84, ly: -140, la: 20, rx: -120, ry: -50, ra: 54 }, 'out'],
    [6, { px: 8, a1: -80, a2: -70, a3: -60, k1: -52, k2: -44, hd: 12, tw: -.1, nR: 1.02, sA: 4, az: 20, aw: 10, fA: 120, fR: .9, lx: 50, ly: -120 }],
    [8, { a1: -76, a2: -60, a3: -47, hd: 20, tw: -1.2, nR: .98, az: -46, aw: -14, fA: 176, fR: .96 }],
    [9.2, { yaw: 1 }],
    [10.2, { yaw: .5, nA: 36, fA: 184 }, 'lin'],
    [10.8, { yaw: -.5 }, 'lin'],
    [11.2, { yaw: -1, nR: .88, az: -158, aw: 6, a1: -90, a2: -88, a3: -85, hd: 8, lx: 40, ly: -170, la: 44, rx: -60, ry: -90, ra: 66, tw: .6 }, 'lin'],
    [12.8, { yaw: -1, az: -240, aw: 22, nA: 24 }, 'lin'],
    [13.3, { yaw: -.5 }, 'lin'],
    [13.8, { yaw: .5 }, 'lin'],
    [14.8, { yaw: 1, az: -326, aw: 18, px: 6, a1: -78, a2: -64, a3: -53, hd: 18, tw: .5, nR: 1.03, sA: 12, fA: 172, fR: 1, lx: 96, ly: -110, la: 10, rx: -140, ry: -70, ra: 60 }, 'lin'],
    [17, { yaw: 1, az: -392, aw: 4, tw: -1 }, 'lin'],
    [17.6, { yaw: 1 }, 'lin'],
    [18.2, { yaw: .5 }, 'lin'],
    [18.8, { yaw: -.5 }, 'lin'],
    [19.4, { yaw: -1, tw: .6 }, 'lin'],
    [20.2, { yaw: -1, az: -536, aw: -4 }, 'lin'],
    [21.4, { yaw: -1 }, 'lin'],
    [22.2, { yaw: -.5 }, 'lin'],
    [22.8, { yaw: .5 }, 'lin'],
    [23.4, { yaw: 1, az: -642, aw: -12, tw: .5 }, 'lin'],
    // Out of the spin with the arm wide open in front, the way a dancer stops.
    [28, { az: -706, aw: -20, nR: .98, sA: -8, tw: -.6, a1: -90, a2: -86, a3: -84, k1: -62, hd: 4, fA: 178, fR: .98, lx: 60, ly: -70, la: 26, rx: -150, ry: -60, ra: 66 }, 'out2'],
    [35, { az: -718, aw: -16, nR: .88, sA: -18, nA: 28, fA: 170 }],
    [48, { ...BRAME_AIR, az: -720, aw: 0 }],
  ], trail: [{ pt: 'blade', t: [4.2, 9.4], w: 74, rate: 3 }, { pt: 'blade', t: [13.4, 24], w: 100, rate: 2 }] },

  // forward air: Canopy. A quick cut straight down the front
  fair: { len: 38, air: true, active: [[7, 9]], keys: [
    [0, { ...BRAME_AIM }],
    [3.8, { px: -40, a1: -98, a2: -104, a3: -104, k1: -78, k2: -58, hd: 8, tw: 1.2, fg: 0, nA: -138, nR: .72, sA: -200, fA: 2, fR: .96, lx: 60, ly: -190, la: 30, rx: -80, ry: -40, ra: 60 }, 'out'],
    [5.6, { px: -10, a1: -90, a2: -88, a3: -82, k1: -62, k2: -48, tw: .8, nA: -104, nR: .9, sA: -176, fA: 40 }],
    [7, { px: 18, a1: -74, a2: -60, a3: -48, k1: -44, k2: -34, hd: 10, tw: 0, nA: -44, nR: 1.03, sA: -66, fA: 104, fR: .84, lx: 96, ly: -110, la: 0, rx: -140, ry: -90, ra: 76 }],
    [8, { nA: -8, nR: 1.05, sA: -6, tw: -.6 }],
    [9, { px: 36, a1: -64, a2: -44, a3: -28, k1: -32, k2: -24, hd: 20, tw: -1.1, nA: 20, nR: 1.02, sA: 38, fA: 172, fR: .96, lx: 60, ly: -70, la: 24, rx: -190, ry: -190, ra: 94 }],
    [11.5, { nA: 56, nR: .94, sA: 98, tw: -1.4, a3: -20, hd: 24, rx: -204, ry: -214, ra: 100 }],
    [15, { px: 38, nA: 82, nR: .84, sA: 138 }, 'out2'],
    [22, { px: 32, nA: 86, nR: .8, sA: 144, a3: -26, fA: 178, rx: -190, ry: -190, ra: 92 }],
    [30, { px: -4, a1: -78, a2: -64, a3: -52, k1: -46, k2: -38, hd: 18, tw: -.7, nA: 62, nR: .72, sA: 52, fA: 160, fR: .8, lx: 70, ly: -80, rx: -130, ry: -90, ra: 56 }],
    [38, { ...BRAME_AIR }],
  ], trail: [{ pt: 'blade', t: [5.2, 11.4], w: 100, rate: 2.4 }] },

  // back air: he turns on them, blade rising, and lands facing the other way
  bair: { len: 40, air: true, active: [[7, 11]], keys: [
    [0, { ...BRAME_AIM, sA: 314 }],
    [3, { px: -20, a1: -92, a2: -88, a3: -80, k1: -80, k2: -80, tw: -1, nA: 126, nR: .8, sA: 190, yaw: 1, fA: 30 }, 'out'],
    [5.4, { yaw: -1, nA: 96, nR: .94, sA: 112, k1: -58, k2: -48, tw: -.6 }, 'lin'],
    [8, { px: 14, a1: -78, a2: -66, a3: -54, k1: -42, k2: -34, hd: 10, tw: .6, nA: 6, nR: 1.02, sA: 2, fA: 150, fR: .92, ly: -110, ry: -80 }, 'lin'],
    [11, { px: 16, a3: -66, tw: 1.2, nA: -44, sA: -56 }, 'lin'],
    [16, { nA: -66, sA: -96, nR: .94, yaw: -1 }, 'out'],
    [40, { ...BRAME_AIR, yaw: -1 }],
  ], trail: [{ pt: 'blade', t: [5.8, 12.6], w: 104, rate: 2.2 }] },

  // up air: a full rainbow over the antlers
  uair: { len: 44, air: true, active: [[5, 10]], keys: [
    [0, { ...BRAME_AIM }],
    [2.6, { px: -14, a1: -72, a2: -48, a3: -32, k1: -36, k2: -34, hd: 14, tw: -1.1, fg: 0, nA: 78, nR: .7, sA: 84, fA: 184, fR: .84, lx: 90, ly: -200, la: 40, rx: -60, ry: -130, ra: 60 }, 'out'],
    [4, { a1: -82, a2: -68, a3: -56, k1: -52, nA: 26, nR: .88, sA: 54, tw: -.7 }],
    [5, { a1: -90, a2: -84, a3: -78, k1: -70, k2: -70, hd: -18, nA: -12, nR: 1, sA: 8, tw: -.3, fA: 120, ly: -120, ry: -20, la: 40, ra: 70 }],
    [6.2, { nA: -52, nR: 1.04, sA: -46, rot: -6 }],
    [7.5, { px: -24, a1: -96, a2: -104, a3: -106, k1: -96, k2: -98, hd: -38, nA: -84, nR: 1.05, sA: -98, tw: .3, fA: 60, rot: -14, lx: 130, ly: -120, la: -6 }],
    [8.8, { nA: -110, nR: 1.02, sA: -142 }],
    [10, { a2: -114, a3: -124, k1: -112, k2: -110, nA: -130, nR: .99, sA: -176, tw: 1.1, fA: 20, fR: .96, rot: -24, lx: 150, ly: -170, la: -20, rx: 20, ry: -50, ra: 20 }],
    [13, { nA: -152, nR: .94, sA: -212, hd: -26, rot: -28 }, 'out2'],
    [19, { a2: -108, a3: -116, k1: -98, hd: -16, nA: -156, nR: .88, sA: -218, rot: -20, fA: 14 }],
    [30, { px: -20, a1: -88, a2: -82, a3: -74, k1: -62, k2: -52, hd: 8, nA: -70, nR: .66, sA: -132, tw: .1, fA: 90, fR: .74, rot: -4, lx: 90, ly: -120, la: 14, rx: -80, ry: -40, ra: 40 }],
    [44, { ...BRAME_AIR, rot: 0 }],
  ], trail: [{ pt: 'blade', t: [3.8, 11.4], w: 104, rate: 2.2 }] },


  // down air: a scythe under his hooves; the middle of the arc sends them down
  dair: { len: 54, air: true, active: [[9, 13]], keys: [
    [0, { ...BRAME_AIM }],
    // Stretched out like a bow with both hands over his crown, then folded in two over the blow.
    [5, { px: -26, py: -404, a1: -96, a2: -104, a3: -106, k1: -78, k2: -52, hd: 26, tw: 1.1, fg: 1, nA: -100, nR: .92, sA: -172, lx: 60, ly: -40, la: 40, rx: -120, ry: -30, ra: 74 }, 'out'],
    [7.4, { px: -14, a1: -84, a2: -72, a3: -58, k1: -42, k2: -20, hd: 40, tw: .7, nA: -46, nR: .96, sA: -104, ly: -120, ry: -90 }],
    [9, { px: 0, py: -400, a1: -70, a2: -44, a3: -22, k1: -14, k2: 6, hd: 56, tw: 0, nA: 34, nR: 1.02, sA: 14, lx: 120, ly: -250, la: 30, rx: -150, ry: -210, ra: 84 }],
    [10, { nA: 62, nR: 1.04, sA: 56, sp: .5 }],
    [11, { nA: 84, nR: 1.04, sA: 94, sp: .6, tw: -.8 }],
    [12, { nA: 100, nR: 1.02, sA: 128 }],
    [13, { px: -14, nA: 114, nR: .98, sA: 158, sp: .3, tw: -1.3, k2: 14 }],
    [16, { nA: 132, nR: .9, sA: 204, sp: 0 }, 'out2'],
    [23, { nA: 136, nR: .86, sA: 212, hd: 48, k2: 4, lx: 110, ly: -220, rx: -160, ry: -190 }],
    [36, { px: -20, py: -386, a1: -82, a2: -66, a3: -54, k1: -44, k2: -34, hd: 22, nA: 104, nR: .74, sA: 262, tw: -.4, fg: .2, ly: -110, ry: -70, la: 20, ra: 48 }],
    [54, { ...BRAME_AIR, sA: 314 }],
  ], trail: [{ pt: 'blade', t: [7, 14.4], w: 112, rate: 2 }] },

  land: { len: 22, keys: [
    [0, { px: -30, py: -270, a1: -76, a2: -58, a3: -46, k1: -50, k2: -44, hd: 22, tw: -.4, pl: 0, gp: 0, fg: 0, nA: 60, nR: .84, sA: -20, fA: 160, fR: .84, lx: 124, rx: -150, ra: 10, sy: .98 }],
    // The legs take the fall, the chest arrives after them, and the arms last.
    [3, { px: -26, py: -218, a1: -70, hd: 26, sy: .96 }, 'out'], [5, { a2: -46, a3: -30, k1: -38, k2: -32, nA: 74, sA: 2, fA: 140 }],
    [12, { px: -34, py: -292, a1: -86, a2: -72, a3: -60, k1: -56, k2: -48, nA: 46, nR: .8, sA: -50, fA: 122, fR: .74, sy: 1, hd: 18 }, 'io'],
    [22, { ...BRAME_REST }],
  ], fx: [[0, 'dust', 1]] },

  // down special: The Oak Falls. Point first, all of him behind it
  oakfall: { len: 84, air: true, active: [[15, 27]], boxes: [['tip', 80], ['blade', 70]], keys: [
    [0, { py: -390, pl: 0, gp: .3, fo: -40, nA: 40, nR: .6, sA: 90, lx: 40, ly: -80, la: 30, rx: -50, ry: -60, ra: 40, my: 0, face: 'headHard' }],
    [9, { px: -30, py: -410, a1: -96, a2: -98, a3: -92, k1: -72, k2: -50, hd: 26, nA: -42, nR: .78, gp: .8, fo: -26, sA: 91, my: -120, lx: 30, ly: -160, la: 50, rx: -50, ry: -150, ra: 60 }, 'out'],
    [14, { my: -134, py: -404, nA: -30, a3: -86, hd: 34 }],
    [16, { px: -34, a1: -88, a2: -76, a3: -60, k1: -44, k2: -20, hd: 48, nA: 22, nR: .74, sA: 90, ly: -190, la: 64, lx: -60, rx: -130, ry: -200, ra: 80, jw: .7, wd: 0, plx: 128 }, 'in2'],
    [27, { my: 1000, pl: 0, plx: 128, sp: 0 }, 'in'],
    [27.5, { pl: 1, my: 1000 }, 'lin'],
    [30, { px: -50, py: -286, a1: -78, a2: -56, a3: -38, k1: -24, k2: -6, hd: 44, lx: 10, ly: 0, la: 0, rx: -130, ry: 0, ra: 24, sy: .97, jw: .2 }, 'out'],
    [44, { py: -282, a3: -36, hd: 40, jw: 0 }],
    [64, { px: -36, py: -340, a1: -88, a2: -78, a3: -66, k1: -50, k2: -40, hd: 22, lx: 24, rx: -110, ra: 0, sy: 1, plx: 128 }],
    [84, { ...BRAME_REST, my: 1000, plx: 128, mx: 0 }],
  ], trail: [{ pt: 'tip', t: [15, 27.2], w: 88, dry: .2 }], fx: [[27.3, 'dust', 2.4], [27.5, 'crack', 1.3]] },


  // up special: First Growth. He tears the sword out of the ground and it takes him with it
  growth: { len: 86, active: [[8, 13], [19, 23]], keys: [
    [0, { sA: 306 }],
    [6, { px: -40, py: -258, a1: -78, a2: -54, a3: -38, k1: -34, k2: -24, hd: 10, pl: 0, gp: 0, fo: -46, nA: 118, nR: .84, sA: 160, tw: -1, my: 0, sy: .96, face: 'headHard', ear: 1 }, 'out'],
    [8.2, { px: 0, py: -400, a1: -84, a2: -80, a3: -76, k1: -70, k2: -64, hd: -14, nA: 6, nR: 1, sA: 8, tw: .4, my: -110, lx: 40, ly: -10, la: 50, rx: -70, ry: 0, ra: 60, sy: 1.05, sp: .6, jw: .8 }, 'in2'],
    [13, { nA: -70, nR: 1, sA: -72, a2: -92, a3: -96, k1: -92, k2: -90, hd: -34, my: -420, lx: 30, ly: -90, la: 50, rx: -50, ry: -30, ra: 74, tw: 1, sp: .3 }, 'lin'],
    [16.5, { yaw: 1, nA: -82, sA: -92, my: -620 }],
    [18.2, { yaw: -1 }, 'lin'],
    [19.6, { yaw: -1, nA: -20, nR: 1, sA: -14, my: -740, sp: .7, lx: 60, ly: -190, rx: -20, ry: -150 }],
    [21.4, { yaw: 1, nA: 4, sA: 10, my: -830 }],
    [28, { my: -900, nA: -46, nR: .9, sA: -58, sp: 0, jw: 0, a1: -88, a2: -80, a3: -70, k1: -58, k2: -46, hd: 10, tw: 0, sy: 1 }, 'out2'],
    [44, { my: -560, nA: 30, sA: -44, hd: 22, lx: 50, ly: -100, la: 14, rx: -70, ry: -70, ra: 26, ear: 0 }, 'in2'],
    [58, { my: 0, py: -384, nA: 50, nR: .82, sA: -46, lx: 50, ly: 0, la: 0, rx: -90, ry: 0, ra: 0 }, 'lin'],
    [63, { py: -262, a1: -74, a2: -54, a3: -42, k1: -44, k2: -36, hd: 26, nA: 62, nR: .7, sA: -30, sy: .96 }, 'out'],
    [86, { ...BRAME_REST, my: 0 }],
  ], trail: [{ pt: 'blade', t: [6.6, 14], w: 104 }, { pt: 'blade', t: [17, 23.5], w: 84 }], fx: [[7, 'dust', 1.4], [58, 'dust', 1.5]] },

  // neutral special: The Bellow. What rutting stags do to a whole valley
  bellow: { len: 96, active: [[26, 46]], boxes: [['mouth', 300]], keys: [
    [0, {}],
    [10, { px: -44, py: -350, a1: -90, a2: -80, a3: -62, k1: -40, k2: -16, hd: 46, br: .985, ear: .4, fg: 0, nA: 80, nR: .8, sA: -30, fA: 60, fR: .7, face: 'headShut' }],
    [20, { nA: 70, sA: -70, fA: 40, px: -58, py: -388, a1: -98, a2: -104, a3: -104, k1: -96, k2: -88, hd: -6, br: 1.06, wd: 0 }],
    [24, { a3: -106, br: 1.07, hd: -10, jw: 0, face: 'headShut' }],
    [27, { px: -12, py: -352, a1: -84, a2: -72, a3: -58, k1: -42, k2: -36, hd: -32, br: 1.03, jw: 1, ear: 1, wd: .5, nA: 142, nR: .94, sA: -176, fA: 156, fR: .94, tw: .6, face: 'headHard' }, 'in2'],
    ...Array.from({ length: 11 }, (_, i) => [29 + i * 2, { hd: -31 + (i % 2 ? 1.6 : -1.6), jw: i % 2 ? .93 : 1, k2: -36 + (i % 2 ? 1.2 : -1.2) }]),
    [50, { py: -348, a3: -56, br: .985, jw: .9, hd: -24, wd: .3 }],
    [62, { px: -30, py: -346, a1: -90, a2: -82, a3: -66, k1: -50, k2: -30, hd: 30, jw: .12, ear: 0, wd: 0, br: 1 }],
    [96, { ...BRAME_REST }],
  ], fx: [[20, 'charge', 1], [27, 'roar', 1], [36, 'roar', 1]] },

  flinch: { len: 26, keys: [
    [0, { px: -104, py: -338, a1: -108, a2: -122, a3: -128, k1: -124, k2: -106, hd: -34, jw: .8, ear: 1, tw: .9, face: 'headPain', nA: 34, nR: .98, sA: 24, fA: -10, fR: .96, lx: 60, ly: -46, la: -14, rx: -190, ra: 0 }],
    [5, { px: -114, py: -330, a2: -118, a3: -120, k1: -112, k2: -90, hd: -20, nA: 42, sA: 34, fA: 14, ly: 0, la: 0 }],
    [14, { px: -74, py: -340, a1: -98, a2: -98, a3: -92, face: 'headHard', jw: .1, k1: -70, k2: -50, hd: 20, nA: 46, sA: 6 }],
    [26, { ...BRAME_REST }],
  ] },
  // thrown: the body leads, neck, arms and sword trail
  launch: { len: 80, lift: true, keys: [
    [0, { px: -20, py: -360, a1: -88, a2: -70, a3: -50, k1: -76, k2: -104, hd: -24, jw: .9, ear: 1, tw: .6, pl: 0, gp: 0, fg: 0, nA: -20, nR: .96, nB: 1, sA: -40, fA: -4, fR: .98, fH: 0, fh: 'open', lx: 120, ly: -110, la: -10, rx: 60, ry: -60, ra: 10, face: 'headPain', wd: 0 }],
    [14, { a2: -60, a3: -36, k1: -50, k2: -82, nA: -40, sA: -70, fA: -30, lx: 90, ly: -150, rx: 40, ry: -120, ra: 40 }],
    [40, { a2: -72, a3: -54, k1: -64, k2: -76, hd: -6, jw: .3, nA: -10, sA: -30, fA: 14, lx: 60, ly: -90, la: 20, rx: -20, ry: -110 }],
    [80, { hd: 4, nA: 10, sA: 0, fA: 30 }],
  ] },
  // flat on his back, then the sword goes over and into the ground, and he climbs it
  down: { len: 92, lift: true, keys: [
    [0, { px: -10, py: -96, a1: -166, a2: -178, a3: -186, k1: -190, k2: -176, hd: -78, tw: .3, pl: 0, gp: 0, fg: 0, fh: 'open', nA: -150, nR: .9, sA: -172, fA: -210, fR: .9, fH: 0, lx: 170, ly: -90, la: -30, rx: 120, ry: -30, ra: -10, face: 'headPain', jw: .6, ear: 1, plx: 200 }],
    [7, { py: -82, a2: -182, hd: -92, lx: 160, ly: 0, la: 0, rx: 90, ry: 0, ra: 0, jw: .2 }, 'out'],
    [22, { hd: -84, face: 'headShut', jw: 0, k2: -168 }],
    [30, { py: -84, a1: -164, a2: -170, a3: -166, k1: -156, k2: -130, hd: -46, face: 'headHard', nA: -120, sA: -140 }],
    [42, { px: -30, py: -104, a1: -122, a2: -96, a3: -74, k1: -56, k2: -34, hd: 14, nA: -46, nR: .92, sA: -50, fg: .4, fA: -40, fo: -40, lx: 130, rx: 0, tw: -.4 }, 'io'],
    [48, { px: -26, py: -140, a1: -96, a2: -64, a3: -44, k1: -30, k2: -12, hd: 32, nA: 30, nR: .9, sA: 62, pl: 0, plx: 200, fg: 1, rx: -80 }, 'in2'],
    [51, { pl: 1, sA: 96, gp: .4, fo: 0 }, 'lin'],
    [60, { px: -46, py: -170, a1: -78, a2: -56, a3: -46, k1: -36, k2: -18, hd: 34, lx: 90, rx: -170, ra: 50, sA: 97, gp: .8 }],
    [76, { px: -38, py: -318, a1: -88, a2: -74, a3: -62, k1: -48, k2: -36, hd: 24, lx: 50, rx: -124, ra: 16, sA: 92, tw: .3, ear: 0, gp: 1, fo: 25 }, 'io'],
    [92, { ...BRAME_REST, plx: 200 }],
  ], fx: [[1, 'dust', 1.3], [51, 'dust', .6]] },
};
// A blade out of the ground stays out until the last stretch before a key plants it again, or the ground would hold the
// hand back through the whole swing.
for (const { keys } of Object.values(BRAME_CLIPS)) keys.forEach(([, key], i) => {
  if (key.pl !== 1 || i === 0 || 'pl' in keys[i - 1][1]) return;
  const last = keys.slice(0, i).findLast(k => 'pl' in k[1]);
  if (last && last[1].pl === 0) keys[i - 1][1].pl = 0;
});
for (const o of [BRAME_BASE, ...Object.values(BRAME_CLIPS).flatMap(c => c.keys.map(k => k[1]))]) for (const p of ['sx', 'sy']) if (p in o) o[p] *= BRAME_SIZE;
