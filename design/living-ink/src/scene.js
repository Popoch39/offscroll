'use strict';
// A scene is a timeline of clips and hits for two fighters. Everything advances in fixed substeps and is drawn
// interpolated between the last two, so motion is smooth at any refresh rate and at any playback speed.

const H = 1 / 240, UNIT = 30; // one Ultimate distance unit in paint units, compressed to fit the demo stage
const DEFS = { z: () => ZIBEL_DEF, g: () => GHANTA_DEF, b: () => BRAME_DEF };

class Scene {
  constructor(spec) {
    this.spec = spec; this.fx = new FX(); this.actors = []; this.hits = (spec.hits || []).map(h => ({ ...h }));
    for (const id in spec.actors) { const A = new Actor(DEFS[id]()); A.id = id; A.script(spec.actors[id]); this.place(A); this.actors.push(A); A.events = this.events(A); }
    this.by = Object.fromEntries(this.actors.map(a => [a.id, a])); this.reset();
  }
  // Where each clip starts. Launches follow docs/mechanics.md: speed = KB * 0.03, decay 0.051 per tick, plus gravity.
  place(A) {
    let x = 0, y = 0, face = 1; const S = A.segs;
    for (let i = 0; i < S.length; i++) {
      const s = S[i], p = S[i - 1]; if (p) { const e = this.pos(A, s.t, i - 1); x = e[0]; y = e[1]; }
      if (s.x !== undefined) x = s.x; if (s.y !== undefined) y = s.y; if (s.face) face = s.face; s.face = face; s.bx = x; s.by = y;
      if (s.launch) {
        const { kb, ang, bounce = 0 } = s.launch, v = kb * .03, c = Math.cos(ang * D2R), n = Math.sin(ang * D2R), P = [x, y], N = Math.ceil((S[i + 1] ? S[i + 1].t : this.spec.len) - s.t) + 2; let lx = c * v, ly = n * v, own = 0, X = x / UNIT, Y = y / UNIT;
        for (let t = 0; t < N; t++) { X += lx; Y += ly + own; lx -= Math.sign(lx) * Math.min(Math.abs(lx), .051 * Math.abs(c)); ly -= Math.sign(ly) * Math.min(Math.abs(ly), .051 * Math.abs(n)); own = Math.min(A.def.fall, own + A.def.gravity); if (Y > 0 && Math.abs(X * UNIT) < GROUND && Y < 6) { Y = 0; if (ly + own > 1.2 && bounce) { ly = -(ly + own) * bounce; own = 0; (s.bounces = s.bounces || []).push(t); } else { ly = 0; own = 0; lx *= .86; } } P.push(X * UNIT, Y * UNIT); } s.path = P;
      }
    }
  }
  pos(A, F, i = A.segAt(F)) { const s = A.segs[i]; if (s.path) { const t = clamp(F - s.t, 0, s.path.length / 2 - 1.001), j = Math.floor(t), u = t - j, p = s.path; return [lerp(p[j * 2], p[j * 2 + 2], u), lerp(p[j * 2 + 1], p[j * 2 + 3], u)]; } if (s.move) { const t = F - s.t, m = s.move; let j = 1; while (j < m.length - 1 && m[j][0] < t) j++; const a = m[j - 1], b = m[j], u = EASE[b[3] || 'io'](clamp((t - a[0]) / (b[0] - a[0]))); return [s.bx + lerp(a[1], b[1], u), s.by + lerp(a[2], b[2], u)]; } const q = A.at(F, A.tmp, i); return [s.bx + (q.mx + (s.vx || 0) * (F - s.t)) * s.face, s.by + q.my]; }
  events(A) {
    const E = [], S = A.segs; S.forEach((s, i) => { const end = S[i + 1] ? S[i + 1].t : this.spec.len, sp = s.c.spec, per = s.c.loop ? s.c.len : 1e9; for (let o = 0; s.t + o - s.off < end; o += per) { for (const [t, k, v, pt] of sp.fx || []) { const at = s.t + t - s.off + o; if (at >= s.t - .01 && at < end) E.push({ t: at, k, v, pt }); } for (const tr of sp.trail || []) { const a = s.t + tr.t[0] - s.off + o, b = Math.min(end, s.t + tr.t[1] - s.off + o); if (a >= s.t && a < end) E.push({ t: a, k: 'trail', v: { ...tr, a, b } }); } } for (const b of s.bounces || []) E.push({ t: s.t + b + 1, k: 'bounce', v: 1.6 }); if (s.trail) E.push({ t: s.t + .5, k: 'trail', v: { pt: 'body', w: 120, ink: 1, core: 1, dry: .3, rate: 1.5, ...s.trail, a: s.t, b: Math.min(end, s.t + (s.trail.for || 40)) } }); }); return E.sort((a, b) => a.t - b.t);
  }
  reset() {
    this.F = this.Fp = 0; this.X = 0; this.lag = 0; this.done = false; this.fx.clear(); this.hi = 0; this.sounds = []; this.pct = { z: 0, g: 0, ...(this.spec.pct || {}) }; this.pop = { z: 0, g: 0 }; const c = this.spec.cam || {}; this.cam = { x: 0, y: -330, zoom: .8, ...c, vx: 0, vy: 0, vz: 0 };
    for (const A of this.actors) { A.rig = A.def.create(); A.ei = 0; A.live = []; A.shake = 0; A.gone = false; this.advance(A, 0, H); } if (this.spec.cam && this.spec.cam.follow) { const t = this.camGoal(); Object.assign(this.cam, t); } this.prev = { ...this.cam };
  }
  sample(A, F) { const i = A.segAt(F), q = A.at(F, A.pose, i), p = this.pos(A, F, i); A.J = A.rig.joints(q, A.J); A.x = p[0]; A.lifted = this.lift(A, q, p); A.y = p[1] - A.lifted; A.face = A.segs[i].face; A.si = i; A.at(F, A.pose, i); return A; }
  // Tumbling bodies rest on the deck instead of sinking a head or a horn through it.
  lift(A, q, p) { const s = A.segs[A.segAt(this.F)]; if (!(s.launch || s.c.spec.lift) || p[1] > 5) return 0; let low = 0; for (const [j, r] of A.rig.low(A.J)) low = Math.max(low, j[1] * q.sy + r + p[1]); return low * clamp((GROUND + 160 - Math.abs(p[0])) / 160); }
  world(A, p) { const q = A.pose; return [A.x + A.face * p[0] * q.sx * q.yaw, A.y + p[1] * q.sy]; }
  advance(A, F, h) { this.sample(A, F); A.rig.step(A.pose, A.J, h, { X: A.x, Y: A.y, face: A.face, time: this.X, seg: A.si, F }); }
  camGoal() {
    const f = this.spec.cam.follow; let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = 200; for (const A of this.actors) { const p = this.pos(A, Math.min(this.F, this.spec.len)), x = clamp(p[0], -2500, 2500), y = clamp(p[1], -1900, 500); x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y - 760); y1 = Math.max(y1, y + 120); }
    const z = clamp(Math.min(2560 / (x1 - x0 + (f.pad || 1500)), 1440 / (y1 - y0 + 620)), f.min || .36, f.max || .8); return { x: (x0 + x1) / 2 * .92, y: (y0 + y1) / 2 - 20, zoom: z };
  }
  hit(h) {
    const a = this.by[h.by], b = this.by[h.to], lag = Math.min(30, Math.floor(h.dmg * .65 + 6)) / 60 * (h.lagx || 1), pt = h.at || this.world(a, a.rig.points(a.J, 1)[h.pt || 'tail']), pow = clamp((h.kb - 30) / 170), deg = h.ang;
    this.sample(b, h.t); const c = h.at || (() => { const q = [b.x, b.y - 330]; return [lerp(pt[0], q[0], .35), lerp(pt[1], q[1], .25)]; })();
    this.fx.impact(c[0], c[1], deg, pow, a.def.pigment, lag, h.ko); if (h.echo) this.fx.ring(c[0], c[1], 80, 900, 34, 0, 1, a.def.pigment, 0, .7); this.lag = lag; a.shake = 0; b.shake = 1; b.shakeAmp = 10 + pow * 26; this.pct[h.to] += h.dmg; this.pop[h.to] = 1; this.sound(h.ko ? 'ko' : 'hit', pow, a.id);
  }
  sound(k, v = 1, who) { if (this.sounds.length < 30) this.sounds.push([k, v, who]); }
  event(A, e) {
    const fx = this.fx, w = A.x, g = A.y + A.lifted, big = { g: 1.7, b: 1.15 }[A.id] || 1;
    if (e.k === 'dust') { fx.dust(w, g, e.v * big); if (big > 1) fx.shake(90, 1500 * e.v); this.sound(big > 1 ? 'stomp' : 'step', e.v); }
    else if (e.k === 'bounce') { fx.dust(w, 0, e.v * big); fx.shake(90, 2600); this.sound('stomp', 1); }
    else if (e.k === 'puddle') { fx.ring(w, g + 20, 20, 210, 17, 90, .2, A.def.pigment, 1, .45); fx.spray(w, g + 20, 90, 16, 900, 70, 11, A.def.pigment, 1); this.sound('step', .8); }
    else if (e.k === 'charge') { const p = this.world(A, A.rig.points(A.J, 1)[e.pt || { z: 'tail', g: 'bell', b: 'tip' }[A.id]]); fx.ring(p[0], p[1], 230, 20, 14, 0, 1, A.def.pigment, 0, .22); }
    else if (e.k === 'slip') { const s = A.segs[A.si], end = this.pos(A, s.t + 22, A.si); A.slip = { x0: this.pos(A, s.t + 13.9 - s.off, A.si)[0], x1: end[0] + 40 * A.face, y: g - 190, t: 0, seed: fx.r() * 5, pig: A.def.pigment }; fx.slips.push(A.slip); fx.dust(w, g, 1.3, A.face); fx.spray(w, g - 170, A.face > 0 ? 0 : 180, 14, 1900, 26, 10, 0, 1); this.sound('whoosh', 1.2); }
    else if (e.k === 'cut') { if (A.slip) { A.slip.cut = A.slip.t; const s = A.slip; for (let i = 0; i < 9; i++) fx.spray(lerp(s.x0, s.x1, (i + .5) / 9), s.y - 10, -90, 6, 1300, 60, 12, A.def.pigment); fx.shake(0, 3200); this.sound('cut', 1); } }
    else if (e.k === 'toll') { const p = this.world(A, A.rig.points(A.J, 1).bell); for (let i = 0; i < 3; i++) fx.rings.push({ x: p[0], y: p[1], r0: 90, r1: 760 + i * 330, w: 46 - i * 11, ang: 0, sq: 1, pig: A.def.pigment, ink: 0, t: -i * .07, L: .62 + i * .12, seed: fx.r() * 5, back: 1 }); fx.bloom(p[0], p[1], 820, A.def.pigment, .5, 1.9); fx.shake(90, 4200); A.rig.ring = 1; this.sound('bell', 1); }
    else if (e.k === 'roar') { const p = this.world(A, A.rig.points(A.J, 1).mouth); for (let i = 0; i < 4; i++) fx.rings.push({ x: p[0] + A.face * (60 + i * 150), y: p[1], r0: 70 + i * 40, r1: 210 + i * 105, w: 34 - i * 5, ang: 0, sq: .42, pig: A.def.pigment, ink: i % 2, t: -i * .045, L: .36 + i * .05, seed: fx.r() * 5, back: 1 }); fx.shake(0, 4200); this.sound('whoosh', 1.4); }
    else if (e.k === 'burst') { const p = this.world(A, A.rig.points(A.J, 1)[e.pt || 'tip']); fx.ring(p[0], p[1], 24, 170 * e.v, 15, 0, 1, A.def.pigment, 0, .3); }
    else if (e.k === 'crack') { const p = this.world(A, A.rig.points(A.J, 1).tip), x = p[0]; fx.spray(x, -8, -90, 34, 2500 * e.v, 46, 15, A.def.pigment, 0); fx.spray(x, -8, -90, 16, 1500 * e.v, 70, 12, 0, 1); fx.ring(x, 0, 30, 430 * e.v, 26, 90, .16, A.def.pigment, 0, .5); fx.shake(90, 5200 * e.v); this.sound('stomp', 1.3); }
    else if (e.k === 'ring') { A.rig.ring = e.v; }
    else if (e.k === 'trail') { const v = e.v; A.live.push({ v, tr: fx.trail({ w: v.w, ink: v.ink || 0, core: v.core, pig: v.core ? this.actors.find(o => o !== A)?.def.pigment ?? 0 : A.def.pigment, dry: v.dry ?? .05, rate: v.rate ?? 1.9 }) }); if (!v.core) this.sound('whoosh', v.w / 80, A.id); }
  }
  step() {
    const h = H; this.X += h; this.prev = { x: this.cam.x, y: this.cam.y, zoom: this.cam.zoom, sx: this.fx.sh[0], sy: this.fx.sh[1] }; this.Fp = this.F;
    if (this.lag > 0) { this.lag -= h; } else if (this.F < this.spec.len) {
      this.F += h * 60; const nh = this.hits[this.hi]; let cap = null; if (nh && nh.t <= this.F) { this.F = nh.t; cap = nh; this.hi++; }
      for (const A of this.actors) {
        this.advance(A, this.F, h); const E = A.events; while (A.ei < E.length && E[A.ei].t <= this.F) this.event(A, E[A.ei++]); if (A.gone) continue;
        let j = 0; for (const l of A.live) { const p = this.world(A, A.rig.points(A.J, 1)[l.v.pt]); l.tr.rows.push(p[0], p[1], this.X); if (this.F >= l.v.b) { l.tr.live = false; l.tr.end = this.X; } else A.live[j++] = l; } A.live.length = j;
        if (!A.gone && (Math.abs(A.x) > 3500 || A.y > 2300 || A.y < -4200)) { A.gone = true; const s = A.segs[A.si]; if (s.launch) { const x = clamp(A.x, -2750, 2750), y = clamp(A.y, -2300, 1000); this.fx.burstKO(x, y, Math.abs(A.x) > 3500 ? (A.x > 0 ? 180 : 0) : A.y > 0 ? -90 : 90, this.actors.find(o => o !== A)?.def.pigment ?? 0); this.sound('blast', 1); } } else if (A.gone && Math.abs(A.x) < 3300 && A.y > -4000 && A.y < 2200) A.gone = false;
      }
      if (cap) this.hit(cap);
    } else this.done = true;
    this.fx.step(h); for (const k in this.pop) this.pop[k] *= Math.exp(-h * 9);
    if (this.spec.cam && this.spec.cam.follow) { const g = this.camGoal(), c = this.cam, w = 5.2; for (const [p, v] of [['x', 'vx'], ['y', 'vy'], ['zoom', 'vz']]) { c[v] += (w * w * (g[p] - c[p]) - 2 * w * c[v]) * h; c[p] += c[v] * h; } }
  }
  seek(F) { if (F < this.F || F === 0) this.reset(); let n = 0; while (this.F < F && n++ < 60000) this.step(); this.sounds.length = 0; }

  // o: boxes, hud, calm (no shake, zoom punch or negative), fade, plain (no stage), also (other scenes drawn on the same stage)
  draw(R, k, o = {}) {
    const f = this.fx, F = lerp(this.Fp, this.F, k), p = this.prev, c = this.cam, z = lerp(p.zoom, c.zoom, k) * (1 + (o.calm ? 0 : f.zoom)), sh = o.calm ? 0 : 1;
    R.inv = f.inv > 0 && !o.calm ? 1 : 0; R.begin({ x: lerp(p.x, c.x, k) + lerp(p.sx || 0, f.sh[0], k) * sh, y: lerp(p.y, c.y, k) + lerp(p.sy || 0, f.sh[1], k) * sh, zoom: z }); if (o.plain) { R.pig = 2; R.screenQuad(MODE.LINE); R.reset(); f.drawBack(R, k); } else drawWorld(R, () => f.drawBack(R, k), this.spec.plats);
    this.drawActors(R, k, F, o); if (o.also) for (const s of o.also) s.drawActors(R, k, lerp(s.Fp, s.F, k), o);
    if (o.hud !== false && this.spec.hud) drawHUD(R, this); if (o.fade) { R.alpha = o.fade; R.pig = 2; R.screenQuad(MODE.LINE); R.reset(); } R.end(this.X);
  }
  drawActors(R, k, F, o) {
    const f = this.fx; f.drawMid(R, k);
    for (const A of this.actors) {
      this.sample(A, F); const q = A.pose; if (A.gone) continue; if (o.face) q.face = o.face; if (o.jaw !== undefined) q.jw = o.jaw;
      let ox = 0, oy = 0; if (this.lag > 0 && A.shake) { const a = A.shakeAmp * Math.min(1, this.lag * 9); ox = Math.sin(this.X * 260) * a; oy = Math.cos(this.X * 190) * a * .35; }
      R.m = [A.face * q.sx * q.yaw, 0, 0, q.sy, A.x + ox, A.y + oy]; R.dis = A.dis || 0; R.pig = A.def.pigment; A.rig.draw(R, q, A.J, k); R.reset(); R.m = [1, 0, 0, 1, 0, 0];
      if (o.boxes) this.boxes(R, A, F);
    }
    f.drawFront(R, k, -H * (1 - k)); R.reset();
  }
  boxes(R, A, F) {
    const J = A.J, b = A.def.body, W = p => this.world(A, p); for (const [p, r] of A.rig.hurt ? A.rig.hurt(J) : [[J.head, b * 1.5], [J.c, b * 1.4], [J.w, b * 1.4], [J.hip, b * 1.4], [J.knN, b], [J.ftN, b * .9], [J.knF, b], [J.ftF, b * .9]]) { const w = W(p); R.circle(w[0], w[1], r, 0, .8); }
    const s = A.segs[A.si], t = F - s.t + s.off, sp = s.c.spec; if ((sp.active || []).some(a => t >= a[0] - .01 && t < a[1] + 1)) { const P = A.rig.points(J, 1), l = (sp.boxes || (sp.trail || []).filter(x => t >= x.t[0] && t <= x.t[1] + 2).map(x => [x.pt, x.w * 1.35])); for (const [n, r] of l) if (P[n]) { const w = W(P[n]); R.circle(w[0], w[1], r, 1, 1); } if (P.tailMid && l.some(x => x[0] === 'tail')) { const w = W(P.tailMid); R.circle(w[0], w[1], 70, 1, 1); } }
  }
}

