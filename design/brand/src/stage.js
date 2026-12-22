'use strict';
// Stills from the real fighters, and the torn page that every Offscroll picture is built on.
// Left of the tear is the painted world. Right of it is the same world in negative, as on a KO in the game.

const canvas = (w, h) => Object.assign(document.createElement('canvas'), { width: Math.round(w), height: Math.round(h) });

// One frame of a scene at tick t. zoom: pixels per paint unit; x, y: the paint point at the centre.
function still(R, scene, w, h, { x, y, zoom, negative = false, plain = false }) {
  // The scenery is painted for 16:9, so wider pictures are cropped from a taller one.
  const c = canvas(w, h), H = Math.max(h, Math.round(w * 9 / 16)); R.size(c.width, H); R.setPigments(scene.pigments || ['cinnabar', 'malachite', 'cinnabar', 'malachite']);
  Object.assign(scene.cam, { x, y, zoom: zoom / Math.min(H / 1440, w / 2560) }); scene.prev = { ...scene.cam }; scene.fx.sh.fill(0); scene.fx.zoom = 0; scene.fx.inv = negative ? 1 : 0;
  scene.draw(R, 1, { hud: false, plain }); c.getContext('2d').drawImage(R.cv, 0, Math.round((h - H) / 2)); return c;
}
const stage = (spec, t) => { const s = new Scene({ hud: false, cam: {}, ...spec }); s.seek(t); return s; };

// The tear runs from (x0, 0) to (x1, h). Returns the printed edge and the edge of the bare paper lip beyond it.
function tear(w, h, x0, x1, seed = 1, scale = h / 1440) {
  const print = [], lip = [], step = Math.max(1, 2 * scale);
  for (let y = -10; y <= h + 10; y += step) {
    const u = y / scale, rough = (fbm(u * .006 + seed, seed * 3) - .5) * 230 + (noise(u * .021, seed + 9) - .5) * 40 + (noise(u * .057, seed + 6) - .5) * 15 + (noise(u * .16, seed + 4) - .5) * 7, x = x0 + (x1 - x0) * y / h + rough * scale;
    print.push([x, y]); lip.push([x + (10 + 46 * noise(u * .013 + 5, seed) + 16 * noise(u * .09, seed + 2) + 7 * noise(u * .5, seed)) * scale, y]);
  }
  return { print, lip, w, h, scale };
}
const trace2d = (g, line, w, h) => { g.beginPath(); line.forEach((p, i) => i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1])); g.lineTo(w + 20, h + 10); g.lineTo(w + 20, -10); g.closePath(); };

function torn(paper, void_, T) {
  const { width: w, height: h } = paper, c = canvas(w, h), g = c.getContext('2d'), s = T.scale; g.drawImage(paper, 0, 0);
  // the lip: bare fibres, a little lighter than the sheet
  g.save(); trace2d(g, T.print, w, h); g.clip(); g.fillStyle = '#fbf6ea'; g.fillRect(0, 0, w, h);
  const r = rng(5); g.lineWidth = Math.max(.6, s); for (let i = 0; i < T.lip.length; i++) { const [x, y] = T.print[i], L = T.lip[i][0] - x; g.strokeStyle = 'rgba(120,104,80,' + (.05 + r() * .16) + ')'; g.beginPath(); g.moveTo(x + L * r() * .5, y); g.lineTo(x + L * (.5 + r() * .5), y + (r() - .5) * 12 * s); g.stroke(); } g.restore();
  // beyond the paper
  const v = canvas(w, h), q = v.getContext('2d'); q.save(); trace2d(q, T.lip, w, h); q.clip(); q.drawImage(void_, 0, 0); q.restore();
  q.globalCompositeOperation = 'source-atop'; q.shadowColor = 'rgba(0,0,0,.85)'; q.shadowBlur = 46 * s; q.shadowOffsetX = 14 * s; q.fillStyle = '#000'; q.beginPath(); T.lip.forEach((p, i) => i ? q.lineTo(...p) : q.moveTo(...p)); q.lineTo(-90, h + 10); q.lineTo(-90, -10); q.closePath(); q.fill();
  g.drawImage(v, 0, 0); return c;
}
