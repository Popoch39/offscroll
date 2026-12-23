// Poses: world-space targets in body units; the rigs solve elbows and knees.
export const PELL = {
  idle: { pelvis: [-1, 47, 0], pelvisR: [52, 4, 0], chestR: [38, 8, -4], headR: [48, -2, 4],
    legL: { to: [15, 6, -7], pole: [1, 0, 0.2], toe: [1, 0, 0.1] }, legR: { to: [-15, 7, 6], pole: [0.8, 0, 0.8], toe: [0.75, 0, 0.65] },
    armL: { to: [26, 70, 0], pole: [0.2, -1, 0], palm: [0.2, 0.1, 1], dir: [0.3, 1, 0], hand: 'two' }, armR: { to: [-10, 55, 20], pole: [-1, -0.2, 0.3], dir: [1, -0.2, 0.5], palm: [0.2, 1, 0.2], hand: 'grip', reel: 1 },
    braid: [[-20, 108, -8], [-36, 98, -10], [-46, 82, -8], [-62, 82, -4]], sash: [[[-22, 48, 8], [-34, 42, 6]], [[-18, 42, 12], [-27, 32, 10]]],
    kite: { o: [-19, 68, -20], R: [14, 0, 18], s: 0.92 }, face: { mouth: 'grin', angry: 0.6 } },
  fsmash: { pelvis: [2, 38, 0], pelvisR: [70, 14, 0], chestR: [48, 26, -8], headR: [66, -4, 0],
    legL: { to: [30, 6, -6], pole: [1, 0.4, 0], toe: [1, 0, 0] }, legR: { to: [-40, 8, 6], pole: [0.2, -1, 0.5], toe: [0.8, -0.35, 0.4] },
    armL: { to: [-10, 74, -16], pole: [-1, -0.4, 0], hand: 'open', palm: [0, 0, 1] }, armR: { to: [44, 60, 12], pole: [0, -1, 0.6], dir: [1, 0.1, 0], palm: [0, 0, -1], hand: 'grip' },
    braid: [[-14, 88, -10], [-34, 90, -10], [-48, 80, -8], [-62, 84, -4]], sash: [[[-24, 42, 8], [-38, 46, 6]], [[-22, 36, 12], [-36, 34, 10]]],
    kite: { o: [70, 62, 8], R: [10, 0, -68], s: 0.95 }, face: { mouth: 'shout', angry: 1 } },
  dair: { pelvis: [-9, 68, 0], pelvisR: [62, 18, 0], chestR: [44, 26, -6], headR: [52, 22, 0],
    legL: { to: [15, 45, -5], pole: [1, 0.7, 0], toe: [0.75, -0.65, 0] }, legR: { to: [-5, 40, 9], pole: [1, 0.2, 0.7], toe: [0.6, -0.75, 0.3] },
    armL: { to: [30, 98, -6], pole: [1, -0.6, 0], hand: 'open', palm: [0.3, 0, 1] }, armR: { to: [-24, 112, 10], pole: [-1, -0.4, 0.3], hand: 'open', palm: [0.3, 0, -1] },
    braid: [[-12, 128, -8], [-22, 142, -8], [-16, 156, -6], [-26, 172, -4]], sash: [[[-24, 78, 8], [-32, 94, 6]], [[-28, 70, 10], [-40, 82, 8]]],
    kite: { o: [8, 25, 1], R: [20, 0, 172], s: 0.86, fold: 0.62 }, face: { mouth: 'grin', angry: 1 } },
  upb: { pelvis: [-2, 50, 0], pelvisR: [54, -10, -6], chestR: [40, -6, 2], headR: [44, -24, 2],
    legL: { to: [10, 24, -5], pole: [1, 0.4, 0], toe: [0.4, -0.9, 0] }, legR: { to: [-22, 8, 6], pole: [1, 0.3, 0.6], toe: [-0.1, -1, 0.2] },
    armL: { to: [12, 104, -2], pole: [1, 0, 0], dir: [0.1, 1, 0], palm: [0, 0, -1], hand: 'grip' }, armR: { to: [-10, 102, 8], pole: [-1, 0, 0.4], dir: [0.1, 1, 0], palm: [0, 0, -1], hand: 'grip' },
    braid: [[-16, 86, -10], [-24, 66, -10], [-34, 48, -8], [-32, 26, -4]], sash: [[[-16, 44, 8], [-22, 28, 6]], [[-10, 38, 12], [-12, 22, 10]]],
    kite: { o: [9, 149, 4], R: [6, -30, -12], s: 1.05 }, face: { mouth: 'grin', angry: 0.2 } },
};

