'use strict';
// Lantern Gorge: a town on stilts between two cliffs, on the night of its lantern festival.
// Distant parts use screen pixels at 2560x1440 with the centre of the screen at (0, 0). Parts of the stage itself use
// paint units / 5, with the surface at y = 0. Pigments: the sky and the rock are dusk, everything lit is light, and
// the cloth and lacquer of the stage take the scenery's cinnabar.

const GORGE_PARTS = (() => {
  // ---------- sky ----------
  const sky = P => {
    P.wash([[-1900, -1000], [1900, -1000], [1900, 900], [-1900, 900]], { ch: 'V', knock: 0, halo: 0, rough: 0, mott: .25, grain: .5, tone: (x, y) => {
      const cloud = fbm(x * .0011 + 3, y * .0042 + 8), side = Math.pow(Math.abs(x) / 1700, 1.6);
      return clamp((.3 * sstep(230, -820, y + (cloud - .5) * 420) + .1 * side) * (.72 + .56 * cloud), 0, .8);
    } });
    const r = rng(41);
    for (let i = 0; i < 15; i++) {
      const y = -760 + i * 62 + r() * 40, x = (r() - .5) * 2500, L = 420 + r() * 620, w = 16 + r() * 34, t = .11 * sstep(260, -700, y) + .02;
      P.stroke([[x - L, y + 14], [x - L * .3, y - 10], [x + L * .4, y + 8], [x + L, y - 12]], [[0, 3], [.3, w], [.7, w * .8], [1, 2]], { ch: 'V', tone: [t, t * .9, t * .5], dry: [.25, .3, .5, .8], bristle: 9, rough: .1, fx: 1, seed: i * 2.3 });
    }
  };
  // The base of the picture, opaque: a translucent wash would lose the hue of its pigment.
  const ember = P => P.wash([[-1900, -1000], [1900, -1000], [1900, 1000], [-1900, 1000]], { ch: 'V', knock: 1, halo: 0, rough: 0, mott: .2, grain: .5, tone: (x, y) => {
    const d = Math.hypot(x / 1500, (y - 60) / (y < 60 ? 760 : 520)), cloud = fbm(x * .0016 + 20, y * .005);
    return .46 * Math.pow(clamp(1 - d * d * .85), 1.4) * (.62 + .76 * cloud);
  } });
  // Bare paper, thickest at the centre: the shader turns it into light.
  const glow = P => P.wash([[-130, -130], [130, -130], [130, 130], [-130, 130]], { knock: 0, halo: 0, rough: 0, mott: 0, grain: 0, tone: (x, y) => { const d = clamp(1 - Math.hypot(x, y) / 124); return 1.5 * d * d * (.35 + .65 * d); } });

  // ---------- rock ----------
  // One slab of a cliff, broken along straight lines: dark at its crest and along its edge, dissolving into the mist below.
  // (x, top): the corner over the void. dir: +1 when the rock is on the right.
  function slab(P, x, top, w, dir, o) {
    const r = rng(o.seed), edge = [[x, top]]; let X = x, y = top;
    while (y < 880) { const fall = 46 + r() * 120; y += fall; edge.push([X + dir * (r() * 10 - 3), y]); if (r() < .72) { X -= dir * (6 + r() * 26); edge.push([X, y + 5 + r() * 12]); y += 12; } else { X += dir * (8 + r() * 22); edge.push([X, y + 8 + r() * 22]); y += 22; } }
    const crest = [[x + dir * w, top - o.rise - r() * 30]]; for (let i = 1; i < 6; i++) { const u = 1 - i / 6, v = x + dir * w * (u + (r() - .5) * .08), h = top - o.rise * u - r() * 34 * (i % 2); crest.push([v, h + 16], [v - dir * 10, h]); }
    const poly = [...crest, ...edge, [x + dir * w, 900]], xAt = Y => { let i = 0; while (i < edge.length - 2 && edge[i + 1][1] < Y) i++; const p = edge[i], q = edge[i + 1]; return lerp(p[0], q[0], clamp((Y - p[1]) / (q[1] - p[1] || 1))); };
    const fade = Y => 1 - .86 * sstep(top + o.tall * .25, top + o.tall, Y), t = o.tone;
    P.wash(poly, { ch: 'V', knock: .94, halo: 0, rough: 2.2, mott: .55, grain: .6, fx: 1, tone: (a, c) => t * fade(c) * (.72 + .5 * sstep(130, 0, (a - xAt(c)) * dir) + .3 * sstep(top + 150, top, c)) });
    P.wash(poly, { knock: 0, halo: 0, rough: 2.2, mott: .8, grain: .7, fx: 1, tone: (a, c) => o.ink * fade(c) * (.3 + .8 * sstep(.45, .8, noise(a * .012 + o.seed, c * .003)) + .5 * sstep(70, 0, (a - xAt(c)) * dir)) });
    P.clip(poly);
    // Long fibres down the face, then short breaks across it.
    const n = Math.round(w / 9); for (let i = 0; i < n; i++) { const d = Math.pow(r(), 1.25) * w, Y = top - o.rise * d / w + r() * o.tall * .75, L = 60 + r() * 190, k = o.ink * 3.2 * fade(Y), a = x + dir * d; P.stroke([[a, Y], [a + (r() - .5) * 7, Y + L * .35], [a + (r() - .5) * 9, Y + L * .7], [a + (r() - .5) * 14, Y + L]], [[0, 1], [.25, 1.6 + r() * 3.4], [.7, 1.4], [1, .4]], { tone: [k, k * .8, k * .3], dry: [.12, .38, .8], bristle: 4, rough: .2, fx: 1, seed: i * 1.7 }); }
    for (let i = 0; i < n * .5; i++) { const Y = top + r() * o.tall * .8, a = xAt(Y) + dir * r() * r() * w * .8, L = 14 + r() * 46, k = o.ink * 3 * fade(Y); P.stroke([[a, Y], [a + dir * L * .5, Y + 3 + r() * 5], [a + dir * L, Y - 2]], [1.6, 2.8, .5], { tone: [k, k * .5], dry: [.1, .4, .8], bristle: 3, fx: 1 }); }
    P.clip(null);
    for (let i = 0; i < edge.length - 1; i++) { if (r() < .2) continue; const p = edge[i], q = edge[i + 1], k = o.ink * 4.2 * fade(p[1]); P.stroke([p, mix(p, q, .5), q], [2.6, 1.6 + r() * 2.6, 1.2], { tone: k, dry: [.08, .3, .4], bristle: 3, fx: 1 }); }
    for (let i = 1; i < crest.length - 1; i++) P.stroke([crest[i], crest[i + 1]], [2.2, 3, 1.4], { tone: o.ink * 4.2, dry: [.1, .3, .4], bristle: 3, fx: 1 });
    // Grass and shrubs that hold on to the crest.
    for (let i = 0; i < w / 14; i++) { const u = r(), a = x + dir * w * u, c = top - o.rise * u + 4; for (let j = 0; j < 4; j++) P.stroke([[a + j * 3, c], [a + j * 3 + (r() - .5) * 12, c - 9 - r() * 15]], [2.4, .4], { tone: o.ink * 3.4, dry: [.05, .4], fx: 1 }); }
  }
  // A pine that leans out over the void.
  function pine(P, x, y, s, dir, t) {
    const f = (a, b) => [x + a * s * dir, y + b * s], r = rng(Math.round(x * 3 + y));
    P.stroke([f(-20, 14), f(10, -6), f(36, -4), f(62, -26), f(92, -30)], [6 * s, 5 * s, 4 * s, 2.6 * s, 1], { tone: t * 1.25, dry: [.05, .2, .3], bristle: 4, fx: 1 });
    for (const [a, b, w] of [[34, -22, 34], [70, -44, 40], [96, -38, 28], [58, -8, 22], [18, -26, 22]]) for (let i = 0; i < 17; i++) { const k = (i / 16 - .5) * 2, c = f(a + k * w, b + Math.abs(k) * 7 - r() * 4); P.stroke([c, [c[0] + (k * 5 + r() * 3) * s * dir, c[1] - (12 - Math.abs(k) * 5) * s]], [1.7 * s, .4], { tone: t * (.8 + r() * .6), dry: .1, fx: 1 }); }
  }

  // Needles of stone, dissolving before they reach the river.
  const far = P => {
    const r = rng(77);
    for (const [x, w, top, t] of [[-1500, 330, -560, .22], [-1180, 250, -640, .25], [-690, 170, -330, .17], [-900, 260, -500, .24], [-520, 210, -450, .21], [-300, 120, -150, .14], [-400, 120, -290, .19], [290, 110, -90, .13], [430, 190, -300, .19], [620, 150, -210, .17], [780, 250, -520, .24], [1010, 180, -360, .2], [1260, 300, -610, .25], [1580, 280, -440, .22]]) {
      const L = [], R = [], n = 10; let lx = -.1, rx = .1;
      for (let i = 0; i <= n; i++) { const v = i / n, y = lerp(top, 480, Math.pow(v, 1.15)); L.push([x + lx * w, y], [x + (lx - .015) * w, y + 14 + r() * 20]); R.push([x + rx * w, y + r() * 20], [x + (rx + .02) * w, y + 26]); lx -= r() * (i % 3 === 1 ? .085 : .03) + .006; rx += r() * (i % 3 === 0 ? .085 : .03) + .006; }
      const poly = [[x - w * .03, top - w * .13], [x + w * .05, top - w * .1], ...R, ...L.reverse()], fade = y => 1 - sstep(top + 60, Math.min(430, top + 780), y);
      P.wash(poly, { ch: 'V', knock: 0, halo: 0, rough: 2.4, mott: .6, grain: .5, fx: 1, tone: (X, y) => t * 1.25 * fade(y) * (.7 + .65 * sstep(-w * .12, w * .2, X - x)) });
      P.clip(poly);
      for (let i = 0; i < w / 8; i++) { const X = x + (r() - .5) * w * .6, y = top + r() * 460, H = 50 + r() * 130; P.stroke([[X, y], [X + 3, y + H * .5], [X - 2, y + H]], [.6, 1.2 + r() * 3, .5], { ch: 'V', tone: [t * fade(y), t * .7 * fade(y), 0], dry: [.15, .4, .8], bristle: 4, fx: 1 }); }
      P.clip(null);
      for (let i = 0; i < 6; i++) { const X = x + (i / 5 - .5) * w * .22; P.stroke([[X, top + 6], [X + r() * 6 - 3, top - 10 - r() * 14]], [3.4 + r() * 3, .6], { ch: 'V', tone: t * 1.2, dry: [.05, .5], fx: 1 }); }
    }
    // A waterfall far up the gorge, left in bare paper.
    for (let i = 0; i < 7; i++) P.stroke([[64 + i * 7, -40 + r() * 20], [66 + i * 7, 160], [60 + i * 10, 420]], [1, 1.6, .6], { ch: 'V', tone: [.22, .1, 0], dry: [.2, .5, .8], fx: 1 });
  };

  const cliff = P => {
    // From the far slabs, pale and low, to the near ones, which leave the picture.
    for (const [x, top, w, rise, tone, ink, tall] of [[-720, -300, 420, 60, .24, .05, 620], [-860, -640, 520, 90, .34, .08, 860], [-800, 40, 460, 40, .27, .06, 420], [-1010, -430, 700, 170, .44, .12, 860], [-1080, -30, 700, 60, .42, .12, 640], [-1290, -700, 620, 160, .58, .19, 1100]]) slab(P, x, top, w + 300, -1, { tone, ink, rise, tall, seed: Math.round(-x + top) });
    for (const [x, top, w, rise, tone, ink, tall] of [[760, -210, 420, 50, .24, .05, 560], [850, -560, 520, 110, .34, .08, 820], [880, 90, 460, 40, .27, .06, 420], [1040, -680, 700, 130, .42, .11, 900], [1010, -80, 700, 80, .42, .12, 640], [1310, -520, 620, 200, .58, .19, 1100]]) slab(P, x, top, w + 300, 1, { tone, ink, rise, tall, seed: Math.round(x - top + 7) });
    pine(P, -850, -640, 1.25, 1, .62); pine(P, -1000, -420, .9, 1, .6); pine(P, 1032, -684, 1.3, -1, .66); pine(P, 868, -560, .9, -1, .5); pine(P, -1070, -26, .95, 1, .5); pine(P, 1006, -76, .9, -1, .5);
    // The river, a long way down.
    const r = rng(8); for (let i = 0; i < 26; i++) { const y = 560 + i * 11 + r() * 8, x = (r() - .5) * 1700, L = 120 + r() * 420; P.stroke([[x - L, y], [x, y - 5 + r() * 10], [x + L, y]], [1, 3 + r() * 6, .6], { ch: 'V', tone: .16 + r() * .14, dry: [.3, .4, .8], bristle: 6, fx: 1 }); }
  };

  // ---------- the town ----------
  // One house on stilts. (x, y): middle of its floor. dir: side of the cliff that holds it.
  function house(P, x, y, w, h, dir, o = {}) {
    const t = o.tone ?? .62, r = rng(Math.round(x * 7 + y * 3)), roofs = o.roofs ?? 1;
    // props, down and back to the rock
    for (const k of [-.42, -.1, .24]) P.stroke([[x + w * k * -dir, y + 6], [x + w * k * -dir * .5 + dir * w * .3, y + h * (.55 + r() * .3)], [x + dir * w * .62, y + h * 1.25]], [3.6, 3, 1.6], { tone: [t * 1.25, t, t * .4], dry: [.05, .2, .5], bristle: 3, fx: 1 });
    P.stroke([[x - w * .4, y + h * .4], [x + dir * w * .5, y + h * .5]], [2, 2], { tone: t * .8, dry: .2, fx: 1 });
    let bw = w, by = y, bh = h;
    for (let n = 0; n < roofs; n++) {
      const a = bw * .4, top = by - bh;
      P.wash([[x - a, by], [x - a * .97, top], [x + a * .97, top], [x + a, by]], { ch: 'V', tone: (X, Y) => .5 + .45 * noise(X * .05, Y * .05 + 3), knock: 1, halo: 2, rough: 1, mott: .4, grain: .5, fx: 1 });
      // paper screens lit from inside, some of them dark
      const cols = Math.max(3, Math.round(bw / 26)); for (let i = 0; i < cols; i++) { const x0 = lerp(x - a, x + a, i / cols), x1 = lerp(x - a, x + a, (i + 1) / cols), u = r(); if (u < .3) P.wash([[x0, by], [x0, top], [x1, top], [x1, by]], { tone: t * (.7 + r() * .5), knock: 0, halo: 0, rough: .8, fx: 1 }); else if (u < .62) P.wash([[x0 + 2, by - bh * .16], [x0 + 2, top + bh * .3], [x1 - 2, top + bh * .3], [x1 - 2, by - bh * .16]], { tone: 0, knock: .85, halo: 0, rough: .8, fx: 1 }); P.stroke([[x0, by], [x0, top]], 1.5, { tone: t * 1.5, dry: .05, fx: 1 }); }
      P.stroke([[x + a, by], [x + a, top]], 1.6, { tone: t * 1.5, fx: 1 }); for (const v of [.34, .68]) P.stroke([[x - a, by - bh * v], [x + a, by - bh * v]], .9, { tone: t * 1.2, dry: .1, fx: 1 });
      // balcony
      P.stroke([[x - bw * .53, by + 3], [x, by + 2], [x + bw * .53, by + 3]], 3.6, { tone: t * 1.7, dry: [.05, .1, .3], bristle: 4, butt: true, fx: 1 }); P.stroke([[x - bw * .52, by - bh * .2], [x + bw * .52, by - bh * .2]], 1.3, { tone: t * 1.4, dry: .1, fx: 1 });
      for (let i = 0; i <= 9; i++) { const X = lerp(x - bw * .51, x + bw * .51, i / 9); P.stroke([[X, by], [X, by - bh * .22]], .9, { tone: t * 1.3, fx: 1 }); }
      // roof: a thick curve, lifted at both ends
      const e = bw * .66, ry = top + 2, peak = bh * .62, roof = [[x - e, ry - bh * .12, 1], [x - e * .66, ry + bh * .06], [x, ry + bh * .08], [x + e * .66, ry + bh * .06], [x + e, ry - bh * .12, 1], [x + e * .55, ry - peak * .42], [x + e * .22, ry - peak, 1], [x - e * .22, ry - peak, 1], [x - e * .55, ry - peak * .42]];
      P.wash(blob(roof), { tone: (X, Y) => t * (1.25 - .5 * sstep(ry - peak, ry, Y)), knock: 1, halo: 2.4, rough: 1, mott: .4, edge: .3, edgeR: 4, fx: 1 });
      P.clip(blob(roof)); for (let i = 0; i <= 12; i++) { const u = i / 12 * 2 - 1; P.stroke([[x + e * .24 * u, ry - peak], [x + e * .6 * u, ry - peak * .4], [x + e * 1.0 * u, ry + bh * .06]], [.7, 1.1, 1.4], { erase: .5, dry: [.2, .3, .5], fx: 1 }); } P.clip(null);
      P.stroke([[x - e * .26, ry - peak - 2], [x, ry - peak + 1], [x + e * .26, ry - peak - 2]], [2.5, 3.6, 2.5], { tone: t * 1.9, dry: .05, fx: 1 });
      // lanterns under the eaves
      for (const s of [-1, 1]) if (r() < .85) { const X = x + s * e * .84, Y = ry + bh * .1; P.stroke([[X, Y - bh * .1], [X, Y + 4]], .8, { tone: t * 1.4, fx: 1 }); P.wash(limb([[X, Y + 7], [X, Y + 15]], [5, 6.5, 5]), { ch: 'V', tone: .85, knock: 1, halo: 1.6, rough: .5, fx: 1 }); }
      by = top - peak * .82; bw *= .68; bh *= .8;
    }
  }
  function bridge(P, a, b, sag, t) {
    const at = u => [lerp(a[0], b[0], u), lerp(a[1], b[1], u) + sag * 4 * u * (1 - u)], line = d => Array.from({ length: 9 }, (_, i) => { const p = at(i / 8); return [p[0], p[1] + d]; });
    P.stroke(line(0), 2.6, { tone: t * 1.4, dry: [.05, .2, .1], bristle: 3, fx: 1 }); P.stroke(line(-22), 1.2, { tone: t * 1.2, dry: .1, fx: 1 });
    for (let i = 1; i < 16; i++) { const p = at(i / 16); P.stroke([p, [p[0], p[1] - 22]], .8, { tone: t, fx: 1 }); P.stroke([[p[0] - 3, p[1] + 3], [p[0] + 3, p[1] + 3]], 1.4, { tone: t * 1.4, fx: 1 }); }
  }
  // Both sides of the gorge, drawn where they stand in the picture.
  const townLeft = P => { house(P, -905, -545, 104, 40, -1, { tone: .46, roofs: 2 }); house(P, -1165, -420, 170, 58, -1, { tone: .6, roofs: 2 }); bridge(P, [-1075, -415], [-905, -330], 26, .5); house(P, -860, -316, 118, 44, -1, { tone: .5 }); house(P, -1020, -110, 190, 64, -1, { tone: .64, roofs: 3 }); house(P, -1290, -60, 200, 66, -1, { tone: .72, roofs: 2 }); bridge(P, [-1195, 30], [-1010, 170], 24, .5); house(P, -1030, 210, 150, 54, -1, { tone: .5, roofs: 2 }); house(P, -1230, 330, 190, 62, -1, { tone: .55 }); };
  const townRight = P => { house(P, 1120, -590, 150, 52, 1, { tone: .56, roofs: 3 }); house(P, 905, -400, 112, 42, 1, { tone: .48, roofs: 2 }); bridge(P, [955, -396], [1150, -330], 26, .5); house(P, 1240, -290, 186, 62, 1, { tone: .68, roofs: 2 }); house(P, 975, -120, 170, 58, 1, { tone: .58, roofs: 2 }); house(P, 1190, 40, 200, 66, 1, { tone: .66, roofs: 2 }); bridge(P, [1000, 180], [1110, 60], 20, .5); house(P, 1000, 230, 132, 48, 1, { tone: .48 }); house(P, 1260, 300, 180, 60, 1, { tone: .55, roofs: 2 }); };

  // ---------- lanterns ----------
  // A paper lantern: rings of bamboo under oiled paper, hot at the heart. Its centre is (x, y).
  function lantern(P, x, y, rx, ry, o = {}) {
    const n = o.ribs ?? 6, t = o.ink ?? 1, k = rx / 30, body = []; for (let i = 0; i < 60; i++) { const a = i / 60 * TAU, c = Math.cos(a), s = Math.sin(a); body.push([x + rx * Math.sign(c) * Math.pow(Math.abs(c), .72), y + ry * s]); }
    P.wash(body, { ch: 'V', knock: 1, halo: o.halo ?? 2.5 * k, rough: .5 * k, mott: .25, grain: .4, edge: .25, edgeR: 5 * k, tone: (X, Y) => { const d = Math.hypot((X - x) / rx, (Y - y - ry * .12) / ry); return lerp(o.core ?? .1, o.rim ?? .95, sstep(.05, 1.02, d)); } });
    P.clip(body); for (let i = 1; i < n; i++) { const v = i / n * 2 - 1, w = rx * 1.02, b = ry * .1 * (1 - Math.abs(v) * .3); P.stroke([[x - w, y + v * ry - b * .4], [x, y + v * ry + b], [x + w, y + v * ry - b * .4]], [.9 * k, .55 * k, .9 * k], { ch: o.ribInk ? 'K' : 'V', tone: o.ribInk ?? o.ribTone ?? .5, dry: [.1, .3, .1], fx: 1 }); } P.clip(null);
    for (const s of [-1, 1]) { const Y = y + s * ry * .97, w = rx * .5; P.stroke([[x - w, Y - s * ry * .02], [x, Y + s * ry * .035], [x + w, Y - s * ry * .02]], ry * .085, { tone: 1.35 * t, dry: [.02, .1, .05], bristle: 4, halo: k, butt: true }); }
  }
  const small = P => { P.stroke([[0, -2], [0, 14]], 1.4, { tone: 1.1 }); lantern(P, 0, 42, 28, 27, { ribs: 7 }); P.stroke([[0, 71], [1, 84], [-1, 100]], [2.4, 3.4, .6], { ch: 'V', tone: 1.1, dry: [0, .2, .6], bristle: 4 }); };
  const tall = P => { P.stroke([[0, -2], [0, 12]], 1.4, { tone: 1.1 }); lantern(P, 0, 50, 20, 37, { ribs: 9 }); P.stroke([[-7, 90], [-8, 106]], [1.6, .5], { tone: .9, dry: [0, .5] }); P.stroke([[7, 90], [8, 108]], [1.6, .5], { tone: .9, dry: [0, .5] }); };
  // A wish let go in the sky: a paper bag over a flame.
  const wish = P => { const b = blob([[-15, 26, 1], [-22, -8], [-15, -30], [0, -35], [15, -30], [22, -8], [15, 26, 1]]); P.wash(b, { ch: 'V', knock: 1, halo: 0, rough: .5, mott: .3, grain: .4, edge: .1, tone: (x, y) => lerp(.06, .8, sstep(26, -40, y)) + .18 * sstep(10, 24, Math.abs(x)) }); P.stroke([[-15, 27], [0, 29], [15, 27]], 1.6, { tone: .5 }); P.stroke([[-7, -31], [-9, 0], [-6, 26]], .7, { ch: 'V', tone: .5, fx: 1 }); P.stroke([[7, -31], [9, 0], [6, 26]], .7, { ch: 'V', tone: .5, fx: 1 }); };
  // The Great Lantern, as big as a house, hung across the gorge. Its pivot is (0, 0), above the picture.
  const great = P => {
    const y = 620, rx = 300, ry = 262;
    for (const x of [-46, 46]) P.stroke([[x * .5, 0], [x * .8, 180], [x, y - ry + 6]], [4, 4.6, 5], { tone: .42, dry: [.15, .25, .1], bristle: 5, fx: 1 });
    lantern(P, 0, y, rx, ry, { ribs: 12, core: .02, rim: .4, ink: .42, halo: 5, ribTone: .22 });
    // The sign of the festival: a scroll that unrolls into a wave. Brushed thin, so that fighters stand out on it.
    P.stroke([[34, y - 6], [10, y - 34], [-30, y - 14], [-22, y + 34], [34, y + 44], [82, y + 2], [66, y - 70], [-4, y - 104], [-86, y - 70], [-108, y + 22], [-62, y + 104], [40, y + 128], [140, y + 92]], [[0, 5], [.2, 12], [.6, 17], [.85, 13], [1, 2]], { ch: 'V', tone: [.5, .46, .4, .3], dry: [.05, .15, .3, .75], bristle: 8, rough: .06, edgeDry: .2, fx: 1 });
    for (const x of [-60, -30, 0, 30, 60]) P.stroke([[x, y + ry + 12], [x * 1.05, y + ry + 60], [x * 1.1 + 3, y + ry + 118 - Math.abs(x) * .5]], [5, 6, 1], { ch: 'V', tone: [.95, .8, .6], dry: [.05, .25, .7], bristle: 5, fx: 1 });
  };

  // ---------- the stage ----------
  const HALF = 806;
  const plank = (P, x0, x1, y, w, seed) => { P.stroke([[x0, y], [lerp(x0, x1, .3), y], [lerp(x0, x1, .7), y], [x1, y]], w, { tone: [1.5, 1.4, 1.4, 1.5], dry: [.1, .08, .14, .2], bristle: 7, rough: .04, halo: 3, butt: true, seed }); };
  // Tiers of brackets, each one shorter than the one above.
  function tier(P, half, y0, y1, tone, n) {
    const h = y1 - y0, poly = [[-half, y0], [half, y0], [half + 4, y0 + h * .3], [half - h * .5, y0 + h * .62], [half - h * .9, y1], [-half + h * .9, y1], [-half + h * .5, y0 + h * .62], [-half - 4, y0 + h * .3]];
    P.wash(poly, { tone: (x, y) => tone * (1 - .32 * sstep(y0, y1, y)), knock: 1, halo: 3, rough: 1.2, mott: .45, edge: .3, edgeR: 6, dryAng: 0, dryF: .1, dry: .1 });
    P.clip(poly);
    for (let i = 0; i <= n; i++) { const x = lerp(-half + h, half - h, i / n); P.stroke([[x - 9, y0 + 2], [x - 9, y1]], 1.1, { erase: .75, dry: [.1, .3, .5] }); P.stroke([[x + 9, y0 + 2], [x + 9, y1]], 1.1, { erase: .75, dry: [.1, .3, .5] }); P.stroke([[x - 22, y1 - 2], [x - 13, y0 + h * .55], [x - 10, y0 + h * .3]], [3, 2, .6], { erase: .55, dry: .2 }); P.stroke([[x + 22, y1 - 2], [x + 13, y0 + h * .55], [x + 10, y0 + h * .3]], [3, 2, .6], { erase: .55, dry: .2 }); }
    const r = rng(n); for (let i = 0; i < n * 3; i++) { const x = (r() - .5) * 2 * half, y = y0 + r() * h, L = 30 + r() * 90; P.stroke([[x - L, y], [x + L, y + 2]], [.5, 1.6, .5], { tone: .7, erase: r() < .4 ? .5 : 0, dry: [.2, .4, .7], bristle: 3 }); }
    P.clip(null);
  }
  const deck = P => {
    tier(P, 300, 98, 152, 1.0, 5); tier(P, 560, 64, 104, 1.15, 10); tier(P, 742, 30, 68, 1.3, 15);
    // Festival cloth, hung in swags from the edge of the boards.
    const n = 16, w = 1500 / n; for (let i = 0; i < n; i++) { const x0 = -750 + i * w, d = 27 + (i % 3) * 3, s = blob([[x0 + 1, 16, 1], [x0 + w - 1, 16, 1], [x0 + w * .82, 16 + d * .7], [x0 + w * .5, 18 + d], [x0 + w * .18, 16 + d * .7]]); P.wash(s, { ch: 'V', tone: (x, y) => .78 + .5 * sstep(16, 46, y), knock: 1, halo: 2, rough: .8, mott: .4, edge: .3, edgeR: 4 }); P.clip(s); for (const k of [.22, .4, .6, .78]) P.stroke([[x0 + w * lerp(.5, k, .5) + (k - .5) * 50, 15], [x0 + w * k, 30], [x0 + w * lerp(.5, k, .7), 18 + d]], [.6, 1.5, .5], { ch: 'V', tone: .55, dry: .2 }); P.clip(null); P.stroke([[x0, 15], [x0 - 1, 34], [x0 + 1, 46]], [3, 4, 1], { tone: 1.25, dry: [0, .1, .4], halo: 1.4 }); }
    // The boards: one loaded stroke, as every floor of the game.
    plank(P, -HALF, HALF, 10, 10, 3); P.stroke([[-HALF + 14, 19.5], [0, 20.5], [HALF - 14, 19.5]], [.8, 1.5, .8], { erase: .8, dry: [.2, .1, .3] });
    for (let i = 1; i < 20; i++) { const x = -HALF + i * 80.6; P.stroke([[x, 3], [x + 1, 17]], .7, { erase: .55, dry: .2 }); }
    // Corner posts with lacquered caps: the ledges, seen from far away.
    for (const s of [-1, 1]) { P.stroke([[s * (HALF - 9), 0], [s * (HALF - 9), 20]], [8, 8, 8], { tone: 1.5, halo: 2, butt: true }); P.wash([[s * (HALF - 9) - 10, 6], [s * (HALF - 9) + 10, 6], [s * (HALF - 9) + 10, 15], [s * (HALF - 9) - 10, 15]], { ch: 'V', tone: 1.2, halo: 1.2, rough: .6 }); }
  };
  const balcony = P => {
    const w = 173;
    // Bamboo scaffolding: pale, because nobody can bump into it.
    for (const s of [-1, 1]) for (const d of [0, 15]) { const x = s * (128 - d), foot = s * (142 - d); P.stroke([[x, 20], [lerp(x, foot, .5), 130], [foot, 240]], [3.4, 3.4, 3.8], { tone: [.62, .42, .36], dry: [.05, .12, .2], bristle: 3, fx: 1 }); for (let i = 1; i < 6; i++) { const u = i / 6, X = lerp(x, foot, u); P.stroke([[X - 4, 20 + u * 220], [X + 4, 20 + u * 220]], 1, { tone: .6, fx: 1 }); } }
    for (const [a, b] of [[[-126, 60], [136, 214]], [[126, 60], [-136, 214]], [[-130, 54], [130, 54]]]) P.stroke([a, b], [2.4, 2.6], { tone: [.4, .34], dry: .16, bristle: 3, fx: 1 });
    for (const [x, y] of [[-128, 60], [128, 60], [0, 136]]) { P.stroke([[x - 8, y - 5], [x + 8, y + 5]], 2.2, { ch: 'V', tone: .8, fx: 1 }); P.stroke([[x + 8, y - 5], [x - 8, y + 5]], 2.2, { ch: 'V', tone: .8, fx: 1 }); }
    P.wash([[-w + 12, 20, 1], [w - 12, 20, 1], [w - 34, 36], [-w + 34, 36]], { tone: 1.1, knock: 1, halo: 2, rough: 1, mott: .4 });
    for (let i = 0; i < 8; i++) { const x = -w + 34 + i * 39.8; P.stroke([[x, 22], [x, 34]], 3.6, { erase: .6, dry: .15 }); }
    plank(P, -w, w, 11, 11, 6); P.stroke([[-w + 6, 21], [0, 22], [w - 6, 21]], [.8, 1.6, .8], { erase: .8, dry: .15 }); for (let i = 1; i < 6; i++) { const x = -w + i * w / 3; P.stroke([[x, 4], [x, 18]], .8, { erase: .55, dry: .2 }); }
  };
  // The same boards without the scaffolding, for a platform that hangs.
  const perch = P => {
    const w = 173;
    P.wash([[-w + 12, 20, 1], [w - 12, 20, 1], [w - 34, 34], [-w + 34, 34]], { tone: 1.1, knock: 1, halo: 2, rough: 1, mott: .4 });
    plank(P, -w, w, 11, 11, 9); P.stroke([[-w + 6, 21], [0, 22], [w - 6, 21]], [.8, 1.6, .8], { erase: .8, dry: .15 }); for (let i = 1; i < 6; i++) { const x = -w + i * w / 3; P.stroke([[x, 4], [x, 18]], .8, { erase: .55, dry: .2 }); }
    // Where the ropes are tied.
    for (const s of [-1, 1]) { P.stroke([[s * 155 - 7, 8], [s * 155 + 7, 14]], 3, { ch: 'V', tone: 1.1, halo: 1 }); P.stroke([[s * 155 + 7, 8], [s * 155 - 7, 14]], 3, { ch: 'V', tone: 1.1, halo: 1 }); }
  };
  // One stretch of rope, drawn many times as tall. Pale: it only passes behind the fight.
  const rope = P => P.stroke([[0, -100], [0, 0]], [1.1, 1.1], { tone: .55, dry: .1, bristle: 3, fx: 1, butt: true });
  // What carries the stage: stilts that go down into the mist.
  const stilts = P => {
    for (const [x, foot, w] of [[-250, -330, 13], [-120, -150, 11], [120, 150, 11], [250, 330, 13]]) { P.stroke([[x, 60], [lerp(x, foot, .4), 330], [foot, 860]], [w, w * .95, w * .9], { tone: [.62, .42, .2, 0], dry: [.04, .12, .25, .5], bristle: 5, rough: .06, fx: 1 }); }
    for (const [y, k, t] of [[220, .3, .42], [400, .5, .3], [580, .7, .16]]) { const X = 250 + 80 * k + 26; P.stroke([[-X, y], [0, y + 3], [X, y]], [6, 6, 6], { tone: t, dry: [.1, .15, .3], bristle: 4, fx: 1 }); P.stroke([[-X + 30, y + 10], [X - 40, y + 176]], 3.4, { tone: [t * .9, t * .55], dry: .2, fx: 1 }); P.stroke([[X - 30, y + 10], [-X + 40, y + 176]], 3.4, { tone: [t * .9, t * .55], dry: .2, fx: 1 }); }
  };

  const at = (name, x0, y0, x1, y1, s, draw) => ({ name, x0, x1, y0, y1, s, draw, ch: 'V' });
  return [
    at('k.sky', -1700, -880, 1700, 800, .3, sky), at('k.ember', -1700, -700, 1700, 860, .22, ember), at('k.glow', -128, -128, 128, 128, 1, glow),
    at('k.far', -1700, -760, 1700, 660, .56, far), at('k.cliff', -1700, -860, 1700, 860, .66, cliff),
    at('k.townLeft', -1450, -720, -760, 480, 1.15, townLeft), at('k.townRight', 800, -790, 1420, 450, 1.15, townRight),
    at('k.great', -330, -4, 330, 1020, 1.1, great), at('k.small', -40, -6, 40, 106, 2.4, small), at('k.tall', -32, -6, 32, 114, 2.4, tall), at('k.wish', -28, -40, 28, 36, 1.6, wish),
    at('k.deck', -830, -14, 830, 170, 2.44, deck), at('k.balcony', -190, -8, 190, 246, 2.4, balcony), at('k.perch', -190, -8, 190, 46, 2.4, perch), at('k.rope', -4, -100, 4, 0, 1, rope), at('k.stilts', -380, 40, 380, 880, 1, stilts),
  ];
})();
