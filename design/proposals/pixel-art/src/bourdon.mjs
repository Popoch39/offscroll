import { Scene, rng, sdPoly } from './engine.mjs';
import { V, rot, apply, compose, aim, at, ik, spline, spin } from './rig.mjs';

// Bourdon, the bell-bearer. Same units as Pell, so both share one scale.
export function bourdon(pose, o = {}) {
  const sc = new Scene(), RP = rot(...pose.pelvisR), RC = rot(...pose.chestR), RH = rot(...pose.headR), pel = pose.pelvis, chest = V.add(pel, pose.spine), head = V.add(chest, pose.neck);
  const A = v => at(pel, RP, v), C = v => at(chest, RC, v), hs = 1.24, H = v => at(head, RH, V.mul(v, hs)), flow = pose.flow || [0, 0, 0], hum = pose.hum ?? 1;
  // A fur lock: a curved, tapering volume that droops with gravity and trails with flow.
  // Fine strands inside each lock, only at key-art scale.
  const strand = o.hero ? (q, W) => { const v = Math.sin((W[0] + W[2] * 0.6) * 2.3 + Math.sin(W[1] * 0.16) * 2.2); return v > 0.72 ? { dl: -0.13 } : v < -0.86 ? { dl: 0.08 } : null; } : null;
  const lock = (g, base, dir, len, r, m = 'fur', dl = 0) => { const d = V.norm(dir), g0 = V.add([0, -0.45, 0], flow), p1 = V.add(base, V.mul(V.norm(V.add(d, V.mul(g0, 0.4))), len * 0.5)), p2 = V.add(p1, V.mul(V.norm(V.add(V.mul(d, 0.6), g0)), len * 0.5)); sc.group(g, 1.0, g); sc.chain(m, [base, p1, p2], [r, r * 0.78, 0.25], { dl, tex: strand }); };
  // Rows of locks on an ellipsoid. rows: [polar angle, count, length, radius]
  const coat = (g, o3, R, rad, rows, seed, m, keep) => { const rnd = rng(seed); rows.forEach(([ph, n, len, r], k) => { for (let i = 0; i < n; i++) { const th = (i + (k % 2) * 0.5 + (rnd() - 0.5) * 0.5) / n * Math.PI * 2, sp = Math.sin(ph * Math.PI / 180), cp = Math.cos(ph * Math.PI / 180), u = [sp * Math.sin(th), cp, sp * Math.cos(th)], ln = len * (0.8 + rnd() * 0.45), dl = (rnd() - 0.5) * 0.14; if (keep && !keep(u, th)) continue;
    const b = at(o3, R, [u[0] * rad[0], u[1] * rad[1], u[2] * rad[2]]), out = apply(R, u); lock(g + k, b, V.add(V.mul(out, 0.5), [0, -0.9, 0]), ln, r * (0.85 + rnd() * 0.3), m, dl); } }); };
  // ---- legs and hooves ----
  for (const [n, s] of [['L', 1], ['R', -1]]) {
    const L = pose['leg' + n], hip = A([13 * s, -4, 0]), k = ik(hip, L.to, 19, 18, L.pole), kn = k.mid, an = k.end, toe = V.norm(L.toe), up0 = L.up || [0, 1, 0], up = V.norm(V.sub(up0, V.mul(toe, V.dot(up0, toe)))), F = [V.cross(up, toe), up, toe], f = v => at(an, F, v);
    sc.group('leg' + n, 4, 'leg' + n); sc.cone('furD', hip, kn, 13, 10.5); sc.cone('furD', kn, an, 10, 7.5);
    coat('lk' + n, V.mix(kn, an, 0.45), [F[0], V.norm(V.sub(kn, an)), F[2]], [9, 9, 9], [[60, 9, 11, 4], [100, 10, 11, 4]], 5 + s, 'furD');
    for (const q of [1, -1]) { sc.group('hoof' + n + q, 1.2, 'hoof' + n + q); sc.cone('hoof', f([3.7 * q, 0.5, -1]), f([4.4 * q, -3.8, 8.5]), 5.6, 4.4, { clip: [[f([0, -7, 0]), V.mul(up, -1)]] }); sc.cone('hoof', f([4.2 * q, -3.5, 6]), f([3.0 * q, -5.0, 13.5]), 4.6, 2.2, { clip: [[f([0, -7, 0]), V.mul(up, -1)]] }); }
    sc.group('ank' + n, 0, 'ank' + n); sc.ring('saffron', f([0, 4.5, 0]), F, 8.2, 1.5);
  }
  // ---- trunk ----
  sc.group('trunk', 8, 'trunk');
  sc.ell('furD', A([0, 2, 0]), RP, [25, 21, 21]); sc.ell('fur', C([0, 0, 0]), RC, [30, 27, 25]); sc.ell('fur', C([0, 13, -10]), RC, [22, 17, 17]);
  const SK = [[74, 17, 30, 6.4], [92, 19, 26, 6.2], [112, 17, 20, 5.8]];
  coat('skirt', A([0, 5, 0]), RP, [24.5, 20, 21], SK, 11, 'fur', (u, th) => th > 0.56 && th < Math.PI * 2 - 0.56);
  coat('flank', C([0, -2, 0]), RC, [29, 26, 24], [[84, 16, 22, 6], [108, 16, 24, 6.4]], 21, 'fur');
  // rope belt
  sc.group('belt', 0, 'belt'); const bc = A([0, 11, 0]);
  sc.local('rope', bc, RP, 36, (x, y, z) => { const a = Math.atan2(z / 25, x / 28), r = Math.hypot(x / 28, z / 25); return (Math.hypot((r - 1) * 26, y + 2 * Math.cos(a - 1.57)) - 3.0 - 0.5 * Math.abs(Math.sin(a * 13 + y * 0.35))) * 0.7; }, { tex: q => { const a = Math.atan2(q[2] / 25, q[0] / 28); return Math.abs(Math.sin(a * 13 + q[1] * 0.35)) < 0.3 ? { dl: -0.3 } : null; } });
  // front apron in the same weave, hanging from the belt
  sc.group('apron', 0, 'apron'); const ap = at(bc, RP, [0, -16, 24]), aR = compose(RP, rot(0, -8 + flow[0] * 20, flow[0] * 60)), AP = [[-10, 17], [10, 17], [12.5, -14], [0, -21], [-12.5, -14]];
  sc.plate('red', ap, aR, AP, 0.8, { bendX: -0.022, tex: q => { const ax = Math.abs(q[0]), y = q[1], h = y + 21 - ax * 0.56; if (h < 2.2 || ax > 9.6 + (17 - y) * 0.08 - 1.6) return 'saffron'; if (h > 3.8 && h < 5) return 'furD'; const dm = ax / 6 + Math.abs(y + 1) / 8.5; if (dm < 0.4) return 'saffron'; if (dm < 0.72) return 'cream'; if (dm < 1) return 'patina'; if (dm < 1.2) return 'furD'; return null; } });
  for (let i = -3; i <= 3; i++) { const x = i * 3.9, b = at(ap, aR, [x, -21 + Math.abs(x) * 0.56, -0.022 * x * x]); sc.group('atas', 0.3, 'atas'); sc.cone(i % 2 ? 'cream' : 'saffron', b, V.add(b, V.add([0, -6, 0], V.mul(flow, 4))), 1.0, 1.7); }
  // ---- woven mantle ----
  const RM = compose(RC, rot(0, 8, 0)), MO = C([0, 4, -3]), mr = [33.5, 31, 31];
  const hem = (x, y, z) => y + 1 + 9 * Math.pow(Math.abs(Math.sin(Math.atan2(x, z) * 1.5)), 2) - (z > 10 ? (z - 10) * 0.55 : 0);
  sc.group('mantle', 0, 'mantle');
  sc.local('red', MO, RM, 36, (x, y, z) => { const a = Math.hypot(x / mr[0], y / mr[1], z / mr[2]), b = Math.hypot(x / mr[0] ** 2, y / mr[1] ** 2, z / mr[2] ** 2), e = a < 1e-4 ? -20 : a * (a - 1) / b; return Math.max(e, -hem(x, y, z) * 0.6) * 0.85; }, { tex: q => {
    const h = hem(...q), a = Math.atan2(q[0], q[2]) * 13; if (h < 2.0) return 'saffron'; if (h > 4 && h < 5.2) return 'furD';
    if (h > 5.2 && h < 12.4) { const t = Math.abs(((a / 6.2) % 1 + 1) % 1 - 0.5) * 2, c = (h - 5.2) / 7.2; return Math.abs(t - c) < 0.24 ? 'saffron' : c < t ? 'cream' : 'red'; }
    if (h > 12.4 && h < 13.6) return 'furD'; if (h > 16 && h < 17.4) return 'saffron'; return null; } });
  for (let i = 0; i < 26; i++) { const a = (i + 0.5) / 26 * Math.PI * 2; let lo = -30, hi = 29; const sx = Math.sin(a), cz = Math.cos(a); for (let it = 0; it < 24; it++) { const y = (lo + hi) / 2, w = Math.sqrt(Math.max(0, 1 - (y / mr[1]) ** 2)); if (hem(sx * mr[0] * w, y, cz * mr[2] * w) > 0) hi = y; else lo = y; } const w = Math.sqrt(Math.max(0, 1 - (hi / mr[1]) ** 2)), b = at(MO, RM, [sx * mr[0] * w * 1.01, hi, cz * mr[2] * w * 1.01]); sc.group('tas' + i, 0.4, 'tas'); sc.ball('saffron', b, 1.5); sc.cone(i % 2 ? 'saffron' : 'cream', b, V.add(b, V.add([0, -7, 0], V.mul(flow, 4))), 1.0, 1.8); }
  // ---- arms ----
  let bellInfo = null;
  for (const [n, s] of [['L', 1], ['R', -1]]) {
    const a = pose['arm' + n], sh = V.add(C([28 * s, 9, 1]), a.shrug || [0, 0, 0]), k = ik(sh, a.to, 27, 25, a.pole), el = k.mid, wr = k.end, fa = V.norm(V.sub(wr, el));
    sc.group('arm' + n, 4, 'arm' + n); sc.cone('fur', sh, el, 12.5, 10.5); sc.cone('fur', el, V.mix(el, wr, 0.35), 10.5, 11.5); sc.cone('fur', V.mix(el, wr, 0.35), wr, 11.5, 7.2);
    const bx = aim(V.sub(el, sh), [0, 0, 1]), by = aim(V.sub(el, wr), [0, 0, 1]);
    coat('au' + n, V.mix(sh, el, 0.62), [bx[0], V.mul(bx[1], -1), bx[2]].map((v, i) => v), [10.5, 12, 10.5], [[80, 9, 15, 4.6], [115, 9, 15, 4.6]], 31 + s, 'fur');
    coat('af' + n, V.mix(el, wr, 0.3), by, [10.5, 11, 10.5], [[62, 9, 13, 4.2], [96, 10, 12, 4.2]], 41 + s, 'fur');
    // woven sleeve that continues the mantle over the shoulder
    sc.group('slv' + n, 0, 'slv' + n); const sd = V.norm(V.sub(el, sh)); sc.cone('red', sh, V.mix(sh, el, 0.62), 15.2, 14.0, { clip: [[V.mix(sh, el, 0.52), sd]], tex: (q, W) => { const l = V.sub(W, sh), a = Math.atan2(V.dot(l, bx[0]), V.dot(l, bx[2])) * 13, h = (0.84 - q[0]) * 17; if (h < 2) return 'saffron'; if (h > 3.6 && h < 4.8) return 'furD'; if (h > 4.8 && h < 11) { const t = Math.abs(((a / 6.4) % 1 + 1) % 1 - 0.5) * 2, c = (h - 4.8) / 6.2; return Math.abs(t - c) < 0.24 ? 'saffron' : c < t ? 'cream' : 'red'; } if (h > 11 && h < 12.2) return 'furD'; if (h > 15 && h < 16.2) return 'saffron'; return null; } });
    for (let i = 0; i < 11; i++) { const a = i / 11 * Math.PI * 2, b = V.add(V.mix(sh, el, 0.52), V.add(V.mul(bx[0], Math.sin(a) * 14.3), V.mul(bx[2], Math.cos(a) * 14.3))); sc.group('stas', 0.4, 'stas'); sc.cone(i % 2 ? 'saffron' : 'cream', b, V.add(b, V.add(V.mul(V.norm(V.add(sd, [0, -1, 0])), 6), V.mul(flow, 4))), 1.1, 1.8); }
    // wrist wraps
    sc.group('cuff' + n, 1, 'cuff' + n); sc.cone('red', V.mix(el, wr, 0.7), V.mix(el, wr, 1.0), 10.2, 8.6, { tex: q => q[0] < 0.2 || q[0] > 0.84 ? 'saffron' : (q[0] * 6 % 1) < 0.22 ? { dl: -0.25 } : null });
    const hR = aim(a.dir || fa, a.palm || [0, 0, 1]);
    paw(sc, 'paw' + n, V.add(wr, V.mul(hR[1], 1)), hR, -s, a.hand || 'open', 1.12);
    if (a.bell) { const bd = V.norm(a.bell), grip = at(wr, hR, [0, 8, 4]), bR = aim(bd, a.bellFace || [0, 0, 1]), bo = V.add(grip, V.mul(bd, 7.5)); bell(sc, bo, bR, a.bellScale || 1.12, hum, a.clap || [0, 0]); bellInfo = { o: bo, R: bR, s: a.bellScale || 1.12 }; }
  }
  // ---- head ----
  sc.group('neck', 8, 'neck'); sc.cone('fur', C([0, 8, 6]), H([0, 0, -6]), 21, 14);
  coat('mane', V.mix(C([0, 8, 6]), H([0, 0, -4]), 0.6), RC, [18, 17, 16], [[70, 12, 17, 5], [98, 12, 19, 5.4]], 51, 'fur');
  sc.group('head', 4, 'head');
  sc.ell('fur', H([0, 3, -1]), RH, [14 * hs, 12 * hs, 12.5 * hs]); sc.cone('fur', H([0, 2, 5]), H([0, -3, 14]), 11 * hs, 9.6 * hs, { tex: strand });
  // broad, blunt muzzle with a wet nose pad between wide nostrils
  const roar = pose.mouth === 'roar', mt = (q, W) => { const l = V.sub(W, head), x = V.dot(l, RH[0]) / hs, y = V.dot(l, RH[1]) / hs, z = V.dot(l, RH[2]) / hs, ax = Math.abs(x); if (roar) return null; if (z > 10 && Math.abs(y + 10.2 + ax * 0.16 - (ax > 8 ? (ax - 8) * 0.3 : 0)) < 0.6) return 'nose'; if (z > 16 && ax < 0.5 && y < -6 && y > -10) return 'nose'; return null; };
  sc.group('muz', 4, 'muz'); for (const s of [1, -1]) { sc.cone('muzzle', H([3.6 * s, -4.5, 11]), H([4.4 * s, -6.0, 18]), 7.8 * hs, 7.2 * hs, { tex: mt }); } sc.ell('muzzle', H([0, -11.6, 15.5]), RH, [7.4 * hs, 3.6 * hs, 7.0 * hs], { tex: mt });
  if (roar) { sc.group('jaw', 2.5, 'jaw'); sc.cone('muzzle', H([-2, -13, 6]), H([-2.4, -21.5, 17]), 6.6 * hs, 5.4 * hs); sc.cone('muzzle', H([2, -13, 6]), H([2.4, -21.5, 17]), 6.6 * hs, 5.4 * hs); sc.group('maw', 0, 'maw'); sc.cone('mouth', H([0, -9, 7]), H([0, -13.6, 14.5]), 5.6 * hs, 5.8 * hs); sc.cone('sailC', H([0, -14, 10]), H([0, -16.8, 17.6]), 3.4 * hs, 3.0 * hs); for (const q of [-3, -1, 1, 3]) sc.box('tooth', H([q * 1.6, -17.2, 20.8 - Math.abs(q) * 0.7]), RH, [1.6, 2.2, 1.1], 0.4); }
  sc.group('nose', 2, 'nose'); sc.ell('nose', H([0, -3.6, 23.4]), compose(RH, rot(0, -18, 0)), [7.4 * hs, 3.9 * hs, 3.4 * hs]); for (const s of [1, -1]) sc.ball('nose', H([6.2 * s, -4.4, 22.6]), 3.3 * hs);
  for (const s of [1, -1]) sc.ell('ink', H([6.4 * s, -5.0, 25.2]), compose(RH, rot(s * 30, 0, s * 24)), [2.3 * hs, 1.6 * hs, 1.5 * hs]);
  // eyes: small, tired, very sure
  const lid = pose.lid ?? 0.35;
  for (const s of [1, -1]) {
    const e = H([9.0 * s, 5.6, 12.4]), eR = compose(RH, rot(s * 20, 4, 0));
    sc.group('eye' + s, 0, 'eye' + s); sc.ball('eyeY', e, 4.3 * hs, { tex: q => { const x = V.dot(q, eR[0]), y = V.dot(q, eR[1]), z = V.dot(q, eR[2]); if (z < 0) return null; const d = Math.hypot(x + s * 0.6, y + 0.3); return Math.hypot(x + s * 0.6 + 1.0, y - 0.6) < 0.75 ? 'glint' : d < 1.7 ? 'ink' : null; } });
    const ln = apply(eR, [s * 0.32, -1, 0.0]); sc.group('lid' + s, 0, 'lid' + s); sc.ball('furD', e, 4.9 * hs, { clip: [[at(e, eR, [0, 2.2 - lid * 4, 0]), ln]] });
    sc.ball('furD', e, 4.8 * hs, { clip: [[at(e, eR, [0, -2.7, 0]), apply(eR, [0, 1, 0])]] });
    for (const [i, [a, b, c, r]] of [[[2.6, 9.6, 14.6], [8.5, 11.6, 15.0], [15.5, 9.8, 10.0], 2.8], [[5.0, 8.8, 15.2], [10.0, 9.4, 13.6], [16.0, 6.4, 9.0], 2.3], [[1.6, 11.0, 13.8], [6.5, 13.4, 14.4], [12.5, 13.6, 10.5], 2.6]].entries()) { sc.group('browb' + s + i, 0.6, 'browb' + s + i); const dy = -lid * 3; sc.chain('fur', [a, b, c].map(v => H([v[0] * s, v[1] + dy, v[2]])), [r * hs, r * 0.85 * hs, 0.3], { dl: 0.06, tex: strand }); }
    // ears with bell rings
    sc.group('ear' + s, 1, 'ear' + s); const ea = H([12 * s, 1.5, -2]), eb = H([22 * s, -5.5, -3]); sc.cone('fur', ea, V.mix(ea, eb, 0.5), 3, 4.6); sc.cone('fur', V.mix(ea, eb, 0.5), eb, 4.6, 1.2);
    // horns
    const HP = spline([[8 * s, 11, -2], [19 * s, 13, -4], [30 * s, 19, -2], [36 * s, 32, 3], [31 * s, 46, 8]].map(H), 15), rad = i => (6.6 - i * 0.4) * hs, last = 14;
    sc.group('horn' + s, 0.6, 'horn' + s); for (let i = 0; i < last; i++) sc.cone('horn', HP[i], HP[i + 1], rad(i), rad(i + 1), { dl: i % 2 ? -0.06 : 0.04, tex: q => i < 7 && q[0] > 0.78 ? { dl: -0.22 } : null });
    sc.group('cap' + s, 0.5, 'cap' + s); for (let i = 11; i < 14; i++) sc.cone('bell', HP[i], HP[i + 1], rad(i) + (i === 11 ? 1.4 : 0.5), rad(i + 1) + 0.6);
    if (s < 0 || o.hero) { sc.group('hw', 0.4, 'hw'); for (const i of [4, 5]) sc.cone('red', V.mix(HP[i], HP[i + 1], 0.2), V.mix(HP[i], HP[i + 1], 0.8), rad(i) + 0.9, rad(i) + 0.8); const t = V.add(HP[5], [0, -rad(5), 1]); sc.group('hwt', 0.4, 'hwt'); sc.chain('red', [t, V.add(t, V.add([0, -7, 0], V.mul(flow, 5))), V.add(t, V.add([0, -14, 0], V.mul(flow, 13)))], [1.4, 1.5, 2.6]); sc.ball('bell', V.add(t, V.add([0, -8, 1], V.mul(flow, 5))), 2.3); }
  }
  // forelock and beard
  const HL = (g, b, d, len, r, dl = 0) => { sc.group(g, 1, g); const p0 = H(b), p1 = V.add(p0, V.add(V.mul(apply(RH, d), len * 0.5), V.mul(flow, len * 0.1))), p2 = V.add(p1, V.add(V.mul(V.norm(V.add(apply(RH, d), [0, -0.9, 0])), len * 0.5), V.mul(flow, len * 0.3))); sc.chain('fur', [p0, p1, p2], [r, r * 0.8, 0.25], { dl }); };
  HL('fl0', [0, 13, 2], [0, 0.0, 1], 19, 4.6, 0.06); HL('fl1', [-4, 13, 1], [-0.25, 0, 0.95], 17, 4.4); HL('fl2', [4, 13, 1], [0.25, 0, 0.95], 17, 4.4, 0.03); HL('fl3', [-8, 12, 0], [-0.75, -0.1, 0.55], 14, 4.0, 0.05); HL('fl4', [8, 12, 0], [0.75, -0.1, 0.55], 14, 4.0); HL('fl5', [0, 13, -3], [0.15, 0.5, 0.7], 15, 4.4, 0.08);
  const bz = pose.mouth === 'roar' ? -8 : 0, by = pose.mouth === 'roar' ? -7 : 0;
  for (const [i, x, z, l] of [[0, 0, 19, 24], [1, -4.5, 16, 21], [2, 4.5, 16, 21], [3, -7, 11, 19], [4, 7, 11, 19], [5, 0, 12, 22]]) HL('bd' + i, [x, -12 + by, z + bz * 0.4], [x * 0.03, -1, 0.1], l, 4.2, (i % 3 - 1) * 0.05);
  // prayer beads
  if (pose.beads !== false) { const bp = spline([C([-15, 16, 20]), C([-13, 2, 28]), C([-1, -9, 31]), C([12, 2, 28]), C([15, 16, 20])], 13); bp.forEach((p, i) => { sc.group('bead' + i, 0, 'bead' + i); sc.ball(i % 4 === 2 ? 'patina' : 'wood', V.add(p, V.mul(flow, 2)), 3.1); }); }
  return { sc, joints: { chest, head, pel, H, C, A, bell: bellInfo } };
}

