// Draws every facial expression as SVG and rasterises it with headless Chromium.
// Units are millimetres in head space, origin between the eyes, x to the viewer's right.
import { mkdirSync, writeFileSync, rmSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const out = join(here, 'faces')
mkdirSync(out, { recursive: true })

const place = (s, dx, dy, k) => `<g transform="translate(${dx} ${dy}) scale(${k})">${s}</g>`
const mirror = s => `<g transform="scale(-1 1)">${s}</g>`

// ---------------------------------------------------------------- Izzi
const izziEye = o => place(izziEyeRaw(o), -5, 5, 1.24)
function izziEyeRaw({ open = 1, gx = 0, gy = 0, id, brow, wide = 0, small = 1, squint = 0 }) {
  const top = -23 * open - wide, low = 17 - squint * 8
  const shape = `M17 5 C21 ${top * .75} 40 ${top - 4} 63 ${-12 * open - wide * .4} C66 2 58 ${low} 45 ${low + 1} C32 ${low + 2} 22 ${low - 5} 17 5 Z`
  const ix = 41 + gx, iy = -1 + gy
  return `<clipPath id="${id}"><path d="${shape}"/></clipPath>
  <path d="${shape}" fill="#fffaf0"/>
  <g clip-path="url(#${id})">
    <ellipse cx="${ix}" cy="${iy}" rx="${14.5 * small}" ry="${20 * small}" fill="#7a1d12"/>
    <ellipse cx="${ix}" cy="${iy + 1}" rx="${12.6 * small}" ry="${18 * small}" fill="#ff9d0a"/>
    <path d="M${ix - 12.6 * small} ${iy + 1} a${12.6 * small} ${18 * small} 0 0 0 ${25.2 * small} 0 q${-12.6 * small} 8 ${-25.2 * small} 0" fill="#ffe14a"/>
    <path d="M${ix} ${iy - 11 * small} L${ix + 5 * small} ${iy} L${ix} ${iy + 12 * small} L${ix - 5 * small} ${iy} Z" fill="#3a0a16"/>
    <path d="M10 -40 H70 V${-8 * open - wide} Q40 ${top + 9} 10 6 Z" fill="#5b1430" opacity=".38"/>
    <ellipse cx="${ix - 5.5}" cy="${iy - 8}" rx="4.6" ry="5.8" fill="#fff"/>
    <circle cx="${ix + 5.5}" cy="${iy + 9}" r="2.4" fill="#fff"/>
  </g>
  <path d="M13 9 C19 ${top * .8 - 2} 38 ${top - 9} 63 ${-15 * open - wide * .4} L77 ${-25 * open - wide * .4} L71 ${-12 * open - wide * .3} L78 ${-13 * open} L66 ${-3 * open} C62 ${-10 * open - wide * .4} 42 ${top + 3} 24 ${top * .45 + 1} C20 ${top * .2} 17 6 13 9 Z" fill="#2a0a1e"/>
  <path d="M27 ${low - 1} Q44 ${low + 6} 58 ${low - 7}" fill="none" stroke="#5a1c2a" stroke-width="2.2" stroke-linecap="round"/>
  <path d="${brow}" fill="#a01050"/>`
}
const izziBrow = (i, o, th = 8) => `M12 ${i} L40 ${(i + o) / 2 - 8} L74 ${o} L42 ${(i + o) / 2 - 8 + th} L14 ${i + th} Z`
const izziBase = `
  <path d="M-3 34 L4 38 L-1 42 Z" fill="#7a3238"/>
  <g stroke="#e2472f" stroke-width="3.4" stroke-linecap="round"><path d="M40 29 l5 7M50 27 l5 7M60 24 l4 6"/><path d="M-40 29 l-5 7M-50 27 l-5 7M-60 24 l-4 6"/></g>`
const teeth = '#fffdf4', mouthIn = '#5a0d24', tongue = '#f2606a', lip = '#3a0a18'
const mouths = {
  // lopsided grin with one fang
  grin: `<clipPath id="mg"><path d="M-20 57 Q8 62 38 46 Q34 78 8 80 Q-12 79 -20 57 Z"/></clipPath>
    <g clip-path="url(#mg)"><rect x="-40" y="40" width="90" height="50" fill="${mouthIn}"/><ellipse cx="8" cy="84" rx="22" ry="14" fill="${tongue}"/>
    <path d="M-30 48 L42 38 L40 56 L32 57 L28 65 L23 60 Q2 68 -16 65 Z" fill="${teeth}"/></g>
    <path d="M-25 54 Q8 64 43 42" fill="none" stroke="${lip}" stroke-width="3.6" stroke-linecap="round"/>
    <path d="M-20 57 Q-12 79 8 80 Q34 78 38 46" fill="none" stroke="${lip}" stroke-width="2.6"/><path d="M40 38 q6 3 5 9" fill="none" stroke="${lip}" stroke-width="2.6" stroke-linecap="round"/>`,
  shout: `<clipPath id="ms"><path d="M-27 52 Q0 42 29 48 Q34 74 18 90 Q2 98 -14 90 Q-28 76 -27 52 Z"/></clipPath>
    <g clip-path="url(#ms)"><rect x="-50" y="30" width="100" height="80" fill="${mouthIn}"/><ellipse cx="2" cy="92" rx="20" ry="17" fill="${tongue}"/>
    <path d="M-34 40 H36 V56 L27 56 L23 65 L18 57 Q0 60 -16 58 L-20 65 L-24 57 Z" fill="${teeth}"/><path d="M-16 92 Q2 82 20 90 V104 H-16 Z" fill="${teeth}" opacity="0"/></g>
    <path d="M-27 52 Q0 42 29 48 Q34 74 18 90 Q2 98 -14 90 Q-28 76 -27 52 Z" fill="none" stroke="${lip}" stroke-width="3.4" stroke-linejoin="round"/>`,
  bite: `<path d="M-27 55 Q0 50 31 48 L27 70 Q2 76 -20 72 Z" fill="${teeth}"/><path d="M-25 63 Q2 64 29 59M-12 53 L-10 73M2 52 L3 75M16 51 L16 73" stroke="#a57a86" stroke-width="1.8" fill="none"/>
    <path d="M-27 55 Q0 50 31 48 L27 70 Q2 76 -20 72 Z" fill="none" stroke="${lip}" stroke-width="3.4" stroke-linejoin="round"/>`,
  joy: `<clipPath id="mj"><path d="M-31 50 Q0 60 33 48 Q30 84 2 88 Q-26 84 -31 50 Z"/></clipPath>
    <g clip-path="url(#mj)"><rect x="-50" y="30" width="100" height="80" fill="${mouthIn}"/><ellipse cx="2" cy="90" rx="22" ry="17" fill="${tongue}"/><path d="M-40 40 H40 V58 L28 58 L24 67 L19 61 Q0 66 -30 60 Z" fill="${teeth}"/></g>
    <path d="M-31 50 Q0 60 33 48 Q30 84 2 88 Q-26 84 -31 50 Z" fill="none" stroke="${lip}" stroke-width="3.2" stroke-linejoin="round"/>`,
}
const izzi = {
  grin: izziBase + izziEye({ id: 'a', open: 1, gx: -1, brow: izziBrow(-33, -52) }) + mirror(izziEye({ id: 'b', open: .8, gx: 1, squint: .5, brow: izziBrow(-24, -38) })) + mouths.grin,
  shout: izziBase + izziEye({ id: 'a', open: 1, wide: 2, small: .82, brow: izziBrow(-20, -48, 9) }) + mirror(izziEye({ id: 'b', open: 1, wide: 2, small: .82, brow: izziBrow(-20, -48, 9) })) + mouths.shout,
  bite: izziBase + izziEye({ id: 'a', open: .8, small: .86, squint: .4, brow: izziBrow(-16, -42, 9) }) + mirror(izziEye({ id: 'b', open: .8, small: .86, squint: .4, brow: izziBrow(-16, -42, 9) })) + mouths.bite,
  joy: izziBase + izziEye({ id: 'a', open: 1.05, wide: 3, gy: -3, brow: izziBrow(-40, -54) }) + mirror(izziEye({ id: 'b', open: 1.05, wide: 3, gy: -3, brow: izziBrow(-40, -54) })) + mouths.joy,
}

// ---------------------------------------------------------------- Bourdon
/*BOURDON*/
function oldEye({ id, lid = .5, gx = 0, brow, k = 1, wide = 0 }) {
  // heavy upper lid: lid=0 wide open, lid=1 closed
  const y = -17 - wide + lid * 20
  const shape = `M20 5 C25 -14 40 ${-22 - wide} 60 -9 C66 -2 62 9 48 12 C36 14 26 12 20 5 Z`
  const ix = 41 + gx
  return `<clipPath id="${id}"><path d="${shape}"/></clipPath>
  <path d="${shape}" fill="#fffaf4"/>
  <g clip-path="url(#${id})">
    <circle cx="${ix}" cy="-2" r="${12.5 * k}" fill="#0b3b5c"/><circle cx="${ix}" cy="-1" r="${10.8 * k}" fill="#17a9a6"/>
    <path d="M${ix - 10.8 * k} -1 a${10.8 * k} ${10.8 * k} 0 0 0 ${21.6 * k} 0 q${-10.8 * k} 5 ${-21.6 * k} 0" fill="#8af5dc"/>
    <circle cx="${ix}" cy="-1" r="${5 * k}" fill="#120a2c"/><circle cx="${ix - 4.5}" cy="-5" r="3.6" fill="#fff"/><circle cx="${ix + 5}" cy="5" r="1.7" fill="#fff"/>
    <path d="M8 -44 H78 V${y + 2} Q42 ${y - 5} 8 ${y + 5} Z" fill="#b987c9"/>
  </g>
  <path d="M17 7 C${22} ${y * .6 + 2} 34 ${y - 3} 46 ${y - 3} S66 ${y + 6} 74 ${y - 3} L69 ${y + 6} L77 ${y + 5} L66 ${y + 13} C58 ${y + 5} 42 ${y + 3} 30 ${y + 6} C24 ${y + 8} 21 4 17 7 Z" fill="#1c0f3a"/>
  <path d="M24 -15 C34 ${-29 - wide} 54 ${-28 - wide} 67 -15" fill="none" stroke="#b05f78" stroke-width="2.4" stroke-linecap="round"/>
  <path d="M27 14 Q42 20 58 12" fill="none" stroke="#8a4058" stroke-width="2.2" stroke-linecap="round"/>
  <path d="M26 21 Q42 28 58 20" fill="none" stroke="#c9788a" stroke-width="2.2" stroke-linecap="round"/>
  <g stroke="#b05f78" stroke-width="2.4" stroke-linecap="round" fill="none"><path d="M72 4 q7 -1 12 -5M71 9 q8 2 14 1M68 14 q7 5 12 7"/></g>
  <path d="${brow}" fill="#d5cdf6" stroke="#2c2266" stroke-width="2.6" stroke-linejoin="round"/>`
}
const oldBrow = (i, m, o) => `M9 ${i} C16 ${i - 13} 34 ${m - 13} 48 ${m - 10} C62 ${m - 7} 74 ${o - 6} 82 ${o} C70 ${o + 3} 62 ${m + 5} 46 ${m + 4} C30 ${m + 3} 20 ${i + 8} 12 ${i + 9} C7 ${i + 8} 6 ${i + 4} 9 ${i} Z`
const oldBase = `<circle cx="54" cy="32" r="15" fill="#f0828a" opacity=".55"/><circle cx="-54" cy="32" r="15" fill="#f0828a" opacity=".55"/>
  <circle cx="-31" cy="54" r="2.8" fill="#471733"/>`
const folds = (d = 0) => `<g stroke="#a8566e" stroke-width="2.6" stroke-linecap="round" fill="none"><path d="M27 32 Q41 42 ${42 + d} ${58 + d}"/><path d="M-27 32 Q-41 42 ${-42 - d} ${58 + d}"/></g>`
const frown = `<g stroke="#b05f78" stroke-width="2.4" stroke-linecap="round"><path d="M5 -22 q-1 -8 2 -14M-5 -22 q1 -8 -2 -14"/></g>`
const rouge = '#a3285e', rougeHi = '#d85a86', oldLine = '#3a0f2c'
const oldMouths = {
  smug: `<path d="M-27 61 Q-14 52 -2 56 Q10 50 24 54 Q34 52 40 45 Q38 62 22 69 Q4 76 -12 71 Q-22 68 -27 61 Z" fill="${rouge}"/>
    <path d="M-10 66 Q6 72 22 63 Q14 71 2 72 Q-6 71 -10 66 Z" fill="${rougeHi}"/>
    <path d="M-29 61 Q-8 64 8 62 Q28 60 42 43" fill="none" stroke="${oldLine}" stroke-width="3.4" stroke-linecap="round"/><path d="M42 37 q6 5 4 12" fill="none" stroke="${oldLine}" stroke-width="2.6" stroke-linecap="round"/>`,
  roar: `<clipPath id="br"><path d="M-34 48 Q0 36 34 48 Q42 72 26 92 Q0 104 -26 92 Q-42 72 -34 48 Z"/></clipPath>
    <g clip-path="url(#br)"><rect x="-60" y="20" width="120" height="100" fill="#4a0c2a"/><ellipse cx="0" cy="98" rx="24" ry="20" fill="#e8647a"/>
    <path d="M-44 30 H44 V57 Q0 48 -44 57 Z" fill="#fffdf4"/><path d="M10 40 h13 v14 l-13 -1 Z" fill="#ffc63a"/><path d="M-3 40 V52 M-16 40 V53 M10 40 V53 M23 40 V56" stroke="#a88aa0" stroke-width="1.6"/></g>
    <path d="M-34 48 Q0 36 34 48 Q42 72 26 92 Q0 104 -26 92 Q-42 72 -34 48 Z" fill="none" stroke="${rouge}" stroke-width="8" stroke-linejoin="round"/>
    <path d="M-39 45 Q0 30 39 45 Q48 74 29 97 Q0 109 -29 97 Q-48 74 -39 45 Z" fill="none" stroke="${oldLine}" stroke-width="2.6"/>`,
  grit: `<path d="M-34 52 Q0 44 34 52 Q38 64 30 76 Q0 84 -30 76 Q-38 64 -34 52 Z" fill="#fffdf4"/><path d="M-34 64 Q0 60 34 64M-20 49 V79M-7 47 V81M7 47 V81M20 49 V79" stroke="#a88aa0" stroke-width="1.8" fill="none"/><path d="M7 48 L20 49.5 V62 L7 61 Z" fill="#ffc63a"/>
    <path d="M-34 52 Q0 44 34 52 Q38 64 30 76 Q0 84 -30 76 Q-38 64 -34 52 Z" fill="none" stroke="${rouge}" stroke-width="7" stroke-linejoin="round"/>
    <path d="M-38 49 Q0 39 38 49 Q43 65 33 80 Q0 89 -33 80 Q-43 65 -38 49 Z" fill="none" stroke="${oldLine}" stroke-width="2.4"/>`,
}
const pair = (o, b) => oldEye({ ...o, id: 'a' }) + mirror(oldEye({ ...o, id: 'b', gx: -(o.gx ?? 0), ...b }))
const bourdon = {
  smug: oldBase + folds() + pair({ lid: .52, gx: 1, brow: oldBrow(-24, -36, -30) }, { lid: .62, brow: oldBrow(-22, -28, -20) }) + oldMouths.smug,
  roar: oldBase + folds(4) + frown + pair({ lid: .22, wide: 3, k: .84, brow: oldBrow(-17, -34, -38) }) + oldMouths.roar,
  hurt: oldBase + folds(4) + pair({ lid: 0, wide: 7, k: .55, brow: oldBrow(-44, -50, -36) }) + oldMouths.roar,
  grit: oldBase + folds(3) + frown + pair({ lid: .36, k: .88, brow: oldBrow(-15, -30, -30) }) + oldMouths.grit,
}

// ---------------------------------------------------------------- bell relief: u across, height up (1 unit = 1000)
const gold = '#ffcf4a', goldD = '#d9902e', pat = '#0f8f95', patL = '#5fe3c8'
function bellTex() {
  let s = ''
  const y = z => 500 - z * 1000
  const band = (z0, z1, c) => `<rect x="0" y="${y(z1)}" width="1000" height="${(z1 - z0) * 1000}" fill="${c}"/>`
  s += band(.262, .308, gold) + band(.222, .243, gold) + band(-.138, -.097, gold) + band(-.168, -.149, gold) + band(-.349, -.301, gold)
  for (let i = 0; i < 48; i++) s += `<ellipse cx="${(i + .5) * 1000 / 48}" cy="${y(.285)}" rx="5.4" ry="10" fill="${goldD}"/>`
  for (let i = 0; i < 40; i++) s += `<path d="M${i * 25} ${y(-.309)} l12.5 -0 l-6.2 31 Z" fill="${goldD}"/>`
  // sound waves rolling round the waist
  for (let i = 0; i < 10; i++) {
    const x = i * 100 + 50
    for (const [r, w] of [[14, 0], [27, 5], [40, 5]]) s += w ? `<path d="M${x - r * .8} ${y(-.095)} a${r * .8} ${r * 1.25} 0 0 1 ${r * 1.6} 0" fill="none" stroke="${pat}" stroke-width="${w}"/>` : `<path d="M${x - r * .8} ${y(-.095)} a${r * .8} ${r * 1.25} 0 0 1 ${r * 1.6} 0" fill="${pat}"/>`
  }
  for (let i = 0; i < 20; i++) s += `<path d="M${i * 50 + 25} ${y(.215)} l9 17 l-9 24 l-9 -24 Z" fill="${pat}"/>`
  for (let i = 0; i < 24; i++) s += `<path d="M${i * 1000 / 24 + 6} ${y(-.29)} v${-58 - 20 * (i % 2)} a7 9 0 0 1 14 0 v${58 + 20 * (i % 2)} Z" fill="${pat}"/>`
  // crest on the chest: a moth-bell with rings
  s += `<g transform="translate(500 ${y(.075)}) scale(.80 1.25)"><circle r="64" fill="#0f7f8d"/><circle r="64" fill="none" stroke="${gold}" stroke-width="8"/><circle r="49" fill="none" stroke="${gold}" stroke-width="3"/>
    <path d="M-28 26 Q-20 10 -19 -8 Q-17 -30 0 -31 Q17 -30 19 -8 Q20 10 28 26 Z" fill="${gold}"/><circle cy="33" r="8" fill="${gold}"/><path d="M-4 -31 v-8 h8 v8" fill="${gold}"/><path d="M-6 26 L2 8 L-5 -2 L3 -16" stroke="#0f7f8d" stroke-width="5" fill="none"/></g>`
  // the crack, closed with gold staples
  const cr = [[432, 960], [438, 905], [420, 868], [441, 822], [424, 770], [446, 716], [433, 668], [452, 622]]
  s += `<path d="M${cr.map(p => p.join(' ')).join(' L')}" fill="none" stroke="#082a4a" stroke-width="13" stroke-linejoin="bevel"/><path d="M${cr.map(p => p.join(' ')).join(' L')}" fill="none" stroke="#1d0f3a" stroke-width="6" stroke-linejoin="bevel"/>`
  for (const [x, yy, a] of [[430, 886, -8], [432, 795, 6], [436, 742, -6], [440, 692, 8]]) s += `<g transform="translate(${x} ${yy}) rotate(${a})"><rect x="-25" y="-7" width="50" height="14" rx="5" fill="${gold}" stroke="#1d0f3a" stroke-width="3.4"/><circle cx="-17" r="2.6" fill="#1d0f3a"/><circle cx="17" r="2.6" fill="#1d0f3a"/></g>`
  return s
}

const jobs = [...Object.entries(izzi).map(([k, s]) => ['izzi-' + k, s]), ...Object.entries(bourdon).map(([k, s]) => ['bourdon-' + k, s])]
jobs.push(['bell', bellTex(), '0 0 1000 1000', 3000])
for (const [name, body, vb = '-120 -120 240 240', px = 1536] of jobs) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${px}" height="${px}" viewBox="${vb}">${body}</svg>`
  const html = join(out, name + '.html')
  writeFileSync(html, `<style>*{margin:0}svg{display:block}</style>${svg}`)
  execFileSync('chromium', ['--headless', '--disable-gpu', '--hide-scrollbars', '--default-background-color=00000000', `--window-size=${px},${px}`, '--screenshot=' + join(out, name + '.png'), 'file://' + html], { stdio: 'ignore' })
  rmSync(html)
}
