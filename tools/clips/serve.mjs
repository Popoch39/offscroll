// Plays every clip of data/clips in a browser and reloads them as they are edited:
//
//   node tools/clips/serve.mjs [port]
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..'), port = Number(process.argv[2] || 4180);
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.ron': 'text/plain', '.mp4': 'video/mp4' };
createServer(async (q, r) => {
  const url = new URL(q.url, 'http://localhost').pathname, path = normalize(join(ROOT, url === '/' ? 'tools/clips/index.html' : decodeURIComponent(url)));
  try { if (!path.startsWith(ROOT + sep)) throw new Error('outside'); const body = await readFile(path); r.setHeader('Content-Type', TYPES[extname(path)] || 'application/octet-stream'); r.setHeader('Cache-Control', 'no-store'); r.end(body); } catch { r.statusCode = 404; r.end(); }
}).listen(port, '127.0.0.1', () => console.log('http://127.0.0.1:' + port));
