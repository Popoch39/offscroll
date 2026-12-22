'use strict';
// Brush lettering, effects and scenery shared by the scenes.

const GLYPH = {
  A: [[[.02, 1], [.5, 0]], [[.46, 0], [1, 1]], [[.22, .64], [.8, .62]]], B: [[[.1, 0], [.12, 1]], [[.06, .03], [.8, .1], [.72, .42], [.16, .48]], [[.16, .48], [.95, .58], [.84, .94], [.08, .98]]],
  C: [[[.92, .14], [.5, 0], [.06, .45], [.4, 1], [.95, .86]]], D: [[[.1, 0], [.12, 1]], [[.04, .03], [.8, .16], [.92, .6], [.6, .94], [.08, .99]]],
  E: [[[.12, .02], [.12, 1]], [[.06, .04], [.9, 0]], [[.12, .49], [.74, .46]], [[.1, .98], [.96, .94]]], F: [[[.12, .02], [.12, 1.04]], [[.06, .04], [.92, 0]], [[.12, .5], [.72, .46]]],
  G: [[[.9, .14], [.5, 0], [.06, .45], [.36, 1], [.86, .9], [.86, .58]], [[.52, .56], [1, .54]]], H: [[[.1, 0], [.1, 1]], [[.9, 0], [.9, 1.05]], [[.1, .52], [.9, .47]]], I: [[[.5, 0], [.5, 1]]],
  L: [[[.12, 0], [.12, .98]], [[.08, .97], [.92, .93]]], M: [[[.06, 1], [.14, 0]], [[.12, 0], [.5, .7]], [[.5, .7], [.88, 0]], [[.86, 0], [.96, 1.04]]], N: [[[.1, 1], [.12, 0]], [[.1, .02], [.9, .98]], [[.9, 1], [.9, -.03]]],
  O: [[[.5, 0], [.05, .45], [.45, 1], [.95, .55], [.55, 0], [.4, .02]]], P: [[[.1, 0], [.12, 1.05]], [[.04, .04], [.88, .12], [.76, .52], [.14, .56]]], R: [[[.1, 0], [.12, 1]], [[.04, .04], [.86, .12], [.74, .48], [.14, .54]], [[.4, .54], [1, 1.02]]],
  S: [[[.9, .12], [.48, 0], [.12, .24], [.5, .5], [.88, .76], [.5, 1], [.06, .88]]], T: [[[0, .05], [1, 0]], [[.5, .03], [.5, 1.05]]], U: [[[.1, 0], [.12, .7], [.5, 1], [.86, .7], [.9, 0]]], W: [[[0, 0], [.26, 1]], [[.26, 1], [.5, .3]], [[.5, .3], [.76, 1]], [[.76, 1], [1, -.03]]],
  0: [[[.5, 0], [.05, .45], [.45, 1], [.95, .55], [.55, 0], [.4, .02]]], 1: [[[.22, .2], [.56, 0]], [[.56, 0], [.54, 1]]], 2: [[[.1, .22], [.5, 0], [.9, .26], [.5, .66], [.06, .97]], [[.06, .97], [1, .92]]], 3: [[[.1, .1], [.6, 0], [.84, .24], [.4, .46]], [[.4, .46], [.95, .62], [.7, .98], [.06, .92]]],
  4: [[[.62, 0], [.04, .66]], [[.02, .66], [1, .62]], [[.7, .3], [.68, 1.05]]], 5: [[[.2, .02], [.16, .44]], [[.18, .03], [.9, 0]], [[.16, .42], [.8, .44], [.86, .84], [.44, 1], [.06, .9]]], 6: [[[.8, .02], [.2, .4], [.14, .84], [.55, 1], [.9, .74], [.56, .48], [.18, .66]]],
  7: [[[.04, .06], [.94, 0]], [[.92, 0], [.5, .5], [.38, 1.04]]], 8: [[[.82, .14], [.46, 0], [.16, .22], [.5, .47], [.88, .76], [.5, 1], [.1, .78], [.5, .47], [.82, .2], [.7, .06]]], 9: [[[.84, .3], [.46, .5], [.14, .26], [.5, 0], [.86, .24], [.74, .7], [.4, 1.03]]],
  '%': [[[.9, .02], [.1, 1]], [[.24, .06], [.06, .24], [.26, .4], [.4, .2], [.22, .05]], [[.78, .6], [.6, .78], [.8, .96], [.96, .76], [.76, .59]]], ':': [[[.4, .3], [.5, .4]], [[.38, .8], [.48, .9]]], '.': [[[.4, .92], [.5, .99]]],
};
function brushText(P, str, x, y, h, o = {}) {
  const adv = c => c === 'I' || c === '1' || c === ':' ? .42 : c === 'M' || c === 'W' || c === '%' ? .92 : c === ' ' ? .5 : .66, gap = (o.gap ?? .16) * h, W = [...str].reduce((s, c) => s + adv(c) * h + gap, -gap);
  let X = o.align === 'center' ? x - W / 2 : o.align === 'right' ? x - W : x; const w = (o.w ?? .085) * h;
  for (const c of str) { const a = adv(c) * h; for (const s of GLYPH[c] || []) { const n = s.length > 2; P.stroke(s.map(p => [X + p[0] * a - (p[1] - .5) * h * (o.slant ?? .12), y - h + p[1] * h]), n ? [w * .8, w * 1.15, w * .9, w * .6] : [w * 1.2, w * .8, w * .95, w * .35], { ch: o.ch, tone: o.tone ?? 1.4, dry: o.dry ?? [.12, .1, .3, .6], rough: .16, halo: o.halo ?? 0, erase: o.erase, bristle: 6, butt: true, edgeDry: .2 }); } X += a + gap; }
  return W;
}

