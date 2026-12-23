'use strict';
// Brame's scenes, added to the viewer's list. Same format as scenes.js.
SCENES_LIST.push(...(() => {
  const stand = (x, face = 1) => ({ t: 0, clip: 'idle', x, y: 0, face }), who = 'b', z = (v, x = 0, y = -400) => ({ x, y, zoom: v });
  const solo = (clip, at, x) => [stand(x), { t: at, clip }, { t: at + BRAME_CLIPS[clip].len, clip: 'idle', blend: 8 }];
  // a hop into an aerial, down to a landing; 'out' is his facing once back on the ground
  const hop = (clip, x, out = 1) => { const n = BRAME_CLIPS[clip].len; return [stand(x), { t: 12, clip: 'jump', move: [[0, 0, 0], [5, 0, 0], [17, 50, -430, 'out2']] }, { t: 29, clip, blend: 4, move: [[0, 0, 0], [9, 50, -50, 'out2'], [n, 190, 430, 'in2']] }, { t: 29 + n, clip: 'land', y: 0, face: out, blend: 3 }, { t: 51 + n, clip: 'idle', blend: 8 }]; };
  const hit = (t, to, dmg, kb, ang, pt = 'blade', ko) => ({ t, by: 'b', to, dmg, kb, ang, pt, ...(ko ? { ko } : {}) }), fly = (t, kb, ang, spin, w = 80, n = 26) => ({ t, clip: 'launch', blend: 0, launch: { kb, ang }, spin, trail: { w, for: n } });
  const hang = (x, y, t, face = -1) => ({ t: 0, clip: 'jump', off: 40, x, y, face, move: [[0, 0, -90], [t, 0, 0]] });
  return [
    { id: 'b.idle', name: 'Idle', move: 'idle', endless: true, len: 36000, actors: { b: [stand(-40)] }, cam: z(1.12, 0, -400) },
    { id: 'b.walk', name: 'Walk', move: 'walk', len: 250, actors: { b: [stand(-1000), { t: 20, clip: 'walk', vx: 11, blend: 12 }, { t: 220, clip: 'idle', blend: 16 }] }, cam: z(.76, 0, -460) },
    { id: 'b.run', name: 'Run', move: 'run', len: 130, actors: { b: [stand(-1450), { t: 14, clip: 'run', vx: 34, blend: 8 }, { t: 98, clip: 'idle', blend: 16 }] }, cam: z(.7, 0, -480) },
    { id: 'b.jump', name: 'Jump', move: 'jump', len: 110, actors: { b: solo('jump', 14, 0) }, cam: z(.7, 0, -700) },
    { id: 'b.jab', name: 'Jab', move: 'jab', len: 140, actors: { b: solo('jab', 16, -380), z: [stand(70, -1), { t: 21, clip: 'flinch', blend: 0 }, { t: 31, clip: 'flinch', blend: 0 }, fly(44, 110, -34, 9)] }, cam: z(.86, 40, -420), hits: [hit(21, 'z', 3, 26, -30), hit(31, 'z', 4, 30, 10), hit(44, 'z', 6, 95, -34, 'tip')] },
    { id: 'b.ftilt', name: 'Forward tilt', move: 'ftilt', len: 110, actors: { b: solo('ftilt', 16, -300), z: [stand(190, -1), fly(24.6, 105, -38, 9)] }, cam: z(.86, 60, -440), hits: [hit(24.6, 'z', 11, 105, -38)] },
    { id: 'b.utilt', name: 'Up tilt', move: 'utilt', len: 110, actors: { b: solo('utilt', 16, -60), z: [hang(60, -640, 24), fly(24, 90, -84, -7)] }, cam: z(.74, 0, -640), hits: [hit(24, 'z', 8, 90, -84)] },
    { id: 'b.dtilt', name: 'Down tilt', move: 'dtilt', len: 90, actors: { b: solo('dtilt', 16, -300), z: [stand(190, -1), fly(23, 70, -52, 5)] }, cam: z(.86, 40, -400), hits: [hit(23, 'z', 9, 70, -52, 'tip')] },
    { id: 'b.fsmash', name: 'Forward smash', title: 'Verdict', move: 'fsmash', len: 130, actors: { b: solo('fsmash', 16, -420), g: [stand(330, -1), fly(29.6, 205, -30, 13, 130, 40)] }, cam: z(.74, 40, -480), hits: [hit(29.6, 'g', 19, 205, -30, 'blade', true)] },
    { id: 'b.usmash', name: 'Up smash', title: 'Crown', move: 'usmash', len: 130, actors: { b: solo('usmash', 16, -40), z: [hang(10, -1090, 28), ...[28, 31, 33, 35].map(t => ({ t, clip: 'flinch', blend: 0, y: -1090 })), fly(38, 175, -87, -16)] }, cam: z(.56, 0, -880), hits: [hit(28, 'z', 1, 10, -90, 'tip'), hit(31, 'z', 2, 10, -90, 'tip'), hit(33, 'z', 2, 10, -90, 'tip'), hit(35, 'z', 2, 10, -90, 'tip'), hit(38, 'z', 10, 175, -87, 'tip')] },
    { id: 'b.dsmash', name: 'Down smash', title: 'Two Harvests', move: 'dsmash', len: 120, actors: { b: solo('dsmash', 16, 0), z: [stand(330, -1), fly(22, 120, -24, 11)], g: [stand(-600, 1), fly(37.4, 130, -152, -6)] }, cam: z(.7, -20, -460), hits: [hit(22, 'z', 11, 120, -24), hit(37.4, 'g', 16, 130, -152)] },
    { id: 'b.nair', name: 'Neutral air', title: 'Rings', move: 'nair', len: 120, actors: { b: hop('nair', -200) }, cam: z(.68, 0, -640) },
    { id: 'b.fair', name: 'Forward air', title: 'Canopy', move: 'fair', len: 110, actors: { b: hop('fair', -380), z: [hang(170, -560, 36.6), fly(36.6, 105, -36, 10)] }, cam: z(.68, 0, -640), hits: [hit(36.6, 'z', 11, 105, -36)] },
    { id: 'b.bair', name: 'Back air', move: 'bair', len: 115, actors: { b: hop('bair', 160, -1), z: [hang(-330, -560, 37.4, 1), fly(37.4, 125, -146, -11)] }, cam: z(.68, 0, -640), hits: [hit(37.4, 'z', 12, 125, -146)] },
    { id: 'b.uair', name: 'Up air', move: 'uair', len: 115, actors: { b: hop('uair', -120), z: [hang(20, -1130, 36), fly(36, 105, -82, -9)] }, cam: z(.6, 0, -800), hits: [hit(36, 'z', 11, 105, -82)] },
    { id: 'b.dair', name: 'Down air', title: 'Scythe', move: 'dair', len: 125, actors: { b: hop('dair', -160), z: [{ ...hang(10, -60, 40), clip: 'idle' }, { t: 40, clip: 'launch', blend: 0, launch: { kb: 95, ang: -80, bounce: 0 }, spin: 8 }] }, cam: z(.66, 0, -640), hits: [hit(40, 'z', 14, 95, -80)] },
    { id: 'b.bellow', name: 'Neutral special', title: 'The Bellow', move: 'bellow', len: 140, actors: { b: solo('bellow', 14, -160) }, cam: z(.82, 40, -440) },
    { id: 'b.rise', name: 'Up special', title: 'First Growth', move: 'growth', len: 140, actors: { b: solo('growth', 16, 0) }, cam: z(.6, 0, -820) },
    { id: 'b.oakfall', name: 'Down special', title: 'The Oak Falls', move: 'oakfall', len: 140, actors: { b: [{ t: 0, clip: 'jump', off: 26, x: -60, y: -1000, blend: 0, face: 1, move: [[0, 0, 0], [12, 0, 0]] }, { t: 12, clip: 'oakfall', y: -1000, blend: 6 }, { t: 100, clip: 'idle', y: 0, blend: 14 }] }, cam: z(.64, 0, -700) },
    { id: 'b.uthrow', name: 'Up throw', move: 'uthrow', len: 110, actors: { b: solo('uthrow', 16, -80), z: [hang(70, -470, 30.2), fly(30.2, 130, -86, -14)] }, cam: z(.7, 0, -680), hits: [hit(30.2, 'z', 7, 130, -86, 'antler')] },
    { id: 'b.hurt', name: 'Hit, launched, back up', move: 'launch', len: 230, actors: { b: [stand(260), { t: 20, clip: 'flinch', blend: 0 }, { t: 52, clip: 'launch', blend: 0, launch: { kb: 74, ang: -112, bounce: .3 }, spin: -2.2 }, { t: 91, clip: 'down', blend: 7 }, { t: 183, clip: 'idle', blend: 10 }], z: [stand(600, -1), { t: 16, clip: 'jab' }, { t: 74, clip: 'idle' }] }, cam: z(.66, 160, -500), hits: [{ t: 20, by: 'z', to: 'b', dmg: 4, kb: 30, ang: -170, pt: 'far' }, { t: 52, by: 'z', to: 'b', dmg: 12, kb: 74, ang: -112, pt: 'tail' }] },
  ].map(s => ({ who, ...s }));
})());
