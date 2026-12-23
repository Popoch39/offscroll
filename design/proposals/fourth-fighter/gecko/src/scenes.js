'use strict';
// Vellum's scenes, played by the living-ink timeline with a few marks of his own.
Object.assign(DEFS, { v: () => VELLUM_DEF, m: () => MOULT_DEF, t: () => LEAF_DEF }); for (let i = 1; i <= 6; i++) DEFS['m' + i] = () => MOULT_DEF;

class GeckoScene extends Scene {
  event(A, e) {
    const fx = this.fx, at = pt => this.world(A, A.rig.points(A.J, 1)[pt]);
    if (e.k === 'print') { const p = at(e.pt), s = e.v; fx.stains.push({ x: p[0], y: p[1], w: 24 * s, h: 24 * s, pig: 3, ink: 0, t: 0, L: 1.5 }); for (let i = 0; i < 5; i++) { const q = polar(p, (i - 2) * 46 + A.pose.rot, 56 * s); fx.stains.push({ x: q[0], y: q[1], w: 17 * s, h: 17 * s, pig: 3, ink: 0, t: 0, L: 1.7 }); } this.sound('step', .6); }
    else if (e.k === 'tear') { const p = [A.x - 20 * A.face, A.y - 330]; fx.flash.push({ x: p[0], y: p[1], s: 2.1, t: 0, L: .13, a: 40 }); fx.ring(p[0], p[1], 40, 330, 13, 90, .5, 3, 1, .36); fx.spray(p[0], p[1], -110, 18, 1500, 50, 9, 3, 0); this.sound('cut', .7); }
    else if (e.k === 'snap') { const p = at('body'); fx.spray(p[0], p[1], -60, 12, 1200, 50, 10, 3, 0); this.sound('hit', .2, 'z'); }
    else if (e.k === 'plate') { const p = at('near'); fx.ring(p[0], p[1], 40, 240, 20, 0, .3, 3, 0, .34); fx.shake(0, 1700); }
    else super.event(A, e);
  }
  // Lines drawn by nobody: the thread that pulls the two bodies past each other.
  step() {
    super.step(); for (const m of this.spec.marks || []) { if (this.F < m.t || this.Fp >= m.t || this.Fp === this.F) continue;
      if (m.k === 'thread') for (const s of [1, -1]) { const T = this.fx.trail({ w: 24, pig: 3, ink: s > 0 ? 0 : 1, dry: .1, rate: 2.4 }); for (let i = 0; i <= 24; i++) { const u = s > 0 ? i / 24 : 1 - i / 24; T.rows.push(lerp(m.x0, m.x1, u), m.y - s * Math.sin(Math.PI * u) * 90, this.X - (1 - i / 24) * .03); } T.live = false; T.end = this.X; }
      if (m.k === 'puff') { this.fx.flash.push({ x: m.x, y: m.y, s: m.s || 1.8, t: 0, L: .12, a: this.fx.rnd(0, 360) }); this.fx.ring(m.x, m.y, 50, 300, 12, 90, .5, 3, 1, .32); this.sound('whoosh', .8); }
      if (m.k === 'clap') { this.fx.ring(m.x, m.y, 60, 760, 40, 0, .22, 3, 0, .55); this.fx.ring(m.x, m.y, 60, 560, 22, 0, .3, 3, 1, .45); this.fx.shake(90, 5000); }
    }
  }
  boxes(R, A, F) { if (A.pose.vis < .5) return; super.boxes(R, A, F); }
}