// Huge loaded brush: several overlapping passes so the stroke splits like real bristles.
function sweep(P, pts, w, o = {}) {
  P.stroke(pts, w, { ch: o.ch, tone: o.tone ?? [1, .9, .8], dry: o.dry ?? [.05, .2, .5, .85], bristle: o.bristle ?? 13, rough: .025, butt: o.butt ?? true, edgeDry: o.edgeDry ?? .42, cover: o.cover ?? .85, conv: 1, fx: 1, halo: o.halo ?? 0, seed: o.seed ?? 3, edge: .3, rim: o.rim ?? 0 });
}

// Impact: a flash of bare paper, then thin and thick strokes thrown mostly along the launch direction.
function burst(P, c, deg, R, o = {}) {
  if (P.sil) return; const r = rng(o.seed ?? 2), n = o.n ?? 26, ch = o.ch || 'V', fl = [];
  for (let i = 0; i < 34; i++) { const a = i / 34 * 360, f = .5 + .5 * Math.cos((a - deg) * D2R); fl.push(polar(c, a, R * (i % 2 ? .3 : .5 + r() * .22) * (.75 + .5 * f))); }
  P.wash(fl, { tone: 0, rough: 1, halo: 0, mott: 0, grain: 0 });
  for (let i = 0; i < n; i++) {
    const a = deg + (i + (r() - .5) * .7) / n * 360, f = Math.pow(.5 + .5 * Math.cos((a - deg) * D2R), 1.5), L = R * (.3 + .75 * r()) * (.45 + .95 * f), a0 = polar(c, a, R * (.34 + .16 * r())), k = i % 5 > 2, w = R * (.014 + .04 * r() * r() + .018 * f);
    P.stroke([a0, polar(a0, a + 2, L * .5), polar(a0, a, L)], [[0, w * .3], [.18, w], [.5, w * .6], [1, .4]], { ch: k ? ch : 'K', tone: k ? 1.1 : 1.35, dry: [.05, .2, .6], bristle: 4, seed: i * 3 + 1 });
  }
  P.splat(c, deg, { ch, n: o.drops ?? 50, spread: 60, from: R * .5, dist: R * 1.4, size: R * .055, seed: (o.seed ?? 2) + 5 }); P.splat(c, deg, { n: 30, spread: 100, from: R * .4, dist: R * 1.2, size: R * .05, seed: (o.seed ?? 2) + 9 });
}

