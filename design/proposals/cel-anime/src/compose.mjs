// node compose.mjs <render dir> [hero-a hero-b poses-a poses-b silhouettes gameplay]
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import * as X from './fx.mjs'

const out = join(dirname(fileURLToPath(import.meta.url)), '..')
const R = process.argv[2], want = process.argv.slice(3)
const { INK } = X
const jobs = {}

jobs['hero-a'] = () => {
  const W = 1600, H = 2000, a = X.json(R + '/ha.json')
  let s = `<rect width="${W}" height="${H}" fill="#1c8df2"/>`
  // sky: one firework the size of the page
  s += X.star(800, 860, 560, 1500, 22, { seed: 12, jit: .18, attr: 'fill="#37a6ff"' }) + X.star(800, 860, 430, 1010, 22, { seed: 12, jit: .2, attr: 'fill="#62c1ff"' })
  s += X.dots(0, 0, W, 700, 34, 15, '#1373d8', -1)
  s += X.sharpWord('IZZI', 118, 150, 6.1, 'fill="#0f5fc9"')
  s += X.star(800, 900, 330, 700, 18, { seed: 31, jit: .28, attr: 'fill="#bfe9ff"' }) + X.star(800, 900, 260, 520, 18, { seed: 31, jit: .28, attr: 'fill="#f2fcff"' })
  s += X.sparks(800, 900, 700, 1180, 40, { seed: 21, w: 9, fill: '#fff' }) + X.sparks(800, 900, 760, 1200, 26, { seed: 23, w: 10, fill: '#ff6fa5' })
  s += X.city(1840, W, 250, '#1257b8', '#ffd23c', 9) + X.fog(1850, W, H, 60, '#5fb4f7', 6, 210) + X.fog(1915, W, H, 50, '#e6f6ff', 8, 260)
  const [fx, fy] = a.footR, [kx, ky] = a.kneeR, [hx, hy] = a.heelR
  s += X.flame([[hx - 10, hy + 60], [hx - 190, hy + 40], [fx - 360, fy - 20], [fx - 500, fy - 190], [fx - 560, fy - 400]], 118, { seed: 15, teeth: 5, lw: 9 })
  s += X.img(R + '/ha.png', 0, 0, W, H)
  s += X.spark(a.spark[0], a.spark[1], 1.35, 6)
  s += X.sparks(hx - 40, hy + 40, 150, 330, 13, { seed: 40, a0: .7, a1: 2.6, w: 9, fill: '#ffd23c' }) + X.sparks(hx - 40, hy + 40, 130, 260, 8, { seed: 44, a0: .6, a1: 2.7, w: 8, fill: '#fff' })
  X.shoot(s, W, H, out + '/hero-a.png')
}

