'use strict';
// Character sheets, drawn with the real-time rig so they always match what moves in the viewer.
(async () => {
const id = new URLSearchParams(location.search).get('who') === 'g' ? 'g' : 'z', $ = i => document.getElementById(i), el = (t, p = {}, ...c) => { const e = Object.assign(document.createElement(t), p); e.append(...c); return e; };
const TEXT = {
  z: { name: 'ZIBEL', line: 'An ermine scribe who lost her brush and found she did not need one. Light rushdown: she darts in, writes three strokes and is gone before they dry.', other: ['Ghanta', 'g'],
    plan: [['Weight', 'Very light. She dies early, so she must not be caught.'], ['Kill moves', 'Full Circle at the ledge, Full Stop off stage.'], ['Combo starter', 'Jab into anything, then Crescent on the landing.'], ['Recovery', 'Flourish goes high and draws its own hitbox. Slow to fall, easy to trap.'], ['Weakness', 'Her range is her tail. Inside it she only has claws.'], ['Mechanic idea: Load', 'Running and claw hits soak the tail tip. The next tail hit spends the ink: wider stroke, more knockback. The tip shows how much she carries.']],
    faces: [['head', 'Calm'], ['headFocus', 'Focus'], ['headFierce', 'Attack'], ['headHurt', 'Hurt'], ['headWide', 'Surprise'], ['headBlink', 'Blink']],
    details: [['tail', 'Tail: bristle root, black belly, wet tip', 1.9, 0], ['chest', 'Quilted vest, sash, ink gourd', 2.7, 0], ['feet', 'Bound legs, straw sandals', 3.4, 0], ['head', 'Ink mask, cheek strokes, tied locks', 2.7, 0]],
    poses: [['z.run', 40, 'Run', .92, -40], ['z.jab', 42, 'Jab, third hit'], ['z.fsmash', 31, 'Full Circle', .72, 120], ['z.usmash', 27, 'Crescent'], ['z.dair', 15, 'Full Stop', .74, 60], ['z.flourish', 30, 'Flourish']], big: [1.36, -70, -345], face: 4.3, body: [-60, -350, .92] },
  g: { name: 'GHANTA', line: 'A buffalo ferrywoman who carries the temple bell across the flooded valley, and rings it on anyone in the way. Superheavy: long reach, few hits, each one final.', other: ['Zibel', 'z'],
    plan: [['Weight', 'Superheavy. Hard to launch, easy to combo.'], ['Kill moves', 'Temple Gate, Moonrise, and Drowning over the edge.'], ['Combo starter', 'Mooring Line drags the target into smash range.'], ['Recovery', 'Throws the bell to the ledge and hauls herself up. Long, readable, punishable.'], ['Weakness', 'Slow startup. Anyone inside the arc of the bell is safe from it.'], ['Mechanic idea: Resonance', 'Toll leaves the bell ringing. While it hums, the next bell hit sends a second ring through the target.']],
    faces: [['head', 'Calm'], ['headGrit', 'Effort'], ['headRoar', 'Roar'], ['headHurt', 'Hurt'], ['headBlink', 'Blink']],
    details: [['head', 'Horn rope, ferry tags, nose ring', 2, 0], ['chest', 'Raincape of 124 straws, prayer beads', 2, 0], ['bell', 'Cast bell: bosses, river scales, worn lip', 2.3, 0], ['feet', 'Printed skirt, bronze anklets, straw sandals on cloven hooves', 2.3, 0]],
    poses: [['g.run', 60, 'Run'], ['g.fsmash', 46, 'Temple Gate', .62, 180], ['g.usmash', 31, 'Moonrise'], ['g.dair', 26, 'Drowning'], ['g.toll', 42, 'Toll'], ['g.mooring', 36, 'Mooring Line', .56, 420]], big: [1.14, 30, -500], face: 2.7, body: [0, -430, .72] },
}[id];
const cv = document.createElement('canvas'), R = await loadInk(cv);
const shot = (S, w, h, cam, o = {}) => { const c = document.createElement('canvas'); c.width = w; c.height = h; R.size(w, h); Object.assign(S.cam, cam); S.prev = { ...S.cam }; S.fx.sh.fill(0); S.fx.zoom = 0; S.draw(R, 1, { plain: true, hud: false, calm: true, ...o }); c.getContext('2d').drawImage(cv, 0, 0); return c; };
// zoom is given for a 1440-high view, so it is corrected for the panel's own shape
const fit = (w, h, z) => z / Math.min(h / 1440, w / 2560) * (h / 1440);
const alone = (sid, t, x) => { const s = SCENES_LIST.find(q => q.id === sid), S = new Scene({ ...s, hits: [], endless: false, len: Math.min(s.len, 400), cam: {}, actors: { [id]: s.actors[id].map((a, i) => ({ ...a, ...(i === 0 && x !== undefined ? { x } : {}) })) } }); S.seek(t); return S; };
const idle = alone(id + '.idle', 70, 0), A = idle.actors[0], W = p => idle.world(A, p), J = A.J, fig = (c, t) => el('figure', {}, c, el('figcaption', { textContent: t }));

$('name').append(brushLabel(TEXT.name, 1.8)); $('name').setAttribute('aria-label', TEXT.name); $('line').textContent = TEXT.line; $('other').textContent = TEXT.other[0]; $('other').href = '?who=' + TEXT.other[1];
const M = $('main'), sec = (t, cls, ...c) => { const s = el('section', { className: cls }, el('h2', { textContent: t }), ...c); M.append(s); }, grid = (n, c) => { const g = el('div', { className: 'grid' }, ...c); g.style.gridTemplateColumns = 'repeat(' + n + ', minmax(0, 1fr))'; return g; };
const big = el('section', { className: '' }, shot(idle, 1500, 1400, { zoom: fit(1500, 1400, TEXT.big[0]), x: TEXT.big[1], y: TEXT.big[2] })); M.append(big);
const side = el('section', {}); M.append(side);
const hd = W(J.head); side.append(el('h2', { textContent: 'Expressions' }), grid(3, TEXT.faces.map(([f, t]) => fig(shot(idle, 560, 420, { zoom: fit(560, 420, TEXT.face), x: hd[0] + (id === 'g' ? 10 : 6), y: hd[1] - (id === 'g' ? 70 : 10) }, { face: f }), t))));
const at = { tail: () => { const p = W(A.rig.points(J, 1)[id === 'z' ? 'tailMid' : 'bell']); return [p[0] + 30, p[1] - 70]; }, chest: () => W(id === 'z' ? [J.w[0] + 6, J.w[1]] : J.B(200, 0)), feet: () => id === 'z' ? [0, -170] : [-30, -210], head: () => [hd[0] - (id === 'z' ? 30 : 40), hd[1] - (id === 'z' ? 10 : 40)], bell: () => { const p = W(A.rig.points(J, 1).bell); return [p[0], p[1] + 10]; } };
side.append(el('h2', { textContent: 'Details' }), grid(4, TEXT.details.map(([k, t, z]) => { const p = at[k](); return fig(shot(idle, 440, 560, { zoom: fit(440, 560, z), x: p[0], y: p[1] }), t); })));
sec('Key poses', 'wide', grid(6, TEXT.poses.map(([sid, t, n, z = id === 'z' ? .92 : .74, dx = id === 'z' ? 90 : 130]) => { const S = alone(sid, t), a = S.actors[0], y = a.y - (id === 'z' ? 300 : 400); return fig(shot(S, 620, 620, { zoom: fit(620, 620, z), x: a.x + dx, y }), n); })));
sec('Palettes', '', grid(4, PALETTES.map(p => { R.setPigments([p, p, p, p]); const c = shot(idle, 420, 470, { zoom: fit(420, 470, TEXT.body[2] * 1.35), x: TEXT.body[0], y: TEXT.body[1] }); R.setPigments(['cinnabar', 'malachite', 'cinnabar', 'malachite']); return fig(c, p); })));
const dl = el('dl', {}); for (const [a, b] of TEXT.plan) dl.append(el('dt', { textContent: a }), el('dd', { textContent: b }));
const far = el('div', {}); { const S = new Scene({ ...SCENES_LIST[0], cam: { x: 0, y: -640, zoom: .36 }, hud: false }); S.seek(id === 'z' ? 22 : 47); far.append(shot(S, 1100, 619, { zoom: .36, x: 0, y: -640 }, { plain: false })); }
sec('How she plays', '', dl, el('h2', { textContent: 'At full camera zoom-out', style: 'margin-top:26px' }), far);
document.body.dataset.ready = '1';
})();
