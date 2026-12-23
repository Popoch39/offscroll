'use strict';
// Paints every part of both fighters and the stage, then uploads them. Yields between parts so the page stays responsive.
async function loadInk(canvas, onProgress = () => {}) {
  const R = new Renderer(canvas), parts = [...ZIBEL_PARTS, ...GHANTA_PARTS, ...(typeof BRAME_PARTS === 'undefined' ? [] : BRAME_PARTS), ...WORLD_PARTS]; let mark = performance.now();
  for (let i = 0; i < parts.length; i++) { parts[i].img = bakePart(parts[i]); if (performance.now() - mark > 24) { onProgress((i + 1) / parts.length); await new Promise(r => setTimeout(r)); mark = performance.now(); } }
  R.pack(parts); onProgress(1); return R;
}
// Names are written with the same brush as the fighters.
function brushLabel(text, s = 1) {
  const part = { name: text, x0: -10, x1: text.length * 62 + 10, y0: -92, y1: 20, s, draw: P => brushText(P, text, 0, 0, 72, { w: .11, gap: .16, tone: 1.7, halo: 0 }) }, im = bakePart(part), c = document.createElement('canvas'); c.width = im.width; c.height = im.height; const g = c.getContext('2d'), d = im.getContext('2d').getImageData(0, 0, im.width, im.height), D = d.data; let right = 0;
  for (let i = 0; i < D.length; i += 4) { const a = D[i + 2], ink = a ? D[i] / a : 1, al = a * (1 - ink); D[i] = 26; D[i + 1] = 23; D[i + 2] = 25; D[i + 3] = al; if (al > 40) right = Math.max(right, i / 4 % im.width); } g.putImageData(d, 0, 0); const o = document.createElement('canvas'); o.width = right + 6; o.height = c.height; o.getContext('2d').drawImage(c, 0, 0); return o;
}
const PALETTES = Object.keys(PIGMENTS).filter(p => p !== 'gold');
const palettesOf = id => id === 'b' ? PALETTES.map(p => p === 'ochre' ? 'gold' : p) : PALETTES;