jobs['hero-b'] = () => {
  const W = 1600, H = 2000, a = X.json(R + '/hb.json')
  let s = `<rect width="${W}" height="${H}" fill="#ff6a3a"/>`
  const cx = 800, cy = 1080
  const ring = (r, w, c) => `<ellipse cx="${cx}" cy="${cy}" rx="${r}" ry="${r}" fill="none" stroke="${c}" stroke-width="${w}"/>`
  for (let i = 9; i > 0; i--) s += `<circle cx="${cx}" cy="${cy}" r="${330 + i * 118}" fill="${i % 2 ? '#ff7d49' : '#ff6431'}"/>`
  s += X.dots(0, 0, W, 560, 34, 15, '#ec4a22', -1)
  s += X.roundWord('BOURDON', 72, 150, 2.72, '#d93a1f', 25, 4)
  s += `<circle cx="${cx}" cy="${cy}" r="560" fill="#ffb36b"/><circle cx="${cx}" cy="${cy}" r="478" fill="#ffe3b8"/>`
  s += ring(610, 9, '#fff1d8') + ring(676, 6, '#fff1d8') + ring(752, 4, '#fff1d8')
  s += X.city(1700, W, 300, '#d5371f', '#ffe08a', 17) + X.fog(1690, W, H, 60, '#ff9a6a', 16, 230)
  // quay stones
  s += `<path d="M-10 1742 Q800 1690 1610 1742 V2010 H-10Z" fill="#4a1f5c"/><path d="M-10 1742 Q800 1690 1610 1742 V1786 Q800 1734 -10 1786Z" fill="#8a3f7c"/>`
  s += `<g stroke="#2f1244" stroke-width="7" fill="none"><path d="M-10 1868 Q800 1816 1610 1868"/><path d="M190 1772 L150 2000M520 1752 L500 2000M1090 1752 L1112 2000M1420 1770 L1462 2000M330 1845 L318 1760M760 1828 L760 1735M1250 1842 L1262 1757"/></g>`
  const [fx, fy] = a.footR, [gx, gy] = a.footL
  s += `<ellipse cx="${fx}" cy="${fy + 26}" rx="230" ry="34" fill="#2f1244"/><ellipse cx="${gx}" cy="${gy + 22}" rx="220" ry="30" fill="#2f1244"/>`
  s += X.img(R + '/hb.png', 0, 0, W, H)
  const D = { fill: '#fff3e0', shade: '#f0b596', lw: 7 }
  s += X.smoke([[fx - 250, fy + 38, 52], [fx - 330, fy + 58, 36], [fx - 180, fy + 60, 36], [fx - 385, fy + 74, 22]], D) + X.smoke([[gx + 230, gy + 28, 56], [gx + 315, gy + 52, 38], [gx + 160, gy + 52, 36], [gx + 372, gy + 66, 22]], D)
  X.shoot(s, W, H, out + '/hero-b.png')
}

const FONT = 'font-family="Adwaita Sans, Noto Sans, sans-serif"'
const label = (x, y, t, fill, ink) => { const w = t.length * 19 + 46; return `<g transform="translate(${x - w / 2} ${y})"><path d="M12 0 H${w} L${w - 12} 44 H0Z" fill="${fill}"/><text x="${w / 2}" y="31" text-anchor="middle" ${FONT} font-weight="900" font-style="italic" font-size="25" letter-spacing="1.5" fill="${ink}">${t}</text></g>` }
const shadow = (x, y, rx, c) => `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${rx * .11}" fill="${c}"/>`
const IW = 1300, IH = 1000

function posesSheet(who, cols, spec, outName) {
  const W = 2400, H = 1000
  let s = `<rect width="${W}" height="${H}" fill="${cols.bg[0]}"/>`
  spec.forEach((p, i) => { s += `<path d="M${p.x0 + 40} 0 H${p.x1 + 40} L${p.x1 - 40} ${H} H${p.x0 - 40}Z" fill="${cols.bg[i % 2]}"/>` })
  s += X.dots(0, 640, W, 360, 26, 8, cols.dot, 1)
  s += `<path d="M0 905 H${W} V1000 H0Z" fill="${cols.floor}"/><path d="M0 905 H${W} V917 H0Z" fill="${cols.edge}"/>`
  spec.forEach(p => {
    const a = X.json(`${R}/${who}-${p.n}.json`), dx = p.cx - IW / 2, dy = p.dy || 0
    const A = Object.fromEntries(Object.entries(a).map(([k, v]) => [k, [v[0] + dx, v[1] + dy]]))
    s += (p.back ? p.back(A) : '') + X.img(`${R}/${who}-${p.n}.png`, dx, dy, IW, IH) + (p.front ? p.front(A) : '')
  })
  spec.forEach(p => { s += label((p.x0 + p.x1) / 2, 936, p.t, cols.tag, cols.tagInk) })
  X.shoot(s, W, H, out + '/' + outName)
}