export const BOURDON = {
  idle: { pelvis: [-22, 41, 0], pelvisR: [52, 8, 0], spine: [11, 36, 2], chestR: [44, 14, 0], neck: [27, 13, 16], headR: [50, 8, 4], flow: [-0.05, 0, 0],
    legL: { to: [2, 9, -12], pole: [1, 0, 0.3], toe: [1, 0, 0.1] }, legR: { to: [-38, 9, 14], pole: [0.7, 0, 0.8], toe: [0.75, 0, 0.7] },
    armL: { to: [-6, 44, -34], pole: [-1, 0, 0], hand: 'fist' }, armR: { shrug: [12, -3, 6], to: [41, 63, 36], pole: [-0.2, -1, 0.6], dir: [0.9, -0.45, 0], palm: [-0.4, -0.5, -0.8], hand: 'grip', bell: [0.1, -1, 0.0], bellScale: 1.0 }, hum: 1 },
  fsmash: { pelvis: [-6, 36, 0], pelvisR: [62, 12, 0], spine: [18, 35, 2], chestR: [38, 20, -8], neck: [27, 17, 12], headR: [58, 0, 4], flow: [-0.7, 0.15, 0], mouth: 'roar', lid: 0.2,
    legL: { to: [30, 9, -12], pole: [1, 0.2, 0.2], toe: [1, 0, 0.1] }, legR: { to: [-42, 9, 14], pole: [0.4, 0, 0.8], toe: [0.85, 0, 0.5] },
    armL: { to: [-34, 74, -30], pole: [-1, -0.3, 0], hand: 'claw' }, armR: { to: [54, 50, 36], pole: [0, -1, 0.6], dir: [1, 0, 0], palm: [0, -0.3, -1], hand: 'grip', bell: [1, 0.02, 0.16], clap: [10, 2] }, hum: 3 },
  dair: { pelvis: [-14, 74, 0], pelvisR: [58, 38, 0], spine: [20, 28, 2], chestR: [46, 52, -4], neck: [24, -2, 12], headR: [54, 38, 0], flow: [0, 0.9, 0], mouth: 'roar', lid: 0.2,
    legL: { to: [-14, 48, -14], pole: [1, 0.4, 0], toe: [0.2, -1, 0], up: [1, 0.2, 0] }, legR: { to: [-40, 52, 14], pole: [0.8, -0.3, 0.6], toe: [-0.3, -1, 0], up: [1, 0, 0] },
    armL: { to: [36, 66, -8], pole: [1, 0, -0.6], dir: [-0.2, -1, 0.2], palm: [-0.5, 0, 0.8], hand: 'claw' }, armR: { to: [14, 62, 40], pole: [-1, 0, 0.6], dir: [0.1, -1, 0], palm: [0.7, 0, 0.6], hand: 'grip', bell: [0.05, -1, 0.1] }, hum: 2 },
  upb: { pelvis: [-10, 42, 0], pelvisR: [50, -8, -8], spine: [6, 35, 2], chestR: [40, -14, -6], neck: [22, 14, 14], headR: [46, -26, 0], flow: [-0.2, -0.7, 0], lid: 0, 
    legL: { to: [8, 13, -12], pole: [1, 0.3, 0.2], toe: [0.5, -0.9, 0], up: [0.9, 0.5, 0] }, legR: { to: [-34, 10, 12], pole: [0.8, 0, 0.7], toe: [-0.1, -1, 0.2], up: [1, 0, 0.3] },
    armL: { to: [46, 96, -10], pole: [1, -0.6, 0], dir: [0.1, 1, 0], palm: [-0.5, 0, 0.8], hand: 'claw' }, armR: { to: [-10, 126, 26], pole: [-1, 0, 0.4], dir: [0.1, 1, 0], palm: [0.3, 0, 1], hand: 'grip', bell: [0.22, 1, 0.12], clap: [4, 0] }, hum: 2 },
};

