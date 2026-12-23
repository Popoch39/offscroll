'use strict';
// Vellum's animation viewer: picks a scene, runs it on a fixed clock and draws it at the display's rate.
(() => {
const $ = id => document.getElementById(id), kit = KITS.gecko, params = new URLSearchParams(location.search), calmer = matchMedia('(prefers-reduced-motion: reduce)').matches;
const st = { R: null, S: null, spec: null, play: !calmer, speed: 1, boxes: false, calm: calmer, acc: 0, tail: 0, fade: 0, last: 0 }, sfx = new Sfx();
const press = (b, on, a = 'aria-pressed') => b.setAttribute(a, on), make = (tag, text) => { const e = document.createElement(tag); e.textContent = text; return e; };

function open(id) {
  const spec = GECKO_SCENES.find(s => s.id === id) || GECKO_SCENES[0]; st.spec = spec; st.S = new GeckoScene(spec); st.acc = st.tail = st.fade = 0; history.replaceState(null, '', '#' + spec.id);
  for (const li of $('moves').children) press(li.firstChild, li.firstChild.dataset.id === spec.id, 'aria-current'); about(); timeline(); setPlay(true);
}
function about() {
  const s = kit.specials.find(x => x.scene === st.spec.id), m = kit.moves.find(x => x.name === st.spec.title), box = $('about'); box.hidden = !s && !m && st.spec.id !== kit.combo.scene;
  if (s) box.replaceChildren(make('h2', s.name), make('p', s.what), make('p', 'Why: ' + s.why)); else if (m) box.replaceChildren(make('h2', m.name), make('p', m.what + ' ' + m.damage + '.')); else if (!box.hidden) box.replaceChildren(make('h2', st.spec.title), make('p', kit.combo.text));
}
function timeline() {
  const { spec, S } = st, len = spec.len, bits = [], add = (c, a, b) => { const i = document.createElement('i'); i.className = c; i.style.left = a / len * 100 + '%'; if (b !== undefined) i.style.width = (b - a) / len * 100 + '%'; bits.push(i); }; $('seek').max = len; let text = '';
  const seg = S.by.v.segs.find(s => s.c.name === spec.move), c = seg && seg.c.spec;
  if (c && c.active) { const o = seg.t - seg.off, a = c.active; add('st', o, o + a[0][0]); add('re', o + a[0][0], o + c.len); for (const [x, y] of a) add('ac', o + x, o + y + 1); text = 'Startup ' + a[0][0] + ', active ' + a.map(([x, y]) => x + 1 + (y > x ? '\u2013' + (y + 1) : '')).join(', ') + ', total ' + c.len; }
  for (const h of spec.hits || []) add('hit', h.t); $('track').replaceChildren(...bits); $('data').textContent = text || (c && c.loop ? 'Loop of ' + c.len + ' frames' : '');
}
function setPlay(on) { st.play = on; $('play').textContent = on ? 'Pause' : 'Play'; $('play').setAttribute('aria-label', on ? 'Pause' : 'Play'); }
function step(d) { setPlay(false); const S = st.S; if (d > 0) for (let i = 0; i < 4; i++) S.step(); else S.seek(Math.max(0, Math.floor(S.F + .001) + d)); st.acc = st.fade = st.tail = 0; S.sounds.length = 0; }
function frame(now) {
  requestAnimationFrame(frame); const dt = Math.min(.05, (now - st.last) / 1000) * st.speed, S = st.S; st.last = now;
  if (st.play) { st.acc += dt; while (st.acc >= H) { S.step(); st.acc -= H; } if (S.sounds.length) { sfx.play(S.sounds, st.speed); S.sounds.length = 0; } if (S.done) { st.tail += dt; st.fade = clamp((st.tail - .55) / .16); if (st.tail > .76) { S.reset(); st.tail = st.acc = 0; } } else if (st.fade > 0) st.fade = Math.max(0, st.fade - dt / .16); }
  S.draw(st.R, st.play ? st.acc / H : 1, { boxes: st.boxes, calm: st.calm, fade: st.fade });
  if (!st.drag) $('seek').value = S.F; const t = 'Frame ' + Math.floor(S.F) + (S.lag > 0 ? ', hitlag ' + Math.ceil(S.lag * 60) : ''); if (st.shown !== t) $('frame').textContent = st.shown = t;
}

(async () => {
  const p = make('p', kit.species + '. ' + kit.role); $('who').append(make('h1', kit.name), p);
  for (const s of GECKO_SCENES) { const li = document.createElement('li'), b = make('button', s.title || s.name); b.dataset.id = s.id; if (s.title) b.append(make('small', s.name)); b.onclick = () => open(s.id); li.append(b); $('moves').append(li); }
  await new Promise(r => setTimeout(r, 30));
  try { const R = st.R = new Renderer($('stage')), parts = [...ZIBEL_PARTS, ...GHANTA_PARTS, ...VELLUM_PARTS, ...WORLD_PARTS]; let t = performance.now(); for (const q of parts) { q.img = bakePart(q); if (performance.now() - t > 40) { await new Promise(r => setTimeout(r)); t = performance.now(); } } R.pack(parts); crispAtlas(R); R.setPigments(['cinnabar', 'malachite', 'cinnabar', 'plum']); }
  catch (e) { $('load').lastElementChild.textContent = 'This page needs WebGL2: ' + e.message; throw e; }
  $('load').classList.add('gone');
  for (const [t, v] of [['1\u00d7', 1], ['\u00bd', .5], ['\u00bc', .25], ['\u215b', .125]]) { const b = make('button', t); b.setAttribute('role', 'radio'); b.setAttribute('aria-label', v + ' times speed'); press(b, v === 1, 'aria-checked'); b.onclick = () => { st.speed = v; for (const o of $('speed').children) press(o, o === b, 'aria-checked'); }; $('speed').append(b); }
  $('play').onclick = () => setPlay(!st.play); $('back').onclick = () => step(-1); $('fwd').onclick = () => step(1);
  $('seek').oninput = e => { setPlay(false); st.want = +e.target.value; st.drag = true; if (!st.busy) { st.busy = true; requestAnimationFrame(() => { st.S.seek(st.want); st.S.sounds.length = 0; st.acc = st.fade = st.tail = 0; st.busy = false; }); } }; $('seek').onchange = () => { st.drag = false; };
  const flip = (b, f) => { b.onclick = () => { const on = b.getAttribute('aria-pressed') !== 'true'; press(b, on); f(on); }; }; flip($('boxes'), on => { st.boxes = on; }); flip($('sound'), on => sfx.toggle(on)); flip($('flash'), on => { st.calm = !on; }); press($('flash'), !st.calm);
  addEventListener('keydown', e => { if (e.ctrlKey || e.metaKey || e.altKey) return; const typing = e.key === ' ' && e.target.tagName === 'BUTTON', k = { ' ': 'play', h: 'boxes', m: 'sound' }[e.key]; if (k && !typing) { e.preventDefault(); $(k).click(); } else if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { e.preventDefault(); step(e.key === 'ArrowRight' ? 1 : -1); } else if ('1234'.includes(e.key)) $('speed').children[e.key - 1].click(); });
  // a mouse click must not leave the button focused, or Space would press it again instead of pausing
  document.addEventListener('click', e => { if (e.detail) e.target.closest('button')?.blur(); });
  new ResizeObserver(([e]) => { const w = e.contentRect.width * devicePixelRatio, h = e.contentRect.height * devicePixelRatio; if (w > 0) st.R.size(Math.round(w), Math.round(h)); }).observe($('stage')); addEventListener('hashchange', () => open(location.hash.slice(1)));
  open(params.get('scene') || location.hash.slice(1) || 'combo'); if (calmer) setPlay(false); if (params.get('boxes')) $('boxes').click(); if (params.get('t')) { setPlay(false); st.S.seek(+params.get('t')); } st.last = performance.now(); requestAnimationFrame(frame);
})();
})();