jobs['poses-a'] = () => posesSheet('izzi', { bg: ['#a9ddff', '#c9ebff'], dot: '#8fd0fb', floor: '#2b6fd0', edge: '#174fa6', tag: '#ffc81e', tagInk: INK }, [
  { n: 'idle', t: 'IDLE', x0: 0, x1: 560, cx: 370, back: A => shadow(A.hip[0] + 5, 912, 165, '#174fa6'), front: A => X.spark(...A.spark, .42, 6) },
  { n: 'fsmash', t: 'FORWARD SMASH', x0: 560, x1: 1380, cx: 1000, back: A => shadow(A.footR[0] + 10, 914, 120, '#174fa6')
      + X.flame([[A.footL[0] + 25, A.footL[1] + 12], [A.footL[0] - 110, A.footL[1] + 95], [A.footL[0] - 270, A.footL[1] + 210], [A.footL[0] - 330, A.footL[1] + 330]], 58, { seed: 9, teeth: 4, lw: 6 })
      + X.star(A.footL[0] + 48, A.footL[1] - 10, 66, 165, 13, { seed: 18, attr: `fill="#ff4a2a" stroke="${INK}" stroke-width="7" stroke-linejoin="round" paint-order="stroke"` }) + X.star(A.footL[0] + 48, A.footL[1] - 10, 50, 125, 13, { seed: 18, attr: 'fill="#ffc21e"' }) + X.star(A.footL[0] + 48, A.footL[1] - 10, 34, 84, 11, { seed: 19, attr: 'fill="#fffbe6"' }),
    front: A => X.sparks(A.footL[0] + 48, A.footL[1] - 10, 120, 230, 15, { seed: 6, a0: -1.5, a1: 1.5, w: 5, fill: '#ff7a1a' }) + X.spark(...A.spark, .5, 6) },
  { n: 'dair', t: 'DOWN AIR (SPIKE)', x0: 1380, x1: 1880, cx: 1680, dy: -22, back: A => X.flame([[A.toeR[0] - 2, A.toeR[1] - 8], [A.footR[0] - 70, A.footR[1] - 90], [A.footR[0] - 130, A.footR[1] - 210], [A.footR[0] - 150, A.footR[1] - 350]], 62, { seed: 25, teeth: 4, lw: 6 })
      + X.star(A.toeR[0] + 6, A.toeR[1] + 6, 52, 135, 13, { seed: 33, sy: .8, attr: `fill="#ff4a2a" stroke="${INK}" stroke-width="7" stroke-linejoin="round" paint-order="stroke"` }) + X.star(A.toeR[0] + 6, A.toeR[1] + 6, 40, 104, 13, { seed: 33, sy: .8, attr: 'fill="#ffc21e"' }) + X.star(A.toeR[0] + 6, A.toeR[1] + 6, 27, 70, 11, { seed: 34, sy: .8, attr: 'fill="#fffbe6"' }), front: A => X.spark(...A.spark, .45, 6) },
  { n: 'upb', t: 'UP SPECIAL', x0: 1880, x1: 2400, cx: 2160, dy: -165, back: A => X.flame([[A.footR[0] + 6, A.footR[1] - 40], [A.footR[0] - 10, A.footR[1] + 50], [A.footR[0] - 28, A.footR[1] + 120], [A.footR[0] - 40, A.footR[1] + 200]], 54, { seed: 45, teeth: 4, lw: 6 })
      + X.smoke([[A.footR[0] - 90, 872, 36], [A.footR[0] - 30, 884, 40], [A.footR[0] + 36, 876, 34], [A.footR[0] - 142, 888, 23], [A.footR[0] + 86, 890, 22]], { fill: '#fff', shade: '#b9cdf0', lw: 5 }), front: A => X.spark(...A.spark, .5, 6) },
], 'poses-a.png')

