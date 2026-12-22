// Opens a page in headless Chromium and saves every picture it posts back.
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../../', import.meta.url)), TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.ttf': 'font/ttf', '.otf': 'font/otf', '.png': 'image/png', '.svg': 'image/svg+xml' };

export async function render(page, out) {
  const profile = mkdtempSync(join(tmpdir(), 'offscroll-')); let finish, fail; const done = new Promise((a, b) => { finish = a; fail = b; });
  const server = createServer(async (q, a) => {
    const path = normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname));
    if (q.method === 'POST') {
      const body = []; for await (const c of q) body.push(c); const data = Buffer.concat(body); a.end();
      if (path === '/done') finish(); else if (path === '/fail') fail(new Error(data.toString())); else if (path.startsWith('/save/')) { const f = join(out, path.slice(6)); mkdirSync(dirname(f), { recursive: true }); writeFileSync(f, data); console.log(path.slice(6)); }
      return;
    }
    try { const data = readFileSync(join(ROOT, path)); a.setHeader('content-type', TYPES[extname(path)] || 'application/octet-stream'); a.end(data); } catch { a.statusCode = 404; a.end(); }
  }).listen(0, '127.0.0.1');
  await new Promise(r => server.once('listening', r));
  const chrome = spawn('chromium', ['--headless=new', '--use-angle=gl-egl', '--ignore-gpu-blocklist', '--no-first-run', '--user-data-dir=' + profile, `http://127.0.0.1:${server.address().port}/${page}`], { stdio: 'ignore' });
  const limit = setTimeout(() => fail(new Error('Rendering timed out')), 480000);
  try { await done; } finally { clearTimeout(limit); const gone = new Promise(r => chrome.once('exit', r)); chrome.kill(); await gone; server.close(); server.closeAllConnections(); rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); }
}
