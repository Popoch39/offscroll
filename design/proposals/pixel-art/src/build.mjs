// Regenerates every picture of the proposal: node build.mjs
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
const src = path.dirname(fileURLToPath(import.meta.url)), out = path.dirname(src);
for (const [script, ...args] of [['hero.mjs', 'a', 'hero-a.png'], ['hero.mjs', 'b', 'hero-b.png'], ['poses-sheet.mjs', 'a', 'poses-a.png'], ['poses-sheet.mjs', 'b', 'poses-b.png'], ['silhouettes.mjs', 'silhouettes.png'], ['gameplay.mjs', 'gameplay.png']]) {
  const file = args.pop(), r = spawnSync(process.execPath, [path.join(src, script), ...args, path.join(out, file)], { stdio: 'inherit' });
  if (r.status) process.exit(r.status); console.log(file);
}
