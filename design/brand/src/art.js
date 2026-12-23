'use strict';
// Every marketing picture. Sizes in pixels; cam is [x, y] in paint units and zoom in pixels per unit.
const INK = '#141214', PAPER = '#f0e8d6', RED = '#cc2a13', RED_ON_INK = '#e23a20', GREEN = '#1c7a64', GOLD = '#a8640f';
const of = id => SCENES_LIST.find(s => s.id === id), SMASH = of('z.fsmash');
// One fighter alone, stopped in a move, with nobody to hit.
const alone = (id, sid, t, pigment) => { const s = of(sid), S = stage({ ...s, hits: [], endless: false, len: Math.min(s.len, 400), actors: { [id]: s.actors[id] } }, t); if (pigment) S.pigments = [pigment, pigment, pigment, pigment]; return S; };

function logo(g, form, x, y, w, theme = 'paper') {
  const L = LOGO_PATHS[form], k = w / L.box[2]; g.save(); g.translate(x, y); g.scale(k, k); g.translate(-L.box[0], -L.box[1]);
  g.fillStyle = theme === 'paper' ? INK : PAPER; g.fill(new Path2D(L.paths.ink)); g.fillStyle = theme === 'paper' ? RED : RED_ON_INK; g.fill(new Path2D(L.paths.red)); g.restore(); return L.box[3] * k;
}
function text(g, str, x, y, size, o = {}) {
  g.font = size + 'px ' + (o.font || 'Brush'); g.fillStyle = o.color || INK; g.textAlign = o.align || 'left'; g.textBaseline = 'alphabetic';
  str.split('\n').forEach((l, i) => g.fillText(l, x, y + i * size * (o.lead || (o.font ? 1.3 : .92))));
}

const JOBS = {
  // --- key art ---
  'key-art/key-art-3840x2160.png': { w: 3840, h: 2160, cam: [620, -590], zoom: 1.2, tear: [.8, .665] },
  'key-art/key-art-logo-3840x2160.png': { w: 3840, h: 2160, cam: [230, -745], zoom: 1.02, tear: [.88, .73], clean: true, draw: g => logo(g, 'stacked', 230, 190, 1420) },
  'key-art/poster-2400x3600.png': { w: 2400, h: 3600, cam: [620, -1000], zoom: 1, tear: [.97, .72], clean: true, draw: g => { logo(g, 'stacked', 170, 190, 1800); text(g, 'STAY ON THE PAGE.', 170, 3480, 215); } },
  // --- Steam: artwork, name and nothing else ---
  'steam/header-capsule-920x430.png': { w: 920, h: 430, cam: [752, -850], zoom: .4, tear: [.89, .73], solo: 'g', bare: true, draw: g => logo(g, 'stacked-small', 34, 40, 500) },
  'steam/small-capsule-462x174.png': { w: 462, h: 174, empty: true, cam: [600, -900], zoom: .2, tear: [1.02, .9], draw: g => logo(g, 'horizontal-small', 18, 22, 400) },
  'steam/main-capsule-1232x706.png': { w: 1232, h: 706, cam: [230, -745], zoom: .327, tear: [.88, .73], clean: true, draw: g => logo(g, 'stacked', 44, 30, 530) },
  'steam/vertical-capsule-748x896.png': { w: 748, h: 896, cam: [620, -1235], zoom: .33, tear: [.97, .74], clean: true, draw: g => logo(g, 'stacked', 44, 34, 590) },
  'steam/library-capsule-600x900.png': { w: 600, h: 900, cam: [620, -1042], zoom: .265, tear: [.97, .74], clean: true, draw: g => logo(g, 'stacked', 38, 44, 490) },
  'steam/library-header-920x430.png': { w: 920, h: 430, cam: [752, -850], zoom: .4, tear: [.89, .73], solo: 'g', bare: true, draw: g => logo(g, 'stacked-small', 34, 40, 500) },
  'steam/library-hero-3840x1240.png': { w: 3840, h: 1240, cam: [480, -590], zoom: 1.02, t: 37.8, tear: [.72, .65] },
  'steam/page-background-1438x810.png': { w: 1438, h: 810, empty: true, cam: [0, -620], zoom: .5, tear: [.97, .9], veil: .45 },
  // --- social ---
  'social/avatar-paper-1024.png': { w: 1024, h: 1024, flat: PAPER, draw: g => logo(g, 'mark', 177, 192, 670) },
  'social/avatar-ink-1024.png': { w: 1024, h: 1024, flat: INK, draw: g => logo(g, 'mark', 177, 192, 670, 'ink') },
  'social/youtube-banner-2560x1440.jpg': { w: 2560, h: 1440, cam: [330, -560], zoom: .62, tear: [.78, .66], solo: 'g', draw: g => { logo(g, 'horizontal', 530, 560, 1000); text(g, 'STAY ON THE PAGE.', 536, 918, 62); } },
  'social/x-header-1500x500.png': { w: 1500, h: 500, cam: [420, -770], zoom: .4, tear: [.84, .74], solo: 'g', draw: g => logo(g, 'horizontal', 90, 105, 760) },
  'social/link-preview-1200x630.png': { w: 1200, h: 630, cam: [230, -745], zoom: .318, tear: [.88, .73], clean: true, draw: g => logo(g, 'stacked', 42, 26, 480) },
  'social/discord-banner-960x540.png': { w: 960, h: 540, cam: [230, -745], zoom: .255, tear: [.88, .73], clean: true, draw: g => logo(g, 'stacked', 34, 22, 405) },
  'social/story-1080x1920.png': { w: 1080, h: 1920, cam: [620, -1187], zoom: .475, tear: [.97, .74], clean: true, draw: g => { logo(g, 'stacked', 80, 250, 800); text(g, 'STAY ON THE PAGE.', 80, 890, 100); } },
  // --- posts ---
  'social/fighter-zibel-1080x1350.png': { w: 1080, h: 1350, scene: () => alone('z', 'z.fsmash', 34.5), cam: [-215, -490], zoom: .98, tear: [1.0, .87], draw: g => { text(g, 'ZIBEL', 64, 270, 300); text(g, 'The ermine scribe', 72, 346, 54, { font: 'Text', color: RED }); text(g, 'Darts in, writes three strokes\nand is gone before they dry.', 72, 1262, 50, { font: 'Text', color: PAPER }); } },
  'social/fighter-ghanta-1080x1350.png': { w: 1080, h: 1350, scene: () => alone('g', 'g.fsmash', 47), cam: [-130, -600], zoom: .76, tear: [1.0, .87], draw: g => { text(g, 'GHANTA', 64, 270, 270); text(g, 'The buffalo ferrywoman', 72, 346, 54, { font: 'Text', color: GREEN }); text(g, 'Swings a temple bell on a rope.\nFew hits, each one final.', 72, 1262, 50, { font: 'Text', color: PAPER }); } },
  'social/fighter-brame-1080x1350.png': { w: 1080, h: 1350, scene: () => alone('b', 'b.fsmash', 29.4, 'gold'), cam: [-150, -520], zoom: 0.92, tear: [1.0, .87], draw: g => { text(g, 'BRAME', 64, 270, 300); text(g, 'The stag king', 72, 346, 54, { font: 'Text', color: GOLD }); text(g, 'Broke his sword once, mended it with gold.\nIt opens for the hits that matter.', 72, 1262, 50, { font: 'Text', color: PAPER }); } },
  'social/slogan-page-1080x1350.png': { w: 1080, h: 1350, empty: true, cam: [500, -900], zoom: .5, tear: [.95, .6], draw: g => { text(g, 'STAY\nON THE\nPAGE.', 70, 400, 330); logo(g, 'horizontal', 76, 1160, 430, 'ink'); } },
  'social/slogan-picture-1080x1350.png': { w: 1080, h: 1350, cam: [1240, -1250], zoom: .74, tear: [.95, .38], solo: 'g', both: (g, color) => text(g, 'HIT THEM\nOUT OF THE\nPICTURE.', 64, 215, 190, { color }) },
  'video/end-card-1920x1080.png': { w: 1920, h: 1080, flat: INK, draw: g => { logo(g, 'stacked', 520, 150, 880, 'ink'); text(g, 'STAY ON THE PAGE.', 960, 940, 96, { color: PAPER, align: 'center' }); } },
};

