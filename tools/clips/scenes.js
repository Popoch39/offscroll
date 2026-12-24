'use strict';
// Builds one viewer scene per clip of the game, straight from data/, and rebuilds them whenever a file changes.
const SCENES_LIST = [];
const GAME = { z: { id: 'zibel', def: ZIBEL_DEF }, g: { id: 'ghanta', def: GHANTA_DEF }, b: { id: 'brame', def: BRAME_DEF } }, FILES = ['clips/zibel.ron', 'clips/zibel_extra.ron', 'clips/zibel_hurt.ron', 'clips/ghanta.ron', 'clips/ghanta_extra.ron', 'clips/ghanta_hurt.ron', 'clips/brame.ron', 'clips/brame_extra.ron', 'clips/brame_hurt.ron', 'fighters/zibel.ron', 'fighters/ghanta.ron', 'fighters/brame.ron'];
const ANIMS = 'idle walk dash run run_stop run_turn turn crouch jump_squat rise fall air_jump air_jump_back wall_jump land helpless shield spot_dodge roll_forward roll_back air_dodge hurt_head hurt_head2 hurt_body hurt_body2 hurt_legs hurt_legs2 hurt_head_behind hurt_head_behind2 hurt_body_behind hurt_body_behind2 hurt_legs_behind hurt_legs_behind2 struck_up_head struck_up_head2 struck_up_body struck_up_body2 struck_away_head struck_away_head2 struck_away_body struck_away_body2 struck_away_legs struck_away_legs2 struck_behind struck_behind2 struck_down_head struck_down_head2 struck_down_body struck_down_body2 launched spin tumble bounce carried lying getup_stand getup_roll getup_roll_back tech tech_roll tech_roll_back tech_wall trip dizzy grab_hold grabbed grab_release ledge_snap ledge_hang ledge_getup ledge_roll ledge_jump respawn taunt victory defeat'.split(' ');
const RUNS = { walk: 34, run: 58, dash: 60 }, SCALE = 36;

