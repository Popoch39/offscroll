// 2D cel effects and graphic backgrounds drawn as SVG strings, plus the Chromium rasteriser.
import { writeFileSync, rmSync, readFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'

export const INK = '#1d0a26'
export function rng(seed) {
  let a = seed >>> 0
  return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 }
}
const f = n => n.toFixed(1)
export const poly = (pts, attr) => `<path d="M${pts.map(p => f(p[0]) + ' ' + f(p[1])).join('L')}Z" ${attr}/>`
const pol = (cx, cy, r, a) => [cx + Math.cos(a) * r, cy + Math.sin(a) * r]

/** Spiky star. Alternating radii with jitter: the anime impact burst. */
export function star(cx, cy, r1, r2, n, { seed = 1, jit = .35, rot = 0, sx = 1, sy = 1, tilt = 0, attr = '' } = {}) {
  const R = rng(seed), pts = []
  for (let i = 0; i < n; i++) {
    const a = rot + (i / n) * Math.PI * 2, st = Math.PI / n
    pts.push(pol(0, 0, r2 * (1 - R() * jit), a + (R() - .5) * st * .7), pol(0, 0, r1 * (1 + (R() - .5) * jit * .4), a + st))
  }
  return `<g transform="translate(${f(cx)} ${f(cy)}) rotate(${tilt}) scale(${sx} ${sy})">${poly(pts, attr)}</g>`
}

/** Thin sparks that fly off a point, tapered at both ends. */
export function sparks(cx, cy, r0, r1, n, { seed = 3, a0 = 0, a1 = Math.PI * 2, w = 5, fill = '#fff', attr = '' } = {}) {
  const R = rng(seed)
  let s = ''
  for (let i = 0; i < n; i++) {
    const a = a0 + (a1 - a0) * ((i + R() * .8) / n), s0 = r0 + (r1 - r0) * R() * .5, s1 = s0 + (r1 - s0) * (.35 + R() * .65), m = s0 + (s1 - s0) * .7, ww = w * (.5 + R() * .7)
    const p = pol(cx, cy, s0, a), q = pol(cx, cy, s1, a), k = pol(cx, cy, m, a), nx = -Math.sin(a) * ww, ny = Math.cos(a) * ww
    s += poly([p, [k[0] + nx, k[1] + ny], q, [k[0] - nx, k[1] - ny]], `fill="${fill}" ${attr}`)
  }
  return s
}

function curve(pts, n) {
  const p = [pts[0].map((x, i) => 2 * x - pts[1][i]), ...pts, pts.at(-1).map((x, i) => 2 * x - pts.at(-2)[i])], out = []
  for (let i = 1; i < p.length - 2; i++) for (let j = 0; j < n; j++) {
    const t = j / n, [a, b, c, d] = p.slice(i - 1, i + 3)
    out.push([0, 1].map(k => .5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3)))
  }
  out.push(pts.at(-1))
  return out
}

