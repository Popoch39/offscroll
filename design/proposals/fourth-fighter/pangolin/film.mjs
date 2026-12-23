// Films scenes of dev.html, frame by frame, to films/<scene>.webm. Usage: node film.mjs [scene...]
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFile, mkdir } from 'node:fs/promises';
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, extname, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = fileURLToPath(new URL('.', import.meta.url)), root = join(here, '../../..'), PORT = 8742, TYPES = { '.html': 'text/html', '.js': 'text/javascript' };
const scenes = process.argv.length > 2 ? process.argv.slice(2) : ['shutters', 'rooffall', 'chimney', 'eaves', 'final', 'combo'];
const CRF = { final: 41, combo: 36 }; let ff;
const server = createServer(async (q, r) => {
  if (q.method === 'POST') {
    const parts = []; for await (const c of q) parts.push(c);
    if (q.url === '/frame') { if (!ff.stdin.write(Buffer.concat(parts))) await new Promise(ok => ff.stdin.once('drain', ok)); } else ff.stdin.end();
    return r.end();
  }
  const path = normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname));
  try { const body = await readFile(join(root, path)); r.setHeader('Content-Type', TYPES[extname(path)] || 'application/octet-stream'); r.end(body); } catch { r.statusCode = 404; r.end(); }
}).listen(PORT, '127.0.0.1');
await mkdir(join(here, 'films'), { recursive: true });
for (const s of scenes) {
  ff = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-c:v', 'mjpeg', '-framerate', '60', '-i', '-', '-c:v', 'libvpx-vp9', '-crf', String(CRF[s] || 33), '-b:v', '0', '-row-mt', '1', '-cpu-used', '3', '-pix_fmt', 'yuv420p', join(here, 'films', s + '.webm')], { stdio: ['pipe', 'inherit', 'inherit'] });
  const done = new Promise(ok => ff.on('close', ok));
  const cr = spawn('chromium', ['--headless=new', '--user-data-dir=' + mkdtempSync(join(tmpdir(), 'kawara-')), '--use-angle=gl', '--ignore-gpu-blocklist', '--remote-debugging-port=0', 'http://127.0.0.1:' + PORT + '/proposals/fourth-fighter/pangolin/dev.html?film=' + s], { stdio: 'ignore' });
  console.log(s, 'ffmpeg exit', await done); cr.kill();
}
server.close(); process.exit(0);
