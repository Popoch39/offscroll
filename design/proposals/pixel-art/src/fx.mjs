import { rng, bayer } from './engine.mjs';

// Smear: a crescent from angle a0 (tail) to a1 (head), solid at the head and torn into streaks at the tail.
export function smear(img, cx, cy, ri, ro, a0, a1, cols, o = {}) {
  const sq = o.squash || 1, th = (o.tilt || 0) * Math.PI / 180, R = ro + 2, dir = Math.sign(a1 - a0), rn = rng(o.seed || 3), tear = Array.from({ length: 64 }, () => rn());
  img.each(cx - R, cy - R, cx + R, cy + R, (i, j) => { const px = i + 0.5 - cx, py = j + 0.5 - cy, x = px * Math.cos(th) + py * Math.sin(th), y = (-px * Math.sin(th) + py * Math.cos(th)) / sq, r = Math.hypot(x, y); let a = Math.atan2(-y, x) * 180 / Math.PI, t = (a - a0) * dir; t = ((t % 360) + 360) % 360 / Math.abs(a1 - a0); if (t > 1) return null;
    const inner = ro - (ro - ri) * Math.pow(t, 0.8), u = (r - inner) / (ro - inner); if (u < 0 || u > 1) return null; const k = tear[Math.floor(u * (o.lanes || 9))]; if (t < 0.12 + k * 0.5) return null; const e = t - (0.12 + k * 0.5); if (e < 0.05 && bayer(i, j) > 0.5) return null;
    const v = u * 0.62 + t * 0.42 + (k - 0.5) * 0.22; return cols[Math.max(0, Math.min(cols.length - 1, Math.floor(v * cols.length)))]; });
}
// Impact star with alternating long and short spikes.
export function burst(img, cx, cy, r, n, cols, o = {}) {
  const rn = rng(o.seed || 7), rot = o.rot || 0; for (let l = 0; l < cols.length; l++) { const s = 1 - l * (o.step || 0.24), pts = []; const r2 = rng(o.seed || 7); for (let i = 0; i < n * 2; i++) { const a = rot + i / n * Math.PI, k = i % 2 ? 0.36 : 0.72 + r2() * 0.4; pts.push([cx + Math.cos(a) * r * k * s * (o.sx || 1), cy + Math.sin(a) * r * k * s * (o.sy || 1)]); } img.poly(pts, cols[l]); }
}
// Pressure ring drawn as a broken ellipse.
export function ring(img, cx, cy, rx, ry, w, col, o = {}) { const g = o.gap ?? 0.18, n = o.n || 7, col2 = o.col2 || col; img.each(cx - rx - 2, cy - ry - 2, cx + rx + 2, cy + ry + 2, (i, j) => { const x = (i + 0.5 - cx) / rx, y = (j + 0.5 - cy) / ry, r = Math.hypot(x, y), a = (Math.atan2(y, x) / (Math.PI * 2) + 1 + (o.ph || 0)) % 1; const f = (a * n) % 1; if (f < g) return null; const k = w * Math.min(1, (f - g) * 5) * Math.min(1, (1 - f) * 5), kin = m => Math.hypot(x * rx / Math.max(1, rx - m), y * ry / Math.max(1, ry - m * Math.min(1, 0.45 + ry / rx))); if (r > 1 || kin(k) < 1) return null; return kin(k * 0.45) > 1 ? col : col2; }); }
export function speed(img, x, y, ang, len, spread, n, cols, seed = 1) { const R = rng(seed), c = Math.cos(ang), s = Math.sin(ang); for (let k = 0; k < n; k++) { const o = (R() - 0.5) * spread, d = R() * len * 0.6, l = len * (0.25 + R() * 0.6), w = R() < 0.4 ? 2 : 1, col = cols[Math.floor(R() * cols.length)]; for (let m = 0; m < w; m++) img.line(x + c * d - s * (o + m), y + s * d + c * (o + m), x + c * (d + l) - s * (o + m), y + s * (d + l) + c * (o + m), col); } }
// Kicked-up dust: a billow at the foot that breaks into loose puffs.
export function dust(img, x, y, dir, s, cols, seed = 2) {
  const R = rng(seed), P = []; for (let k = 0; k < 11; k++) { const t = k / 10, d = t * t * s * 5.4 + R() * s * 0.6; P.push([x + dir * d, y - s * (0.35 + R() * 0.75) * (1 - t * 0.35) - t * s * 0.9, s * (1.0 - t * 0.72) * (0.8 + R() * 0.35)]); }
  for (const [l, dx, dy, m] of [[0, 0, 0, 1], [1, -dir * 0.14, -0.2, 0.78], [2, -dir * 0.26, -0.38, 0.42]]) for (const [a, b, r] of P) img.each(a - r - 2, b - r - 2, a + r + 2, y, (i, j) => Math.hypot(i + 0.5 - a - dx * r, j + 0.5 - b - dy * r) < r * m ? cols[l] : null);
}
// Tapered streaks along a direction, head at (x, y).
export function streaks(img, x, y, dx, dy, list) { const l = Math.hypot(dx, dy); dx /= l; dy /= l; for (const [o, len, w, c, lead = 0] of list) { const a = x - dy * o + dx * lead, b = y + dx * o + dy * lead; img.poly([[a - dy * w, b + dx * w], [a + dx * w * 1.5, b + dy * w * 1.5], [a + dy * w, b - dx * w], [a - dx * len, b - dy * len]], c); } }
export function sparks(img, x, y, r0, r1, n, cols, seed = 4) { const R = rng(seed); for (let k = 0; k < n; k++) { const a = R() * 6.283, d = r0 + (r1 - r0) * R(), s = R() < 0.3 ? 3 : R() < 0.6 ? 2 : 1; img.rect(x + Math.cos(a) * d, y + Math.sin(a) * d, s, s, cols[Math.floor(R() * cols.length)]); } }
// Dithered glow in one or more flat tones.
export function glow(img, cx, cy, r, cols, k = 1) { img.each(cx - r, cy - r, cx + r, cy + r, (i, j) => { const d = Math.hypot(i + 0.5 - cx, j + 0.5 - cy) / r; if (d > 1) return null; const v = (1 - d) * cols.length * k; const n = Math.floor(v + bayer(i, j) - 0.35); return n < 1 ? null : cols[Math.min(cols.length, n) - 1]; }); }
