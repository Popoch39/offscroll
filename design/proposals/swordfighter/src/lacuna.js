'use strict';
// Lacuna, a caracal: a portrait someone scraped off the scroll, who climbed back out with the scraper's blade.
FIGHTERS.lacuna = { pigment: 'plum', paint(P) {
  const plum = (pts, w, o) => pig(P, pts, w, { halo: 2, ...o });
  // Underdrawing: what remains where the paint was scraped away.
  const ghost = (pts, w = 1.8) => P.stroke(pts, [w * .4, w, w * .6, w, .4], { ch: 'V', tone: .8, dry: [.3, .1, .4, .15, .5], detail: 1 });
  const drop = (x, y, s, ch) => P.wash(curve([[x, y - 2.6 * s, 1], [x + .62 * s, y - .5 * s], [x + .8 * s, y + .3 * s], [x, y + s], [x - .8 * s, y + .3 * s], [x - .62 * s, y - .5 * s]], true, 2), { ch, tone: 1.35, halo: 1.6, rough: .2 });

  // ---- coat tails, lining turned out by the turn of the body
  const lining = curve([[-70, -520, 1], [-150, -430], [-250, -310], [-390, -214, 1], [-330, -196], [-300, -150, 1], [-226, -190], [-170, -120, 1], [-110, -240], [10, -440, 1]], true);
  form(P, lining, { ch: 'V', tone: (x, y) => .95 + .4 * noise(x * .02, y * .02), dry: (x, y) => .5 * sstep(-210, -390, x), dryAng: 140, dryF: .1, halo: 5.5 }, () => { for (const [a, b, c, w] of [[[-70, -480], [-190, -330], [-340, -210], 6], [[-50, -470], [-140, -300], [-230, -200], 8], [[-30, -460], [-100, -300], [-170, -150], 5]]) line(P, [a, b, c], taper(w), { tone: .8 }); });

  // tail: short, ringed, wet at the tip
  lock(P, [[-70, -470], [-150, -440], [-222, -452], [-268, -506], [-318, -524]], 17, { seed: 60, halo: 4 });

  // ---- long straight hair behind the body, turning back into wet ink
  const H = [[[[-10, -930], [-86, -880], [-116, -770], [-134, -640], [-196, -520], [-300, -452]], 27, 2], [[[-26, -900], [-104, -830], [-140, -720], [-176, -610], [-250, -530], [-350, -510]], 25, 3], [[[-6, -900], [-66, -820], [-90, -700], [-100, -570], [-140, -440], [-218, -350]], 26, 4], [[[-30, -880], [-120, -800], [-170, -704], [-230, -622], [-320, -590], [-404, -604]], 17, 5]];
  for (const [p, w, s] of H) lock(P, p, w, { seed: s, halo: 3 });

  // ---- legs: narrow breeches, tall boots
  const leg = (h, k, a, far) => {
    P.fade = far ? .64 : 1;
    form(P, limb([h, k], [[0, 46], [1, 29]], [[0, 44], [1, 30]]), { tone: .42, halo: 5 }, () => { const d = angOf(h, k); P.stroke([polar(h, d + 90, 26), polar(k, d + 90, 17)], [14, 9], { tone: .8, dry: .2, detail: 1, rim: .3 }); for (const t of [.4, .62, .84]) line(P, [polar(mix(h, k, t), d - 90, 30), polar(mix(h, k, t + .06), d + 90, 6)], taper(3), { tone: .9 }); });
    const sp = [add(mix(h, k, .82), [0, 0]), k, mix(k, a, .5), a], L = limb(sp, [[0, 35], [.25, 33], [.5, 29], [.85, 19], [1, 20]], [[0, 36], [.25, 31], [.55, 32], [.85, 20], [1, 22]]);
    form(P, L, { tone: 1.32, halo: 5 }, () => { const d = angOf(k, a); cut(P, [polar(k, d - 90, 19), polar(mix(k, a, .5), d - 90, 16), polar(a, d - 90, 10)], taper(6)); for (const t of [.55, .68, .8]) cut(P, [polar(mix(k, a, t), d - 90, 24), polar(mix(k, a, t + .05), d + 90, 2)], taper(2)); });
    const d = angOf(h, k), c = mix(h, k, .8); plum([polar(c, d - 90, 36), polar(c, d + 90, 37)], 5.5);
    form(P, curve([[a[0] - 26, a[1] - 14, 1], [a[0] + 22, a[1] - 16], [a[0] + 62, a[1] + 12], [a[0] + 118, a[1] + 30], [a[0] + 124, a[1] + 40, 1], [a[0] + 26, a[1] + 40, 1], [a[0] + 14, a[1] + 28], [a[0] - 4, a[1] + 28, 1], [a[0] - 6, a[1] + 42, 1], [a[0] - 30, a[1] + 42, 1], [a[0] - 32, a[1] + 10]], true), { tone: 1.4, halo: 4 }, () => { cut(P, [[a[0] + 14, a[1] - 6], [a[0] + 54, a[1] + 18], [a[0] + 108, a[1] + 34]], taper(4)); });
    for (const t of [.6, .9]) { const q = mix(k, a, t), d2 = angOf(k, a), w = t < .7 ? 31 : 22; P.stroke([polar(q, d2 - 90, w), polar(q, d2 + 90, w)], 4.6, { tone: .1, halo: 2, rim: 1.5, detail: 1 }); form(P, blob([[-7, -7], [7, -7], [7, 7], [-7, 7]].map(p => add(p, polar(q, d2 - 90, w * .3)))), { ch: 'V', tone: 1.1, halo: 1.6, rough: .3 }); }
    P.fade = 1;
  };
  leg([-30, -480], [-104, -276], [-190, -44], 1); leg([10, -486], [92, -286], [84, -44]);

  // ---- front coat skirt
  const skirt = curve([[-92, -540, 1], [-20, -552], [30, -540, 1], [34, -470], [18, -380], [22, -270], [4, -170, 1], [-34, -196], [-70, -140, 1], [-104, -190], [-160, -168, 1], [-150, -290], [-112, -430]], true);
  form(P, skirt, { tone: (x, y) => 1.12 + .3 * noise(x * .02, y * .02), halo: 5.5, dryAng: 96, dryF: .1, dry: (x, y) => .34 * sstep(-280, -150, y) }, () => { for (const [a, b, c, w] of [[[-76, -530], [-116, -350], [-136, -180], 7], [[-50, -530], [-76, -350], [-72, -160], 5], [[-20, -536], [-34, -360], [-34, -200], 6], [[8, -536], [-2, -380], [0, -200], 3]]) cut(P, [a, b, c], taper(w)); });
  plum([[30, -538], [34, -470], [18, -380], [22, -270], [4, -172]], [3, 5, 5, 5, 3]); cut(P, [[22, -520], [24, -460], [8, -376], [12, -270], [-2, -196]], [.5, 1.5, 1.5, 1.5, .4]);

  // ---- torso: shirt, then the open coat
  const body = curve([[-74, -530, 1], [-92, -640], [-88, -720], [-46, -766], [10, -778], [56, -748], [76, -680], [60, -600], [48, -530, 1]], true);
  form(P, body, { tone: .03, edge: .35, edgeR: 6 }, () => { for (const [a, b, c, w] of [[[52, -730], [44, -640], [20, -540], 5], [[66, -690], [54, -620], [38, -540], 4], [[30, -740], [20, -650], [0, -560], 3]]) line(P, [a, b, c], taper(w), { tone: .45, dry: .3 }); });
  line(P, [[54, -750], [77, -684], [62, -604], [50, -530]], [1, 4, 3.4, 1.4]);
  const coat = curve([[-78, -524, 1], [-98, -636], [-96, -720], [-52, -778, 1], [-10, -768], [22, -690], [20, -610], [6, -524, 1]], true);
  form(P, coat, { tone: (x, y) => 1.1 + .3 * noise(x * .03, y * .03), halo: 5 }, () => { for (const [a, b, c, w] of [[[-20, -740], [-6, -650], [-14, -530], 4], [[-60, -640], [-50, -580], [-40, -526], 5]]) cut(P, [a, b, c], taper(w)); });
  plum([[-8, -770], [23, -690], [21, -610], [7, -526]], [4, 7, 7, 5], { butt: true }); cut(P, [[-8, -748], [15, -686], [13, -610], [1, -536]], [.5, 1.5, 1.5, .5]);
  for (let i = 0; i < 5; i++) form(P, blob([[-6, -5], [6, -6], [7, 5], [-5, 6]].map(p => add(p, [36 + i * 1.5 - i * i * .6, -690 + i * 34]))), { tone: 1.3, halo: 1.6, rough: .3 });
  // far lapel, and the far sleeve: empty, pinned up
  form(P, curve([[44, -764, 1], [82, -716], [92, -640], [70, -526, 1], [54, -530, 1], [68, -620], [62, -700]], true), { tone: 1.2, halo: 4 }, () => cut(P, [[62, -740], [80, -650], [66, -550]], taper(4)));
  // belt with a hanging loop
  form(P, curve([[-86, -558], [-16, -570], [66, -556]], false).concat(curve([[68, -522], [-14, -536], [-86, -522]], false)), { tone: 1.42, halo: 3.6 }, () => { cut(P, [[-84, -550], [-16, -562], [64, -549]], 1.2, { dry: .1 }); cut(P, [[-84, -530], [-16, -543], [64, -530]], 1.2, { dry: .1 }); });
  P.stroke(Array.from({ length: 14 }, (_, i) => [28 + 19 * Math.cos(i * .45 - .6), -546 + 19 * Math.sin(i * .45 - .6)]), 4.6, { ch: 'V', tone: 1.2, halo: 2.4 });

  // ---- throat and folded stock
  form(P, limb([[0, -770], [16, -840]], [[0, 38], [1, 31]], [[0, 38], [1, 30]]), { tone: .14, edge: .3 }, () => P.stroke([[-10, -770], [2, -830]], 16, { tone: .4, dry: .2, detail: 1, rim: .3 }));
  line(P, [[48, -812], [40, -790], [40, -766]], [1, 3, 1.4]);
  for (const [p, w] of [[[[-26, -764], [10, -752], [50, -768]], 9], [[[-24, -778], [12, -768], [48, -784]], 8]]) { P.stroke(p, [w * .6, w, w * .6], { tone: .05, halo: 2.4, rim: 2.2, detail: 1 }); }
  form(P, curve([[14, -752, 1], [40, -756], [58, -706], [50, -660, 1], [38, -676], [24, -654, 1], [16, -706]], true), { tone: .03, edge: .7, edgeR: 4 }, () => { for (const x of [24, 34, 44]) line(P, [[x, -750], [x + 4, -700], [x + 1, -664]], taper(2), { tone: .7 }); });
  form(P, blob([[22, -758], [38, -760], [40, -744], [24, -742]]), { ch: 'V', tone: 1.2, halo: 2 }, () => cut(P, [[26, -754], [34, -755]], 1.6));

  head(P, frame([28, -878], 4, 1.08));

  // ---- standing collar, in front of the jaw line
  const col = curve([[-66, -752, 1], [-78, -806], [-62, -862, 1], [-30, -826], [-2, -796], [6, -760, 1], [-26, -742]], true);
  form(P, col, { tone: 1.25, halo: 5 }, () => { cut(P, [[-60, -760], [-66, -806], [-56, -842]], taper(4)); cut(P, [[-40, -756], [-42, -792], [-48, -826]], taper(3)); }); plum([[-62, -861], [-30, -826], [-2, -796], [6, -760]], [2, 5.5, 6, 3]);

  // ---- the sword arm, raised in a salute
  const sh = [-46, -720], el = [18, -590], wr = [150, -640], F = frame([172, -652], -64);
  sword(F);
  const up = limb([sh, [-26, -650], el], [[0, 42], [.4, 37], [1, 27]], [[0, 38], [.4, 35], [1, 29]]);
  form(P, up, { tone: 1.16, halo: 5.5 }, () => { for (const [a, b, c, w] of [[[-70, -716], [-50, -640], [-2, -584], 6], [[-40, -736], [-14, -670], [22, -616], 4], [[-54, -680], [-32, -626], [0, -590], 3]]) cut(P, [a, b, c], taper(w)); });
  const fo = limb([el, mix(el, wr, .5), wr], [[0, 29], [.4, 27], [1, 23]], [[0, 29], [.4, 30], [.9, 30], [1, 27]]), fa = angOf(el, wr);
  form(P, fo, { tone: 1.16, halo: 5 }, () => { cut(P, [add(el, [4, -14]), add(mix(el, wr, .5), [0, -14]), add(wr, [-8, -12])], taper(5)); cut(P, [add(el, [-10, 6]), add(el, [24, 8]), add(el, [44, -6])], taper(4)); });
  const cuff = frame(mix(el, wr, .84), fa); form(P, cuff.all([[-22, -30, 1], [20, -26, 1], [24, 30, 1], [-20, 36, 1]]), { ch: 'V', tone: 1.1, halo: 4, edge: .5, edgeR: 5 }, () => { line(P, cuff.all([[-10, -30], [-8, 34]]), 2.2, { tone: .9 }); line(P, cuff.all([[10, -28], [13, 32]]), 1.4, { tone: .9 }); }); 
  for (const y of [-10, 6, 22]) P.wash(limb([cuff(-1, y), cuff(-.5, y)], 3.6), { tone: .02, halo: 1, rough: .1, edge: 1, edgeR: 2 });
  hand(F);

  // ---- layered shoulder cape, torn like paper
  for (const [k, t] of [[0, 1.2], [1, 1.05], [2, 1.3]]) { const y = -k * 20, s = 1 - k * .14, c = [-52, -722], p = curve([[-10, -56, 1], [38, -34], [62, 14], [58, 66, 1], [36, 46], [18, 76, 1], [0, 50], [-22, 78, 1], [-36, 48], [-62, 62, 1], [-66, 6], [-46, -40]], true).map(q => [c[0] + q[0] * s, c[1] + q[1] * s + y]); form(P, p, { tone: t, halo: 4.6 }, () => { for (const x of [-40, -14, 12, 36]) cut(P, [[c[0] + x * .5, c[1] - 40 + y], [c[0] + x * .9, c[1] + y], [c[0] + x, c[1] + 50 * s + y]], taper(3)); }); plum(curve([[58, 66, 1], [36, 46], [18, 76, 1], [0, 50], [-22, 78, 1], [-36, 48], [-62, 62, 1]]).filter((_, i) => i % 2 === 0).map(q => [c[0] + q[0] * s, c[1] + q[1] * s + y]), 2.6, { halo: 0 }); }

  // ---- the scraping: long dry strokes of nothing, and the drawing found underneath
  const scrape = (pts, w, seed, dry = [.2, .12, .3, .7]) => P.stroke(pts, w, { erase: .97, dry, bristle: 15, rough: .06, butt: true, seed, detail: 1 });
  scrape([[-190, -226], [-90, -300], [60, -372]], [22, 30, 18], 3); scrape([[-420, -260], [-280, -274], [-170, -330]], [26, 30, 12], 5);
  scrape([[-118, -560], [-60, -620], [30, -654]], [8, 14, 6], 8, [.4, .3, .4, .8]);
  ghost([[-120, -420], [-152, -300], [-162, -176]]); ghost([[-90, -420], [-104, -290], [-98, -190]], 1.3); ghost([[18, -400], [20, -330], [22, -280]]); ghost([[-396, -218], [-300, -276], [-180, -390]]); ghost([[-330, -200], [-250, -262], [-170, -330]], 1.3);
  for (const [x, y, s, c] of [[-306, -426, 7], [-226, -318, 8], [-232, -284, 4.5], [-352, -482, 6], [-410, -572, 5], [-318, -396, 3.6], [-204, -330, 3.4], [-398, -170, 6, 'V'], [-176, -92, 5, 'V'], [-304, -112, 4, 'V']]) drop(x, y, s, c);

  function head(P, f) {
    // caracal ears: tall, black-backed, each ending in a long tuft that drips like a wet brush
    const ear = (o, a, s, far) => { const e = frame(o, a, s);
      form(P, e.all([[-8, -34, 1], [44, -36], [92, -18], [124, 2, 1], [84, 20], [38, 32], [-8, 30, 1]]), { tone: far ? .9 : 1.3, halo: 4.5 });
      form(P, blob(e.all([[8, -16], [46, -20], [84, -8], [104, 2], [76, 11], [38, 18], [8, 16]])), { tone: .05, halo: 0, rough: .8 }, () => P.stroke(e.all([[4, 8], [50, 8], [100, 2]]), [8, 9, 1], { ch: 'V', tone: [.9, .7, .4], dry: [.1, .3, .6] }));
      furEdge(P, e.all([[2, -16], [44, -16], [76, -8]]), 7, 36, 5, 24, { white: 1, seed: 4 });
      for (const [p, w, sd] of [[[[112, 6], [150, 4], [184, -22], [206, -62]], 7, 51], [[[112, 2], [146, -10], [168, -40], [172, -78]], 5, 52]]) lock(P, e.all(p), w, { seed: sd, halo: 2 }); };
    P.fade = .8; ear(f(26, -66), -66, .86, 1); P.fade = 1;
    // skull and short muzzle in profile
    const sk = curve(f.all([[-62, 6], [-58, -44], [-24, -78], [18, -80], [46, -58], [60, -34], [82, -18], [98, -8], [104, 4], [98, 16], [102, 28], [96, 42], [80, 52], [52, 60], [16, 72], [-26, 62]]), true, 2);
    form(P, sk, { tone: (x, y) => .16 + .08 * noise(x * .03, y * .03), edge: .35, edgeR: 6, halo: 5.5, rough: .5 }, () => {
      P.wash(blob(f.all([[62, 6], [84, 2], [108, 12], [112, 40], [84, 60], [40, 74], [-20, 72], [-30, 50], [20, 46], [48, 34]])), { tone: .01, halo: 0, rough: 1.4, mott: 0 });
      P.wash(blob(f.all([[24, -40], [44, -44], [58, -32], [46, -28], [30, -30]])), { tone: .01, halo: 0, rough: 1, mott: 0 });
      hairs(P, scatter(46, 7, r => [...f(-52 + r() * 84, -58 + r() * 92), (r() - .5) * 24]), 196, 17, { tone: .7, w: .9 });
      P.stroke(f.all([[-40, 60], [10, 66], [60, 56]]), [8, 9, 4], { tone: .34, dry: .3, detail: 1 });
    });
    line(P, f.all([[34, -70], [58, -36], [82, -18], [96, -9]]), [.8, 2.6, 2.6, 1.2], { dry: 0 });
    form(P, curve(f.all([[86, -13, 1], [100, -10], [107, 0], [99, 9], [90, 2]]), true, 2), { ch: 'V', tone: 1.35, halo: 1.6, rough: .2 }, () => { line(P, f.all([[94, 1], [100, 2]]), [1, 3, 1]); });
    line(P, f.all([[98, 9], [94, 19], [80, 27], [60, 26]]), [1.4, 2.6, 2.8, .5], { dry: 0 }); line(P, f.all([[96, 21], [101, 30], [95, 43], [79, 53], [50, 61], [14, 73], [-22, 64]]), [.8, 2, 2.8, 3, 3, 2.6, .8], { dry: 0 });
    P.wash(f.all([[79, 26, 1], [84, 24], [82, 37, 1]]), { tone: .01, halo: 1.6, rough: .1, edge: 1, edgeR: 2 });
    for (let i = 0; i < 7; i++) P.wash(limb([f(74 + (i % 3) * 7, 8 + Math.floor(i / 3) * 6), f(74.5 + (i % 3) * 7, 8 + Math.floor(i / 3) * 6)], 1.5), { tone: 1.3, halo: 0, rough: .1 });
    // brow bar, lids, slit pupil
    P.stroke(f.all([[66, -26], [52, -38], [30, -46], [10, -42]]), [2, 6, 4.6, .5], { tone: 1.5, detail: 1 });
    P.wash(curve(f.all([[24, -22, 1], [40, -28], [58, -21], [66, -11, 1], [50, -10], [34, -14]]), true, 2), { tone: 0, halo: 1.6, rough: .05 });
    P.wash(limb(f.all([[51, -18], [51.4, -17.4]]), 7), { ch: 'V', tone: 1.2, halo: 0, knock: 0, rough: .05 }); P.stroke(f.all([[52, -24], [52, -11]]), [.8, 2.2, .8], { tone: 1.6, detail: 1 });
    P.stroke(f.all([[12, -26], [36, -31], [58, -24], [72, -8]]), [.6, 4.6, 4.4, 1.4], { tone: 1.6, detail: 1 }); line(P, f.all([[24, -20], [42, -11], [66, -9]]), [.6, 2.4, 1.2], { dry: 0 });
    line(P, f.all([[68, -9], [76, 2], [76, 16]]), [2.4, 3.6, .5]);
    // the tear lines of the species, here a stain that never dried
    for (const [x, y, w, l] of [[56, -5, 3.6, 42], [46, -6, 2.6, 56], [37, -9, 2.2, 34]]) pig(P, f.all([[x, y], [x + 1, y + l * .5], [x - 3, y + l]]), [w, w * .7, .4], { tone: 1.05, dry: [0, .1, .3], halo: 1.2 });
    for (const [a, l] of [[172, 70], [180, 82], [188, 74]]) P.stroke([f(76, 16), polar(f(76, 16), a + 8, l * .5), polar(f(76, 16), a, l)], [1.1, 1, .3], { tone: .02, halo: 1, rim: 2, detail: 1 });
    furEdge(P, f.all([[30, 70], [-6, 72], [-40, 54]]), 13, 48, 9, -42, { white: 1, seed: 5, curl: 14 });
    // hair swept back into the tie, two wet strands over the brow
    form(P, curve(f.all([[30, -78, 1], [0, -98], [-48, -90], [-84, -46], [-84, 6], [-60, 40, 1], [-40, 14], [-32, -24], [-8, -54]]), true), { tone: 1.35, halo: 4.5 }, () => { for (const [a, b, c, w] of [[[18, -80], [-36, -72], [-72, -10], 5], [[8, -70], [-32, -50], [-58, 14], 3.4], [[-10, -92], [-60, -66], [-80, -10], 3]]) cut(P, f.all([a, b, c]), taper(w)); });
    ear(f(-22, -70), -104, 1);
    for (const [p, w, s] of [[[[-44, -40], [-70, 20], [-64, 90], [-84, 160]], 14, 41], [[[-34, -30], [-46, 20], [-40, 74], [-54, 128]], 9, 42], [[[14, -82], [50, -92], [82, -66], [86, -34], [98, -10]], 9, 43], [[[10, -80], [30, -72], [36, -52], [26, -34]], 6, 45]]) lock(P, f.all(p), w, { seed: s, halo: 2 });
    { const e = frame(f(-22, -70), -104, 1); for (const y of [26, 40]) P.stroke(Array.from({ length: 12 }, (_, i) => polar(e(y, 28), i * 30, 6.5)), 2.4, { ch: 'V', tone: 1.2, halo: 1.5 }); }
    P.stroke(f.all([[-92, 4], [-70, 12], [-50, 6]]), 6.5, { ch: 'V', tone: 1.2, halo: 2.4 }); for (const p of [[[-90, 6], [-130, 18], [-150, 50], [-190, 56]], [[-90, 6], [-118, 40], [-124, 80], [-156, 106]]]) P.stroke(f.all(p), [[0, 2.6], [.3, 5], [.9, 6], [1, 4.6]], { ch: 'V', tone: 1.1, halo: 2.4, butt: true, dry: [0, .05, .3] });
  }
  function sword(f) {
    // a blade of bare paper: only its edges were ever painted
    const e = [[30, -15], [220, -13.5], [400, -10], [462, 0]], top = curve([[30, -15], [220, -13.5], [400, -10], [464, 0]]), bl = top.concat(curve([[464, 0], [400, 10], [220, 13.5], [30, 15]]));
    form(P, f.all(bl), { tone: 0, halo: 7, rough: .2, mott: 0, edge: 0 }, () => { P.stroke(f.all([[26, 7], [220, 6], [440, 2]]), [6.4, 5.8, 1.5], { tone: .12, detail: 1, dry: .1 }); });
    for (const s of [-1, 1]) { P.stroke(f.all([[30, 13 * s], [220, 11.5 * s], [400, 8 * s], [463, 0]]), [4.6, 4.2, 3.6, 1], { ch: 'V', tone: 1.2, detail: 1, rough: .05 }); line(P, f.all([[30, 16.4 * s], [220, 15 * s], [400, 11 * s], [468, 0]]), [1.6, 1.7, 1.5, .8], { dry: 0 }); }
    line(P, f.all([[34, 0], [230, 0], [430, 0]]), [1.8, 1.4, .4], { dry: [0, .1, .4] });
    // writing scraped into the ricasso
    for (let i = 0; i < 5; i++) { const x = 46 + i * 17; line(P, f.all([[x, -7], [x + 5, -2], [x + 1, 5]]), [.6, 2.2, .6]); if (i % 2) line(P, f.all([[x - 3, 1], [x + 9, 3]]), [.5, 1.8, .5]); }
    // guard: a ring drawn in one stroke that never closes
    const ring = Array.from({ length: 26 }, (_, i) => { const a = (38 + i * 11.6) * D2R; return f(14 + 14 * Math.cos(a) * 1.1, 50 * Math.sin(a)); }); P.stroke(ring, [[0, 7], [.3, 8.6], [.8, 6], [1, 1.4]], { tone: 1.4, halo: 3.4, dry: [0, 0, .1, .5], bristle: 5 });
    P.stroke(f.all([[4, -26], [16, 0], [4, 26]]), 5, { ch: 'V', tone: 1.2, halo: 2 });
    P.stroke(f.all([[8, 0], [-50, 0], [-92, 0]]), [9.5, 8.6, 9], { tone: 1.3, halo: 3.6 }); for (let i = 0; i < 9; i++) cut(P, f.all([[-88 + i * 11, -9], [-83 + i * 11, 9]]), 1.3, { dry: 0 });
    form(P, blob(f.all([[-90, -12], [-104, -13], [-116, 0], [-104, 13], [-90, 12]])), { ch: 'V', tone: 1.15, halo: 2.8, edge: .6, edgeR: 4 });
    P.stroke([f(-112, 0), add(f(-118, 0), [-4, 26]), add(f(-118, 0), [2, 46])], 2, { ch: 'V', tone: 1.2, halo: 1.8 }); for (let i = 0; i < 6; i++) { const o = add(f(-118, 0), [2, 44]); P.stroke([o, add(o, [(i - 2.5) * 4, 26]), add(o, [(i - 2.5) * 5 - 6, 62 + (i % 3) * 8])], [[0, 2], [.4, 4.4], [1, .4]], { tone: 1.3, halo: 1.6, dry: [0, .05, .4] }); }
  }
  function hand(f) {
    // furred hand, dark fingers, short claws
    form(P, blob(f.all([[-42, -17], [-20, -24], [6, -20], [11, 0], [2, 17], [-24, 21], [-46, 13]])), { tone: .18, halo: 4, rough: .5, edge: .4, edgeR: 4 }, () => hairs(P, scatter(14, 3, r => [...f(-38 + r() * 40, -16 + r() * 16), (r() - .5) * 20]), -64, 11, { tone: .6, w: .9 }));
    for (let i = 0; i < 4; i++) { const x = -36 + i * 12.8; P.wash(f.all([[x - 5, 20, 1], [x - 12, 25], [x - 13, 32, 1], [x + 1, 25]]), { tone: .03, halo: 1.4, rough: .1, edge: 1.2, edgeR: 2 }); P.wash(limb(f.all([[x - 2, -3], [x + 3, 10], [x - 1, 21]]), [7.2, 7, 5.6]), { tone: 1.36, halo: 2.2, rough: .4 }); cut(P, f.all([[x, 0], [x + 3, 9]]), taper(2.2)); }
    P.wash(limb(f.all([[-22, -21], [2, -16], [18, -6]]), [7.6, 7, 5]), { tone: 1.38, halo: 2.2, rough: .4 }); cut(P, f.all([[-16, -23], [2, -18]]), taper(2.2));
  }
} };
