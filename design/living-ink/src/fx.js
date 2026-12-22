'use strict';
// Live ink: strokes that dry along their path, drops that stain the stage, blooms, spikes and rings.
// Effects run on the scene clock, so they keep moving while both fighters are frozen in hitlag.

const GROUND = 1610;
class FX {
  constructor() { this.clear(); }
  clear() { this.trails = []; this.drops = []; this.stains = []; this.spikes = []; this.blooms = []; this.puffs = []; this.rings = []; this.slips = []; this.flash = []; this.sh = [0, 0, 0, 0]; this.zoom = 0; this.inv = 0; this.time = 0; this.r = rng(77); this.b = new Float64Array(6000); }
  rnd(a, b) { return a + (b - a) * this.r(); }
  trail(o) { const t = { rows: [], live: true, born: this.time, seed: this.r() * 5, w: 60, pig: 0, ink: 0, dry: .06, rate: 1.9, ...o }; this.trails.push(t); return t; }
  dust(x, y, k = 1, dir = 0) { for (let i = 0; i < 6; i++) { const s = i % 2 ? 1 : -1, v = this.rnd(160, 620) * k; this.puffs.push({ x: x + s * this.rnd(10, 60), y: y - 6, vx: s * v + dir * 400, vy: -this.rnd(20, 190) * k, a: this.rnd(-20, 20), f: s, s: this.rnd(.5, 1.1) * k, t: 0, L: this.rnd(.28, .5), n: Math.floor(this.r() * 4) }); } this.spray(x, y - 4, -90, 7, 420 * k, 80, 7, 0, 1); }
  spray(x, y, deg, n, v, spread, r, pig, ink) { for (let i = 0; i < n; i++) { const a = (deg + (this.r() + this.r() - 1) * spread) * D2R, s = v * (.25 + this.r() ** 1.6 * 1.1); this.drops.push({ x, y, vx: Math.cos(a) * s, vy: Math.sin(a) * s, r: r * (.25 + 1.1 * this.r() ** 3), pig, ink: ink || (ink === undefined && this.r() < .4 ? 1 : 0), t: 0, L: this.rnd(.5, 1.3), up: y < 0 }); } }
  bloom(x, y, R, pig, dens = .5, life = 2.4) { this.blooms.push({ x, y, R, pig, dens, t: 0, L: life, seed: this.r() * 9 }); }
  ring(x, y, r0, r1, w, ang, sq, pig, ink, life = .5) { this.rings.push({ x, y, r0, r1, w, ang, sq, pig, ink, t: 0, L: life, seed: this.r() * 5 }); }
  shake(deg, p) { this.sh[2] += Math.cos(deg * D2R) * p; this.sh[3] += Math.sin(deg * D2R) * p; }
  impact(x, y, deg, pow, pig, lag, ko) {
    const n = Math.round(12 + pow * 22), R = 170 + pow * 400;
    this.flash.push({ x, y, s: 1.2 + pow * 2.6, t: 0, L: Math.min(.2, lag * .55 + .03), a: this.rnd(0, 360) });
    for (let i = 0; i < n; i++) { const a = deg + (i + (this.r() - .5) * .8) / n * 360, f = (.5 + .5 * Math.cos((a - deg) * D2R)) ** 1.6, L = R * (.35 + .7 * this.r()) * (.45 + 1.05 * f); this.spikes.push({ x, y, a, L, r: R * .17, w: .5 + 1.3 * this.r() ** 2 + f * .5 + pow * .3, pig, ink: i % 5 > 2 ? 0 : 1, t: -this.r() * .025, L0: lag * .7 + this.rnd(.16, .34), n: Math.floor(this.r() * 4) }); }
    this.spray(x, y, deg, Math.round(14 + pow * 46), 1200 + pow * 2300, 62, 11 + pow * 15, pig); this.spray(x, y, deg + 180, Math.round(5 + pow * 12), 900, 90, 9, pig);
    this.ring(x, y, 40, R * 1.05, 10 + pow * 14, deg, .34, pig, 1, .34 + pow * .2); if (pow > .35) this.bloom(x + Math.cos(deg * D2R) * 90, y + Math.sin(deg * D2R) * 90, 300 + pow * 480, pig, .34 + pow * .16, 1.3 + pow * 1.3);
    this.shake(deg, 900 + pow * 5200); this.zoom = Math.max(this.zoom, pow * .055); if (ko) this.inv = lag + .05;
  }
  burstKO(x, y, deg, pig) {
    for (let i = 0; i < 30; i++) { const a = deg + (this.r() + this.r() - 1) * 44; this.spikes.push({ x, y, a, L: this.rnd(900, 2900), r: 30, w: this.rnd(3, 9), pig, ink: i % 3 ? 0 : 1, t: -this.r() * .06, L0: this.rnd(.45, .85), n: i % 4, back: 1 }); }
    this.bloom(x, y, 1500, pig, .6, 2.6); this.bloom(x + Math.cos(deg * D2R) * 700, y + Math.sin(deg * D2R) * 700, 900, pig, .45, 2.2); this.spray(x, y, deg, 90, 5200, 50, 20, pig); this.shake(deg, 11000);
  }
  step(h) {
    this.time += h; const s = this.sh; for (const i of [0, 1]) { s[i + 2] += (-s[i] * 5200 - s[i + 2] * 34) * h; s[i] += s[i + 2] * h; } this.zoom *= Math.exp(-h * 9); this.inv = Math.max(0, this.inv - h);
    const life = (L, f) => { let j = 0; for (let i = 0; i < L.length; i++) { const p = L[i]; p.t += h; if (f(p) !== false) L[j++] = p; } L.length = j; };
    life(this.drops, p => { p.vy += 5200 * h; const d = Math.exp(-h * 1.5); p.vx *= d; p.vy *= d; p.x += p.vx * h; p.y += p.vy * h; if (p.up && p.y > 2 && Math.abs(p.x) < GROUND) { this.stains.push({ x: p.x, y: 5 + this.r() * 12, w: p.r * (2 + Math.min(4, Math.abs(p.vx) * .0012)), h: p.r * .5, pig: p.pig, ink: p.ink, t: 0, L: 3.2 }); return false; } return p.y < 3000 && p.t < 3; });
    life(this.stains, p => p.t < p.L); life(this.spikes, p => p.t < p.L0); life(this.blooms, p => p.t < p.L); life(this.rings, p => p.t < p.L); life(this.flash, p => p.t < p.L); life(this.slips, p => p.cut === undefined || p.t - p.cut < 1.5);
    life(this.puffs, p => { const d = Math.exp(-h * 6); p.vx *= d; p.vy *= d; p.x += p.vx * h; p.y += p.vy * h; return p.t < p.L; });
    let j = 0; for (const t of this.trails) if (t.live || this.time - t.end < 1.4) this.trails[j++] = t; this.trails.length = j;
  }
  mark(R, p) { R.pig = p.pig; R.toPig = p.ink ? 0 : 1; }
  drawBack(R, k) {
    for (const p of this.blooms) { this.mark(R, p); const u = p.t / p.L, g = .95 * (1 - Math.exp(-p.t * 5.5)) + .05 * u; R.alpha = 1; R.box(p.x, p.y, p.R, p.R, 0, MODE.BLOOM, p.seed, g * .8, p.dens * (1 - sstep(.35, 1, u))); } R.reset();
  }
  drawMid(R, k, dt) {
    for (const p of this.stains) { this.mark(R, p); R.alpha = 1 - sstep(.5, 1, p.t / p.L); R.box(p.x, p.y, p.w * Math.min(1, .4 + p.t * 14), p.h, 0, MODE.DROP, 0, 0, 0); } R.reset();
    for (const t of this.trails) this.drawTrail(R, t);
    for (const s of this.slips) this.drawSlip(R, s);
    this.drawRings(R, true); this.drawSpikes(R, true); // a KO burst stays behind whoever is still standing
    R.reset(); for (const p of this.puffs) { const u = p.t / p.L, s = p.s * (.6 + 1.1 * (1 - (1 - u) ** 3)); R.dis = u * .95; R.far = .5; R.sprite('f.dust' + p.n, p.x, p.y - s * 16, p.a * p.f, s * p.f, s); } R.reset();
  }
  drawTrail(R, t) {
    const P = t.rows, n0 = P.length / 3; if (n0 < 2) return; const b = this.b, hx = t.head; let m = 0, L = 0;
    // resample the recorded path with a spline so a whip crack stays a curve
    const X = i => P[clamp(i, 0, n0 - 1) * 3], Y = i => P[clamp(i, 0, n0 - 1) * 3 + 1], put = (x, y, tm) => { if (m >= 1180) return; if (m) L += Math.hypot(x - b[m * 5 - 5], y - b[m * 5 - 4]); b[m * 5] = x; b[m * 5 + 1] = y; b[m * 5 + 3] = tm; b[m * 5 + 4] = L; m++; };
    for (let i = 0; i < n0 - 1; i++) { const d = Math.hypot(X(i + 1) - X(i), Y(i + 1) - Y(i)), q = d > 260 ? 8 : d > 90 ? 5 : d > 30 ? 2 : 1; for (let j = 0; j < q; j++) { const u = j / q, u2 = u * u, u3 = u2 * u, c = f => .5 * (2 * f(i) + (f(i + 1) - f(i - 1)) * u + (2 * f(i - 1) - 5 * f(i) + 4 * f(i + 1) - f(i + 2)) * u2 + (3 * f(i) - f(i - 1) - 3 * f(i + 1) + f(i + 2)) * u3); put(c(X), c(Y), lerp(P[i * 3 + 2], P[i * 3 + 5], u)); } } put(X(n0 - 1), Y(n0 - 1), P[n0 * 3 - 1]); if (t.live && hx) put(hx[0], hx[1], this.time);
    if (L < 12) return; const end = t.live ? 0 : this.time - t.end;
    for (let i = 0; i < m; i++) { const j = i * 5, f = b[j + 4] / L, age = this.time - b[j + 3]; b[j + 2] = t.w * Math.min(1, .12 + (f * 2.6) ** .8) * (1 - (t.live ? .2 : .72) * sstep(.8, 1, f)) * (1 + .12 * Math.min(1, end * 3)); b[j + 3] = t.dry + age * t.rate * (.75 + .5 * (1 - f)) + .34 * (1 - f) ** 2 + end * .35; }
    this.mark(R, t); R.stroke(b, m, t.seed, 1); if (t.core) { R.toPig = 1; for (let i = 0; i < m; i++) b[i * 5 + 2] *= .3; R.stroke(b, m, t.seed + 1, 1); }
  }
  // Zibel's side special: a hairline until the cut, then the whole stroke fills at once.
  drawSlip(R, s) {
    const b = this.b, n = 40, dx = s.x1 - s.x0, grow = clamp(s.t / .085), c = s.cut === undefined ? -1 : s.t - s.cut; let L = 0;
    for (let i = 0; i < n; i++) { const u = i / (n - 1) * EASE.out(grow), j = i * 5; b[j] = s.x0 + dx * u; b[j + 1] = s.y - Math.sin(u * Math.PI * 1.9) * 34 - u * 26; L = Math.abs(dx) * u; b[j + 4] = L; const bell = Math.sin(Math.PI * clamp(u * .96 + .02)) ** .45; b[j + 2] = bell * (c < 0 ? 5 + 26 * Math.exp(-s.t * 13) : 7 + 118 * Math.min(1, EASE.snap(clamp(c / .07))) * (1 - .25 * sstep(.1, .7, c))); b[j + 3] = c < 0 ? .02 : .02 + 1.15 * EASE.in2(clamp(c / .95 - (1 - u) * -.15)); }
    R.pig = s.pig; R.toPig = c < 0 ? 0 : 1; R.stroke(b, n, s.seed); if (c >= 0) { R.toPig = 0; for (let i = 0; i < n; i++) { b[i * 5 + 1] += 46; b[i * 5 + 2] *= .16; } R.stroke(b, n, s.seed + 2); }
  }
  drawRings(R, back) {
    for (const p of this.rings) { if (!!p.back !== back || p.t < 0) continue; this.mark(R, p); const u = p.t / p.L, r = lerp(p.r0, p.r1, EASE.out(u)), b = this.b, c = Math.cos(p.ang * D2R), s = Math.sin(p.ang * D2R); for (let i = 0; i < 49; i++) { const a = i / 48 * TAU * .93 + p.seed * 7, x = Math.cos(a) * r * p.sq, y = Math.sin(a) * r, j = i * 5; b[j] = p.x + x * c - y * s; b[j + 1] = p.y + x * s + y * c; b[j + 2] = p.w * Math.sin(Math.PI * clamp(i / 48 + .04)) ** .5 * (1 - u * .5); b[j + 3] = .05 + u * u * 1.1; b[j + 4] = i * r * .13; } R.stroke(b, 49, p.seed); }
  }
  drawSpikes(R, back) {
    for (const p of this.spikes) { if (p.t < 0 || !!p.back !== back) continue; this.mark(R, p); const u = p.t / p.L0, o = p.r + p.L * EASE.snap(u), i = p.r + (p.L * .96) * EASE.in(u), c = Math.cos(p.a * D2R), s = Math.sin(p.a * D2R); const q = this.b; q[0] = p.x + c * i; q[1] = p.y + s * i; q[2] = p.x + c * (i + o) / 2; q[3] = p.y + s * (i + o) / 2; q[4] = p.x + c * o; q[5] = p.y + s * o; R.ribbon('f.spike' + p.n, q, 3, 0, 260, p.w * (1 - u * u * .7)); }
  }
  drawFront(R, k, dt) {
    this.drawRings(R, false); this.drawSpikes(R, false);
    for (const p of this.drops) { this.mark(R, p); const v = Math.hypot(p.vx, p.vy), st = 1 + Math.min(4.5, v * .0011); R.box(p.x + p.vx * dt, p.y + p.vy * dt, p.r * st, p.r, Math.atan2(p.vy, p.vx) / D2R, MODE.DROP, 0, Math.min(1, v * .001), 0); } R.reset();
    for (const p of this.flash) { const u = p.t / p.L; R.toPig = -1; const s = p.s * (.75 + .5 * EASE.out(u)); R.alpha = 1 - sstep(.6, 1, u); R.sprite('f.blot0', p.x, p.y, p.a, s); R.sprite('f.blot2', p.x, p.y, p.a + 70, s * .9); } R.reset();
  }
}
