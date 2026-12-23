'use strict';
// Vellum's painted parts. Same conventions as the other fighters: limbs lie along +x and are bent at run time.
// Upright, +y is the belly side of the torso (painted bottom to top) and the back side of arms and legs (top to bottom).
// Every part is painted twice: once as him (v.*), once as the empty skin he leaves behind (m.*).

const VELLUM_PARTS = (() => {
  // Bark: a warm grey body, cracks, pale lichen, darker towards the back.
  function bark(P, poly, seed, n, box, o = {}) {
    P.wash(poly, { tone: o.tone ?? ((x, y) => .5 + .26 * noise(x * .035 + seed, y * .05) + (o.shade ? o.shade(x, y) : 0)), rough: 2.2, halo: 4.5, edge: .5, edgeR: 7, mott: .5 });
    P.clip(poly); const r = rng(seed), [x0, x1, y0, y1] = box;
    for (let i = 0; i < n; i++) { const x = lerp(x0, x1, r()), y = lerp(y0, y1, r()), a = (r() - .5) * 50 + (o.grain ?? 0), l = 9 + r() * 20; P.stroke([[x, y], polar([x, y], a, l * .5), polar([x, y], a + 26, l)], [.5, 1.7, .4], { tone: 1.1, dry: .15, detail: 1 }); }
    for (let i = 0; i < n * .5; i++) { const x = lerp(x0, x1, r()), y = lerp(y0, y1, r()), q = 3 + r() * 6; P.stroke([[x - q, y], [x, y - q * .5], [x + q, y + q * .3]], [.6, q * .55, .5], { erase: .62, dry: .3, bristle: 4 }); }
    P.clip(null);
  }
  // Ragged flaps of skin along an edge: what makes a leaf-tailed gecko vanish on a trunk.
  function frill(P, line, n, L, lean, seed, tone = .62) {
    const c = curve(line, false, 4), r = rng(seed);
    for (let i = 0; i < n; i++) { const j = clamp(Math.floor((i + .25 + r() * .5) / n * (c.length - 1)), 2, c.length - 3), a = angOf(c[j - 2], c[j + 2]) + lean + (r() - .5) * 26, l = L * (.55 + r() * .75), f = frame(c[j], a), w = l * .42; P.wash(blob([f(-5, -w, 1), f(l * .5, -w * .55), f(l, r() * 6 - 3, 1), f(l * .55, w * .3), f(-5, w, 1)]), { tone, rough: .8, halo: 2.4, edge: .9, edgeR: 3 }); }
  }
  // A toe with its round adhesive pad, ridged, always loaded with pigment.
  function toe(P, a, b, w, pad, o = {}) {
    P.wash(limb([a, mix(a, b, .5), b], [w, w * .78, w * .7]), { tone: .55, rough: .6, halo: 2.6, edge: .7, edgeR: 3 });
    const d = angOf(a, b), f = frame(b, d), q = []; for (let i = 0; i < 16; i++) { const t = i / 16 * TAU; q.push(f(pad * .35 + Math.cos(t) * pad * (o.flat ?? .92), Math.sin(t) * pad)); }
    P.wash(blob(q), { ch: 'V', tone: 1.1, rough: .6, halo: 2.8, edge: .7, edgeR: 4 }); P.clip(blob(q));
    for (const k of [-.35, .15, .62]) P.stroke([f(k * pad, -pad), f(k * pad + pad * .25, 0), f(k * pad, pad)], [.5, 1.5, .5], { erase: .75, detail: 1 }); P.clip(null);
    P.stroke([f(-2, -w * .6), f(-pad * .5, -w * .2)], [.5, 1.6], { tone: 1.3, detail: 1 });
  }

  function torso(P) {
    const body = limb([[-24, 0], [60, -2], [150, 2], [236, 0]], [[0, 44], [.25, 44], [.5, 46], [.78, 50], [1, 30]], [[0, 44], [.22, 40], [.45, 44], [.75, 54], [1, 32]]);
    bark(P, body, 4, 26, [-20, 80, -46, 40], { shade: (x, y) => .3 * sstep(10, -44, y) });
    // pale belly with its scales
    const belly = blob([[-22, 14], [60, 10], [150, 16], [232, 6], [236, 34], [180, 58], [90, 48], [-22, 46]]); P.clip(body);
    P.wash(belly, { tone: .06, rough: 2, halo: 0, edge: .3, edgeR: 5 }); for (let i = 0; i < 13; i++) { const x = -14 + i * 19; P.stroke([[x, 16], [x + 6, 34], [x, 56]], [.5, 1.6, .5], { tone: .8, dry: .15, detail: 1 }); } P.clip(null);
    // short black jacket, cut away over the belly
    const j = blob([[34, -52, 1], [90, -58], [160, -64], [214, -52], [236, -30, 1], [230, 8], [200, 28], [150, 34], [100, 30], [60, 18], [30, -4, 1]]);
    P.wash(j, { tone: (x, y) => 1.2 + .3 * noise(x * .03, y * .03), rough: 1.5, halo: 4.6, edge: .3, mott: .2, dryF: .12, dry: (x, y) => .36 * sstep(-20, -60, y) }); P.clip(j);
    for (const [a, b, c] of [[[44, -30], [120, -40], [214, -30]], [[60, -6], [130, -10], [220, -4]], [[90, 14], [150, 14], [204, 8]]]) P.stroke([a, b, c], [.6, 2.6, .6], { erase: .55, dry: [.3, .3, .5], bristle: 5 });
    // failed proofs, stitched on as patches
    for (const [x, y, a] of [[96, -34, 12], [164, -22, -16]]) { const f = frame([x, y], a); P.wash([f(-17, -13), f(16, -14), f(18, 13), f(-16, 14)], { tone: .06, rough: 1, halo: 0, edge: .4, edgeR: 3 }); for (const k of [-6, 0, 6]) P.stroke([f(-11, k), f(0, k - 1.5), f(11, k)], [.5, 1.3, .4], { tone: 1, dry: .3, detail: 1 }); for (const [u, v] of [[-17, -8], [-17, 6], [17, -8], [17, 6]]) P.stroke([f(u - 5, v), f(u + 5, v)], 1.2, { ch: 'V', tone: 1.2, detail: 1 }); }
    P.clip(null);
    P.stroke([[232, 8], [200, 29], [150, 35], [100, 31], [60, 19], [31, -3]], [5, 7, 7, 6.5, 6, 4], { ch: 'V', tone: 1.15, halo: 2, dry: .06, butt: true });
    P.stroke([[34, -52], [26, -28], [31, -3]], [4, 5, 4], { ch: 'V', tone: 1.15, halo: 1.6, butt: true });
    // buttons
    for (const [x, y] of [[196, 16], [158, 22], [118, 19]]) { P.wash(limb([[x, y], [x + .5, y]], 5.4), { tone: .02, rough: 0, halo: 1, edge: 1, edgeR: 2 }); }
    // belt
    const belt = blob([[4, -50, 1], [24, -52, 1], [20, 0], [26, 48, 1], [4, 48, 1], [-2, 0]]); P.wash(belt, { tone: 1.3, rough: .8, halo: 3, edge: .3 }); P.stroke([[14, -46], [9, 0], [14, 44]], [.5, 1.6, .5], { erase: .7, dry: .2 });
  }
  function collar(P) {
    // stands up behind the jaw; x runs up the neck
    const c = blob([[-26, -52, 1], [24, -66], [72, -84, 1], [58, -44], [50, -8], [30, 34, 1], [-6, 44], [-32, 30, 1], [-36, -10]]);
    P.wash(c, { tone: 1.25, rough: 1.4, halo: 4.4, edge: .3, mott: .2 }); P.stroke([[-24, -52], [24, -67], [70, -84]], [2, 4, 1], { tone: 1.4, detail: 1 }); P.stroke([[70, -82], [56, -44], [48, -8], [30, 33]], [3, 6, 6.5, 4], { ch: 'V', tone: 1.15, halo: 1.8 }); P.stroke([[-20, -36], [18, -44], [44, -50]], [.6, 3, .6], { erase: .55, dry: .4 }); P.stroke([[-22, 4], [6, 0], [32, -4]], [.6, 2, .6], { erase: .5, dry: .4 });
  }

  function leg(P) {
    const sh = limb([[84, 2], [210, 0], [306, 0]], [[0, 27], [.3, 24], [.5, 22], [.85, 14], [1, 15]], [[0, 27], [.3, 24], [.5, 25], [.85, 14], [1, 15]]);
    frill(P, [[172, 25], [220, 21], [280, 14]], 7, 24, 40, 6); bark(P, sh, 9, 18, [150, 300, -24, 24], { shade: (x, y) => .35 * sstep(0, 24, y) });
    P.stroke([[136, -24], [220, -18], [300, -14]], [1, 3, 1.4], { tone: 1.2, dry: .12, detail: 1 }); P.stroke([[136, 25], [220, 21], [300, 14]], [1, 3.6, 1.4], { tone: 1.3, dry: .1, detail: 1 });
    // breeches, gathered under the knee
    const b = blob([[-42, -40], [0, -58], [54, -58], [96, -44], [120, -32, 1], [128, 0], [120, 34, 1], [92, 50], [46, 62], [-6, 54], [-46, 20]]);
    P.wash(b, { tone: (x, y) => 1.08 + .32 * noise(x * .024, y * .03) + .2 * sstep(10, 60, y), rough: 2, halo: 4.8, edge: .35, mott: .22, dryF: .11, dry: (x, y) => .38 * sstep(-14, -58, y) }); P.clip(b);
    for (const [a, m, c, w] of [[[-20, -26], [50, -36], [116, -18], 4], [[0, 8], [64, 8], [120, 2], 2.8], [[14, 36], [70, 37], [116, 18], 4.2]]) P.stroke([a, m, c], [.6, w, .8], { erase: .62, dry: [.4, .3, .5], bristle: 5 });
    P.clip(null); P.stroke([[119, -34], [128, 0], [120, 36]], [6, 7, 6], { ch: 'V', tone: 1.15, halo: 2, butt: true }); P.stroke([[131, -26], [138, 0], [131, 27]], [.6, 1.6, .6], { tone: 1.2, detail: 1 });
  }
  function foot(P) {
    for (const [a, b, w, p] of [[[-6, 6], [-34, 13], 7, 9], [[26, 2], [70, 2], 8, 13], [[20, 8], [92, 14], 8.5, 14]]) toe(P, a, b, w, p, { flat: 1 });
    const f = blob([[-24, -16], [0, -22], [26, -12], [44, 2], [40, 16], [10, 22], [-22, 18]]); bark(P, f, 15, 5, [-18, 34, -14, 14]); toe(P, [16, 12], [62, 17], 8, 12, { flat: 1 });
    P.stroke([[-20, -17], [2, -23], [28, -12], [48, 0]], [1, 3, 2.4, .6], { tone: 1.25, detail: 1 });
  }

  function arm(P) {
    const fo = limb([[72, 0], [180, 1], [262, 0]], [[0, 22], [.4, 21], [.8, 13], [1, 13]], [[0, 22], [.4, 23], [.8, 13], [1, 13]]);
    frill(P, [[120, 22], [180, 22], [236, 14]], 7, 24, 38, 21); bark(P, fo, 12, 16, [110, 256, -20, 20], { shade: (x, y) => .3 * sstep(0, 20, y) });
    P.stroke([[120, -22], [186, -19], [258, -13]], [1, 3, 1.4], { tone: 1.2, dry: .1, detail: 1 }); P.stroke([[120, 23], [186, 21], [258, 13]], [1, 3.6, 1.4], { tone: 1.3, dry: .1, detail: 1 });
    const s = blob([[-36, -18], [-14, -38], [30, -42], [70, -34], [98, -32, 1], [106, 0], [98, 32, 1], [70, 36], [24, 42], [-20, 36], [-40, 12]]);
    P.wash(s, { tone: (x, y) => 1.2 + .3 * noise(x * .03 + 4, y * .03), rough: 1.6, halo: 4.6, edge: .3, mott: .2, dryF: .12, dry: (x, y) => .34 * sstep(-6, -40, y) });
    P.stroke([[-16, -22], [34, -28], [88, -20]], [.6, 4, .6], { erase: .58, dry: [.4, .35, .5], bristle: 5 }); P.stroke([[-10, 14], [40, 20], [88, 16]], [.6, 2.6, .6], { erase: .5, dry: .4 });
    // rolled cuff and sleeve garter
    P.stroke([[98, -33], [106, 0], [98, 33]], [7, 8, 7], { tone: .06, halo: 2.4, rim: 2.6, butt: true }); P.stroke([[60, -36], [67, 0], [60, 37]], [4.6, 5.4, 4.6], { ch: 'V', tone: 1.15, halo: 1.8, butt: true });
  }
  // Open hand from the side of the palm: five toes in a star. This is what hits.
  function handOpen(P) {
    for (const [a, L, p] of [[-78, 50, 13], [-40, 62, 15], [-6, 68, 16], [30, 60, 15], [84, 42, 12]]) toe(P, polar([12, 0], a, 10), polar([14, 0], a, L), 8, p);
    bark(P, blob([[-12, -14], [10, -24], [34, -18], [42, 2], [32, 20], [8, 24], [-12, 14]]), 18, 6, [0, 30, -14, 14]); P.stroke([[-8, -15], [12, -24], [34, -18]], [.8, 2.6, .8], { tone: 1.2, detail: 1 });
  }
  // The same hand facing forward and seen edge-on: a slap or a press.
  function handPress(P) {
    for (const [y, b, p] of [[-16, [34, -58], 14], [-8, [48, -32], 15], [2, [52, 0], 15], [10, [48, 30], 14], [14, [26, 52], 12]]) toe(P, [14, y], b, 8.5, p, { flat: .62 });
    bark(P, blob([[-12, -14], [12, -26], [32, -18], [36, 2], [30, 20], [8, 25], [-12, 14]]), 19, 5, [0, 28, -14, 14]); P.stroke([[-8, -15], [12, -26], [32, -18]], [.8, 2.8, .8], { tone: 1.2, detail: 1 });
  }
  function handRest(P) {
    for (const [a, m, p] of [[[24, -14], [50, -16], 11], [[28, -4], [58, 0], 12], [[26, 8], [54, 18], 12], [[8, 18], [30, 36], 10]]) toe(P, a, m, 7.5, p);
    bark(P, blob([[-12, -14], [10, -22], [32, -18], [38, 0], [30, 16], [8, 20], [-12, 14]]), 20, 5, [0, 30, -12, 12]); P.stroke([[-8, -15], [12, -22], [34, -17]], [.8, 2.6, .8], { tone: 1.2, detail: 1 });
  }

  // The leaf: thin stalk, wide blade with bites out of it, midrib and veins.
  function leafLine(side) { const L = [[-10, 12], [40, 11], [86, 13], [120, 30], [150, 58], [190, 80], [206, 64, 1], [222, 88], [268, 92], [300, 82], [312, 58, 1], [326, 72], [366, 56], [400, 34], [424, 24, 1], [440, 12], [476, 0, 1]]; return L.map(([x, y, c]) => c ? [x + (side > 0 ? 9 : 0), y * side * (side > 0 ? .94 : 1), 1] : [x + (side > 0 ? 9 : 0), y * side * (side > 0 ? .94 : 1)]); }
  function tail(P) {
    const poly = curve(leafLine(-1), false, 4).concat(curve(leafLine(1).slice(0, -1), false, 4).reverse());
    P.wash(poly, { tone: (x, y) => .34 + .3 * noise(x * .02, y * .03) + .5 * sstep(110, 10, x) + .22 * sstep(30, 90, Math.abs(y)), rough: 2.4, halo: 5, edge: .8, edgeR: 9, mott: .6 }); P.clip(poly);
    for (const s of [-1, 1]) for (let i = 0; i < 9; i++) { const x = 118 + i * 34, L = 92 - Math.abs(i - 3.4) * 9, a = s * (52 - i * 2.4), m = polar([x, 0], a, L * .55), e = polar(m, a - s * 14, L * .6); P.stroke([[x, 0], m, e], [3.4, 2.4, .4], { ch: 'V', tone: 1.1, dry: [0, .1, .4], detail: 1 }); P.stroke([mix([x, 0], m, .6), polar(m, a + s * 38, 26)], [1.5, .3], { tone: 1, dry: .2, detail: 1 }); P.stroke([m, polar(m, a - s * 48, 28)], [1.4, .3], { tone: 1, dry: .2, detail: 1 }); }
    const r = rng(8); for (let i = 0; i < 22; i++) { const x = 130 + r() * 270, y = (r() - .5) * 130, q = 4 + r() * 7; P.stroke([[x - q, y], [x, y - q * .4], [x + q, y]], [.5, q * .5, .5], { erase: .6, dry: .35, bristle: 4 }); }
    P.clip(null);
    P.stroke([[-14, 0], [90, -2], [260, 2], [400, 0], [488, -4]], [10, 7, 6, 3.4, .5], { ch: 'V', tone: 1.2, halo: 1.6, dry: [0, 0, .05, .2] }); P.stroke([[-14, -9], [60, -10], [120, -26]], [1, 3, .8], { tone: 1.3, detail: 1 }); P.stroke([[-14, 9], [60, 10], [120, 26]], [1, 3, .8], { tone: 1.3, detail: 1 });
    for (const [x, y, q] of [[250, -50, 9], [345, 26, 7], [176, 34, 6]]) P.wash(limb([[x, y], [x + 2, y + 1]], q), { tone: 0, rough: 1.6, halo: 0, edge: 2.4, edgeR: 2 });
  }
  function stump(P) { P.wash(limb([[-14, 0], [26, 0]], [[0, 12], [.7, 12], [1, 9]]), { tone: .6, rough: 1.2, halo: 3.4, edge: .6, edgeR: 4 }); P.wash(limb([[34, 0], [35, 0]], 8.5), { ch: 'V', tone: 1.2, rough: 1, halo: 1.4, edge: .6, edgeR: 3 }); }

  // Three carved stamps on a cord.
  function seals(P) {
    P.stroke([[-4, 0], [40, 2], [104, 0]], 2.2, { tone: 1.4, halo: 1.6 });
    for (const [x, w, h] of [[26, 11, 26], [58, 13, 30], [94, 12, 34]]) { const b = [[x - 8, -w * .7], [x + h * .55, -w], [x + h * .55, w], [x - 8, w * .7]]; P.wash(b, { tone: .1, rough: .8, halo: 2.6, edge: 1.1, edgeR: 3 }); P.wash([[x + h * .5, -w - 1], [x + h * .5 + 8, -w - 1], [x + h * .5 + 8, w + 1], [x + h * .5, w + 1]], { ch: 'V', tone: 1.2, rough: .8, halo: 1.4 }); P.stroke([[x - 4, 0], [x + h * .4, 0]], [.5, 1.6, .5], { tone: 1, detail: 1 }); }
  }
  // Scroll tube slung across the back. x runs along the tube.
  function tube(P) {
    const b = [[-92, -19], [92, -19], [92, 19], [-92, 19]]; P.wash([[-116, -13], [-88, -14], [-88, 14], [-114, 12]], { tone: .04, rough: 1, halo: 3, edge: .7, edgeR: 4 }); P.stroke([[-114, -5], [-100, 4], [-90, -3]], [.5, 1.6, .5], { tone: 1, detail: 1 });
    P.wash(b, { tone: (x, y) => .95 + .5 * sstep(-4, 18, y), rough: 1.2, halo: 4.4, edge: .4, mott: .3 }); P.stroke([[-84, -9], [0, -11], [84, -9]], [.6, 3.4, .6], { erase: .6, dry: .35, bristle: 5 });
    for (const x of [-84, 84]) P.stroke([[x, -21], [x + 1, 0], [x, 21]], 7, { ch: 'V', tone: 1.15, halo: 2, butt: true }); P.stroke([[20, -20], [21, 20]], 3, { tone: .1, halo: 1, rim: 2, butt: true });
  }

  function head(P, o) {
    const op = o.open || 0, jaw = frame([-34, 26], op * 26), E = [10, -34], R = 41;
    // flaps behind the jaw
    frill(P, [[-88, -26], [-96, 8], [-78, 40]], 5, 38, 78, 31, .7);
    if (op > .1) { P.wash(blob([[-10, 24], [60, 28], [128, 8], jaw(158, -10), jaw(90, 6), jaw(20, 8)]), { ch: 'V', tone: 1.35, rough: .8, halo: 0 }); P.wash(blob([[-20, 22], [30, 30], jaw(60, 6), jaw(10, 8)]), { tone: 1, rough: 1, halo: 0, knock: 0 }); P.stroke([jaw(30, 2), jaw(80, -10), jaw(124, -12)], [8, 13, 6], { ch: 'V', tone: .6, halo: 1.4 }); }
    // jaw: pale, wide, with its own frill
    const jw = blob([jaw(-40, -6), jaw(20, 2), jaw(90, -2), jaw(156, -22), jaw(168, -12), jaw(150, 8), jaw(90, 28), jaw(20, 38), jaw(-36, 28)]);
    frill(P, [jaw(130, 14), jaw(76, 31), jaw(20, 36), jaw(-20, 30)], 6, 26, -52, 41, .6);
    P.wash(jw, { tone: (x, y) => .07 + .3 * sstep(30, 60, y), rough: 1.6, halo: 4, edge: .45, edgeR: 6 }); P.stroke([jaw(168, -14), jaw(150, 9), jaw(90, 29), jaw(20, 39), jaw(-30, 30)], [1, 3.6, 4.4, 4, 1], { tone: 1.3, dry: [0, .05, .2], detail: 1 });
    // flat wedge of a skull
    const sk = blob([[-92, 24], [-104, -10], [-84, -44], [-46, -62], [-20, -78], [24, -82], [62, -60], [98, -36], [130, -24], [148, -8], [140, 10], [96, 22], [40, 28], [-20, 24], [-60, 36]]);
    bark(P, sk, 27, 26, [-90, 130, -60, 20], { tone: (x, y) => .44 + .3 * noise(x * .03, y * .04) + .35 * sstep(-20, -70, y) + .2 * sstep(-40, -90, x) });
    P.clip(sk); P.stroke([[146, 4], [96, 16], [30, 20], [-20, 16]], [4, 9, 8, 2], { erase: .8, dry: .25, bristle: 6 }); P.stroke([[-96, 0], [-70, -16], [-44, -14]], [2, 8, 1], { ch: 'V', tone: 1.1, dry: .15, detail: 1 }); P.stroke([[-90, 18], [-62, 4], [-40, 8]], [2, 6, 1], { ch: 'V', tone: 1.1, dry: .15, detail: 1 }); P.clip(null);
    // contour, nostril, and a mouth that always smiles
    P.stroke([[-100, -14], [-82, -46], [-44, -64]], [1.5, 5, 3], { tone: 1.35, dry: .08, detail: 1 }); P.stroke([[58, -62], [98, -37], [132, -24], [150, -7]], [2.5, 4.4, 4, 2], { tone: 1.35, dry: .08, detail: 1 });
    P.wash(limb([[126, -13], [132, -11]], 3.4), { tone: 1.6, rough: .2, halo: 1.2 });
    P.stroke([[149, -4], [138, 11], [96, 23], [38, 28], [-18, 22], [-44, o.sad ? 26 : 2]], [1, 3.4, 4, 4, 3.4, .7], { tone: 1.6, detail: 1 }); if (!o.sad) P.stroke([[-50, -4], [-44, 8], [-34, 10]], [.6, 2.2, .5], { tone: 1.4, detail: 1 });
    // brow horns: loose bark standing over the eye
    for (const [x, y, a, l] of [[-34, -70, -128, 34], [-12, -82, -108, 42], [14, -86, -84, 36], [38, -78, -62, 26]]) { const f = frame([x, y], a); P.wash(blob([f(-8, -9, 1), f(l * .5, -6), f(l, 3, 1), f(l * .5, 5), f(-8, 9, 1)]), { tone: .85, rough: .8, halo: 2.8, edge: .6, edgeR: 3 }); }
    // the eye: a planet in a jeweller's loupe
    const ring = (r, w, t, q = {}) => { const c = []; for (let i = 0; i <= 28; i++) c.push(polar(E, i / 28 * 360, r)); P.stroke(c, w, { tone: t, rough: .05, ...q }); }, disc = r => { const c = []; for (let i = 0; i < 28; i++) c.push(polar(E, i / 28 * 360, r)); return c; };
    P.stroke([[-92, -34], [-60, -40], [-30, -40]], [6, 6.5, 6], { tone: 1.4, halo: 2.4 }); P.stroke([[-88, -36], [-60, -42], [-36, -42]], [.5, 1.4, .5], { erase: .7 });
    P.wash(disc(R + 9), { tone: 1.45, rough: .5, halo: 3.4 });
    if (o.hollow) { P.wash(disc(R), { tone: 2, rough: 1, halo: 0 }); return; }
    P.wash(disc(R), { tone: .015, rough: .2, halo: 0 }); P.clip(disc(R));
    const r = rng(3); for (let i = 0; i < 40; i++) { const a = i * 9 + r() * 7, u = R * (.24 + r() * .2); P.stroke([polar(E, a, u), polar(E, a + 6, R * (.55 + r() * .3))], [1.7, .4], { ch: 'V', tone: .8, dry: .25, detail: 1 }); } ring(R * .97, 4.5, .55, { ch: 'V', dry: .2, detail: 1 });
    P.stroke([polar(E, 200, R), polar(E, 270, R * .92), polar(E, 340, R)], [2, 9, 2], { tone: .45, dry: .1, detail: 1 });
    const pw = { focus: 3, wide: 20, pain: 0 }[o.eye] ?? 8, sl = o.look || 5;
    if (o.eye === 'pain') { for (const k of [-1, 1]) P.stroke([[E[0] - 20, E[1] - 20 * k], [E[0] + 2, E[1]], [E[0] + 24, E[1] + 20 * k]], [2, 7, 2], { tone: 2, detail: 1 }); }
    else { const p = []; for (let i = 0; i <= 14; i++) { const t = i / 14; p.push([E[0] + sl + pw * Math.sin(Math.PI * t) ** .7 * (1 + .28 * Math.cos(t * Math.PI * 6)), E[1] - R * .8 + t * R * 1.6]); } for (let i = 14; i >= 0; i--) { const t = i / 14; p.push([E[0] + sl - pw * Math.sin(Math.PI * t) ** .7 * (1 + .28 * Math.cos(t * Math.PI * 6)), E[1] - R * .8 + t * R * 1.6]); } P.wash(p, { tone: 2.1, rough: 0, halo: 0, knock: 0 }); }
    P.wash(limb([[E[0] - 14, E[1] - 17], [E[0] - 9, E[1] - 20]], 6), { tone: 0, rough: 0, halo: 0 }); P.clip(null);
    ring(R + 3, 1.3, 1, { erase: .85, dry: .15 });
    // hinge of the loupe, and a second lens folded up
    P.wash(limb([[E[0] + 33, E[1] - 38], [E[0] + 40, E[1] - 45]], 7), { ch: 'V', tone: 1.2, rough: .3, halo: 2 });
    if (o.lick) { P.stroke([[104, 20], [112, -34], [74, -84], [26, -78], [-6, -46]], [[0, 9], [.4, 12], [.8, 15], [1, 8]], { ch: 'V', tone: 1.05, halo: 3, rough: .06 }); P.stroke([[108, 6], [106, -36], [72, -74], [30, -68]], [.6, 2, .6], { erase: .5, dry: .2 }); }
  }

  const headPart = (name, o) => ({ name, x0: -160, x1: 190, y0: -140, y1: 135, s: 1.5, draw: P => head(P, o) });
  const list = [
    { name: 'torso', x0: -80, x1: 270, y0: -84, y1: 84, s: 1.3, draw: torso }, { name: 'collar', x0: -56, x1: 96, y0: -104, y1: 64, s: 1.3, draw: collar }, { name: 'leg', x0: -70, x1: 330, y0: -84, y1: 90, s: 1.25, draw: leg }, { name: 'foot', x0: -64, x1: 126, y0: -40, y1: 46, s: 1.4, draw: foot },
    { name: 'arm', x0: -60, x1: 285, y0: -64, y1: 66, s: 1.25, draw: arm }, { name: 'open', x0: -36, x1: 112, y0: -86, y1: 80, s: 1.4, draw: handOpen }, { name: 'press', x0: -36, x1: 86, y0: -90, y1: 84, s: 1.4, draw: handPress }, { name: 'rest', x0: -36, x1: 90, y0: -46, y1: 66, s: 1.4, draw: handRest },
    { name: 'tail', x0: -34, x1: 510, y0: -116, y1: 116, s: 1.25, draw: tail }, { name: 'stump', x0: -34, x1: 62, y0: -30, y1: 30, s: 1.3, draw: stump }, { name: 'seals', x0: -20, x1: 136, y0: -30, y1: 30, s: 1.4, draw: seals }, { name: 'tube', x0: -136, x1: 116, y0: -42, y1: 42, s: 1.2, draw: tube },
    headPart('head', {}), headPart('headFocus', { eye: 'focus' }), headPart('headGrin', { open: .75, eye: 'focus' }), headPart('headWide', { open: .3, eye: 'wide' }), headPart('headHurt', { open: 1, eye: 'pain', sad: 1 }), headPart('headLick', { open: .25, lick: 1 }),
  ].map(p => ({ ch: 'V', ...p }));

  // The empty skin: the same painting with the colour drained out. Contours and creases stay, everything else is bare paper.
  const empty = (draw, after) => P => {
    draw(P); const { W, H: h, K, V, G } = P, n = W * h, cov = new Float32Array(n), dark = new Float32Array(n); for (let i = 0; i < n; i++) { cov[i] = 1 - clamp(G[i]) * Math.exp(-(K[i] + V[i]) * 2); dark[i] = Math.min(1.2, K[i] + V[i] * .7); }
    const cb = P.blur(cov, W, h, 4 * P.s), db = P.blur(dark, W, h, 3 * P.s);
    for (let i = 0; i < n; i++) { const e = clamp((cov[i] - cb[i]) * 2.4), c = Math.abs(dark[i] - db[i]); V[i] = 0; G[i] = Math.min(G[i], 1 - sstep(.45, .8, cov[i])); K[i] = cov[i] * (.012 + 1.7 * e * e + .55 * sstep(.12, .5, c) + .02 * dark[i]); }
    if (after) after(P);
  };
  const skins = [...list.filter(p => !/^(head.+|stump)$/.test(p.name)).map(p => p.name === 'head' ? headPart('head', { hollow: 1 }) : p)].map(p => ({ ...p, ch: 'V', name: 'm.' + p.name, draw: empty(p.draw, p.name === 'head' && (P => { P.wash(limb([[9, -34], [11, -34]], 33), { tone: 1.5, rough: 2.4, halo: 0, mott: .5, edge: .3 }); P.stroke([[-14, -46], [2, -58], [22, -56]], [.6, 3, .6], { erase: .6, dry: .3 }); })) }));
  return [...list.map(p => ({ ...p, name: 'v.' + p.name })), ...skins];
})();
