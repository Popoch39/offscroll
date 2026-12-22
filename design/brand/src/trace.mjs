// Merges layers of overlapping bristles into clean outlines with potrace.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { bounds, d } from './brush.mjs';

// Returns { box: [x, y, w, h], paths: { layer: svg path data } } in the units of the polygons.
export function trace(layers, { pad = 40, px = 3200, speck = 10 } = {}) {
  const [a, b, c, e] = bounds(Object.values(layers).flat()), box = [a - pad, b - pad, c - a + 2 * pad, e - b + 2 * pad], k = px / box[2], dir = mkdtempSync(join(tmpdir(), 'trace-')), paths = {};
  try {
    for (const [name, polys] of Object.entries(layers)) {
      const svg = join(dir, name + '.svg'), png = join(dir, name + '.png'), pbm = join(dir, name + '.pbm');
      writeFileSync(svg, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box.join(' ')}"><rect x="${box[0]}" y="${box[1]}" width="100%" height="100%" fill="#fff"/><path d="${d(polys)}"/></svg>`);
      execFileSync('rsvg-convert', ['-w', String(px), svg, '-o', png]); execFileSync('magick', [png, '-threshold', '50%', pbm]);
      execFileSync('potrace', ['-s', '--flat', '-t', String(speck), '-a', '1.1', '-O', '0.4', pbm, '-o', svg]);
      const out = readFileSync(svg, 'utf8'), [, tx, ty, sx, sy] = out.match(/translate\(([-\d.]+),([-\d.]+)\) scale\(([-\d.]+),([-\d.]+)\)/).map(Number);
      paths[name] = place(out.match(/ d="([^"]+)"/)[1], tx / k + box[0], ty / k + box[1], sx / k, sy / k);
    }
  } finally { rmSync(dir, { recursive: true, force: true }); }
  return { box, paths };
}
// Applies potrace's transform: the first point of each subpath is absolute, the rest is relative.
function place(data, tx, ty, sx, sy) {
  const out = [], tok = data.match(/[a-zA-Z]|-?[\d.]+/g); let cmd = '', i = 0; const f = v => String(+v.toFixed(1));
  while (i < tok.length) {
    if (/[a-zA-Z]/.test(tok[i])) { cmd = tok[i++]; if (cmd === 'z' || cmd === 'Z') { out.push('Z'); continue; } out.push(cmd); }
    const n = cmd === 'c' || cmd === 'C' ? 6 : 2, abs = cmd === cmd.toUpperCase();
    out.push(tok.slice(i, i + n).map((v, j) => f(+v * (j % 2 ? sy : sx) + (abs ? (j % 2 ? ty : tx) : 0))).join(' ') + ' '); i += n;
  }
  return out.join('');
}