/** Fire ribbon: head at pts[0], tongues lick towards the tail. */
export function flame(pts, w, { seed = 5, teeth = 6, cols = ['#d81e3f', '#ff6a1a', '#ffc21e', '#fff6cf'], ink = INK, lw = 7 } = {}) {
  const c = curve(pts, 24), N = c.length - 1
  const at = t => { const x = Math.min(N - 1, Math.max(0, t * N)), i = Math.floor(x), u = x - i; return [c[i][0] * (1 - u) + c[i + 1][0] * u, c[i][1] * (1 - u) + c[i + 1][1] * u] }
  const nor = t => { const a = at(Math.max(0, t - .02)), b = at(Math.min(.999, t + .02)), l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [-(b[1] - a[1]) / l, (b[0] - a[0]) / l] }
  const layer = (k, len, sd) => {
    const R = rng(sd), side = sg => {
      const o = []
      for (let i = 0; i < teeth; i++) {
        const t0 = (i / teeth) * len, t1 = ((i + 1) / teeth) * len
        const W = t => w * k * (t < .12 ? .62 + 3.2 * t : 1.0 * (1 - (t - .12) / 1.0)) 
        const b0 = at(t0), n0 = nor(t0), tip = at(Math.min(.999, t1 + .13 + R() * .10)), nt = nor(Math.min(.999, t1 + .1)), W0 = W(t0) * .62, Wt = W(t1) * (1.0 + R() * .45)
        const m = at((t0 + t1) / 2), nm = nor((t0 + t1) / 2), Wm = W((t0 + t1) / 2) * 1.12
        const back = at(t1), nb = nor(t1), Wb = W(t1) * .62
        o.push({ a: [b0[0] + sg * n0[0] * W0, b0[1] + sg * n0[1] * W0], m: [m[0] + sg * nm[0] * Wm, m[1] + sg * nm[1] * Wm], t: [tip[0] + sg * nt[0] * Wt, tip[1] + sg * nt[1] * Wt], b: [back[0] + sg * nb[0] * Wb, back[1] + sg * nb[1] * Wb] })
      }
      return o
    }
    const L = side(1), Q = side(-1), end = at(Math.min(.999, len + .06)), h = at(0), nh = nor(0), d0 = [nh[1], -nh[0]]
    let d = `M${L[0].a.map(f)}`
    for (const s of L) d += ` Q${s.m.map(f)} ${s.t.map(f)} Q${[(s.b[0] * .7 + s.t[0] * .3), (s.b[1] * .7 + s.t[1] * .3)].map(f)} ${s.b.map(f)}`
    d += ` L${end.map(f)} L${Q.at(-1).b.map(f)}`
    for (let i = Q.length - 1; i >= 0; i--) { const s = Q[i]; d += ` Q${[(s.b[0] * .7 + s.t[0] * .3), (s.b[1] * .7 + s.t[1] * .3)].map(f)} ${s.t.map(f)} Q${s.m.map(f)} ${s.a.map(f)}` }
    d += ` Q${[h[0] - d0[0] * w * k * .9, h[1] - d0[1] * w * k * .9].map(f)} ${L[0].a.map(f)}Z`
    return d
  }
  let s = ''
  cols.forEach((c_, i) => { s += `<path d="${layer(1 - i * .24, .84 - i * .15, seed + i)}" fill="${c_}" ${i === 0 && lw ? `stroke="${ink}" stroke-width="${lw}" stroke-linejoin="round" paint-order="stroke"` : ''}/>` })
  return s
}

/** Lit spark at the end of the fuse. */
export function spark(x, y, k = 1, seed = 2) {
  return sparks(x, y, 60 * k, 190 * k, 16, { seed: seed + 4, w: 5 * k, fill: '#ffd23c' }) + sparks(x, y, 40 * k, 130 * k, 11, { seed: seed + 9, w: 5 * k, fill: '#fff8dc' })
    + star(x, y, 46 * k, 118 * k, 11, { seed, attr: `fill="#ff4a2a" stroke="${INK}" stroke-width="${7 * k}" stroke-linejoin="round" paint-order="stroke"` })
    + star(x, y, 36 * k, 88 * k, 11, { seed, attr: 'fill="#ffc21e"' }) + star(x, y, 24 * k, 56 * k, 9, { seed: seed + 1, attr: 'fill="#fffbe6"' })
}

/** Two-tone cel smoke made of overlapping puffs. */
export function smoke(puffs, { fill = '#fff', shade = '#c9d6f2', ink = INK, lw = 7, off = [-.16, -.2] } = {}) {
  const id = 'k' + Math.abs(puffs.flat().reduce((a, b) => (a * 31 + b * 7) | 0, 7)) + puffs.length
  const c = (k, dx, dy, a) => puffs.map(p => `<circle cx="${f(p[0] + p[2] * dx)}" cy="${f(p[1] + p[2] * dy)}" r="${f(p[2] * k)}" ${a}/>`).join('')
  return (lw ? puffs.map(p => `<circle cx="${f(p[0])}" cy="${f(p[1])}" r="${f(p[2] + lw)}" fill="${ink}"/>`).join('') : '')
    + `<clipPath id="${id}">${c(1, 0, 0, '')}</clipPath><g clip-path="url(#${id})">${c(1, 0, 0, `fill="${shade}"`)}${c(.94, off[0], off[1], `fill="${fill}"`)}</g>`
}