function paint(R, j) {
  let c;
  if (j.flat) { c = canvas(j.w, j.h); const g = c.getContext('2d'); g.fillStyle = j.flat; g.fillRect(0, 0, j.w, j.h); }
  else {
    const S = j.scene ? j.scene() : stage(SMASH, j.t ?? 38.6), o = { x: j.cam[0], y: j.cam[1], zoom: j.zoom };
    if (j.clean) { S.fx.blooms = []; S.fx.drops = S.fx.drops.filter(d => d.y > -1200); } // nothing may land on the logo
    if (j.empty || j.solo) { for (const A of S.actors) if (A.id !== j.solo) A.gone = true; S.fx.trails = S.fx.trails.filter(t => j.solo && t.core && !j.bare); for (const k of ['blooms', 'drops', 'stains', 'spikes', 'rings', 'puffs', 'flash']) S.fx[k] = []; }
    const page = still(R, S, j.w, j.h, o), beyond = still(R, S, j.w, j.h, { ...o, negative: true });
    if (j.both) { j.both(page.getContext('2d'), INK); j.both(beyond.getContext('2d'), PAPER); } // lettering that crosses the tear changes sides too
    c = torn(page, beyond, tear(j.w, j.h, j.tear[0] * j.w, j.tear[1] * j.w, j.seed ?? 1, Math.min(j.w * 1.1, j.h) / 1440));
    if (j.veil) { const g = c.getContext('2d'); g.globalAlpha = j.veil; g.fillStyle = INK; g.fillRect(0, 0, j.w, j.h); g.globalAlpha = 1; }
  }
  if (j.draw) j.draw(c.getContext('2d')); return c;
}

(async () => {
  for (const [n, f] of [['Brush', 'OffscrollBrush.otf'], ['Text', 'AlegreyaSans-Bold.ttf']]) document.fonts.add(await new FontFace(n, 'url(../fonts/' + f + ')').load());
  const R = await loadInk(canvas(16, 16)), only = new URLSearchParams(location.search).get('only');
  for (const [name, j] of Object.entries(JOBS)) { if (only && !name.includes(only)) continue; const b = await new Promise(r => paint(R, j).toBlob(r, name.endsWith('jpg') ? 'image/jpeg' : 'image/png', .93)); await fetch('/save/' + name, { method: 'POST', body: b }); }
  await fetch('/done', { method: 'POST' });
})().catch(e => fetch('/fail', { method: 'POST', body: String(e.stack) }));