const GECKO_SCENES = (() => {
  const stand = (x, face = 1, clip = 'idle') => ({ t: 0, clip, x, y: 0, face }), z = (zoom, x = 0, y = -400) => ({ x, y, zoom }), len = c => VELLUM_CLIPS[c].len;
  const solo = (clip, at, x) => [stand(x), { t: at, clip }, { t: at + len(clip), clip: 'idle', blend: 10 }];
  const hop = (clip, x) => { const n = len(clip); return [stand(x), { t: 12, clip: 'jump', move: [[0, 0, 0], [4, 0, 0], [16, 50, -400, 'out2']] }, { t: 28, clip, blend: 4, move: [[0, 0, 0], [9, 50, -40, 'out2'], [n, 180, 400, 'in2']] }, { t: 28 + n, clip: 'land', y: 0, blend: 3 }, { t: 48 + n, clip: 'idle', blend: 8 }]; };
  const hit = (t, by, to, dmg, kb, ang, pt, o = {}) => ({ t, by, to, dmg, kb, ang, pt, ...o }), fly = (t, kb, ang, spin, o = {}) => ({ t, clip: 'launch', blend: 0, launch: { kb, ang, bounce: .3 }, spin, trail: { w: 90, for: 26 }, ...o });
  const hang = (x, y, t, face = -1) => ({ t: 0, clip: 'jump', off: 40, x, y, face, move: [[0, 0, -90], [t, 0, 0]] });
  // He is painted last, so a palm that lands stays in front of its victim.
  const front = s => { if (s.id === 'final') return s; const { v, ...rest } = s.actors; return { ...s, actors: { ...rest, v } }; };
  // The moult's half of a copied blow comes 14 ticks after his.
  return [
    { id: 'idle', name: 'Idle', move: 'idle', endless: true, len: 36000, actors: { v: [stand(-20)] }, cam: z(1.25, 0, -290) },
    { id: 'run', name: 'Run', move: 'run', len: 130, actors: { v: [stand(-1400), { t: 14, clip: 'run', vx: 38, blend: 7 }, { t: 88, clip: 'land', off: 2, blend: 8, move: [[0, 0, 0], [18, 150, 0, 'out2']] }, { t: 106, clip: 'idle', blend: 10 }] }, cam: z(.72, 0, -400) },
    { id: 'jump', name: 'Jump', move: 'jump', len: 110, actors: { v: solo('jump', 14, 0) }, cam: z(.74, 0, -560) },
    { id: 'ftilt', name: 'Forward tilt', title: 'Paste', move: 'ftilt', len: 100, actors: { v: solo('ftilt', 16, -260), z: [stand(350, -1), fly(23, 96, -34, 8)] }, cam: z(.92, 60, -380), hits: [hit(23, 'v', 'z', 7, 84, -30, 'near')] },
    { id: 'utilt', name: 'Up tilt', title: 'Bookmark', move: 'utilt', len: 100, actors: { v: solo('utilt', 16, 0), z: [hang(20, -560, 24.4), fly(24.4, 92, -86, -7)] }, cam: z(.76, 0, -600), hits: [hit(24.4, 'v', 'z', 6, 84, -86, 'tail')] },
    { id: 'fsmash', name: 'Forward smash', title: 'Hard Press', move: 'fsmash', len: 120, actors: { v: solo('fsmash', 16, -420), z: [stand(370, -1), fly(32, 165, -34, 13, { trail: { w: 100, for: 40 } })] }, cam: z(.78, 60, -440), hits: [hit(32, 'v', 'z', 12, 165, -34, 'near')] },
    { id: 'usmash', name: 'Up smash', title: 'Fly Leaf', move: 'usmash', len: 120, actors: { v: solo('usmash', 16, -80), z: [hang(80, -640, 27), fly(27, 165, -84, -14, { trail: { w: 100, for: 40 } })] }, cam: z(.64, 40, -720), hits: [hit(27, 'v', 'z', 12, 165, -84, 'tail')] },
    { id: 'dsmash', name: 'Down smash', title: 'Blot', move: 'dsmash', len: 110, actors: { v: solo('dsmash', 16, 0), z: [stand(450, -1), fly(22.6, 120, -30, 11)], g: [stand(-600, 1), fly(30, 105, -148, -5)] }, cam: z(.72, -20, -430), hits: [hit(22.6, 'v', 'z', 10, 120, -30, 'foot'), hit(30, 'v', 'g', 10, 105, -148, 'foot')] },
    { id: 'nair', name: 'Neutral air', title: 'Watermark', move: 'nair', len: 105, actors: { v: hop('nair', -160), z: [hang(385, -500, 33), fly(33, 88, -40, 8)] }, cam: z(.76, 40, -560), hits: [hit(33, 'v', 'z', 8, 84, -40, 'far')] },
    { id: 'fair', name: 'Forward air', title: 'Dog-Ear', move: 'fair', len: 105, actors: { v: hop('fair', -220), z: [hang(330, -470, 38), fly(38, 105, -26, 10)] }, cam: z(.72, 60, -580), hits: [hit(38, 'v', 'z', 9, 100, -26, 'tail')] },

    { id: 'shed', name: 'Down special', title: 'Second Skin', move: 'shed', len: 215, copy: 1,
      actors: { m: [{ t: 0, clip: 'gone', x: 340, y: 0, face: 1 }, { t: 23.4, clip: 'born', blend: 0 }, { t: 49, clip: 'shell', blend: 6 }, { t: 90, clip: 'ftilt', blend: 3 }, { t: 124, clip: 'shell', blend: 8 }, { t: 150, clip: 'tradeOut', blend: 3 }, { t: 155, clip: 'tradeIn', x: -360, blend: 0 }, { t: 164, clip: 'shell', blend: 10 }],
        v: [stand(340), { t: 14, clip: 'shed' }, { t: 54, clip: 'idle', blend: 6 }, { t: 76, clip: 'ftilt' }, { t: 110, clip: 'idle', blend: 8 }, { t: 150, clip: 'tradeOut', blend: 3 }, { t: 155, clip: 'tradeIn', x: 340, blend: 0 }, { t: 181, clip: 'idle', blend: 8 }] },
      marks: [{ t: 154.8, k: 'thread', x0: -360, x1: 340, y: -300 }], cam: z(.86, 40, -370) },
    { id: 'close', name: 'Side special', title: 'Close the Book', move: 'close', len: 150, copy: 1,
      actors: { g: [stand(60, -1), { t: 41, clip: 'flinch', blend: 0 }, fly(42.4, 190, -82, 9, { trail: { w: 140, for: 44 } })],
        m: [{ t: 0, clip: 'shell', x: 1000, y: 0, face: -1 }, { t: 20, clip: 'close', blend: 4, move: [[0, 0, 0], [12, 0, 0], [16, -210, -60, 'in2'], [21, -490, -20, 'lin'], [28, -520, 0, 'out2'], [52, -520, 0]] }, { t: 52, clip: 'crumble', blend: 6 }, { t: 86, clip: 'gone', blend: 0 }],
        v: [stand(-900), { t: 20, clip: 'close', move: [[0, 0, 0], [12, 0, 0], [16, 220, -60, 'in2'], [21, 510, -20, 'lin'], [28, 540, 0, 'out2'], [52, 540, 0]] }, { t: 72, clip: 'idle', blend: 10 }] },
      hits: [hit(41, 'v', 'g', 7, 60, 0, 'near', { at: [40, -330] }), hit(42.4, 'v', 'g', 9, 190, -82, 'near', { at: [60, -360], lagx: 1.3 })], marks: [{ t: 42.2, k: 'clap', x: 60, y: -350 }], cam: z(.68, 50, -520) },
    { id: 'tail', name: 'Neutral special', title: 'Loose Leaf', move: 'cast', len: 190,
      actors: { v: [stand(-620), { t: 14, clip: 'cast' }, { t: 58, clip: 'bare', blend: 6 }],
        z: [stand(1100, -1), { t: 66, clip: 'run', vx: 40, blend: 6 }, fly(90, 60, -112, -9, { launch: { kb: 60, ang: -112, bounce: .25 } }), { t: 126, clip: 'down', blend: 5 }],
        t: [{ t: 0, clip: 'gone', x: -380, y: 0, face: 1 }, { t: 26.6, clip: 'toss', blend: 0 }, { t: 52.6, clip: 'wriggle', x: 120, y: 0, blend: 0 }, { t: 90, clip: 'sprung', blend: 0 }, { t: 124, clip: 'wriggle', blend: 6 }] },
      hits: [hit(90, 'v', 'z', 4, 60, -112, 'near', { at: [150, -80] })], cam: z(.72, 40, -420) },
    { id: 'climb', name: 'Up special', title: 'Climb the Margin', move: 'climb', len: 145, actors: { v: solo('climb', 14, -520) }, cam: z(.62, 0, -760) },
    { id: 'final', name: 'Final Smash', title: 'The Whole Edition', move: 'dash', len: 260, copy: 1,
      actors: (() => {
        const X = 180, A = { g: [stand(X, -1), { t: 33, clip: 'flinch', blend: 0 }], v: [stand(-1100), { t: 12, clip: 'dash', move: [[0, 0, 0], [9, 0, 0], [21, 780, -20, 'lin'], [30, 790, 0]] }, { t: 36, clip: 'spin', blend: 3 }, { t: 62, clip: 'watch', blend: 9, move: [[0, 0, 0], [12, X + 760, -330, 'out2'], [200, X + 760, -300]] }, { t: 152, clip: 'plunge', blend: 4, move: [[0, 0, 0], [8, -330, -60, 'out'], [14, -450, 0, 'in2']] }, { t: 176, clip: 'land', x: X - 40, y: 0, blend: 4 }, { t: 188, clip: 'bow', blend: 6 }] };
        // place from the victim, move, tick of the blow, ticks of startup, how close it must get
        [[-620, 'ftilt', 72, 7, 520], [640, 'fsmash', 84, 16, 560], [-880, 'dsmash', 96, 7, 380], [900, 'ftilt', 107, 7, 520], [-1140, 'fsmash', 118, 16, 560], [1160, 'fair', 129, 10, 430]].forEach(([d, c, t, s, near], i) => {
          const f = d < 0 ? 1 : -1, b = 40 + i * 3, go = f * (Math.abs(d) - near), up = c === 'fair' ? -190 : 0, n = VELLUM_CLIPS[c].len, end = f * (Math.abs(d) - 430 - Math.floor(i / 2) * 60);
          A['m' + (i + 1)] = [{ t: 0, clip: 'gone', x: X + d, y: 0, face: f }, { t: b, clip: 'born', blend: 0 }, { t: b + 26, clip: 'shell', blend: 4 }, { t: t - s, clip: c, blend: 3, move: [[0, 0, 0], [s - 1, go, up, 'io'], [s + 8, go, up], [Math.min(n - 1, 148 - t + s), 0, 0, 'io']] }].concat(t - s + n < 144 ? [{ t: t - s + n, clip: 'shell', blend: 6, x: X + d, y: 0 }] : [], [{ t: 148, clip: 'close', blend: 4, x: X + d, y: 0, move: [[0, 0, 0], [12, 0, 0], [20, end, -30, 'in2'], [52, end, 0]] }, { t: 180, clip: 'crumble', blend: 4 }, { t: 214, clip: 'gone', blend: 0 }]);
        });
        for (const t of [72, 84, 96, 107, 118, 129]) A.g.push({ t, clip: 'flinch', blend: 0, x: X, y: 0 }); A.g.push(fly(168, 240, -70, 14, { trail: { w: 150, for: 50 } })); return A;
      })(),
      hits: [hit(33, 'v', 'g', 5, 40, 0, 'near', { at: [110, -330] }), ...[['m1', 72, 0], ['m2', 84, 180], ['m3', 96, 0], ['m4', 107, 180], ['m5', 118, 0], ['m6', 129, 180]].map(([m, t, a], i) => hit(t, m, 'g', 4, 44, a, 'near', { at: [180 + (i % 2 ? 90 : -90), -330 - (i % 3) * 60], lagx: .6 })), hit(168, 'v', 'g', 12, 240, -70, 'near', { at: [180, -360], ko: true, lagx: 1.5 })],
      marks: [-620, 640, -880, 900, -1140, 1160].map((d, i) => ({ t: 40 + i * 3, k: 'puff', x: 180 + d, y: -280 })).concat([{ t: 167.6, k: 'clap', x: 180, y: -340 }]), cam: z(.56, 160, -640) },
    { id: 'combo', name: 'Combo with the moult', title: 'Two places at once', move: 'ftilt', len: 290, copy: 1,
      actors: {
        g: [stand(-60, -1), { t: 31, clip: 'flinch', blend: 0, move: [[0, 0, 0], [13, 210, 0, 'out2']] }, { t: 46, clip: 'flinch', blend: 0, move: [[0, 0, 0], [14, -250, 0, 'out2']] }, { t: 72, clip: 'launch', blend: 0, spin: 3, move: [[0, 0, 0], [20, 60, -430, 'out2'], [44, 110, -330, 'in2']] }, { t: 110, clip: 'launch', blend: 0, spin: 9, move: [[0, 0, 0], [16, 150, 330, 'in2']] }, { t: 126, clip: 'flinch', blend: 3, y: 0 }, { t: 157, clip: 'flinch', blend: 0 }, fly(158.6, 205, -84, 8, { trail: { w: 150, for: 50 } })],
        m: [{ t: 0, clip: 'shell', x: 760, y: 0, face: -1 }, { t: 38, clip: 'ftilt', blend: 3 }, { t: 72, clip: 'shell', blend: 8 }, { t: 136, clip: 'close', blend: 4, move: [[0, 0, 0], [12, 0, 0], [16, -60, -50, 'in2'], [21, -130, -15, 'lin'], [28, -140, 0, 'out2'], [52, -140, 0]] }, { t: 168, clip: 'crumble', blend: 6 }, { t: 202, clip: 'gone', blend: 0 }],
        v: [stand(-1360), { t: 5, clip: 'run', vx: 38, blend: 5 }, { t: 24, clip: 'ftilt', blend: 4 }, { t: 50, clip: 'run', blend: 5, move: [[0, 0, 0], [10, 210, 0, 'lin'], [12, 230, 0]] }, { t: 62, clip: 'utilt', blend: 4 }, { t: 86, clip: 'jump', off: 2, blend: 4, move: [[0, 0, 0], [3, 0, 0], [14, 40, -330, 'out2']] }, { t: 100, clip: 'fair', blend: 4, move: [[0, 0, 0], [9, 40, -40, 'out2'], [27, 50, 340, 'in2']] }, { t: 127, clip: 'land', y: 0, blend: 3 }, { t: 136, clip: 'close', blend: 4, move: [[0, 0, 0], [12, 0, 0], [16, 20, -50, 'in2'], [21, 40, -15, 'lin'], [28, 50, 0, 'out2'], [52, 50, 0]] }, { t: 188, clip: 'bow', blend: 10 }, { t: 258, clip: 'idle' }],
      },
      hits: [hit(31, 'v', 'g', 7, 60, 0, 'near'), hit(46, 'm', 'g', 4, 50, 180, 'near'), hit(72, 'v', 'g', 6, 90, -84, 'tail'), hit(110, 'v', 'g', 9, 90, 60, 'tail'), hit(157, 'v', 'g', 7, 60, 0, 'near'), hit(158.6, 'v', 'g', 9, 205, -84, 'near', { lagx: 1.4, ko: true })], marks: [{ t: 158.4, k: 'clap', x: 170, y: -360 }], cam: z(.64, 0, -540) },
  ].map(front);
})();