/** Crescent slash: arc ribbon tapered at both ends. */
export function slash(cx, cy, r, a0, a1, w, { cols = ['#fff'], sx = 1, sy = 1, tilt = 0, ink, lw = 7, bias = .7 } = {}) {
  const D = Math.PI / 180, mk = (ww, trim) => {
    const o = [], q = [], n = 48, b0 = a0 + (a1 - a0) * trim
    for (let i = 0; i <= n; i++) { const t = i / n, a = (b0 + (a1 - b0) * t) * D, k = Math.sin(Math.PI * Math.min(1, t ** (1 / bias))) ** .8 * ww; o.push(pol(0, 0, r, a)); q.unshift(pol(0, 0, r - k, a)) }
    return [...o, ...q]
  }
  return `<g transform="translate(${f(cx)} ${f(cy)}) rotate(${tilt}) scale(${sx} ${sy})">` + cols.map((c, i) => poly(mk(w * (1 - i * .3), i * .16), `fill="${c}" ${i === 0 && ink ? `stroke="${ink}" stroke-width="${lw}" stroke-linejoin="round" paint-order="stroke"` : ''}`)).join('') + '</g>'
}

/** Radial focus lines that leave the centre clear. */
export function focus(cx, cy, r0, r1, n, { seed = 8, fill = '#fff', w = .012, op = 1 } = {}) {
  const R = rng(seed)
  let s = `<g fill="${fill}" opacity="${op}">`
  for (let i = 0; i < n; i++) { const a = (i + R()) / n * Math.PI * 2, h = w * (.3 + R()), q = r0 * (1 + R() * .55); s += poly([pol(cx, cy, q, a), pol(cx, cy, r1, a - h), pol(cx, cy, r1, a + h)], '') }
  return s + '</g>'
}

/** Halftone dots fading along y inside a box. */
export function dots(x, y, w, h, step, rmax, fill, dir = 1) {
  let s = ''
  for (let j = 0; j * step * .866 < h; j++) for (let i = 0; i * step < w + step; i++) {
    const t = (j * step * .866) / h, r = rmax * (dir > 0 ? t : 1 - t)
    if (r > .6) s += `<circle cx="${f(x + i * step + (j % 2) * step / 2)}" cy="${f(y + j * step * .866)}" r="${f(r)}"/>`
  }
  return `<g fill="${fill}">${s}</g>`
}

/** Harbour city on stilts, the shared world of both fighters. */
export function city(y, W, h, col, win, seed = 4) {
  const R = rng(seed)
  let s = '', x = -40
  while (x < W + 40) {
    const w = 50 + R() * 90, hh = h * (.35 + R() * .65), kind = R(), top = y - hh
    s += `<rect x="${f(x)}" y="${f(top)}" width="${f(w)}" height="${f(hh + 400)}"/>`
    if (kind < .35) s += `<path d="M${f(x - 14)} ${f(top + 2)} L${f(x + w / 2)} ${f(top - w * .55)} L${f(x + w + 14)} ${f(top + 2)}Z"/>`
    else if (kind < .6) { const c = x + w / 2; s += `<path d="M${f(c - w * .32)} ${f(top + 2)} q${f(w * .06)} ${f(-w * .5)} ${f(w * .32)} ${f(-w * .62)} q${f(w * .26)} ${f(w * .12)} ${f(w * .32)} ${f(w * .62)}Z"/><rect x="${f(c - 3)}" y="${f(top - w)}" width="6" height="${f(w * .5)}"/>` }
    else if (kind < .8) s += `<rect x="${f(x + w * .2)}" y="${f(top - 46)}" width="${f(w * .18)}" height="60"/><path d="M${f(x - 10)} ${f(top + 2)} h${f(w + 20)} l-14 -22 h${f(-w + 8)}Z"/>`
    else s += `<path d="M${f(x)} ${f(top + 2)} L${f(x + w)} ${f(top - 40)} V${f(top + 2)}Z"/>`
    if (win) for (let k = 0; k < 4; k++) if (R() < .6) s += `<rect x="${f(x + 12 + R() * (w - 34))}" y="${f(top + 18 + R() * hh * .5)}" width="10" height="15" fill="${win}"/>`
    x += w - 2
  }
  return `<g fill="${col}">${s}</g>`
}