function toSpec(c, poses) {
  const keys = c.keys.map(([t, p, e]) => { const { like, ...own } = p; if (like && !poses[like]) throw new Error('no pose ' + like); return [t, { ...(like ? poses[like] : {}), ...own }, e]; });
  return { ...c, keys, trail: (c.trail || []).map(t => ({ ...t, ink: t.ink ? 1 : 0 })), fx: c.fx || [] };
}
function clipsOf(files) {
  const out = {}, poses = {}, aliases = {}; let base; for (const f of files) { base = f.base || base; Object.assign(poses, f.poses); for (const n in f.clips || {}) out[n] = toSpec(f.clips[n], poses); Object.assign(aliases, f.aliases); }
  for (const n in aliases) { const a = aliases[n], c = out[a.clip]; if (!c) throw new Error('no clip ' + a.clip); out[n] = { ...c, keys: a.still ? c.keys.map(([t, { mx, my, ...p }, e]) => [t, p, e]) : c.keys, from: a.range ? a.range[0] : 0, len: a.range ? a.range[1] : c.len }; } return out;
}
// Where the move itself carries the fighter: its events, integrated as the simulation does.
function path(m, air) {
  let x = 0, y = 0, vx = 0, vy = 0, g = 0, drag = .1; const P = [[0, 0, 0]];
  for (let f = 1; f <= m.total; f++) { for (const [at, e] of m.events || []) if (at === f) { const v = e.value; if (e.tag === 'Velocity') { if (v.x !== undefined) vx = v.x; if (v.y !== undefined) { vy = v.y; g = .1; air = true; } } if (e.tag === 'Aim') { vx = v.speed * Math.cos(v.angle * D2R); vy = v.speed * Math.sin(v.angle * D2R); g = .1; air = true; } if (e.tag === 'Traction') drag = Array.isArray(v) ? v[0] : v; } x += vx; y = air ? y + vy : 0; if (air) vy -= g; else vx -= Math.sign(vx) * Math.min(Math.abs(vx), drag); P.push([f, x * SCALE, -y * SCALE, 'lin']); }
  return P;
}
// The victim of a throw, from the hold on frame 1 to the launch, as `build_carry` in blood/content does.
function held(s, t, { other, w, at, def, clip }) {
  const rig = def.create(), GRIPS = { Upright: 'grabbed', Carried: 'carried', Crushed: 'bounce' }, mid = other === 'g' ? 351 : 252, x0 = -200, segs = [{ t: 0, clip: 'grabbed', x: x0 + t.holds[0][1].offset[0] * SCALE, y: 0, face: -1 }]; rig.floor = 1e9;
  const place = (f, h) => { const p = h.by ? rig.points(rig.joints(samplePose(clip, f, {}, def.delay)), 1)[h.by.value[0]] : [0, 0]; return [p[0] + h.offset[0] * SCALE, p[1] - h.offset[1] * SCALE + (h.grip === 'Carried' ? mid : 0)]; };
  t.holds.forEach(([f, h], i) => {
    const [end, to] = t.holds[i + 1] || [t.release, h], n = Math.max(1, end - f), grip = to.grip === 'Carried' ? 'Carried' : h.grip || 'Upright', turn = h.turn || 0, path = [];
    for (let k = 0; k <= n; k++) { const u = EASE[to.ease || 'io'](k / n), a = place(f + k, h), b = place(f + k, to); path.push([k, lerp(a[0], b[0], u), lerp(a[1], b[1], u), 'lin']); }
    segs.push({ t: at + f, clip: GRIPS[grip], x: x0, y: 0, face: -1, blend: grip === 'Crushed' ? 1 : 4, move: path, ...(grip === 'Carried' ? { off: turn / 5 + 144, rate: ((to.turn || 0) - turn) / 5 / n } : grip === 'Crushed' ? { rate: 0 } : {}) });
  });
  const hit = t.hit, back = hit.direction === 'Backward', ang = back ? -180 + hit.angle : -hit.angle, kb = Math.min(190, hit.base + hit.growth * .9), pt = 'near', last = t.holds.at(-1)[1], q = place(t.release, last);
  segs.push({ t: at + t.release, clip: 'tumble', x: x0 + q[0], y: Math.min(0, q[1]), blend: 0, launch: { kb, ang, bounce: .25 }, spin: 8, trail: { w: 110, for: 34 } });
  s.actors[other] = segs; s.hits = [...(t.blows || []).map(([f, b]) => ({ t: at + f, by: w, to: other, dmg: b.damage, kb: 40, ang: -30, pt, lagx: b.hitlag || 1 })), { t: at + t.release, by: w, to: other, dmg: hit.damage, kb, ang, pt, lagx: .4 }];
}
function build(data) {
  const list = [{ id: 'duel', who: 'duel', name: 'Duel', hud: false, len: 60, cam: { x: 0, y: -400, zoom: .7 }, actors: { z: [{ t: 0, clip: 'idle', x: -500, y: 0, face: 1 }], g: [{ t: 0, clip: 'idle', x: 500, y: 0, face: -1 }] } }];
  for (const w in GAME) {
    const { id, def } = GAME[w], fighter = data['fighters/' + id + '.ron'], other = w === 'z' ? 'g' : 'z', moves = {}; def.clips = clipsOf([data['clips/' + id + '.ron'], data['clips/' + id + '_extra.ron'], data['clips/' + id + '_hurt.ron']]); for (const m of fighter.moves) moves[m.clip] = m;
    for (const name of [...ANIMS, ...fighter.moves.map(m => m.clip)]) {
      const c = def.clips[name]; if (!c) continue; const m = moves[name], air = !!c.air, y = air ? -520 : 0, s = { id: w + '.' + name, who: w, move: name, name: name.replace(/_/g, ' '), title: m && m.name, cam: { x: 0, y: air ? -820 : -520, zoom: .74 } }, still = air ? 'fall' : 'idle';
      if (c.loop) Object.assign(s, RUNS[name] ? { len: 3000 / RUNS[name], actors: { [w]: [{ t: 0, clip: name, x: -1500, y, vx: RUNS[name], face: 1 }] } } : { endless: true, len: 36000, actors: { [w]: [{ t: 0, clip: name, x: 0, y, face: 1 }] } });
      else {
        const at = 14, from = c.from || 0, end = at + c.len - from, seg = { t: at, clip: name, off: from, blend: 3 }; s.len = end + 26; if (m && (m.events || []).some(e => ['Velocity', 'Aim'].includes(e[1].tag))) seg.move = path(m, air);
        s.actors = { [w]: [{ t: 0, clip: still, x: -200, y, face: 1 }, seg, { t: end, clip: still, blend: 8 }] };
        const h = m && (m.hits || [])[0];
        if (m && m.throw) held(s, m.throw, { other, w, at, def, clip: new Actor(def).clips[name] });
        else if (h && h.kind !== 'Grab' && h.hit) { const f = h.frames[0], A = new Actor(def), rig = def.create(); rig.floor = 1e9; const J = rig.joints(A.clips[name] ? samplePose(A.clips[name], f, {}, def.delay) : {}); if (rig.bell) rig.bell.a = rig.bell.o = J.bA; if (rig.tail) rig.floor = 1e9; const p = rig.points(J, 1)[h.point] || [300, -400], o = seg.move ? seg.move[f] : [0, 0, 0], back = h.hit.direction === 'Backward' || p[0] < -80, ang = h.hit.angle === 361 ? 38 : h.hit.angle, kb = Math.min(190, (h.hit.base || 30) + (h.hit.growth || 60) * .9), t = at + f; const X = -200 + o[1] + p[0] + (back ? -90 : 90), Y = Math.min(0, y + o[2] + p[1] + 330);
          s.actors[other] = [{ t: 0, clip: Y < -30 ? 'fall' : 'idle', x: X, y: Y, face: back ? 1 : -1 }, { t, clip: 'tumble', blend: 0, launch: { kb, ang: back ? -180 + ang : -ang, bounce: .25 }, spin: kb > 100 ? 8 : 3, ...(kb > 95 ? { trail: { w: 110, for: 34 } } : {}) }]; s.hits = [{ t, by: w, to: other, dmg: h.hit.damage || 5, kb, ang: back ? -180 + ang : -ang, pt: rig.points(J, 1)[h.point] ? h.point : 'near', lagx: 1 }]; }
      }
      list.push(s);
    }
  }
  SCENES_LIST.splice(0, SCENES_LIST.length, ...list);
}
(async () => {
  const last = {}, note = document.getElementById('note');
  const load = async () => { const all = await Promise.all(FILES.map(async f => [f, await (await fetch('/data/' + f, { cache: 'no-store' })).text()])), changed = all.some(([f, t]) => last[f] !== t); if (!changed) return false; for (const [f, t] of all) last[f] = t; const data = {}; for (const [f, t] of all) try { data[f] = parseRon(t); } catch (e) { throw new Error(f + ': ' + e.message); } build(data); return true; };
  await load(); if (!location.hash) history.replaceState(null, '', location.pathname + location.search + '#g.jab1'); const s = document.createElement('script'); s.src = 'src/viewer.js'; document.body.append(s);
  for (;;) { await new Promise(r => setTimeout(r, 700)); try { if (await load()) dispatchEvent(new Event('hashchange')); note.hidden = true; } catch (e) { note.textContent = e.message; note.hidden = false; } }
})();
