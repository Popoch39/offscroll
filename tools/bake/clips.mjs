// Rewrites the design's motion data as RON, value for value.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import vm from 'node:vm';

const DESIGN = 'design/living-ink/src/clips';
const FIGHTERS = ['zibel', 'ghanta', 'brame'];
// What a clip file may use to work out its keys.
const lerp = (a, b, t) => a + (b - a) * t, sstep = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

const number = v => String(Math.round(v * 1e5) / 1e5);
const value = v => typeof v === 'string' ? JSON.stringify(v) : number(v);
const pose = p => '(' + Object.entries(p).map(([k, v]) => k + ': ' + value(v)).join(', ') + ')';
const pair = ([a, b]) => '(' + number(a) + ', ' + number(b) + ')';
const list = (items, f) => '[' + items.map(f).join(', ') + ']';

function clip(name, c) {
  const out = ['len: ' + number(c.len)];
  for (const flag of ['loop', 'lift', 'air']) if (c[flag]) out.push(flag + ': true');
  if (c.active) out.push('active: ' + list(c.active, pair));
  if (c.charge) out.push('charge: ' + pair(c.charge));
  if (c.boxes) out.push('boxes: ' + list(c.boxes, ([p, r]) => '(' + value(p) + ', ' + number(r) + ')'));
  if (c.echo) out.push('echo: (shift: ' + number(c.echo.shift) + ', map: {' + Object.entries(c.echo.map).map(([a, b]) => value(a) + ': ' + value(b)).join(', ') + '})');
  if (c.trail) out.push('trail: ' + list(c.trail, t => '(pt: ' + value(t.pt) + ', t: ' + pair(t.t) + ', w: ' + number(t.w) + (t.ink ? ', ink: true' : '') + (t.dry === undefined ? '' : ', dry: ' + number(t.dry)) + (t.rate === undefined ? '' : ', rate: ' + number(t.rate)) + ')'));
  if (c.fx) out.push('fx: ' + list(c.fx, ([t, n, k]) => '(' + number(t) + ', ' + value(n) + ', ' + number(k) + ')'));
  const keys = c.keys.map(([t, p, ease]) => '                (' + number(t) + ', ' + pose(p) + (ease ? ', ' + ease : '') + '),');
  return '        ' + value(name) + ': (\n            ' + out.join(', ') + ',\n            keys: [\n' + keys.join('\n') + '\n            ],\n        ),';
}

export async function clipFiles(root) {
  const files = [];
  for (const id of FIGHTERS) {
    const source = await readFile(join(root, DESIGN, id + '.js'), 'utf8'), up = id.toUpperCase();
    const data = vm.runInNewContext(source + '\n;({ base: ' + up + '_BASE, clips: ' + up + '_CLIPS })', { lerp, sstep });
    const legend = source.split('\n').slice(2).filter((l, i, all) => l.startsWith('//') && all.slice(0, i).every(m => m.startsWith('//')));
    const text = ['// Written by tools/bake/bake.mjs from ' + DESIGN + '/' + id + '.js. Do not edit: clips made for the game are in ' + id + '_extra.ron.', ...legend, '(', '    skeleton: ' + id + ',', '    base: ' + pose(data.base) + ',', '    clips: {', ...Object.entries(data.clips).map(([n, c]) => clip(n, c)), '    },', ')', ''];
    files.push([id + '.ron', text.join('\n')]);
  }
  return files;
}
