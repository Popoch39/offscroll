'use strict';
// Pose data for Sabet. Angles in degrees: 0 = right, 90 = down, -90 = up.
const SABET_POSES = {
  idle: {
    hip: [-30, -500], body: -68, head: [118, -872], headAng: 4, lid: .4,
    legN: { at: [-70, -12], ang: 2, spread: 13 }, legF: { at: [148, -190], ang: 52, spread: 20, curl: .5 },
    wingN: { at: [18, -478], bend: 1, fan: [104, 150], len: [150, 235], sec: [112, 128], secL: [90, 150], fb: 14, sb: 14 },
    wingF: { at: [270, -640], bend: 1, fan: [-60, 20], len: [90, 130], sec: [110, 80], secL: [90, 100] },
    crest: { ang: 196, spread: 30, bend: 26 }, tail: { ang: 150, bend: 12 }, sash: { ang: 128, bend: 24, seal: 88 },
  },
  hero: {
    hip: [-40, -512], body: -112, head: [-52, -930], headAng: -8, lid: .5, open: .0, nk1: 60,
    legN: { at: [352, -900], ang: -62, spread: 40, curl: .25, bend: 1 }, legF: { at: [-78, -14], ang: 0, spread: 14 },
    wingN: { at: [-330, -560], bend: -1, fan: [120, 196], len: [230, 300], sec: [92, 120], secL: [130, 200], fb: 14, sb: 12, fw: 17 },
    wingF: { at: [60, -760], bend: -1, fan: [-100, -20], len: [200, 270], sec: [40, 0], secL: [100, 130], fb: -10, sb: -8 },
    crest: { ang: 212, spread: 36, bend: -22, len: 240 }, tail: { ang: 136, bend: -16, len: 1.35 }, sash: { ang: 150, bend: -30, seal: 100, len: 330 },
  },
  fsmash: {
    hip: [-90, -492], body: -128, head: [-178, -872], headAng: 6, lid: .55, open: .7, nk1: 58,
    legN: { at: [474, -560], ang: -8, spread: 44, curl: .1, bend: -1, size: 1.25 }, legF: { at: [-150, -14], ang: 0, spread: 14 },
    wingN: { at: [-400, -560], bend: -1, fan: [150, 214], len: [190, 260], sec: [100, 140], secL: [110, 170], fb: 12, sb: 12, fw: 16 },
    wingF: { at: [40, -790], bend: -1, fan: [-84, -14], len: [150, 210], sec: [40, 0], secL: [90, 110], fb: -10, sb: -8 },
    crest: { ang: 206, spread: 32, bend: -16, len: 230 }, tail: { ang: 140, bend: -18, len: 1.1 }, sash: { ang: 172, bend: -22, seal: 118, len: 290 },
  },
  dair: {
    hip: [-6, -584], body: -84, head: [116, -896], headAng: 36, lid: .5, open: .8, nk1: 40,
    legN: { at: [46, -14], ang: 84, spread: 42, curl: .15, bend: 1, size: 1.25 }, legF: { at: [-150, -330], ang: 120, spread: 26, curl: .6, bend: 1 },
    wingN: { at: [-176, -924], bend: 1, fan: [-148, -82], len: [220, 280], sec: [186, 210], secL: [130, 180], fb: -12, sb: -12, fw: 16 },
    wingF: { at: [260, -884], bend: -1, fan: [-88, -22], len: [190, 250], sec: [-20, -50], secL: [110, 150], fb: 12, sb: 10 },
    crest: { ang: 246, spread: 40, bend: -14, len: 225 }, tail: { ang: 236, bend: 22 }, sash: { ang: 226, bend: 28, seal: 262 },
  },
  upb: {
    hip: [-60, -420], body: -64, head: [142, -810], headAng: -58, lid: .4, open: .5, nk1: 74, nk2: [-52, 34],
    legN: { at: [-250, 96], ang: 116, spread: 16, curl: .3, bend: 1 }, legF: { at: [30, -60], ang: 96, spread: 22, curl: .5, bend: 1 },
    wingN: { at: [-150, -640], bend: 1, fan: [112, 170], len: [220, 290], sec: [100, 124], secL: [120, 180], fb: 16, sb: 14, fw: 16 },
    wingF: { at: [276, -800], bend: 1, fan: [-84, -8], len: [190, 260], sec: [60, 20], secL: [110, 150], fb: 14, sb: 10 },
    crest: { ang: 176, spread: 36, bend: -30, len: 230 }, tail: { ang: 118, bend: -8, len: 1.15 }, sash: { ang: 128, bend: -26, seal: 104 },
  },
};