// Three thick hoof-tipped fingers and a thumb.
function paw(sc, name, o, R, side, type, s) {
  const P = (x, y, z) => at(o, R, [x * s, y * s, z * s]); sc.group(name, 1.5, name); sc.box('muzzle', P(0, 4.6, 0), R, [7.4 * s, 6.2 * s, 4.4 * s], 3.6 * s, { dl: -0.2 });
  const c = type === 'open' ? [14, 24] : type === 'claw' ? [30, 46] : [84, 92];
  for (let i = 0; i < 3; i++) { const sp = type === 'grip' || type === 'fist' ? 0 : (1 - i) * 15 * side; let p = P((1 - i) * 4.8 * side, 9.6, 0), d = apply(R, V.norm([Math.sin(sp * Math.PI / 180), Math.cos(sp * Math.PI / 180), 0])); d = spin(d, R[0], c[0]); const q = V.add(p, V.mul(d, 6 * s)); sc.group(name + i, 0.8, name + i); sc.cone('muzzle', p, q, 3.1 * s, 3.0 * s, { dl: -0.2 }); d = spin(d, R[0], c[1]); const e = V.add(q, V.mul(d, 5.2 * s)); sc.cone('hoof', V.mix(q, e, 0.1), e, 3.5 * s, 1.9 * s); }
  sc.group(name + 't', 0.8, name + 't'); const t0 = P(6.0 * side, 2.6, 1), shut = type === 'grip' || type === 'fist', t1 = shut ? P(6.8 * side, 6.6, 5.0) : P(11.4 * side, 6.6, 2.2), t2 = shut ? P(1.6 * side, 8.6, 8.2) : P(14.0 * side, 11.6, 3.6); sc.cone('muzzle', t0, t1, 3.5 * s, 3.0 * s, { dl: -0.2 }); sc.cone('hoof', V.mix(t1, t2, 0.3), t2, 3.2 * s, 2.0 * s);
}

