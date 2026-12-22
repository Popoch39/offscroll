// Rebuilds the brand kit: node build.mjs [logos] [font] [art[=filter]]. No argument builds everything.
// Needs rsvg-convert, magick, potrace and chromium. The font step also needs a python with fonttools, given as PYTHON.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from './render.mjs';

const here = fileURLToPath(new URL('.', import.meta.url)), kit = join(here, '..'), args = process.argv.slice(2), want = n => !args.length || args.some(a => a.split('=')[0] === n);
const run = (cmd, list) => execFileSync(cmd, list, { stdio: 'inherit' });
if (want('logos')) run('node', [join(here, 'export-logos.mjs')]);
if (want('font')) { const tmp = mkdtempSync(join(tmpdir(), 'font-')); try { run('node', [join(here, 'font-data.mjs'), join(tmp, 'font.json')]); run(process.env.PYTHON || 'python3', [join(here, 'font.py'), join(tmp, 'font.json'), join(kit, 'fonts/OffscrollBrush')]); } finally { rmSync(tmp, { recursive: true, force: true }); } }
if (want('art')) { const only = args.find(a => a.startsWith('art='))?.slice(4) ?? ''; await render('brand/src/art.html?only=' + encodeURIComponent(only), kit); }
