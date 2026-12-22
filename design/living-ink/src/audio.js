'use strict';
// Every sound is synthesised here: taiko thumps, paper slaps, brush whooshes and one large bronze bell.
// Slow motion lowers and stretches the sounds with the picture.

class Sfx {
  constructor() { this.on = false; this.ctx = null; }
  toggle(on) {
    this.on = on; if (!on) { if (this.ctx) this.ctx.suspend(); return; } if (this.ctx) { this.ctx.resume(); return; }
    const c = this.ctx = new AudioContext(), comp = c.createDynamicsCompressor(); comp.threshold.value = -14; comp.ratio.value = 5; comp.attack.value = .002; comp.release.value = .16; this.out = c.createGain(); this.out.gain.value = .62; this.out.connect(comp).connect(c.destination);
    // a short wooden room, shared by everything
    const n = Math.floor(c.sampleRate * 1.3), ir = c.createBuffer(2, n, c.sampleRate), r = rng(5); for (let k = 0; k < 2; k++) { const d = ir.getChannelData(k); for (let i = 0; i < n; i++) d[i] = (r() * 2 - 1) * Math.exp(-i / n * 7.5); } this.room = c.createConvolver(); this.room.buffer = ir; const wet = c.createGain(); wet.gain.value = .2; this.room.connect(wet).connect(comp);
    this.noise = c.createBuffer(1, c.sampleRate * 2, c.sampleRate); const d = this.noise.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = r() * 2 - 1;
  }
  env(g, a, d, t = this.t) { const n = this.ctx.createGain(); n.gain.setValueAtTime(0, t); n.gain.linearRampToValueAtTime(g, t + a); n.gain.exponentialRampToValueAtTime(.0001, t + a + d); n.connect(this.out); n.connect(this.room); return n; }
  tone(f0, f1, d, g, type = 'sine', wait = 0) { const c = this.ctx, o = c.createOscillator(), t = this.t + wait; d /= this.k; o.type = type; o.frequency.setValueAtTime(f0 * this.k, t); o.frequency.exponentialRampToValueAtTime(f1 * this.k, t + d * .7); o.connect(this.env(g, .002, d, t)); o.start(t); o.stop(t + d + .05); }
  air(type, f0, f1, f2, d, g, q = 1, a = .002, wait = 0) { const c = this.ctx, s = c.createBufferSource(), f = c.createBiquadFilter(), t = this.t + wait; d /= this.k; s.buffer = this.noise; s.loop = true; f.type = type; f.Q.value = q; f.frequency.setValueAtTime(f0 * this.k, t); f.frequency.exponentialRampToValueAtTime(f1 * this.k, t + d * .4); f.frequency.exponentialRampToValueAtTime(f2 * this.k, t + d); s.connect(f).connect(this.env(g, a / this.k, d, t)); s.start(t, Math.random() * 1.5); s.stop(t + d + .1); }
  play(list, speed) {
    if (!this.on || !this.ctx || this.ctx.state !== 'running') return; this.t = this.ctx.currentTime + .003; this.k = Math.max(.4, Math.min(1, speed) ** .5); const seen = {};
    for (const [kind, v, who] of list) { if (seen[kind]) continue; seen[kind] = 1; const low = who === 'g' ? .62 : 1, p = Math.max(.15, Math.min(1.4, v)); this[kind](p, low); }
  }
  step(v) { this.air('lowpass', 900, 500, 200, .07, .22 * v); }
  stomp(v) { this.tone(92, 38, .26, .55 * Math.min(1, v)); this.air('lowpass', 500, 260, 90, .2, .3 * v); }
  whoosh(v, low) { const d = .14 + v * .13; this.air('bandpass', 420 * low, 2500 * low, 600 * low, d, .34 * v, 1.3, d * .3); }
  hit(v, low) { this.tone(210 * low, 52, .13 + v * .22, .75); this.air('bandpass', 2600, 1300, 500, .05 + v * .1, .8, .7); this.air('highpass', 3800, 3000, 2600, .03, .45); if (v > .4) this.tone(96, 36, .42, .6 * v); }
  ko(v, low) { this.hit(1, low); this.tone(74, 27, .95, 1); this.air('lowpass', 2600, 500, 70, .8, .75, .6); this.tone(1244, 1238, 1.5, .05, 'sine', .02); this.tone(1866, 1851, 1.1, .035, 'sine', .02); }
  cut() { this.air('highpass', 5200, 7200, 4200, .2, .5, .8); this.tone(3130, 3080, .8, .07); this.tone(4710, 4650, .5, .045); this.tone(150, 50, .22, .5); }
  bell(v) { const f = 98; for (const [r, g, d] of [[1, .34, 4.6], [2, .3, 3.6], [2.4, .2, 2.9], [3.01, .16, 2.3], [4.5, .1, 1.5], [5.33, .07, 1.1], [6.7, .05, .7]]) { this.tone(f * r, f * r * .998, d, g * v); this.tone(f * r * 1.004, f * r * 1.002, d * .9, g * v * .5); } this.air('bandpass', 2300, 1400, 900, .08, .5, .9); }
  blast() { this.tone(110, 28, 1.2, 1); this.air('lowpass', 5200, 900, 60, 1.3, .9, .5); this.tone(82, 30, .8, .7, 'sine', .11); }
}
