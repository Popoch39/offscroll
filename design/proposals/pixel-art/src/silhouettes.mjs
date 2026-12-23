// Silhouette test, 800x450 native pixels at 2x. Usage: node silhouettes.mjs out.png
import { Img, render } from './engine.mjs';
import { MATS } from './palette.mjs';
import { PELL, BOURDON } from './poses.mjs';
import { pell } from './pell.mjs';
import { bourdon } from './bourdon.mjs';
import * as S from './scenery.mjs';
const im = new Img(800, 450, '#f4ecd8'), SC = 1.42; im.rect(0, 210, 800, 240, '#e6ecea');
for (const [f, P, n, x, y, t] of [[pell, PELL, 'idle', 215, 184, 'PELL  IDLE'], [pell, PELL, 'fsmash', 530, 184, 'PELL  FORWARD SMASH'], [bourdon, BOURDON, 'idle', 215, 428, 'BOURDON  IDLE'], [bourdon, BOURDON, 'fsmash', 530, 428, 'BOURDON  FORWARD SMASH']]) {
  const { sc } = f(P[n], {}), r = render(sc, MATS, { scale: SC, w: 440, h: 236, ox: 160, oy: 226 }); im.rect(x - 130, y, n === 'idle' ? 250 : 330, 1, '#b9b4a6'); im.blit(r, x - 160, y - 226, { tint: '#0a0a12' }); S.text(im, t, x - 130, y + 8, '#7d7868');
}
im.save(process.argv[2], +(process.argv[3] || 2));