const toll = (x, y, rs, c, sq = 1, w = 7) => rs.map((r, i) => `<ellipse cx="${x}" cy="${y}" rx="${r}" ry="${r * sq}" fill="none" stroke="${c}" stroke-width="${w * (1 - i * .22)}"/>`).join('')
const starB = (x, y, k, seed, o = {}) => X.star(x, y, 70 * k, 175 * k, 12, { seed, ...o, attr: `fill="#1a8f9c" stroke="#150b33" stroke-width="7" stroke-linejoin="round" paint-order="stroke"` }) + X.star(x, y, 56 * k, 138 * k, 12, { seed, ...o, attr: 'fill="#7df0dc"' }) + X.star(x, y, 40 * k, 96 * k, 10, { seed: seed + 1, ...o, attr: 'fill="#ffffff"' })
jobs['poses-b'] = () => posesSheet('bourdon', { bg: ['#ffd9bd', '#ffe8d2'], dot: '#ffc6a0', floor: '#c94a34', edge: '#93283a', tag: '#1fc0ad', tagInk: '#150b33' }, [
  { n: 'idle', t: 'IDLE', x0: 0, x1: 450, cx: 224, back: A => shadow(A.hip[0] + 5, 910, 180, '#93283a') },
  { n: 'fsmash', t: 'FORWARD SMASH', x0: 450, x1: 1290, cx: 640, back: A => shadow(A.hip[0] + 20, 912, 215, '#93283a')
      + X.slash(A.hip[0] + 20, A.ball[1] + 6, A.ball[0] - A.hip[0] + 26, -128, 4, 140, { cols: ['#37c9bd', '#a8f5e6', '#ffffff'], ink: '#150b33', lw: 6, bias: .86, sy: .50, tilt: -4 })
      + toll(A.ball[0] + 10, A.ball[1], [118, 158, 200], '#1a8f9c') + starB(A.ball[0] + 36, A.ball[1] + 4, .82, 8), front: A => X.sparks(A.ball[0] + 30, A.ball[1], 110, 190, 13, { seed: 12, a0: -1.4, a1: 1.4, w: 5, fill: '#ff6a3a' }) },
  { n: 'dair', t: 'DOWN AIR (SPIKE)', x0: 1290, x1: 1720, cx: 1484, dy: -48, back: A => [-52, -20, 18, 54].map((d, i) => `<path d="M${A.ball[0] + d} ${A.ball[1] - 30} L${A.ball[0] + d - 5} ${A.ball[1] - [250, 330, 360, 230][i]} L${A.ball[0] + d - 10} ${A.ball[1] - 30}Z" fill="#1a8f9c"/>`).join('')
      + toll(A.balltip[0], A.balltip[1] + 4, [112, 158, 205], '#1a8f9c', .24) + starB(A.balltip[0], A.balltip[1] + 6, .74, 18, { sy: .62 }) },
  { n: 'upb', t: 'UP SPECIAL', x0: 1720, x1: 2400, cx: 2010, dy: 10, back: A => { const d = [A.ball[0] - A.hip[0], A.ball[1] - A.hip[1]], l = Math.hypot(...d), u = [d[0] / l, d[1] / l], n = [-u[1], u[0]]
      return toll(A.ball[0], A.ball[1], [84, 112], '#1a8f9c') + [-130, -80, 85, 135].map((o, i) => { const L = [120, 200, 190, 120][i], p = [A.hip[0] + n[0] * o - u[0] * 110, A.hip[1] + n[1] * o - u[1] * 110], q = [p[0] - u[0] * L, p[1] - u[1] * L]; return `<path d="M${p[0] + n[0] * 8} ${p[1] + n[1] * 8} L${q[0]} ${q[1]} L${p[0] - n[0] * 8} ${p[1] - n[1] * 8}Z" fill="#1a8f9c"/>` }).join('') } },
], 'poses-b.png')

jobs['silhouettes'] = () => {
  const W = 1600, H = 900
  let s = `<rect width="${W}" height="${H}" fill="#f4efe6"/><rect y="700" width="${W}" height="200" fill="#e6ddcd"/><path d="M800 110 V790" stroke="#d3c7b2" stroke-width="3"/>`
  for (const [f, cx] of [['izzi-idle', 200], ['izzi-fsmash', 575], ['bourdon-idle', 938], ['bourdon-fsmash', 1198]]) s += X.img(`${R}/sil-${f}.png`, cx - 450, 0, 900, 900)
  const t = (x, a) => `<text x="${x}" y="800" text-anchor="middle" ${FONT} font-weight="900" font-style="italic" font-size="30" letter-spacing="3" fill="#120818">${a}</text>`
  s += t(400, 'IZZI') + t(1200, 'BOURDON')
  X.shoot(s, W, H, out + '/silhouettes.png')
}

