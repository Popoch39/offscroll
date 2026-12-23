'use strict';
// The living-ink scene, plus what is new with Istra: threaded quills that live in the world.
// A quill is a pure function of the scene's tick, like everything in the simulation:
//   { slot, out: tick it leaves her hand, fly: ticks in flight, to: [x, y] or victim id, ang: how it sits, from: point of the rig,
//     pull: tick it starts home, back: ticks it needs }. out < 0: planted before the scene starts.

DEFS.i = () => ISTRA_DEF;

class IstraScene extends Scene {
  constructor(spec) { super(spec); }
  get me() { return this.actors.find(a => a.id === 'i'); }
  reset() { super.reset(); this.pct.i = 0; this.pop.i = 0; this.memo = new Map(); }
  hand(F, pt = 'far') { const A = this.me; this.sample(A, F); const J = A.J, p = pt === 'near' ? J.haN : J.haF; return this.world(A, p); }
  host(id, F, off) { const A = this.by[id]; this.sample(A, F); const p = A.J.c || A.J.s3 || A.J.hip, w = this.world(A, p); return [w[0] + off[0], w[1] + off[1]]; }
  // Where quill n is at tick F: { p: its tip, a: direction, mode }. Null while it sits in the crest.
  needle(n, F) {
    if (F < n.out) return null; const hostAt = f => typeof n.to === 'string' ? this.host(n.to, f, n.off || [0, 0]) : n.to;
    if (n.fly >= 1 && F < n.out + n.fly) { const u = (F - n.out) / n.fly, a = this.memo.get(n) || this.memo.set(n, this.hand(n.out, n.from || 'near')).get(n), b = hostAt(F), p = mix(a, b, u); p[1] -= Math.sin(Math.PI * u) * (n.arc || 0); const v = angOf(a, b) + (n.arc ? Math.atan2(-Math.cos(Math.PI * u) * Math.PI * n.arc, len(a, b)) / D2R * Math.sign(1) * (b[0] < a[0] ? -1 : 1) : 0); return { p, a: v, mode: 'fly', u }; }
    if (n.pull === undefined || F < n.pull) { const t = F - n.out - n.fly, w = n.out < 0 ? 0 : Math.exp(-t * .16) * Math.sin(t * 1.5) * 9, near = n.pull !== undefined ? sstep(n.pull - 8, n.pull - 1, F) : 0; return { p: hostAt(F), a: n.ang + w + near * Math.sin(F * 3.1) * 3, mode: 'stuck', taut: near }; }
    const u = (F - n.pull) / n.back; if (u >= 1) return null; // Pulled by its thread, so the eye leads and the barbs follow. In the final blow the points close in instead.
    const a = hostAt(n.pull), h = n.goal || this.hand(F, n.home || 'far'), dir = n.goal ? angOf(a, h) : angOf(h, a), b = n.goal ? h : polar(h, dir, 240), e = u * u * (1.6 - .6 * u), t = sstep(0, .3, u); return { p: mix(a, b, e), a: n.ang + near360(dir - n.ang) * t, mode: 'home', u, from: a, e };
  }
  ammoAt(F) { const A = this.me, L = [1, 1, 1, 1, 1]; for (const n of this.spec.needles || []) { if (F < n.out - 9) continue; const end = n.pull === undefined ? 1e9 : n.pull + n.back; L[n.slot] = F < end ? clamp((n.out - 6 - F) / 3) : clamp((F - end) / 5); } return L; }
  event(A, e) {
    if (A.id !== 'i') return super.event(A, e); const fx = this.fx, P = A.rig.points(A.J, 1), at = pt => this.world(A, P[pt] || P.near), pig = A.def.pigment;
    if (e.k === 'dust') { fx.dust(A.x, A.y + A.lifted, e.v); this.sound('step', e.v); }
    else if (e.k === 'charge') { const p = at(e.pt || 'fan'); fx.ring(p[0], p[1], 210, 20, 13, 0, 1, pig, 0, .22); }
    else if (e.k === 'rattle') { const p = at('low'); for (let i = 0; i < 3; i++) fx.rings.push({ x: p[0], y: p[1], r0: 20, r1: 90 + i * 50, w: 8 - i * 2, ang: 0, sq: 1, pig, ink: 1, t: -i * .05, L: .26, seed: fx.r() * 5, back: 1 }); this.sound('step', 1); }
    else if (e.k === 'flick') { const p = at(e.pt); fx.spray(p[0], p[1], A.face > 0 ? -12 : 192, 7, 900, 24, 8, pig); fx.ring(p[0], p[1], 10, 74, 7, 0, .5, pig, 1, .2); this.sound('whoosh', .8, 'i'); }
    else if (e.k === 'stick') { const n = this.spec.needles[e.v], q = this.needle(n, n.out + n.fly + .01); if (q) { fx.ring(q.p[0], q.p[1], 6, 78, 8, 90, typeof n.to === 'string' ? 1 : .25, pig, 0, .3); fx.spray(q.p[0], q.p[1], -90, 8, 620, 60, 7, 0, 1); this.sound('hit', .12); } this.sample(A, this.F); }
    else if (e.k === 'whirl') { const p = at('body'); for (let i = 0; i < 3; i++) fx.ring(p[0], p[1], 90, 520 + i * 160, 30 - i * 7, 0, 1, pig, i % 2, .4 + i * .1); fx.shake(-90, 5200); this.sound('whoosh', 1.4, 'i'); }
    else if (e.k === 'tug') { fx.shake(A.face > 0 ? 180 : 0, 2600); const p = at('far'); fx.ring(p[0], p[1], 150, 14, 12, 0, 1, pig, 0, .2); this.sound('cut', 1); }
    else if (e.k === 'bloom') { const p = e.v.at || at(e.pt || 'body'); fx.bloom(p[0], p[1], e.v.r || 500, pig, e.v.d || .5, e.v.l || 1.6); }
    else super.event(A, e);
  }
  events(A) { const E = super.events(A); if (A.id === 'i') { for (const [i, n] of (this.spec.needles || []).entries()) if (n.out >= 0) E.push({ t: n.out + n.fly, k: 'stick', v: i }); for (const x of this.spec.fx || []) E.push({ t: x[0], k: x[1], v: x[2] }); } return E.sort((a, b) => a.t - b.t); }
  advance(A, F, h) { if (A.id === 'i') { A.rig.ammo = this.ammoAt(F); } super.advance(A, F, h); }
  // A thread, slack or taut, as a thin live stroke.
  thread(R, a, b, sag, w, seed, back) { const r = this.fx.b, n = 22; let L = 0, px, py; w = Math.max(w, w * .42 / R.scale); for (let i = 0; i < n; i++) { const u = i / (n - 1), x = lerp(a[0], b[0], u) + Math.sin(u * 9 + seed) * sag * .06, y = Math.min(lerp(a[1], b[1], u) + Math.sin(Math.PI * u) * sag, Math.max(a[1], b[1], -6)); if (i) L += Math.hypot(x - px, y - py); px = x; py = y; const j = i * 5; r[j] = x; r[j + 1] = y; r[j + 2] = w * (.75 + .35 * Math.sin(u * 7 + seed * 3)); r[j + 3] = .02; r[j + 4] = L; } R.pig = this.me.def.pigment; R.toPig = 1; R.stroke(r, n, seed); R.reset(); }
  drawActors(R, k, F, o) {
    if (!this.me) return super.drawActors(R, k, F, o); const N = this.spec.needles || [], live = []; for (const [i, n] of N.entries()) { const s = this.needle(n, F); if (s) live.push([n, s, i]); }
    const me = this.me; me.rig.ammo = this.ammoAt(F); const hold = this.hand(F, 'far');
    const eyes = new Map(live.map(([n, s]) => [n, polar(s.p, s.a, -300)]));
    for (const [n, s, i] of live) { if (n.born) { const q = n.link === undefined ? null : eyes.get(N[n.link]); if (q && s.mode === 'stuck') { const e = eyes.get(n), u = clamp((F - n.out - n.fly) / 5); this.thread(R, q, mix(q, e, u), 0, 3.2, 1 + i * .37); if (n.link === 0 && F > 100) this.thread(R, q, hold, (1 - s.taut) * 120, 3.4, 9); } continue; } const eye = polar(s.p, s.a, -300), d = len(eye, hold), slack = s.mode === 'stuck' ? (1 - (s.taut || 0)) * Math.min(230, 60 + d * .16) : s.mode === 'fly' ? 40 : 0; this.thread(R, eye, hold, slack, s.mode === 'home' || s.taut > .6 ? 4.4 : 2.7, 1 + i * .37); }
    super.drawActors(R, k, F, o);
    for (const [n, s, i] of live) {
      if (s.mode !== 'stuck') { const m = 12, r = this.fx.b, far = s.mode === 'home' ? mix(s.p, s.from, clamp(420 / (len(s.p, s.from) + 1))) : polar(s.p, s.a, -Math.min(520, 520 * s.u + 60)); for (let j = 0; j < m; j++) { const u = j / (m - 1), q = mix(far, s.p, u); r[j * 5] = q[0]; r[j * 5 + 1] = q[1]; r[j * 5 + 2] = (s.mode === 'home' ? 30 : 15) * u ** .7; r[j * 5 + 3] = .75 - .6 * u; r[j * 5 + 4] = u * 500 + F * 40; } R.pig = me.def.pigment; R.toPig = 1; R.stroke(r, m, 2 + i); R.reset(); }
      R.pig = me.def.pigment; const z = s.mode === 'stuck' ? .86 : 1; const st = polar(s.p, s.a, -(330 - (s.mode === 'stuck' ? 46 : 0)) * z); R.sprite('i.needle', st[0], st[1], s.a, z, z * 1.15); if (s.mode === 'stuck') { const e = polar(st, s.a, 14); R.sprite('i.tassel', e[0], e[1], 90 + Math.sin(this.X * 2.4 + i) * 7, .8); } R.reset();
    }
    if (o.boxes) for (const [n, s] of live) if (s.mode !== 'stuck') R.circle(s.p[0], s.p[1], 44, 1, 1);
  }
  boxes(R, A, F) { if (A.id !== 'i') return super.boxes(R, A, F); const J = A.J, W = p => this.world(A, p); for (const [p, r] of A.rig.hurt(J)) { const w = W(p); R.circle(w[0], w[1], r, 0, .8); } const s = A.segs[A.si], t = F - s.t + s.off, sp = s.c.spec, P = A.rig.points(J, 1); (sp.active || []).forEach((a, i) => { if (t < a[0] - .01 || t >= a[1] + 1) return; const l = Array.isArray(sp.boxes[0][0]) ? sp.boxes[i] : sp.boxes; for (const [n, r] of l) { const w = W(P[n]); R.circle(w[0], w[1], r, 1, 1); } }); }
}
