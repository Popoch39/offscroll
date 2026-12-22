// Writes every logo file, plus logos.js for the art page.
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { stacked, horizontal, mark } from './logo.mjs';
import { trace } from './trace.mjs';

const OUT = fileURLToPath(new URL('../logo/', import.meta.url));
const THEMES = { 'on-paper': ['#141214', '#cc2a13'], 'on-ink': ['#f0e8d6', '#e23a20'], black: ['#000', '#000'], white: ['#fff', '#fff'] };
const FORMS = { stacked: stacked(), horizontal: horizontal(), mark: mark(), 'stacked-small': stacked({ dry: 0 }), 'horizontal-small': horizontal({ dry: 0 }), 'mark-small': mark({ dry: 0 }) };

mkdirSync(OUT, { recursive: true }); const all = {};
const png = (svg, out, w) => execFileSync('rsvg-convert', ['-w', String(w), svg, '-o', out]);
for (const [form, layers] of Object.entries(FORMS)) {
  const { box, paths } = all[form] = trace(layers, { pad: 0, px: 4000 }), view = box.map(v => v.toFixed(1)).join(' ');
  for (const [theme, [ink, red]] of Object.entries(THEMES)) {
    const svg = join(OUT, `offscroll-${form}-${theme}.svg`);
    writeFileSync(svg, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${view}"><title>Offscroll</title><path fill="${ink}" d="${paths.ink}"/><path fill="${red}" d="${paths.red}"/></svg>\n`);
    if (!form.endsWith('small')) png(svg, svg.replace('.svg', '.png'), form === 'mark' ? 1024 : 2400);
  }
}
mkdirSync(join(OUT, '../steam'), { recursive: true }); execFileSync('rsvg-convert', ['-h', '720', join(OUT, 'offscroll-stacked-on-paper.svg'), '-o', join(OUT, '../steam/library-logo-720h.png')]);
// Square icons with their own ground
const m = all['mark-small'], big = all.mark, icon = (logo, bg, ink, red, k) => { const [x, y, w, h] = logo.box, s = Math.max(w, h) * k; return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${x + w / 2 - s / 2} ${y + h / 2 - s / 2} ${s} ${s}"><rect x="${x + w / 2 - s / 2}" y="${y + h / 2 - s / 2}" width="${s}" height="${s}" fill="${bg}"/><path fill="${ink}" d="${logo.paths.ink}"/><path fill="${red}" d="${logo.paths.red}"/></svg>\n`; };
for (const [name, bg, ink, red] of [['paper', '#f0e8d6', '#141214', '#cc2a13'], ['ink', '#141214', '#f0e8d6', '#e23a20']]) {
  writeFileSync(join(OUT, `icon-${name}.svg`), icon(big, bg, ink, red, 1.42)); png(join(OUT, `icon-${name}.svg`), join(OUT, `icon-${name}-1024.png`), 1024);
}
writeFileSync(join(OUT, 'favicon.svg'), icon(m, '#f0e8d6', '#141214', '#cc2a13', 1.16)); for (const s of [32, 64, 184]) png(join(OUT, 'favicon.svg'), join(OUT, `icon-${s}.png`), s);
writeFileSync(fileURLToPath(new URL('logos.js', import.meta.url)), 'const LOGO_PATHS = ' + JSON.stringify(all) + ';\n');