function groundStroke(P, x0, x1, y, w, o = {}) {
  const m = (x0 + x1) / 2; P.stroke([[x0, y + 6], [mix([x0], [x1], .3)[0] || m, y - 2], [m, y + 3], [x1, y - 4]], [w * .5, w, w * .8, w * .4], { tone: o.tone ?? [.9, 1.1, .8, .5], dry: o.dry ?? [.55, .3, .45, .85], bristle: 11, rough: .05, butt: true, edgeDry: .5, conv: 1, fx: 1, seed: o.seed ?? 8 });
}

// Pale ridge: dark at the crest, dissolving into mist.
function ridge(P, pts, depth, tone, o = {}) {
  const top = curve(pts, false, 12), base = Math.max(...pts.map(p => p[1])) + depth, poly = top.concat([[pts[pts.length - 1][0], base], [pts[0][0], base]]), xs = top.map(p => p[0]);
  const yAt = x => { let lo = 0, hi = top.length - 1; while (hi - lo > 1) { const m = (lo + hi) >> 1; if (xs[m] > x) hi = m; else lo = m; } return lerp(top[lo][1], top[hi][1], clamp((x - xs[lo]) / (xs[hi] - xs[lo] || 1))); };
  P.wash(poly, { tone: (x, y) => { const d = y - yAt(x); return tone * Math.pow(clamp(1 - d / depth), 1.8) * (.75 + .5 * noise(x * .008, y * .008)); }, knock: o.knock ?? 0, halo: 0, rough: o.rough ?? 2.5, mott: .7, grain: .5, fx: 1 });
  P.clip(poly); // texture strokes run down from the crest
  const r = rng(Math.round(depth + tone * 100)), n = o.tex ?? 60;
  for (let i = 0; i < n; i++) { const x = lerp(xs[0], xs[xs.length - 1], (i + r()) / n), y = yAt(x), v = (xs[xs.length - 1] - xs[0]) / 30; if (yAt(x - v) < y - 3 && yAt(x + v) < y - 3) { r(); r(); continue; } const sl = Math.sign(yAt(x + 20) - yAt(x - 20)) || 1, L = Math.min(depth * .4, v * 2.2) * (.4 + r() * .7); P.stroke([[x, y + 4], [x + sl * L * .35, y + L * .5], [x + sl * L * .5, y + L]], [1, 3 + r() * 5, 1], { tone: [tone * 1.2, tone * .9, tone * .3], dry: [.2, .4, .8], bristle: 5, fx: 1, seed: i }); }
  P.clip(null);
  if (o.line) P.stroke(top.filter((_, i) => i % 3 === 0), [1, 4, 2, 5, 1], { tone: tone * 1.3, dry: [.4, .3, .6, .3], fx: 1 });
}

// Personal seal, pressed in the fighter's own pigment.
function seal(P, x, y, s, ch, who) {
  P.wash([[x - s, y - s * .96], [x + s * .97, y - s], [x + s, y + s * .97], [x - s * .96, y + s]], { ch, tone: 1.15, rough: 2.2, halo: 0, mott: .7, grain: .9, edge: .3, dry: .12, dryF: .3 });
  const e = (p, w) => P.stroke(p.map(q => [x + q[0] * s, y + q[1] * s]), w.map(v => v * s), { erase: .97, rough: .15, dry: .08 });
  if (who === 'a') { e([[0, .35], [0, -.7]], [.13, .12, .05]); e([[-.02, .3], [-.35, -.05], [-.6, -.5]], [.12, .11, .05]); e([[.02, .3], [.35, -.05], [.6, -.5]], [.12, .11, .05]); e([[0, .3], [.02, .74]], [.14, .06]); }
  else { e([[-.1, -.66], [0, -.78], [.1, -.66]], [.06, .07, .06]); e([[-.6, .5], [-.4, .3], [-.36, -.3], [0, -.55], [.36, -.3], [.4, .3], [.6, .5]], [.08, .1, .1, .1, .1, .1, .08]); e([[-.66, .56], [0, .64], [.66, .56]], [.07, .09, .07]); e([[-.34, 0], [.34, 0]], [.06, .06]); }
}