// The bell: y runs from the crown to the mouth. hum (0..3) heats the crack.
export function bell(sc, o, R, s, hum, clap) {
  const pr = [[0, 0], [9, 0.4], [15, 3.6], [18, 10], [19.6, 24], [22.4, 34], [28.6, 43], [28.8, 46], [26, 46.4], [19.6, 35], [16.6, 24], [14.6, 11], [0, 6]].map(p => [p[0] * s, p[1] * s]);
  const crack = [[0, 46], [0.12, 40], [-0.05, 34], [0.12, 27], [0.0, 20]];
  const tex = q => {
    const r = Math.hypot(q[0], q[2]) / s, y = q[1] / s, a = Math.atan2(q[0], q[2]);
    const lim = y < 11 ? 11 : y < 34 ? 17.6 + (y - 11) * 0.12 : 20.6 + (y - 34) * 0.58; if (r < lim && y > 5) return hum >= 2 ? { m: 'bellHot', dl: (24 - y) / 46 * 0.75 } : 'bellIn'; if (r < 27.6 && y > 45.6) return hum >= 2 ? { m: 'bellHot', dl: (24 - y) / 46 * 0.75 } : 'bellIn';
    for (let i = 0; i < 4; i++) { const [a0, y0] = crack[i], [a1, y1] = crack[i + 1]; if (y <= y0 && y >= y1) { const t = (y0 - y) / (y0 - y1), c = -0.55 + a0 + (a1 - a0) * t, w = (0.055 + hum * 0.012) * (0.35 + 0.65 * (y - 19) / 27); if (Math.abs(a - c) < w) return hum > 0 ? { m: 'glow', dl: hum * 0.22 - 0.5 } : 'ink'; if (Math.abs(a - c) < w + 0.045) return { dl: -0.34 }; } }
    if (y > 42.6) return 'patina'; if (y > 40.6) return { dl: -0.2 }; if (y > 37 && y < 38) return { dl: -0.26 };
    if (y > 6.6 && y < 8) return { dl: -0.26 }; if (y > 11 && y < 12.2) return { dl: -0.26 };
    // frieze of rising wind curls
    if (y > 14 && y < 28) { const k = 7, u = ((a / (Math.PI * 2) * k) % 1 + 1) % 1, cx = (u - 0.5) * 17.5, cy = y - 21, rr = Math.hypot(cx, cy), an = Math.atan2(cy, cx) / (Math.PI * 2) + 0.5, sp = rr - (1.4 + an * 4.6); if ((Math.abs(sp) < 0.75 && rr < 6.4) || (cy < -4.2 && cy > -5.6 && cx > 0)) return { m: 'patina', dl: -0.12 }; }
    if (y > 29.4 && y < 30.6) return { dl: -0.26 };
    const drip = Math.sin(a * 9) * 1.6 + Math.sin(a * 23 + 1) * 1.1; if (y > 39 + drip * 0.9 && y > 38) return 'patina';
    return null;
  };
  sc.group('bell', 0.6, 'bell'); sc.lathe('bell', o, R, pr, { round: 0.4 * s, tex });
  sc.ring('bell', at(o, R, [0, 32.4 * s, 0]), R, 22.2 * s, 1.4 * s); sc.ring('bell', at(o, R, [0, 9.4 * s, 0]), R, 18.1 * s, 1.1 * s);
  for (let i = 0; i < 12; i++) { const a = (i + 0.5) / 12 * Math.PI * 2; sc.group('stud', 0, 'stud'); sc.ball('saffron', at(o, R, [Math.sin(a) * 23.6 * s, 35.6 * s, Math.cos(a) * 23.6 * s]), 1.5 * s); }
  // crown loop she grips
  sc.group('loop', 1, 'loop'); const cR = [R[1], R[0], V.mul(R[2], -1)]; const L = 9 * s; sc.chain('bell', [[-L, 2 * s, 0], [-L * 0.95, -6 * s, 0], [-L * 0.45, -10 * s, 0], [L * 0.45, -10 * s, 0], [L * 0.95, -6 * s, 0], [L, 2 * s, 0]].map(v => at(o, R, v)), [2.8, 2.7, 2.6, 2.6, 2.7, 2.8].map(v => v * s));
  // clapper
  sc.group('clap', 1, 'clap'); const c0 = at(o, R, [0, 8 * s, 0]), c1 = at(o, R, [clap[0], 43 * s, clap[1]]); sc.cone('furD', c0, c1, 1.8 * s, 2.2 * s); sc.ball('bell', c1, 6.2 * s, { dl: -0.1 });
}