/** Rolling fog bank with scalloped crests. */
export function fog(y, W, H, amp, fill, seed = 6, step = 150) {
  const R = rng(seed)
  let d = `M-60 ${H + 20} V${y}`, x = -60
  while (x < W + 60) { const w = step * (.6 + R() * .8), h = amp * (.4 + R() * .8); d += ` q${f(w * .1)} ${f(-h)} ${f(w * .55)} ${f(-h)} q${f(w * .42)} 0 ${f(w * .45)} ${f(h)}`; x += w }
  return `<path d="${d} V${H + 20}Z" fill="${fill}"/>`
}

const LET = {
  I: [26, '0 0 26 0 26 100 0 100'], Z: [70, '0 0 70 0 70 22 32 76 72 76 72 100 -4 100 -4 80 36 24 0 24'],
}
/** Hand-cut block letters for IZZI. */
export function sharpWord(word, x, y, k, attr, gap = 14) {
  let s = '', dx = 0
  for (const c of word) { const [w, p] = LET[c]; s += `<polygon transform="translate(${dx} 0)" points="${p}"/>`; dx += w + gap }
  return `<g transform="translate(${x} ${y}) skewX(-12) scale(${k})" ${attr}>${s}</g>`
}
const RND = { B: [66, 'M14 14 V86 M14 14 H34 a17 17 0 0 1 0 34 H14 M34 48 h4 a19 19 0 0 1 0 38 H14'], O: [80, 'M40 14 a26 36 0 1 0 .1 0Z'], U: [72, 'M14 14 V60 a22 26 0 0 0 44 0 V14'], R: [68, 'M14 14 V86 M14 14 H34 a19 19 0 0 1 0 38 H14 M36 52 L54 86'], D: [72, 'M14 14 V86 M14 14 H26 a32 36 0 0 1 0 72 H14'], N: [74, 'M14 86 V14 L60 86 V14'] }
export function roundWord(word, x, y, k, col, sw = 24, gap = 6) {
  let s = '', dx = 0
  for (const c of word) { const [w, p] = RND[c]; s += `<path transform="translate(${dx} 0)" d="${p}"/>`; dx += w + gap }
  return `<g transform="translate(${x} ${y}) scale(${k})" fill="none" stroke="${col}" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round">${s}</g>`
}

export const img = (file, x = 0, y = 0, w, h, attr = '') => `<image href="data:image/png;base64,${readFileSync(file).toString('base64')}" x="${x}" y="${y}" width="${w}" height="${h}" ${attr}/>`
export const json = file => JSON.parse(readFileSync(file, 'utf8'))

export function shoot(svgBody, w, h, out) {
  const html = out.replace(/\.png$/, '.tmp.html')
  writeFileSync(html, `<style>*{margin:0}svg{display:block}</style><svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${svgBody}</svg>`)
  execFileSync('chromium', ['--headless', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', `--window-size=${w},${h}`, '--screenshot=' + out, 'file://' + html], { stdio: 'ignore' })
  rmSync(html)
}
