import { Scene, inPoly, sdPoly } from './engine.mjs';
import { V, rot, apply, compose, aim, at, ik, hand, spline, spin } from './rig.mjs';

// Pell, the kite runner. Units: about 100 from sole to crown.
export function pell(pose, o = {}) {
  const sc = new Scene(), hero = !!o.hero;
  const RP = rot(...pose.pelvisR), RC = rot(...pose.chestR), RH = rot(...pose.headR), pel = pose.pelvis;
  const waist = at(pel, RP, [0, 8, 0]), chest = V.add(waist, apply(RC, [0, 9, 0])), neck = at(chest, RC, [0, 9.5, -0.6]), head = V.add(V.add(neck, apply(RC, [0, 2, 0.4])), apply(RH, [0, 8.6, 1.2]));
  const A = v => at(pel, RP, v), C = v => at(chest, RC, v), hs = 1.16, H = v => at(head, RH, V.mul(v, hs));
  // ---- legs ----
  const legs = [['L', 1], ['R', -1]].map(([n, s]) => {
    const L = pose['leg' + n], hip = A([4.6 * s, -1.5, 0]), k = ik(hip, L.to, 24.5, 24.5, L.pole), knee = k.mid, ank = k.end, sh = V.norm(V.sub(ank, knee)), th = V.norm(V.sub(knee, hip));
    sc.group('leg' + n, 2.2, 'leg' + n);
    sc.cone('navy', hip, knee, 5.6, 3.9); sc.cone('navy', knee, V.mix(knee, ank, 0.35), 3.7, 4.1); sc.cone('navy', V.mix(knee, ank, 0.35), ank, 4.1, 2.5);
    // knee guard: a pink folded diamond
    const kf = V.norm(V.sub(V.mul(L.pole, 1), V.mul(sh, V.dot(L.pole, sh)))), kR = aim(V.mul(V.add(sh, th), -1), kf);
    sc.group('kn' + n, 0, 'kn' + n); sc.plate('pink', V.add(knee, V.mul(kR[2], 3.9)), kR, [[0, 6.4], [4.2, 0.6], [0, -5.6], [-4.2, 0.6]], 0.8, { bendX: -0.11, bendY: -0.035, round: 0.3, tex: q => Math.abs(q[0]) < 0.45 ? { dl: 0.18 } : null });
    // boot
    const cut = V.mix(knee, ank, 0.46), toe = V.norm(L.toe), up = V.norm(V.sub(V.mul(sh, -1), V.mul(toe, V.dot(V.mul(sh, -1), toe)))), F = [V.cross(up, toe), up, toe], f = v => at(ank, F, v);
    sc.group('boot' + n, 1.6, 'boot' + n);
    const stripe = q => q[0] < 0.13 ? 'teal' : null;
    sc.cone('white', V.mix(knee, ank, 0.44), ank, 5.0, 3.3, { clip: [[cut, V.mul(sh, -1)]], tex: stripe });
    sc.cone('white', f([0, -0.8, -1.2]), f([0, -2.4, 5]), 3.5, 2.9); sc.cone('white', f([0, -2.4, 5]), f([0, -2.2, 12.5]), 2.9, 1.0, { tex: q => q[0] > 0.42 ? 'teal' : null });
    sc.cone('white', f([0, -1, -1.4]), f([0, -2.8, -3]), 3.2, 2.4);
    sc.group('sole' + n, 0.6, 'sole' + n); sc.plate('pink', f([0, -4.7, 4]), [F[0], F[2], V.mul(F[1], -1)], [[-2.6, -8], [2.6, -8], [3.4, 1.5], [1.4, 8.6], [-1.4, 8.6], [-3.4, 1.5]], 0.8, { round: 0.3, bendY: -0.012 });
    // cuff points, like folded paper
    sc.group('cuff' + n, 0, 'cuff' + n);
    const ctop = V.add(cut, V.mul(sh, -3.4)), cn = V.mul(sh, -1);
    sc.cone('teal', V.add(cut, V.mul(sh, 3)), V.add(ctop, V.mul(sh, -3)), 4.9, 7.4, { clip: [[V.add(cut, V.mul(sh, 1.2)), sh], [V.add(ctop, V.mul(kf, 1)), V.add(cn, V.mul(kf, -0.75))]], tex: q => q[0] < 0.42 ? 'white' : null });
    return { hip, knee, ank, th, f };
  });
  // ---- shorts ----
  sc.group('shorts', 2, 'shorts');
  sc.ell('teal', A([0, 1.6, 0]), RP, [8.6, 6.2, 7.0]);
  legs.forEach((L, i) => { const e = V.mix(L.hip, L.knee, 0.36), h = V.mix(L.hip, L.knee, 0.5); sc.group('short' + i, 1.5, 'short' + i); sc.cone('teal', V.mix(L.hip, L.knee, 0.04), e, 6.9, 7.7); sc.cone('teal', e, h, 7.7, 6.0); sc.group('hem' + i, 0, 'hem' + i); sc.cone('white', V.mix(L.hip, L.knee, 0.5), V.mix(L.hip, L.knee, 0.57), 6.6, 6.3, { clip: [[V.mix(L.hip, L.knee, 0.6), L.th], [V.mix(L.hip, L.knee, 0.47), V.mul(L.th, -1)]] }); });
  // ---- torso ----
  sc.group('torso', 3, 'torso');
  sc.cone('navy', A([0, 3, 0]), waist, 6.0, 5.3); sc.cone('navy', waist, C([0, -3, 0.3]), 5.3, 6.2); sc.ell('navy', C([0, 1, 0]), RC, [7.6, 8.8, 5.6]);
  const cen = C([0, 0, 0]);
  sc.group('vest', 1.5, 'vest');
  const trim = (q, W) => { const l = V.sub(W, cen), x = V.dot(l, RC[0]), y = V.dot(l, RC[1]), z = V.dot(l, RC[2]); if (y < -4.6 + Math.abs(x) * 0.35 - (z > 0 ? 2.4 : 0) + 1.4) return 'teal'; if (z > 0 && Math.abs(x) < 0.55 + Math.max(0, (y - 3) * 0.55)) return y > 3 ? 'navy' : 'teal'; return null; };
  const vc = [[C([0, -5.2, 0]), V.mul(V.add(RC[1], V.mul(RC[2], 0.2)), -1)]];
  sc.ell('white', C([0, 1.6, 0.2]), RC, [8.9, 9.6, 6.9], { clip: vc, tex: trim });
  for (const s of [1, -1]) sc.ell('white', C([3.3 * s, 0.4, 3.2]), RC, [4.0, 4.2, 3.6], { clip: vc, tex: trim });
  // asymmetric folded collar
  sc.group('collar', 0, 'collar');
  for (const s of [1, -1]) { sc.group('collar' + s, 0, 'collar' + s); const b = s > 0 ? 1 : 1.12;
    const p = [[0.6 * s, 2.6, 7.6], [9.4 * s * b, 6.6, 7.2], [15.0 * s * b, 15.8 * b, 2.6], [3.6 * s, 12.0, 4.2]].map(C); sc.facet('white', p, 0.55, { tex: trimEdge(p, s) }); }
  // sash and tails
  sc.group('sash', 0.8, 'sash'); sc.lathe('pink', A([0, 5.6, 0]), RP, [[0, -1.9], [6.9, -1.9], [7.2, 0], [6.7, 1.9], [0, 1.9]], { round: 0.4 });
  sc.ball('pink', A([-6.6, 5.4, 2.6]), 2.3);
  (pose.sash || []).forEach((P, i) => ribbon(sc, 'sash' + i, 'pink', [A([-6.6, 5.4, 2.6]), ...P], 2.2, 4.2));
  // ---- arms ----
  for (const [n, s] of [['L', 1], ['R', -1]]) {
    const a = pose['arm' + n], sh = C([8.4 * s + (a.shrug?.[0] || 0), 5.6 + (a.shrug?.[1] || 0), a.shrug?.[2] || 0]), k = ik(sh, a.to, 16.5, 15.5, a.pole), el = k.mid, wr = k.end, fa = V.norm(V.sub(wr, el));
    sc.group('arm' + n, 2, 'arm' + n);
    sc.ball('skin', sh, 4.0); sc.cone('skin', sh, V.mix(sh, el, 0.45), 3.6, 3.3); sc.cone('skin', V.mix(sh, el, 0.45), el, 3.3, 2.6); sc.cone('skin', el, V.mix(el, wr, 0.35), 2.7, 3.1); sc.cone('skin', V.mix(el, wr, 0.35), wr, 3.1, 2.0);
    sc.group('band' + n, 0, 'band' + n); sc.cone('pink', V.mix(sh, el, 0.55), V.mix(sh, el, 0.68), 3.75, 3.6);
    sc.group('wrap' + n, 1, 'wrap' + n); sc.cone('wrap', V.mix(el, wr, 0.3), V.mix(el, wr, 0.96), 3.7, 2.7, { tex: q => { const f = (q[0] * 5 + 0.5) % 1; return f < 0.2 ? { dl: -0.22 } : null; } });
    const hR = aim(a.dir || fa, a.palm || [0, 0, 1]);
    hand(sc, 'hand' + n, 'navy', 'skin', V.add(wr, V.mul(hR[1], 0.6)), hR, -s, a.hand || 'fist', a.hs || 1.18);
    if (n === 'R') pose._fist = at(wr, hR, [0, 5, 2]);
    if (a.reel) { const c = at(wr, hR, [0, 5.6, 2.2]), ax = hR[0], sp = aim(ax, hR[1]); reel(sc, V.add(c, V.mul(ax, -s * 7.5)), sp); sc.group('reelh', 0); sc.cone('wood', V.add(c, V.mul(ax, -s * 7.5)), V.add(c, V.mul(ax, s * 5)), 1.1, 1.1); pose._reel = V.add(c, V.mul(ax, -s * 7.5)); }
  }
  if (pose.hipReel) { reel(sc, A([-11.5, 0.5, 0]), compose(RP, rot(20, 0, 90))); pose._reel = A([-11.5, 0.5, 0]); }
  // ---- neck and head ----
  sc.group('neck', 1.5, 'neck'); sc.cone('skin', C([0, 7, -0.8]), V.add(head, apply(RH, [0, -5, -1])), 3.3, 3.0);
  sc.group('head', 2.6, 'head');
  const ft = face(head, RH, hs, pose.face || {}, hero);
  sc.ell('skin', H([0, 2, -0.4]), RH, [8.3 * hs, 8.8 * hs, 8.6 * hs], { tex: ft }); sc.cone('skin', H([0, -1.6, 2.0]), H([0, -6.6, 4.4]), 6.3 * hs, 2.2 * hs, { tex: ft });
  sc.group('nose', 0.6, 'head'); sc.cone('skin', H([0, 0.4, 7.6]), H([0, -2.2, 8.9]), 0.5, 1.15, { tex: ft, dl: 0.06 });
  for (const s of [1, -1]) { sc.group('ear' + s, 0.4, 'ear' + s); sc.ell('skin', H([8.1 * s, -0.6, -0.6]), compose(RH, rot(s * 20, 0, s * -14)), [1.2, 3.0, 2.0]); sc.ball('saffron', H([8.9 * s, -4.4, -0.2]), 1.1); }
  // ---- hair ----
  sc.group('hair', 2.4, 'hair');
  const top = [[H([0, 5.2, 3.6]), apply(RH, [0, -0.55, 1])]];
  sc.ell('hair', H([0, 3.3, -1.6]), RH, [9.0 * hs, 9.0 * hs, 9.0 * hs], { clip: [[H([0, 3.6, 5.4]), apply(RH, [0, -0.75, 1])]] });
  sc.cone('hair', H([0, 9, -4]), H([0, 11.5, -8]), 5.4, 3.0);
  const sw = pose.sway || [0, 0, 0], Sh = (nm, pts, r) => { sc.group(nm, 0.8, nm); const p = pts.map((v, i) => V.add(H(v), V.mul(sw, i / (pts.length - 1)))); sc.chain('hair', p, r); };
  // fringe: overlapping shards that sweep to her left like a kite's leading edge
  Sh('b0', [[-3, 10.5, 3], [-7.4, 7.4, 6.6], [-9.0, 1.6, 6.4]], [3.4, 2.4, 0.2]);
  Sh('b1', [[-2, 11.5, 2], [-3.6, 9.4, 8.2], [-4.6, 4.6, 9.8]], [3.6, 2.6, 0.2]);
  Sh('b2', [[0, 11.8, 2], [1.0, 10.8, 9.4], [0.2, 5.4, 11.4]], [3.8, 2.8, 0.2]);
  Sh('b3', [[2, 11.5, 1.5], [5.4, 10.2, 8.4], [7.0, 4.6, 10.0]], [3.8, 2.7, 0.2]);
  Sh('b4', [[4, 10.4, 0.5], [8.8, 8.2, 5.0], [11.0, 2.6, 6.4]], [3.4, 2.4, 0.2]);
  Sh('b5', [[1, 12.0, 0], [4.2, 15.4, 4.5], [9.0, 16.2, 6.8]], [3.4, 2.0, 0.2]);
  Sh('b6', [[-1, 12.0, -1], [0.6, 16.4, 1.2], [3.2, 19.4, 1.4]], [3.2, 1.7, 0.2]);
  for (const s of [1, -1]) Sh('side' + s, [[8.0 * s, 3, 1.4], [9.0 * s, -2.6, 2.4], [7.6 * s, -9.4, 3.6]], [2.2, 1.7, 0.2]);
  Sh('nape', [[0, -2, -8], [0, -7, -9], [-1, -11, -12]], [4, 2.4, 0.2]);
  // pinwheel hair tie
  const tie = H([0, 12.2, -8.6]);
  // ---- braid with kite-tail bows ----
  const bp = spline([tie, ...pose.braid], 17), bq = spline([tie, ...pose.braid], 25);
  for (let i = 0; i < 24; i++) { const a = bq[i], d = V.norm(V.sub(bq[i + 1], a)), l = V.len(V.sub(bq[i + 1], a)), r = 3.7 - i * 0.075, k = i % 2 ? 1 : -1, sd = V.norm(V.cross(d, [0, 0, 1])); sc.group('br' + i, 0, 'br' + i); const p0 = V.add(V.add(a, V.mul(sd, k * r * 0.75)), V.mul(d, -l * 0.3)), p1 = V.add(V.add(a, V.mul(sd, -k * r * 0.25)), V.mul(d, l * 1.05)); sc.cone('hair', V.add(p0, [0, 0, (i % 2) * 0.5]), p1, r * 0.72, r * 0.86); }
  sc.group('brt', 0.5); const e = bp[16], de = V.norm(V.sub(bp[16], bp[14])); for (const s of [-1, 0, 1]) sc.cone('hair', e, V.add(e, V.mul(V.norm(spin(de, [0, 0, 1], s * 22)), 9 - Math.abs(s) * 2)), 1.7, 0.2);
  bow(sc, 'bw0', tie, V.sub(bp[1], bp[0]), 7.5, 'pink'); bow(sc, 'bw1', bp[6], V.sub(bp[7], bp[6]), 6.4, 'sailB'); bow(sc, 'bw2', bp[11], V.sub(bp[12], bp[11]), 5.8, 'pink'); bow(sc, 'bw3', bp[16], V.sub(bp[16], bp[15]), 5.2, 'sailB');
  // ---- kite ----
  if (pose.kite) kite(sc, pose.kite.o, Array.isArray(pose.kite.R[0]) ? pose.kite.R : rot(...pose.kite.R), pose.kite.s || 1, pose.kite.fold || 1);
  return { sc, joints: { head, chest, pel, H, C, A, reel: pose._reel, fist: pose._fist } };
}