jobs['gameplay'] = () => {
  const W = 2560, H = 1440, a = X.json(R + '/stage.json')
  const sky = ['#6f86d8', '#8298e2', '#9aabeb', '#b5bcf0', '#d0caf0', '#ead3e6', '#f7dcd6']
  let s = `<rect width="${W}" height="${H}" fill="${sky[0]}"/>` + sky.slice(1).map((c, i) => X.fog(190 + i * 150, W, H, 74 - i * 6, c, 40 + i * 3, 420 - i * 30)).join('')
  s += `<circle cx="1950" cy="640" r="300" fill="#f3d9ea"/><circle cx="1950" cy="640" r="238" fill="#fbe9ea"/>`
  for (const [x, y, r, c, n, sd] of [[420, 330, 210, '#a9b8f2', 16, 3], [2210, 250, 170, '#a3b2ee', 14, 5], [930, 190, 120, '#a9b8f2', 12, 8]]) s += X.star(x, y, r * .16, r, n, { seed: sd, jit: .2, attr: `fill="${c}"` }) + X.star(x, y, r * .1, r * .55, n, { seed: sd + 1, jit: .2, attr: 'fill="#c9d1f8"' })
  s += X.city(1090, W, 420, '#b3b0e2', '', 21) + X.fog(960, W, H, 46, '#c9c4ec', 5, 260) + X.city(1230, W, 330, '#9a98d4', '#f7dfc0', 33) + X.fog(1130, W, H, 60, '#dccdec', 12, 300) + X.fog(1260, W, H, 60, '#efdcea', 15, 340)
  s += X.img(R + '/stage.png', 0, 0, W, H)
  const F = a.A_heelL, B = a.B_hip, hx = F[0] + 34, hy = F[1] - 6
  // launch trail: tapered ribbons plus cel smoke from the hit to the victim
  const dx = B[0] - hx, dy = B[1] - hy, L = Math.hypot(dx, dy), n = [-dy / L, dx / L]
  const P = (t, o) => [hx + dx * t + n[0] * o - 0 * t, hy + dy * t + n[1] * o + Math.sin(t * Math.PI) * 34]
  const rib = (o0, o1, w, c) => { const u = [], v = []; for (let i = 0; i <= 20; i++) { const t = i / 20, o = o0 + (o1 - o0) * t, k = w * Math.sin(Math.min(1, t * 1.15) * Math.PI * .80) ** .9; u.push(P(t, o - k)); v.unshift(P(t, o + k)) } return X.poly([...u, ...v], `fill="${c}"`) }
  s += rib(0, 0, 74, '#ff6a2a') + rib(0, 0, 52, '#ffb52a') + rib(0, 4, 28, '#fff3cf')
  for (const [t, o, k] of [[.34, -48, .8], [.40, 46, .9], [.55, -62, 1], [.60, 62, 1.05]]) { const [x, y] = P(t, o); s += X.smoke([[x, y, 26 * k], [x - 27 * k, y + 13 * k, 18 * k], [x + 25 * k, y + 9 * k, 20 * k], [x + 4 * k, y + 19 * k, 19 * k], [x - 44 * k, y + 20 * k, 10 * k]], { fill: '#fff8ee', shade: '#f0b9a2', lw: 3.5 }) }
  s += X.flame([[F[0] + 8, F[1] + 8], [F[0] - 55, F[1] + 52], [F[0] - 125, F[1] + 92], [F[0] - 180, F[1] + 150]], 27, { seed: 9, teeth: 4, lw: 4 })
  const st = (k, sd, c, r, o = '') => X.star(hx, hy, 42 * k, r * k, 13, { seed: sd, attr: `fill="${c}" ${o}` })
  s += X.sparks(hx, hy, 110, 260, 22, { seed: 6, w: 6, fill: '#fff' }) + st(1, 18, '#ff3d2a', 150, `stroke="${INK}" stroke-width="6" stroke-linejoin="round" paint-order="stroke"`) + st(.8, 18, '#ffc21e', 145) + st(.58, 19, '#fffdf0', 140)
  s += X.img(R + '/fighters.png', 0, 0, W, H)
  s += X.sparks(hx, hy, 90, 200, 12, { seed: 16, a0: -1.2, a1: 1.3, w: 5, fill: '#ff7a1a' }) + X.spark(...a.A_spark.slice(0, 2), .28, 6)
  s += X.smoke([[a.A_footR[0] - 60, a.A_footR[1] + 12, 15], [a.A_footR[0] - 76, a.A_footR[1] + 18, 11], [a.A_footR[0] - 46, a.A_footR[1] + 19, 11], [a.A_footR[0] - 90, a.A_footR[1] + 23, 6]], { fill: '#fff', shade: '#c8b4dc', lw: 3 })
  // HUD
  const card = (x, col, dark, name, pct, dec, pc, stocks, icon, file, crop, meter) => {
    const id = 'c' + x
    return `<g transform="translate(${x} 1236)"><path d="M34 0 H520 L486 156 H0Z" fill="#1d0f38"/><path d="M34 0 H520 L516 18 H30Z" fill="${col}"/>
      <clipPath id="${id}"><path d="M22 -38 H190 L148 156 H-20 Z"/></clipPath><g clip-path="url(#${id})"><rect x="-40" y="-60" width="260" height="230" fill="${dark}"/>${X.img(R + '/' + file, ...crop)}</g>
      <path d="M22 -38 H190 L148 156 H-20 Z" fill="none" stroke="#1d0f38" stroke-width="7"/>
      <text x="206" y="46" ${FONT} font-weight="900" font-style="italic" font-size="27" letter-spacing="2" fill="#fff">${name}</text>
      <text x="474" y="134" text-anchor="end" ${FONT} font-weight="900" font-style="italic" font-size="98" letter-spacing="-5" fill="${pc}" stroke="#0d0620" stroke-width="12" paint-order="stroke" stroke-linejoin="round">${pct}<tspan font-size="50" letter-spacing="0">.${dec}%</tspan></text>
      <g transform="translate(${502 - stocks * 34} 38)">${Array.from({ length: stocks }, (_, i) => `<g transform="translate(${i * 36} 0)">${icon}</g>`).join('')}</g>${meter}</g>`
  }
  const icA = X.star(0, 0, 8, 16, 8, { jit: 0, attr: 'fill="#ff4a2a"' }) + '<circle r="5" fill="#fff3cf"/>'
  const icB = '<path d="M-14 11 Q-9 5 -8 -4 Q-7 -14 0 -14 Q7 -14 8 -4 Q9 5 14 11Z" fill="#1fc0ad"/><circle cy="13" r="4" fill="#ffcf4a"/>'
  const fuse = `<g transform="translate(176 146)"><rect width="286" height="16" rx="8" fill="#0d0620"/><rect x="3" y="3" width="150" height="10" rx="5" fill="#fff3d9"/>${Array.from({ length: 9 }, (_, i) => `<path d="M${8 + i * 16} 13 l8 -10 h6 l-8 10Z" fill="#ef2a5a"/>`).join('')}${X.star(156, 8, 8, 20, 9, { attr: 'fill="#ffc21e"' })}</g>`
  const ring = `<g transform="translate(190 154)">${[0, 1, 2].map(i => `<circle cx="${i * 34}" r="12" fill="${i < 2 ? '#1fc0ad' : '#0d0620'}" stroke="${i < 2 ? '#c9fff0' : '#54407a'}" stroke-width="4"/>`).join('')}</g>`
  const ha = X.json(R + '/ha.json').head, hb = X.json(R + '/hb.json').head
  const kA = .40, kB = .40
  s += card(690, '#ffc81e', '#2a78dc', 'IZZI', 47, 2, '#ffe9c0', 3, icA, 'ha.png', [92 - ha[0] * kA, 62 - ha[1] * kA, 1600 * kA, 2000 * kA], fuse)
  s += card(1350, '#1fc0ad', '#ff7d49', 'BOURDON', 118, 6, '#ff5a3c', 2, icB, 'hb.png', [88 - hb[0] * kB, 74 - hb[1] * kB, 1600 * kB, 2000 * kB], ring)
  s += `<g transform="translate(2300 44)"><path d="M18 0 H216 L198 70 H0Z" fill="#1d0f38"/><text x="106" y="52" text-anchor="middle" ${FONT} font-weight="900" font-style="italic" font-size="48" fill="#fff">3:42</text></g>`
  X.shoot(s, W, H, out + '/gameplay.png')
}


for (const k of want.length ? want : Object.keys(jobs)) { jobs[k](); console.log('composed', k) }
