// The three logo forms, as ink and pigment layers of polygons.
import { stroke, drops, ellipse, move, bounds } from './brush.mjs';
import { letter, LETTERS } from './letters.mjs';

// The ring stays open where the stroke leaves it.
const openRing = { ...LETTERS.O[0], p: ellipse(312, 500, 222, 412, -30, 276), dry: [0, 0, .05, .25, .75] };
// Space before each letter, set by eye: flat sides need more than round ones.
const GAPS = { F: 34, S: 22, C: 34, R: 46, O: 24, L: 44 };

function line(word, x, y, size, seed, dry) {
  const k = size / 1000, out = []; let ring;
  [...word].forEach((c, i) => {
    const open = word.length > 3 && c === 'O' && word.lastIndexOf('O') === i, polys = letter(c, seed + i * 7, { dry, strokes: open ? [openRing] : undefined });
    const solid = bounds(letter(c, 1, { dry: 0 })), left = solid[0], shift = i ? GAPS[c] - (word[i - 1] === 'F' ? 90 : word[i - 1] === 'L' ? 34 : word[i - 1] === 'R' ? 36 : 0) : 0;
    x += shift * k; const ox = x - left * k;
    out.push(...move(polys, p => [ox + p[0] * k, y + p[1] * k])); if (open) ring = [ox, y, k];
    x += (solid[2] - left) * k;
  });
  return { polys: out, right: x, ring };
}
const flight = (points, w, dry, seed) => stroke(points, { w, dry: dry ? [.35, .08, 0, .12, .5, .85] : [0, 0], cut: [.2, .7], fray: dry ? [.5, 1.1] : [0, 0], bristles: 46, seed });

export function stacked({ dry = 1 } = {}) {
  const top = line('OFF', 0, 0, 1000, 3, dry), low = line('SCROLL', 0, 1110, 1000, 40, dry), [ox, oy, k] = low.ring;
  const from = [ox + 345 * k, oy + 560 * k], end = [low.right + 30, 10];
  const red = flight([from, [from[0] + 125, from[1] - 400], [from[0] + 330, from[1] - 780], [from[0] + 660, from[1] - 1130], [from[0] + 1000, from[1] - 1400], end], [10, 58, 108, 142, 140, 96], dry, 8);
  return { ink: [...top.polys, ...low.polys], red: dry ? [...red, ...drops(end[0] - 60, 90, -42, { n: 9, spread: 60, from: 130, to: 330, size: 30, seed: 5 })] : red };
}
export function horizontal({ dry = 1 } = {}) {
  const a = line('OFF', 0, 0, 1000, 3, dry), b = line('SCROLL', a.right - 40, 0, 1000, 40, dry), [ox, oy, k] = b.ring, from = [ox + 345 * k, oy + 560 * k], end = [b.right + 330, -400];
  const red = flight([from, [from[0] + 115, from[1] - 360], [from[0] + 320, from[1] - 680], [from[0] + 680, from[1] - 890], [from[0] + 1050, from[1] - 960], end], [10, 48, 82, 98, 88, 54], dry, 8);
  return { ink: [...a.polys, ...b.polys], red };
}
export function mark({ dry = 1 } = {}) {
  const ink = stroke(ellipse(470, 560, 372, 372, 2, 300, 8), { w: [84, 104, 96, 84, 44], dry: dry ? [0, 0, .05, .3, .9] : [0, 0], cut: [.3, .5], fray: dry ? [.2, 1.2] : [0, 0], bristles: 44, seed: 4 });
  const red = flight([[440, 650], [610, 530], [760, 370], [890, 190], [990, 10]], [8, 56, 98, 108, 78], dry, 12);
  return { ink, red };
}