// Pink edge along the outer two sides of a collar facet.
function trimEdge(p) { const seg = (a, b, w) => { const d = V.sub(b, a), t = Math.max(0, Math.min(1, V.dot(V.sub(w, a), d) / V.dot(d, d))); return V.len(V.sub(w, V.add(a, V.mul(d, t)))); }; return (q, w) => Math.min(seg(p[0], p[1], w), seg(p[1], p[2], w)) < 1.5 ? 'pink' : null; }

// A flat streamer folded into facets, ending in a swallow tail.
export function ribbon(sc, name, m, pts, w0, w1) {
  const N = 9, p = spline(pts, N), e = p.map((a, i) => { const d = V.norm(V.sub(p[Math.min(N - 1, i + 1)], p[Math.max(0, i - 1)])), w = w0 + (w1 - w0) * i / (N - 1), l = V.norm(V.add(V.cross([0, 0, 1], d), [0, 0, Math.sin(i * 1.7 + 0.6) * 0.75])); return [V.add(a, V.mul(l, w)), V.sub(a, V.mul(l, w)), d]; });
  sc.group(name, 0, name); for (let i = 0; i + 1 < N; i++) { const a = e[i], b = e[i + 1]; sc.facet(m, [a[0], a[1], b[1]], 0.45); sc.facet(m, [a[0], b[1], b[0]], 0.45); }
  const z = e[N - 1]; for (const k of [0, 1]) sc.facet(m, [p[N - 1], z[k], V.add(z[k], V.mul(z[2], w1 * 1.5))], 0.45);
}
function bow(sc, name, o, dir, s, m) {
  const y = V.norm(dir), R = aim(y, [0.1, 0.1, 1]); sc.group(name, 0, name);
  for (const k of [1, -1]) sc.plate(m, V.add(o, V.mul(R[2], 1.6)), compose(R, rot(k * -14, 0, 0)), [[0, 0.9], [k * s, s * 0.52], [k * s * 0.86, -s * 0.5], [0, -0.9]], 0.6, { round: 0.25, tex: q => Math.abs(q[0]) < s * 0.34 ? { dl: -0.2 } : null });
  sc.group(name + 'k', 0, name + 'k'); sc.ball(m, V.add(o, V.mul(R[2], 2.2)), 1.6);
}
function reel(sc, o, R) { // R: y is the axle
  for (const k of [-1, 1]) { sc.group('reel' + k, 0, 'reel' + k); sc.lathe('wood', at(o, R, [0, 4.6 * k, 0]), R, [[0, -0.5], [6.2, -0.5], [6.2, 0.5], [0, 0.5]], { round: 0.2, tex: q => { const r = Math.hypot(q[0], q[2]), a = Math.atan2(q[2], q[0]) / Math.PI * 3; return r > 5.0 ? 'white' : r < 1.6 ? 'saffron' : Math.abs(a - Math.round(a)) * r < 1.1 ? 'white' : 'ink'; } }); }
  sc.group('reelc', 0, 'reelc'); sc.lathe('pink', o, R, [[0, -4.2], [3.2, -4.2], [4.3, 0], [3.2, 4.2], [0, 4.2]], { tex: q => ((q[1] * 0.7 + 9) % 1) < 0.35 ? { dl: -0.2 } : null });
}
export function kite(sc, o, R, s, fold) {
  const f = fold, P = [[0, 27 * s], [25 * s * f, 7 * s], [0, -36 * s], [-25 * s * f, 7 * s]];
  const tex = q => {
    const x = q[0] / s / f, y = q[1] / s, ax = Math.abs(x), front = q[2] > -0.02; const ed = -sdPoly(P, q[0], q[1]) / s;
    if (ed < 1.6) return 'sailD';
    if (ed < 3.4) return 'sailB';
    const ey = Math.hypot(x, (y - 6) * 1.0);
    if (inPoly([[-13, 6], [0, 14.5], [13, 6], [0, -2.5]], x, y)) { if (ey < 2.2) return 'sailB'; if (ey < 5.2) return 'sailD'; return inPoly([[-11, 6], [0, 12.8], [11, 6], [0, -0.8]], x, y) ? 'sailC' : 'sailD'; }
    if (ax < 0.55) return 'sailD';
    if (y < 4 - ax * 0.45 && y < -5 + ax * 0.9 && ax < 60) return (Math.floor((y + ax * 0.6 + 60) / 4.4) % 2) ? 'sailC' : 'sailB';
    return y > 5 + 0 * ax ? 'sailA' : { m: 'sailA', dl: -0.2 };
  };
  sc.group('kite', 0, 'kite'); sc.plate('sailA', o, R, P, 0.55, { bendX: -0.0075 / s, tex });
  // spars and tail fin
  sc.group('spar', 0, 'spar'); sc.cone('wood', at(o, R, [0, 28.5 * s, -1.4]), at(o, R, [0, -37 * s, -1.4]), 0.9, 0.9);
  sc.group('fin', 0, 'fin'); sc.plate('sailC', at(o, R, [0, -36 * s, 0]), R, [[0, 6 * s], [9 * s * f, -7 * s], [0, -4 * s], [-9 * s * f, -7 * s]], 0.55);
}

