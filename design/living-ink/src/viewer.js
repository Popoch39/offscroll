'use strict';
// The animation viewer: picks a scene, runs it on a fixed clock and draws it at whatever rate the display offers.
(() => {
const $ = id => document.getElementById(id), CSS_PIG = { cinnabar: '#d3341b', malachite: '#1f8f76', indigo: '#27457f', ochre: '#cf8a1e', plum: '#7c2f63', moss: '#66792a', rust: '#a4471f', slate: '#4e5c6b', gold: '#dba01f' };
const ABOUT = {
  duel: ['Duel', 'Six hits, one stock.', ''],
  z: ['Ermine, rushdown', 'She writes with her tail. Fast, light, first to die.', 'sheet.html?who=z'],
  g: ['Buffalo, heavyweight', 'A ferrywoman and her bell. Slow, long reach, hits once.', 'sheet.html?who=g'],
  b: ['Stag, greatsword', 'A king mended with gold. Middleweight, clean cuts, smashes that open his blade.', 'sheet.html?who=b'],
};
const params = new URLSearchParams(location.search), calmer = matchMedia('(prefers-reduced-motion: reduce)');
const st = { R: null, S: null, spec: null, tab: 'duel', play: !calmer.matches, speed: 1, boxes: false, calm: calmer.matches, acc: 0, tail: 0, fade: 0, last: 0, pal: { z: 'cinnabar', g: 'malachite', b: 'gold' } }, sfx = new Sfx();

const press = (b, on, a = 'aria-pressed') => b.setAttribute(a, on);

function open(id) {
  const spec = SCENES_LIST.find(s => s.id === id) || SCENES_LIST[0]; st.spec = spec; st.tab = spec.who; st.S = new Scene(spec); st.acc = st.tail = 0; st.fade = 0; history.replaceState(null, '', '#' + spec.id); perf.n = perf.i = 0;
  for (const b of $('tabs').children) press(b, b.dataset.id === spec.who); const [t, d, sheet] = ABOUT[spec.who]; $('who').innerHTML = '<strong>' + t + '</strong>' + d + (sheet ? ' <a href="' + sheet + '">Character sheet</a>' : '');
  $('moves').replaceChildren(...SCENES_LIST.filter(s => s.who === spec.who && s.who !== 'duel').map(s => { const li = document.createElement('li'), b = document.createElement('button'); b.textContent = s.title || s.name; if (s.title) { const m = document.createElement('small'); m.textContent = s.name; b.append(m); } press(b, s === spec, 'aria-current'); b.onclick = () => open(s.id); li.append(b); return li; }));
  timeline(); setPlay(true);
}
function timeline() {
  const { spec, S } = st, T = $('track'), len = spec.endless ? 240 : spec.len; $('seek').max = len; $('seek').disabled = !!spec.endless; const bits = [], add = (c, a, b) => { const i = document.createElement('i'); i.className = c; i.style.left = a / len * 100 + '%'; if (b !== undefined) i.style.width = (b - a) / len * 100 + '%'; bits.push(i); }; let text = '';
  const A = S.by[spec.who], seg = A && A.segs.find(s => s.c.name === spec.move), c = seg && seg.c.spec;
  if (c && c.active) { const o = seg.t - seg.off, a = c.active, end = o + c.len; add('st', o, o + a[0][0]); add('re', o + a[0][0], end); for (const [x, y] of a) add('ac', o + x, o + y + 1); text = 'Startup ' + (a[0][0]) + ', active ' + a.map(([x, y]) => x + 1 + (y > x ? '\u2013' + (y + 1) : '')).join(', ') + ', total ' + c.len + (c.charge ? '. Chargeable' : ''); }
  for (const h of spec.hits || []) add('hit', h.t); T.replaceChildren(...bits); $('data').textContent = text || (c && c.loop ? 'Loop of ' + c.len + ' frames' : '');
}
function setPlay(on) { st.play = on; $('play').textContent = on ? 'Pause' : 'Play'; $('play').setAttribute('aria-label', on ? 'Pause' : 'Play'); }
function step(d) { setPlay(false); const S = st.S; if (d > 0) for (let i = 0; i < 4; i++) S.step(); else S.seek(Math.max(0, Math.floor(S.F + .001) + d)); st.acc = 0; S.sounds.length = 0; }
function palettes() { st.R.setPigments([st.pal.z, st.pal.g, 'cinnabar', st.pal.b]); }

const perf = { d: new Float32Array(720), c: new Float32Array(720), g: 0, i: 0, n: 0, t: 0, q: null, wait: false };
function meter(now, ms, cpu) {
  const p = perf; if (ms > 0 && ms < 400) { p.d[p.i] = ms; p.c[p.i] = cpu; p.i = (p.i + 1) % 720; p.n = Math.min(720, p.n + 1); } if (now - p.t < 500 || p.n < 60) return; p.t = now; const a = p.d.slice(0, p.n).sort(), c = p.c.slice(0, p.n).sort(), k = Math.max(1, Math.round(p.n / 100)); let s = 0, w = 0; for (const v of a) s += v; for (let i = 0; i < k; i++) w += a[p.n - 1 - i];
  $('perf').hidden = false; $('perf').textContent = Math.round(1000 * p.n / s) + ' fps   1% low ' + Math.round(1000 * k / w) + '   CPU ' + c[p.n >> 1].toFixed(1) + ' ms' + (p.g ? '   GPU ' + p.g.toFixed(1) + ' ms' : '') + '   ' + st.R.cv.width + '\u00d7' + st.R.cv.height;
}
function gpuBegin(gl) { const p = perf; if (p.ext === undefined) p.ext = gl.getExtension('EXT_disjoint_timer_query_webgl2'); if (!p.ext) return; if (p.wait) { if (gl.getQueryParameter(p.q, gl.QUERY_RESULT_AVAILABLE)) { const v = gl.getQueryParameter(p.q, gl.QUERY_RESULT) / 1e6; if (!gl.getParameter(p.ext.GPU_DISJOINT_EXT)) p.g += (v - p.g) * (p.g ? .08 : 1); p.wait = false; } return; } p.q = p.q || gl.createQuery(); gl.beginQuery(p.ext.TIME_ELAPSED_EXT, p.q); p.open = true; }
function gpuEnd(gl) { if (perf.open) { gl.endQuery(perf.ext.TIME_ELAPSED_EXT); perf.open = false; perf.wait = true; } }

function frame(now) {
  requestAnimationFrame(frame); const ms = now - st.last, dt = Math.min(.05, ms / 1000) * st.speed, S = st.S, R = st.R; st.last = now; const t0 = performance.now();
  if (st.play) { st.acc += dt; while (st.acc >= H) { S.step(); st.acc -= H; } if (S.sounds.length) { sfx.play(S.sounds, st.speed); S.sounds.length = 0; } if (S.done) { st.tail += dt; st.fade = clamp((st.tail - .55) / .16); if (st.tail > .76) { S.reset(); st.tail = 0; st.acc = 0; } } else if (st.fade > 0) st.fade = Math.max(0, st.fade - dt / .16); }
  gpuBegin(R.gl); S.draw(R, st.play ? st.acc / H : 1, { boxes: st.boxes, calm: st.calm, fade: st.fade }); gpuEnd(R.gl); meter(now, ms, performance.now() - t0);
  if (!st.drag) $('seek').value = st.spec.endless ? S.F % 240 : S.F; const f = Math.floor(S.F % (st.spec.endless ? 240 : 1e9)) + ''; if (st.shown !== f + S.lag) { st.shown = f + S.lag; $('frame').textContent = 'Frame ' + f + (S.lag > 0 ? '   hitlag ' + Math.ceil(S.lag * 60) : ''); }
}

// ?bench=1&w=2560&h=1440&fighters=4: runs the duel uncapped and waits for the GPU after every frame.
async function bench(R) {
  const w = +(params.get('w') || 2560), h = +(params.get('h') || 1440), n = +(params.get('fighters') || 4), frames = +(params.get('frames') || 2400), gl = R.gl, px = new Uint8Array(4), spec = SCENES_LIST[0], S = new Scene(spec), more = []; for (let i = 2; i < n; i += 2) { const o = new Scene(spec); o.seek(60); more.push(o); }
  R.size(w, h); const T = new Float32Array(frames), C = new Float32Array(frames), Q = []; let acc = 0; const one = i => { const t = performance.now(); acc += 1 / 144; while (acc >= H) { S.step(); for (const o of more) { o.step(); if (o.done) o.reset(); } acc -= H; } if (S.done) S.reset(); S.sounds.length = 0; S.draw(R, acc / H, { also: more }); const c = performance.now(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); if (i >= 0) { T[i] = performance.now() - t; C[i] = c - t; Q.push(R.n); } };
  for (let i = -240; i < frames; i++) { one(i); if (i % 60 === 0) await new Promise(r => setTimeout(r)); }
  const s = [...T].sort((a, b) => a - b), c = [...C].sort((a, b) => a - b), k = Math.ceil(frames / 100), low = s.slice(-k).reduce((a, b) => a + b, 0) / k, r = { size: w + 'x' + h, fighters: n, frames, avgMs: +(s.reduce((a, b) => a + b, 0) / frames).toFixed(2), p50: +s[frames >> 1].toFixed(2), p99: +s[frames - k].toFixed(2), worst: +s[frames - 1].toFixed(2), onePercentLowFps: Math.round(1000 / low), avgFps: Math.round(1000 * frames / s.reduce((a, b) => a + b, 0)), cpuP50: +c[frames >> 1].toFixed(2), cpuP99: +c[frames - k].toFixed(2), maxQuads: Math.max(...Q), gpu: (() => { const e = gl.getExtension('WEBGL_debug_renderer_info'); return e ? gl.getParameter(e.UNMASKED_RENDERER_WEBGL) : ''; })() };
  console.log('BENCH ' + JSON.stringify(r)); $('perf').hidden = false; $('perf').textContent = JSON.stringify(r, null, 1);
}

(async () => {
  const lc = $('loadInk'), lg = lc.getContext('2d'), bar = u => { lg.clearRect(0, 0, 900, 120); lg.strokeStyle = '#1a1719'; lg.lineCap = 'round'; for (let i = 0; i < 26; i++) { const y = 44 + i * 1.5 + Math.sin(i * 9) * 2, e = 24 + 850 * u - Math.abs(i - 13) * 5 * (1 + Math.sin(i * 4)); lg.lineWidth = 1.6 + Math.sin(i * 7); lg.beginPath(); lg.moveTo(24 + Math.abs(i - 13), y); lg.lineTo(Math.max(26, e), y + Math.sin(i) * 2); lg.stroke(); } };
  let R; try { bar(.02); R = st.R = await loadInk($('stage'), bar); } catch (e) { $('load').lastElementChild.textContent = 'This page needs WebGL2: ' + e.message; throw e; }
  $('load').classList.add('gone'); if (params.get('bench')) return bench(R);
  for (const [id, n] of [['duel', 'DUEL'], ['z', 'ZIBEL'], ['g', 'GHANTA'], ['b', 'BRAME']]) { const b = document.createElement('button'); b.dataset.id = id; b.setAttribute('aria-label', n[0] + n.slice(1).toLowerCase()); b.append(brushLabel(n)); b.onclick = () => open((SCENES_LIST.find(s => s.id === { z: 'z.fsmash', g: 'g.fsmash', b: 'b.fsmash' }[id]) || SCENES_LIST[0]).id); $('tabs').append(b); }
  for (const id of ['z', 'g', 'b']) { const r = document.createElement('div'); r.className = 'row'; r.setAttribute('role', 'group'); const name = { z: 'Zibel', g: 'Ghanta', b: 'Brame' }[id]; r.setAttribute('aria-label', name); for (const p of palettesOf(id)) { const b = document.createElement('button'); b.style.setProperty('--c', CSS_PIG[p]); b.title = b.ariaLabel = name + ': ' + p; press(b, st.pal[id] === p); b.onclick = () => { st.pal[id] = p; for (const o of r.children) press(o, o === b); palettes(); }; r.append(b); } $('palettes').append(r); }
  for (const [t, v] of [['1\u00d7', 1], ['\u00bd', .5], ['\u00bc', .25], ['\u215b', .125]]) { const b = document.createElement('button'); b.textContent = t; b.setAttribute('role', 'radio'); b.setAttribute('aria-label', v + ' times speed'); press(b, v === 1, 'aria-checked'); b.onclick = () => { st.speed = v; for (const o of $('speed').children) press(o, o === b, 'aria-checked'); }; $('speed').append(b); }
  $('play').onclick = () => setPlay(!st.play); $('back').onclick = () => step(-1); $('fwd').onclick = () => step(1);
  $('seek').oninput = e => { setPlay(false); st.want = +e.target.value; st.drag = true; if (!st.busy) { st.busy = true; requestAnimationFrame(() => { st.S.seek(st.want); st.acc = 0; st.fade = st.tail = 0; st.busy = false; }); } }; $('seek').onchange = () => { st.drag = false; };
  const flip = (b, f) => { b.onclick = () => { const on = b.getAttribute('aria-pressed') !== 'true'; press(b, on); f(on); }; }; flip($('boxes'), on => { st.boxes = on; }); flip($('sound'), on => sfx.toggle(on)); flip($('flash'), on => { st.calm = !on; }); press($('flash'), !st.calm);
  addEventListener('keydown', e => { if (e.ctrlKey || e.metaKey || e.altKey) return; const typing = e.key === ' ' && e.target.tagName === 'BUTTON'; const k = { ' ': 'play', h: 'boxes', m: 'sound' }[e.key]; if (k && !typing) { e.preventDefault(); $(k).click(); } else if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { e.preventDefault(); step(e.key === 'ArrowRight' ? 1 : -1); } else if ('1234'.includes(e.key)) $('speed').children[e.key - 1].click(); });
  // a mouse click must not leave the button focused, or Space would press it again instead of pausing
  document.addEventListener('click', e => { if (e.detail) e.target.closest('button')?.blur(); });
  document.addEventListener('visibilitychange', () => { if (sfx.ctx && sfx.on) document.hidden ? sfx.ctx.suspend() : sfx.ctx.resume(); perf.n = perf.i = 0; });
  new ResizeObserver(([e]) => { const b = e.devicePixelContentBoxSize ? e.devicePixelContentBoxSize[0] : { inlineSize: e.contentRect.width * devicePixelRatio, blockSize: e.contentRect.height * devicePixelRatio }; if (b.inlineSize > 0) R.size(Math.round(b.inlineSize), Math.round(b.blockSize)); }).observe($('stage')); addEventListener('hashchange', () => open(location.hash.slice(1)));
  palettes(); open(params.get('scene') || location.hash.slice(1) || 'duel'); if (calmer.matches) setPlay(false); if (params.get('t')) { setPlay(false); st.S.seek(+params.get('t')); } st.last = performance.now(); requestAnimationFrame(frame);
})();
})();
