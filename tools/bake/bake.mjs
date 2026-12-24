// Turns the design sources into the game's atlas and clips. Run it again whenever the design changes:
//
//   node tools/bake/bake.mjs            everything
//   node tools/bake/bake.mjs clips      data/clips/{zibel,ghanta,brame}.ron and the reference poses of blood/rig, in a blink
//   node tools/bake/bake.mjs atlas      assets/ only
//
// It needs Node and Chromium (or CHROME=/path/to/browser), nothing else. The same sources give the same files.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { clipFiles } from './clips.mjs';
import { encodePng } from './png.mjs';
import { referenceFile } from './reference.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const PAGE = 4096, PADDING = 16, EM = 100;

// Texels per part unit, as a factor on the design's own scale. The design was tuned for a demo camera; in the game a
// fighter can fill the screen at 2560x1440, and the slab is stretched almost four times.
const SCALES = [['z.', 1.6], ['g.', 1.6], ['g.rope', 1.35], ['b.', 1.3], ['i.', 1.5], ['kw.', 1.4], ['v.', 1.5], ['m.', 1.25], ['w.slab', 2.65], ['w.plat', 2.4], ['w.temple', 1.5], ['w.far', 1.2], ['w.near', 1.2], ['f.', 1.5], ['w.card', 1.5], ['h.', 1.3]];
// The design demo's own damage plates. The game writes its numbers with `h.` and its names with `t.`.
const DEMO_ONLY = ['d.', 'n.'];

async function paint() {
  const parts = [], types = { '.html': 'text/html', '.js': 'text/javascript' };
  const profile = await mkdtemp(join(tmpdir(), 'bake-'));
  let finish, fail; const finished = new Promise((y, n) => { finish = y; fail = n; });
  const server = createServer(async (q, r) => {
    const url = new URL(q.url, 'http://localhost');
    try {
      if (q.method === 'POST') {
        const chunks = []; for await (const c of q) chunks.push(c); const body = Buffer.concat(chunks); r.end();
        if (url.pathname === '/part') { const o = Object.fromEntries(url.searchParams); for (const k in o) if (k !== 'name') o[k] = Number(o[k]); parts.push({ ...o, rgb: body }); process.stdout.write('\r' + parts.length + ' parts painted'); }
        else if (url.pathname === '/done') finish(); else fail(new Error(body.toString()));
      } else if (url.pathname === '/settings') r.end(JSON.stringify({ only: '', skip: DEMO_ONLY, scales: SCALES }));
      else { const path = normalize(join(ROOT, url.pathname)); if (!path.startsWith(ROOT + sep)) throw new Error('outside'); const text = await readFile(path); r.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream'); r.end(text); }
    } catch { r.statusCode = 404; r.end(); }
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const browser = spawn(process.env.CHROME || 'chromium', ['--headless=new', '--no-first-run', '--disable-gpu', '--force-color-profile=srgb', '--user-data-dir=' + profile, 'http://127.0.0.1:' + server.address().port + '/tools/bake/page.html'], { stdio: 'ignore' });
  browser.on('error', fail); browser.on('exit', code => fail(new Error('the browser closed early, code ' + code)));
  try { await finished; } finally {
    browser.removeAllListeners('exit'); const closed = new Promise(done => browser.on('exit', done)); browser.kill(); await closed; server.close(); server.closeAllConnections();
    await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
  console.log(); return parts;
}

// Rows of parts of similar height, the tallest first.
function pack(parts) {
  const list = parts.filter(p => p.rgb.some(v => v)).sort((a, b) => b.h - a.h || b.w - a.w || (a.name < b.name ? -1 : 1));
  const rows = [], heights = [];
  for (const p of list) {
    const w = p.w + 2 * PADDING, h = p.h + 2 * PADDING; if (w > PAGE || h > PAGE) throw new Error(p.name + ' does not fit a page');
    let row = rows.find(r => r.h >= h && r.x + w <= PAGE);
    if (!row) { let page = heights.findIndex(y => y + h <= PAGE); if (page < 0) page = heights.push(0) - 1; row = { page, x: 0, y: heights[page], h }; heights[page] += h; rows.push(row); }
    p.page = row.page; p.ax = row.x + PADDING; p.ay = row.y + PADDING; row.x += w;
  }
  return heights;
}

async function atlas() {
  const parts = await paint(), heights = pack(parts), dir = join(ROOT, 'assets'); await mkdir(dir, { recursive: true });
  for (const f of await readdir(dir)) if (/^atlas.*\.png$/.test(f)) await rm(join(dir, f));
  const pages = heights.map((_, i) => 'atlas-' + i + '.png');
  for (const [i, file] of pages.entries()) {
    const rgb = Buffer.alloc(PAGE * PAGE * 3);
    for (const p of parts) if (p.page === i) for (let y = 0; y < p.h; y++) p.rgb.copy(rgb, ((p.ay + y) * PAGE + p.ax) * 3, y * p.w * 3, (y + 1) * p.w * 3);
    const png = encodePng(PAGE, PAGE, rgb); await writeFile(join(dir, file), png); console.log(file, (png.length / 1e6).toFixed(1) + ' MB,', Math.round(heights[i] / PAGE * 100) + '% used');
  }
  const n = v => String(Math.round(v * 1e4) / 1e4), key = s => JSON.stringify(s);
  const rows = parts.sort((a, b) => a.name < b.name ? -1 : 1).map(p => '        ' + key(p.name) + ': (' + (p.page === undefined ? '' : 'page: ' + p.page + ', at: (' + p.ax + ', ' + p.ay + '), scale: ' + n(p.s) + ', bounds: (' + [p.x0, p.y0, p.x1, p.y1].map(n).join(', ') + ')') + (p.advance ? (p.page === undefined ? '' : ', ') + 'advance: ' + n(p.advance) : '') + '),');
  await writeFile(join(dir, 'atlas.ron'), '// Written by tools/bake/bake.mjs from design/living-ink. Do not edit.\n(\n    size: (' + PAGE + ', ' + PAGE + '),\n    padding: ' + PADDING + ',\n    em: ' + EM + ',\n    pages: [' + pages.map(key).join(', ') + '],\n    parts: {\n' + rows.join('\n') + '\n    },\n)\n');
}

async function clips() {
  const dir = join(ROOT, 'data', 'clips'); await mkdir(dir, { recursive: true });
  for (const [name, text] of await clipFiles(ROOT)) { await writeFile(join(dir, name), text); console.log('data/clips/' + name); }
  const reference = 'blood/rig/design.ron'; await writeFile(join(ROOT, reference), await referenceFile(ROOT)); console.log(reference);
}

const what = process.argv[2];
if (what && what !== 'atlas' && what !== 'clips') { console.error('usage: node tools/bake/bake.mjs [atlas|clips]'); process.exit(2); }
if (what !== 'atlas') await clips();
if (what !== 'clips') await atlas();
