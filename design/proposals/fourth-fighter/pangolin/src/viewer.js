'use strict';
// The viewer of living-ink, cut down to one fighter: scenes run on a fixed clock and are drawn at the display's rate.
(() => {
const $ = id => document.getElementById(id), KIT = KITS.pangolin, params = new URLSearchParams(location.search), calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const CSS = { indigo: '#27457f', cinnabar: '#d3341b', malachite: '#1f8f76', gold: '#dba01f', plum: '#7c2f63', moss: '#66792a', rust: '#a4471f', slate: '#4e5c6b' }, NOTES = Object.fromEntries(KIT.specials.map(s => [s.scene, s])); NOTES.slam = NOTES.rooffall;
const st = { play: !calm, speed: 1, boxes: false, acc: 0, tail: 0, last: 0, notes: true }, sfx = new Sfx(), press = (b, on, a = 'aria-pressed') => b.setAttribute(a, on), el = (t, x) => { const e = document.createElement(t); e.textContent = x; return e; };
function open(id) {
  const spec = KAWARA_SCENES.find(s => s.id === id) || KAWARA_SCENES[0]; st.spec = spec; st.S = new Scene(spec); st.acc = st.tail = 0; history.replaceState(null, '', '#' + spec.id);
  for (const b of document.querySelectorAll('#moves button')) press(b, b.dataset.id === spec.id, 'aria-current');
  const len = spec.endless ? 240 : spec.len; $('seek').max = len; $('seek').disabled = !!spec.endless;
  const bits = [], add = (c, a, b) => { const i = document.createElement('i'); i.className = c; i.style.left = a / len * 100 + '%'; if (b !== undefined) i.style.width = (b - a) / len * 100 + '%'; bits.push(i); }; let text = '';
  const seg = st.S.by.k.segs.find(s => s.c.name === spec.move), c = seg ? seg.c.spec : {};
  if (c.active) { const o = seg.t - seg.off; add('st', o, o + c.active[0][0]); add('re', o + c.active[0][0], o + c.len); for (const [x, y] of c.active) add('ac', o + x, o + Math.min(c.len, y + 1)); text = 'Startup ' + c.active[0][0] + ', active ' + c.active.map(([x, y]) => x + 1 + '\u2013' + (y + 1)).join(', '); }
  for (const h of spec.hits || []) add('hit', h.t); $('track').replaceChildren(...bits); $('data').textContent = text;
  const n = NOTES[spec.id], m = KIT.moves.find(m => m.name === spec.title), lines = n ? [n.what, n.why] : spec.id === 'combo' ? [KIT.combo.text] : m ? [m.frames + (m.damage ? '. ' + m.damage : ''), m.what] : [];
  $('note').replaceChildren(...(lines.length ? [el('strong', n ? n.input + ': ' + n.name : spec.title || spec.name), ...lines.map((t, i) => { const p = el('p', t); if (i) p.className = 'why'; return p; })] : []));
  st.has = lines.length > 0; $('note').hidden = !st.notes || !st.has; play(true);
}
function play(on) { st.play = on; $('play').textContent = on ? 'Pause' : 'Play'; }
function step(d) { play(false); const S = st.S; if (d > 0) for (let i = 0; i < 4; i++) S.step(); else S.seek(Math.max(0, Math.floor(S.F + .001) + d)); st.acc = 0; S.sounds.length = 0; }
function frame(now) {
  requestAnimationFrame(frame); const dt = Math.max(0, Math.min(.05, (now - st.last) / 1000)) * st.speed, S = st.S; st.last = now;
  if (st.play) { st.acc += dt; while (st.acc >= H) { S.step(); st.acc -= H; } if (S.sounds.length) { sfx.play(S.sounds, st.speed); S.sounds.length = 0; } if (S.done && (st.tail += dt) > .7) { S.reset(); st.tail = st.acc = 0; } }
  S.draw(st.R, st.play ? st.acc / H : 1, { boxes: st.boxes, calm, hud: false }); if (!st.drag) $('seek').value = st.spec.endless ? S.F % 240 : S.F;
  $('frame').textContent = 'Frame ' + Math.floor(S.F % (st.spec.endless ? 240 : 1e9)) + (S.lag > 0 ? '   hitlag ' + Math.ceil(S.lag * 60) : '');
}
(async () => {
  const say = t => { $('load').lastElementChild.textContent = t; };
  const R = st.R = await loadKawara($('stage'), u => say('Grinding ink, ' + Math.round(u * 100) + '%')).catch(e => { say('This page needs WebGL2: ' + e.message); throw e; }); $('load').classList.add('gone');
  $('tabs').append(brushLabel('KAWARA')); $('who').append(el('strong', 'Pangolin, momentum bruiser'), el('span', KIT.mechanic.name + ': rolling lights his scales row by row, and his heavy blows spend them.'), Object.assign(el('a', 'Full design, next to the other two'), { href: '../index.html#pangolin' }));
  for (const s of KAWARA_SCENES) { const li = document.createElement('li'), b = el('button', s.title || s.name); if (s.title) b.append(el('small', s.name)); b.dataset.id = s.id; b.onclick = () => open(s.id); li.append(b); $('moves').append(li); }
  const row = document.createElement('div'); row.className = 'row'; row.setAttribute('role', 'group'); row.ariaLabel = 'Palette';
  for (const p of K_PIGMENTS) { const b = document.createElement('button'); b.style.setProperty('--c', CSS[p]); b.title = b.ariaLabel = p; press(b, p === 'indigo'); b.onclick = () => { kPigments(R, p); for (const o of row.children) press(o, o === b); }; row.append(b); } $('palettes').append(row);
  for (const [t, v] of [['1\u00d7', 1], ['\u00bd', .5], ['\u00bc', .25], ['\u215b', .125]]) { const b = el('button', t); b.setAttribute('role', 'radio'); b.ariaLabel = v + ' times speed'; press(b, v === 1, 'aria-checked'); b.onclick = () => { st.speed = v; for (const o of $('speed').children) press(o, o === b, 'aria-checked'); }; $('speed').append(b); }
  $('play').onclick = () => play(!st.play); $('back').onclick = () => step(-1); $('fwd').onclick = () => step(1); $('seek').oninput = e => { play(false); st.drag = true; st.S.seek(+e.target.value); st.acc = 0; }; $('seek').onchange = () => { st.drag = false; };
  const flip = (id, f) => { $(id).onclick = () => { const on = $(id).getAttribute('aria-pressed') !== 'true'; press($(id), on); f(on); }; };
  flip('boxes', on => { st.boxes = on; }); flip('sound', on => sfx.toggle(on)); flip('notes', on => { st.notes = on; $('note').hidden = !on || !st.has; });
  addEventListener('keydown', e => { if (e.ctrlKey || e.metaKey || e.altKey) return; const k = { ' ': 'play', h: 'boxes', m: 'sound', n: 'notes' }[e.key]; if (k && !(e.key === ' ' && e.target.tagName === 'BUTTON')) { e.preventDefault(); $(k).click(); } else if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { e.preventDefault(); step(e.key === 'ArrowRight' ? 1 : -1); } });
  document.addEventListener('click', e => { if (e.detail) e.target.closest('button')?.blur(); });
  new ResizeObserver(([e]) => { const b = e.devicePixelContentBoxSize ? e.devicePixelContentBoxSize[0] : { inlineSize: e.contentRect.width * devicePixelRatio, blockSize: e.contentRect.height * devicePixelRatio }; if (b.inlineSize > 0) R.size(Math.round(b.inlineSize), Math.round(b.blockSize)); }).observe($('stage')); addEventListener('hashchange', () => open(location.hash.slice(1)));
  open(location.hash.slice(1) || 'rooffall'); if (calm) play(false); if (params.get('t')) { play(false); st.S.seek(+params.get('t')); } if (params.get('boxes')) $('boxes').click(); st.last = performance.now(); requestAnimationFrame(frame);
})();
})();