PELL.hero = { pelvis: [0, 58, 0], pelvisR: [38, 6, -6], chestR: [22, 6, -12], headR: [26, 2, -6],
  legL: { to: [25, 32, 2], pole: [0.8, 1, 0.3], toe: [0.75, -0.65, 0.2] }, legR: { to: [-32, 20, 4], pole: [0.6, -0.6, 0.8], toe: [-0.45, -0.85, 0.25] },
  armL: { to: [36, 92, 16], pole: [0.2, -1, 0.2], dir: [0.6, 0.8, 0.1], palm: [-0.2, 0.0, -1], hand: 'two', hs: 1.4 }, armR: { to: [-30, 98, 12], pole: [-0.6, -1, 0.2], dir: [-0.35, 0.9, 0.2], palm: [0.5, 0.2, -0.8], hand: 'grip', hs: 1.3 },
  braid: [[-20, 104, -14], [-38, 92, -14], [-46, 74, -10], [-54, 58, -6], [-66, 58, -4]], sash: [[[-22, 58, 8], [-38, 50, 8], [-50, 54, 6]], [[-18, 50, 12], [-30, 38, 12], [-42, 38, 10]]],
  kite: { o: [-34, 132, -34], R: [12, -10, 24], s: 1.25 }, face: { mouth: 'grin', angry: 0.5, look: [0.1, 0] }, hipReel: 1, sway: [-1.5, 0.6, 0] };
BOURDON.hero = { pelvis: [0, 42, 0], pelvisR: [20, 4, 3], spine: [4, 38, 4], chestR: [16, 10, -8], neck: [20, 6, 30], headR: [9, 10, -5], flow: [0.12, 0, 0], lid: 0.3,
  legL: { to: [28, 9, 2], pole: [0.6, 0, 1], toe: [0.65, 0, 1] }, legR: { to: [-24, 9, 8], pole: [-0.5, 0, 1], toe: [-0.4, 0, 1] },
  armL: { to: [56, 50, 20], pole: [1, 0, -0.2], dir: [0.45, -0.85, 0.3], palm: [-0.75, -0.3, -0.6], hand: 'claw' }, armR: { to: [-44, 104, 14], pole: [-1, -0.6, 0.2], dir: [-0.1, 1, 0.1], palm: [0.3, 0, 1], hand: 'grip', bell: [-0.3, 0.87, 0.4], bellFace: [0.95, 0.2, 0.75], bellScale: 1.2, clap: [-3, 4] }, hum: 2 };

// Launched: hips lead, everything else trails toward the hit. Drawn facing right, flipped in play.
BOURDON.hurt = { pelvis: [-4, 52, 0], pelvisR: [52, -26, 0], spine: [-10, 34, 2], chestR: [44, -34, 6], neck: [18, 20, 14], headR: [46, -24, 10], flow: [0.85, 0.1, 0], mouth: 'roar', lid: -0.25,
  legL: { to: [44, 34, -8], pole: [0.2, 1, 0], toe: [0.7, 0.7, 0], up: [-0.7, 0.7, 0] }, legR: { to: [28, 14, 18], pole: [0.6, 0.8, 0.5], toe: [0.85, 0.35, 0.3], up: [-0.4, 0.9, 0] },
  armL: { to: [38, 116, -22], pole: [0, 1, 0], dir: [0.8, 0.6, 0], palm: [-0.4, 0.5, 0.8], hand: 'open' }, armR: { to: [40, 74, 40], pole: [0, -1, 0.3], dir: [1, -0.1, 0], palm: [0, 0, -1], hand: 'grip', bell: [0.86, -0.42, 0.22], bellScale: 0.98, clap: [6, 3] }, hum: 0 };
