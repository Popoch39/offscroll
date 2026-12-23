// SVG to PNG through headless Chromium. Used by build.mjs.
import { execFileSync } from 'node:child_process';
import { writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
export const TMP = process.env.RH_TMP || join(tmpdir(), 'rubber-hose');
/** Rasterise an SVG body to a PNG with headless Chromium. */
export function shoot(name, w, h, body, out) {
  mkdirSync(TMP, { recursive: true });
  const html = join(TMP, name + '.html');
  writeFileSync(html, '<!doctype html><meta charset="utf-8"><style>*{margin:0}html,body{overflow:hidden;background:#fff}svg{display:block}</style><svg xmlns="http://www.w3.org/2000/svg" width="' + w + '" height="' + h + '" viewBox="0 0 ' + w + ' ' + h + '">' + body + '</svg>');
  execFileSync('chromium', ['--headless', '--no-sandbox', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', '--user-data-dir=' + join(TMP, 'profile'), '--window-size=' + w + ',' + h, '--screenshot=' + out, 'file://' + html], { stdio: 'ignore', timeout: 120000 });
}