// Damage plates, painted with the same brush as everything else.
function drawHUD(R, S) {
  const c = R.cam, s = 1.32 / c.zoom;
  for (const [id, gx] of [['z', -440], ['g', 440]]) {
    const A = S.by[id]; if (!A) continue; const p = Math.round(S.pct[id]), pop = S.pop[id], str = String(p), hot = Math.min(1, p / 160); R.m = [s, 0, 0, s, c.x + gx / c.zoom, c.y + R.halfH - 114 / c.zoom]; R.pig = A.def.pigment;
    R.toPig = -1; R.sprite('w.plate', 0, 6, 0, 1, 1.25); R.toPig = 0; R.sprite(id === 'z' ? 'z.head' : 'g.head', -206, id === 'z' ? 6 : 34, id === 'z' ? 2 : 14, id === 'z' ? .8 : .36);
    let X = -112; for (const d of str) { R.toPig = pop > .12 ? 1 : 0; R.sprite('d.' + d, X + 30 + Math.sin(S.X * 90 + X) * pop * 9, 30 - pop * 14, 0, 1 + pop * .3 + hot * .06); X += d === '1' ? 48 : 66; } R.toPig = 1; R.sprite('d.%', X + 24, 30, 0, .46);
    R.toPig = 0; R.sprite('n.' + id, -108, 64, 0, .44); for (let i = 0; i < 3; i++) R.sprite('n.seal' + id, 142 + i * 40, 46, 0, .32);
  }
  R.m = [1, 0, 0, 1, 0, 0]; R.reset();
}

function drawWorld(R, washes, plats) {
  const c = R.cam, z = c.zoom, lay = (f, s0) => { const s = (z / .5) ** s0 / z; R.m = [s, 0, 0, s, c.x - c.x * f * s, c.y - (c.y + 330) * f * s]; };
  R.screenQuad(MODE.SKY); R.pig = 2; lay(.02, .1); R.sprite('w.sun', 520, -300); lay(.05, .16); R.sprite('w.far', 0, 60); R.alpha = .5; R.m = [1, 0, 0, 1, 0, 0]; R.screenQuad(MODE.MIST, .2, -.3, .75, 1.6); R.alpha = 1;
  lay(.1, .24); R.sprite('w.temple', -760, 250, 0, 1.1); R.sprite('w.near', 0, 170); R.sprite('w.water', 0, 560); R.m = [1, 0, 0, 1, 0, 0]; R.alpha = .55; R.screenQuad(MODE.MIST, .7, .05, 1.2, 2.2); R.alpha = 1; R.reset();
  washes(); R.pig = 2; R.sprite('w.slab', 20, 0, 0, 2.2); if (plats) for (const x of [-900, 900]) R.sprite('w.plat', x, -1000, 0, 2.2); R.pig = 0;
}
