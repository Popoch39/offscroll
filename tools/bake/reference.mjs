// Poses and swinging parts as the design's own runtime computes them, for the test that compares the game with it.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import vm from 'node:vm';

const SOURCES = ['proposals/ink-wash/src/engine.js', 'living-ink/src/rig.js', 'living-ink/src/fx.js', 'living-ink/src/clips/zibel.js', 'living-ink/src/clips/ghanta.js', 'living-ink/src/clips/brame.js', 'living-ink/src/zibel.js', 'living-ink/src/ghanta.js', 'living-ink/src/brame.js'];

function measure() {
  const H = 1 / 240, rows = [], round = v => Math.round(v * 100) / 100;
  for (const [id, def, joints, loose] of [
    ['zibel', ZIBEL_DEF, { near: 'haN', far: 'haF', foot: 'ftN', farFoot: 'ftF', hip: 'hip', chest: 'c', head: 'head' }, 'tail'],
    ['ghanta', GHANTA_DEF, { near: 'fist', far: 'hF', foot: 'fN', farFoot: 'fF', hip: 'P', head: 'head' }, 'bell'],
    ['brame', BRAME_DEF, { near: 'hN', far: 'hF', foot: 'fN', farFoot: 'fF', knee: 'kN', farKnee: 'kF', elbow: 'eN', hip: 'P', chest: 's3', head: 'head' }],
  ]) for (const name in def.clips) {
    const spec = def.clips[name], clip = compileClip(name, spec, def.base), rig = def.create(), q = {}, start = spec.loop ? 0 : 1;
    const put = (tick, point, [x, y]) => rows.push([id, name, tick, point, round(x * q.sx * q.yaw + q.mx), round(y * q.sy + q.my)]);
    const pose = t => { samplePose(clip, t + start, q, def.delay); const J = rig.joints(q); if (spec.lift) q.my -= Math.max(0, ...rig.low(J).map(([p, r]) => p[1] * q.sy + r)); return J; };
    for (const share of [0, .13, .31, .5, .72, 1]) {
      const tick = Math.round((spec.len - 1) * share * 4) / 4, J = pose(tick);
      // The far hand joins the near fist along another path in the game.
      for (const point in joints) if (point !== 'far' || !(q.fg > 0 && q.fg < 1)) put(tick, point, J[joints[point]]);
    }
    // Springs, over the void: the game lays a tail on the ground in its own way.
    if (loose && spec.air) for (let tick = 0, step = 1; tick < spec.len; tick++) {
      let J; for (let i = 3; i >= 0; i--, step++) { J = pose(Math.max(0, tick - i / 4)); rig.step(q, J, H, { face: 1, X: 0, Y: 1000, time: step * H, seg: -1 }); }
      if (tick % 5 === 0) put(tick, loose, rig.points(J, 1)[loose]);
    }
  }
  return rows;
}

export async function referenceFile(root) {
  const sources = await Promise.all(SOURCES.map(s => readFile(join(root, 'design', s), 'utf8')));
  const rows = vm.runInNewContext(sources.join('\n;\n') + '\n;(' + measure + ')()');
  return '// Written by tools/bake/bake.mjs from design/living-ink. Do not edit.\n// Fighter, clip, tick, point, x, y.\n[\n' + rows.map(r => '    (' + r.map(v => typeof v === 'string' ? JSON.stringify(v) : v).join(', ') + '),').join('\n') + '\n]\n';
}
