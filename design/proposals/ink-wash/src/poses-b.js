'use strict';
// Pose data for Ghanta. Angles in degrees: 0 = right, 90 = down, -90 = up.
const GHANTA_POSES = {
  idle: {
    pelvis: [-70, -335], body: -68, head: [225, -650], headAng: 22,
    legN: { at: [-170, -32], ang: 0 }, legF: { at: [90, -32], ang: 0 },
    armN: { at: [170, -372], bend: 1, hand: { ang: -8 } }, armF: { at: [300, -300], bend: 1, hand: { ang: 50 } },
    bell: { at: [372, -298], ang: 90, via: [[330, -372]], mouth: .22 }, tail: 112,
  },
  hero: {
    pelvis: [-60, -330], body: -52, head: [330, -590], headAng: 26, open: .5, cape: 26, wrapSwing: -46, tail: 160,
    legN: { at: [-250, -32], ang: 0 }, legF: { at: [150, -32], ang: 0 },
    armN: { at: [-250, -770], bend: -1, hand: { ang: 10 } }, armF: { at: [520, -430], bend: 1, hand: { type: 'open', ang: -18 } },
    bell: { at: [-390, -960], ang: -128, via: [[-330, -870]], mouth: .5, size: 1.2 },
    order: ['tail', 'armF', 'legF', 'torso', 'legN', 'wrap', 'cape', 'armN', 'mantle', 'head', 'bell'],
  },
  fsmash: {
    pelvis: [-90, -300], body: -34, head: [282, -566], headAng: 8, open: 1, cape: 42, wrapSwing: -60, tail: 175,
    legN: { at: [-330, -32], ang: 0 }, legF: { at: [130, -32], ang: 0 },
    armN: { at: [530, -330], bend: 1, hand: { ang: 2 } }, armF: { at: [440, -318], bend: 1, hand: { ang: 4 } },
    bell: { at: [712, -332], ang: 2, mouth: .55, size: 1.2, shade: 1 },
  },
  dair: {
    pelvis: [-40, -500], body: -74, head: [210, -790], headAng: 52, open: .6, cape: 74, wrapSwing: -40, tail: -120,
    legN: { at: [-76, -300], ang: 6 }, legF: { at: [78, -300], ang: 0 },
    armN: { at: [140, -480], bend: 1, hand: { ang: 40 } }, armF: { at: [230, -500], bend: 1, hand: { ang: 60 } },
    bell: { at: [30, -262], ang: 90, mouth: .3, size: 1.22, rope: 1, via: [[150, -350]] },
    order: ['tail', 'armF', 'bell0', 'legF', 'torso', 'legN', 'wrap', 'cape', 'armN', 'mantle', 'head', 'rope'],
  },
  upb: {
    pelvis: [-70, -300], body: -78, head: [214, -606], headAng: 17, open: .35, cape: -16, wrapSwing: -30, tail: 96,
    legN: { at: [-190, 30], ang: 50 }, legF: { at: [40, 0], ang: 40 },
    armN: { at: [84, -950], bend: -1, hand: { ang: 0 } }, armF: { at: [150, -910], bend: 1, hand: { ang: 0 } },
    bell: { at: [128, -1130], ang: -86, mouth: .35, size: .95, via: [] },
    order: ['tail', 'legF', 'torso', 'legN', 'wrap', 'cape', 'armF', 'armN', 'mantle', 'bell', 'head'],
  },
  hurt: {
    pelvis: [-20, -420], body: -128, head: [-150, -760], headAng: -40, open: 1, cape: -40, wrapSwing: 40, tail: 40,
    legN: { at: [160, -200], ang: -50 }, legF: { at: [250, -330], ang: -60 },
    armN: { at: [170, -640], bend: 1, hand: { type: 'open', ang: 10 } }, armF: { at: [110, -790], bend: 1, hand: { ang: 0 } },
    bell: { from: 'F', at: [330, -820], ang: 12, mouth: .45, size: .95 },
    order: ['tail', 'armF', 'legF', 'torso', 'legN', 'wrap', 'cape', 'head', 'armN', 'mantle', 'bell'],
  },
};
