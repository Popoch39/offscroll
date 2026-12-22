'use strict';
// Bakes one painted part into channels the real-time shader can recolour:
//   R = alpha * ink transmittance, G = alpha * pigment transmittance, B = alpha.
// The Ink engine never writes the third pigment buffer for a given fighter, so that buffer starts at 1
// and ends up holding how much of the background still shows through (a coverage probe).

function bakePart(part) {
  const s = part.s || 1, W = Math.ceil((part.x1 - part.x0) * s), H = Math.ceil((part.y1 - part.y0) * s);
  const P = new Ink(W, H, { grain: Math.max(1, s) }), pigment = part.ch || 'V', probe = pigment === 'V' ? P.G : P.V, pig = P[pigment];
  probe.fill(1); P.set(s, -part.x0 * s, -part.y0 * s); part.draw(P);
  const c = document.createElement('canvas'); c.width = W; c.height = H;
  const x = c.getContext('2d'), im = x.createImageData(W, H), d = im.data;
  for (let i = 0; i < W * H; i++) {
    const tk = Math.exp(-P.K[i] * 2.35), tp = Math.exp(-pig[i] * 2.5), see = clamp(probe[i]) * tk * tp, a = 1 - see, j = i * 4;
    // Solve for the layer colour that gives the exact painted result once composited over paper.
    d[j] = 255 * clamp(tk - see); d[j + 1] = 255 * clamp(tp - see); d[j + 2] = 255 * a; d[j + 3] = 255;
    if (a < .004) d[j] = d[j + 1] = d[j + 2] = 0;
  }
  x.putImageData(im, 0, 0); return c;
}

// Flat preview over paper, for contact sheets.
function previewPart(c, ch) {
  const o = document.createElement('canvas'); o.width = c.width; o.height = c.height;
  const x = o.getContext('2d'), im = c.getContext('2d').getImageData(0, 0, c.width, c.height), d = im.data, e = ch === 'V' ? [.05, .69, 1] : [.92, .21, .26];
  for (let i = 0; i < d.length; i += 4) {
    const a = d[i + 2] / 255, k = a ? d[i] / 255 / a : 1, p = a ? Math.max(.001, d[i + 1] / 255 / a) : 1, b = [240, 232, 214], bg = [205, 208, 204];
    for (let n = 0; n < 3; n++) d[i + n] = bg[n] * (1 - a) + a * b[n] * k * Math.pow(p, e[n]);
  }
  x.putImageData(im, 0, 0); return o;
}

// ---------- shared marks ----------
// Tapered hair flicks along a polyline. lean: degrees off the tangent.
function furEdge(P, line, n, L, w, lean, o = {}) {
  const c = curve(line, false, 5), r = rng(o.seed || 3), white = o.white;
  for (let i = 0; i < n; i++) {
    const t = (i + r() * .8) / n, j = Math.min(c.length - 2, Math.floor(t * (c.length - 1))), a = angOf(c[Math.max(0, j - 2)], c[Math.min(c.length - 1, j + 2)]) + lean + (r() - .5) * 16, l = L * (.65 + r() * .7), q = c[j];
    P.stroke([q, polar(q, a, l * .5), polar(q, a + (o.curl ?? 10), l)], [[0, w * .3], [.3, w], [.65, w * .7], [1, .3]], white
      ? { tone: [.02, .05, .3], halo: 1.6, rim: .9, dry: [0, .1, .4] }
      : { tone: o.tone ?? 1.25, halo: i % 3 ? 0 : 1.4, dry: [0, .15, .6], ch: o.ch });
  }
}
// Fine hair ticks inside a shape.
function hairs(P, pts, a, L, o = {}) { for (const [x, y, da = 0, k = 1] of pts) P.stroke([[x, y], polar([x, y], a + da, L * k * .5), polar([x, y], a + da + 8, L * k)], [.4, o.w ?? 1.8, .3], { tone: o.tone ?? .6, erase: o.erase, dry: .2, detail: 1 }); }
const scatter = (n, seed, f) => { const r = rng(seed), o = []; for (let i = 0; i < n; i++) o.push(f(r, i)); return o; };