// Face features are painted in head space, so they follow every head turn.
function face(o, R, hs, F, hero) {
  const look = F.look || [0, 0], squint = F.squint || 0, mouth = F.mouth || 'grin', angry = F.angry ?? 0.6;
  return (q, W) => {
    const l = V.sub(W, o), x = V.dot(l, R[0]) / hs, y = V.dot(l, R[1]) / hs, z = V.dot(l, R[2]) / hs; if (z < 1.5) return null;
    const ax = Math.abs(x), ex = ax - 3.75, s = x > 0 ? 1 : -1;
    // brow
    const by = 5.0 - angry * 1.2 + ex * (0.28 + angry * 0.16) - (s < 0 ? 0 : -0.7);
    if (ex > -3 && ex < 3.4 && Math.abs(y - by) < 0.85 - Math.max(0, ex - 1) * 0.22) return 'brow';
    // eye: sharp outer corner, heavy upper lid
    const topY = 3.0 - squint * 1.4 + ex * 0.22 - ex * ex * 0.13, botY = -1.5 + squint * 0.6 + ex * 0.24 + ex * ex * 0.14;
    if (ex > -2.75 && ex < 3.0 && y < topY + 0.95 && y > topY - 0.1) return 'ink';
    if (ex > 2.4 && ex < 3.6 && y > botY + 1.4 && y < topY + 1.5) return 'ink';
    if (ex > -2.5 && ex < 2.6 && y <= topY && y >= botY) {
      const ix = x - s * 3.45 - look[0], iy = y - 0.75 - look[1];
      if (Math.hypot(ix + 0.75, iy - 1.0) < 0.75) return 'glint';
      if (Math.hypot(ix, iy * 0.86) < 0.95) return 'ink';
      if (Math.hypot(ix, iy * 0.82) < 1.95) return { m: 'iris', dl: iy < 0 ? 0.4 : -0.3 };
      return { m: 'eyeW', dl: y > topY - 0.8 ? -0.5 : 0.3 };
    }
    if (ex > -1.6 && ex < 2.2 && y < botY && y > botY - 0.42) return hero ? { dl: -0.3 } : null;
    // paint stripe across nose and cheeks
    if (y < -2.0 + ax * 0.12 && y > -3.5 + ax * 0.12 && ax < 7.4 && ax > 0.2) return 'paint';
    // mouth
    if (mouth === 'grin') { const mx = x - 0.9, c = -5.6 + mx * mx * 0.075 + mx * 0.1; if (mx > -2.5 && mx < 3.5) { const h = 1.35 * (1 - Math.pow((mx - 0.6) / 3.1, 2)); if (y > c - h && y < c + 0.42) { if (y > c + 0.05 || y < c - h + 0.4) return 'ink'; return 'tooth'; } } }
    else if (mouth === 'shout') { const e = Math.hypot(x / 2.5, (y + 6.0) / 2.0); if (e < 1) return e > 0.76 ? 'ink' : y > -5.2 ? 'tooth' : y < -6.6 ? 'paint' : 'mouth'; }
    else if (mouth === 'smirk') { const c = -5.7 + (x + 1) * 0.16 + (x > 1.5 ? (x - 1.5) * 0.3 : 0); if (x > -2 && x < 3 && Math.abs(y - c) < 0.36) return 'ink'; }
    return null;
  };
}
