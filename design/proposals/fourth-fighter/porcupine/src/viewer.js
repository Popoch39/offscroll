'use strict';
// Istra's viewer, adapted from living-ink/src/viewer.js: one fighter, and the reasons behind each special next to it.
(async () => {
  const $ = id => document.getElementById(id), LIST = SCENES_LIST.filter(s => s.who === 'i'), KIT = KITS.porcupine, CSS = { plum: '#7c2f63', cinnabar: '#d3341b', malachite: '#1f8f76', indigo: '#27457f', ochre: '#cf8a1e', moss: '#66792a', rust: '#a4471f', slate: '#4e5c6b' };
  const params = new URLSearchParams(location.search), calmer = matchMedia('(prefers-reduced-motion: reduce)'), sfx = new Sfx(), press = (b, on, a = 'aria-pressed') => b.setAttribute(a, on);
  const st = { play: !calmer.matches, speed: 1, boxes: false, calm: calmer.matches, acc: 0, tail: 0, fade: 0, last: 0 };
  let R;
  const lc = $('loadInk').getContext('2d'), bar = u => { lc.fillStyle = '#1a1719'; lc.clearRect(0, 0, 900, 120); lc.fillRect(24, 56, 852 * u, 12); };
  try { R = new Renderer($('stage')); const parts = [...ZIBEL_PARTS, ...GHANTA_PARTS, ...ISTRA_PARTS, ...WORLD_PARTS]; let mark = performance.now(); for (let i = 0; i < parts.length; i++) { parts[i].img = bakePart(parts[i]); if (performance.now() - mark > 24) { bar((i + 1) / parts.length); await new Promise(r => setTimeout(r)); mark = performance.now(); } } R.pack(parts); } catch (e) { $('load').lastElementChild.textContent = 'This page needs WebGL2: ' + e.message; throw e; }
  const paint = p => R.setPigments([p === 'cinnabar' ? 'indigo' : 'cinnabar', p === 'malachite' ? 'ochre' : 'malachite', 'cinnabar', p]); paint('plum'); $('load').classList.add('gone'); $('name').append(brushLabel(KIT.name));

  const setPlay = on => { st.play = on; $('play').textContent = on ? 'Pause' : 'Play'; };
  function note(spec) {
    const s = KIT.specials.find(q => q.scene === spec.id), m = KIT.moves.find(q => q.name === spec.title), rows = s ? [['', s.what], ['Why', s.why], ['Counterplay', s.counterplay]] : spec.id === 'i.combo' ? [['', KIT.combo.text]] : m ? [['', m.what], ['Damage', m.damage + '%']] : [];
    $('note').replaceChildren(...rows.map(([k, t]) => { const p = document.createElement('p'); if (k) { const b = document.createElement('b'); b.textContent = k + '. '; p.append(b); } p.append(t); return p; }));
  }
  function open(id) {
    const spec = LIST.find(s => s.id === id) || LIST[0]; Object.assign(st, { spec, S: new IstraScene(spec), acc: 0, tail: 0, fade: 0 }); history.replaceState(null, '', '#' + spec.id); note(spec);
    $('moves').replaceChildren(...LIST.map(s => { const li = document.createElement('li'), b = document.createElement('button'); b.textContent = s.title || s.name; if (s.title) { const m = document.createElement('small'); m.textContent = s.name; b.append(m); } press(b, s === spec, 'aria-current'); b.onclick = () => open(s.id); li.append(b); return li; }));
    const len = spec.endless ? 240 : spec.len, bits = [], add = (c, a, b) => { const i = document.createElement('i'); i.className = c; i.style.left = a / len * 100 + '%'; if (b !== undefined) i.style.width = (b - a) / len * 100 + '%'; bits.push(i); }; let text = ''; $('seek').max = len; $('seek').disabled = !!spec.endless;
    const seg = st.S.me.segs.find(s => s.c.name === spec.move), c = seg && seg.c.spec; if (c && c.active) { const o = seg.t, a = c.active; add('st', o, o + a[0][0]); add('re', o + a[0][0], o + c.len); for (const [x, y] of a) add('ac', o + x, o + y + 1); text = 'Active ' + a.map(([x, y]) => (x + 1) + (y > x ? '\u2013' + (y + 1) : '')).join(', ') + ', total ' + c.len + (c.charge ? '. Chargeable' : ''); }
    for (const h of spec.hits || []) add('hit', h.t); $('track').replaceChildren(...bits); $('data').textContent = text; setPlay(true);
  }
  function step(d) { setPlay(false); const S = st.S; if (d > 0) for (let i = 0; i < 4; i++) S.step(); else S.seek(Math.max(0, Math.floor(S.F + .001) + d)); st.acc = 0; S.sounds.length = 0; }
  function frame(now) {
    requestAnimationFrame(frame); const dt = Math.min(.05, (now - st.last) / 1000) * st.speed, S = st.S; st.last = now;
    if (st.play) { st.acc += dt; while (st.acc >= H) { S.step(); st.acc -= H; } if (S.sounds.length) { sfx.play(S.sounds, st.speed); S.sounds.length = 0; } if (S.done) { st.tail += dt; st.fade = clamp((st.tail - .55) / .16); if (st.tail > .76) { S.reset(); st.tail = st.acc = 0; } } else if (st.fade > 0) st.fade = Math.max(0, st.fade - dt / .16); }
    S.draw(R, st.play ? st.acc / H : 1, { boxes: st.boxes, calm: st.calm, fade: st.fade }); if (!st.drag) $('seek').value = st.spec.endless ? S.F % 240 : S.F; $('frame').textContent = 'Frame ' + Math.floor(S.F % (st.spec.endless ? 240 : 1e9)) + (S.lag > 0 ? '   hitlag ' + Math.ceil(S.lag * 60) : '');
  }
  for (const p in CSS) { const b = document.createElement('button'); b.style.setProperty('--c', CSS[p]); b.title = b.ariaLabel = p; press(b, p === 'plum'); b.onclick = () => { for (const o of b.parentNode.children) press(o, o === b); paint(p); }; document.querySelector('#palettes .row').append(b); }
  for (const [t, v] of [['1\u00d7', 1], ['\u00bd', .5], ['\u00bc', .25], ['\u215b', .125]]) { const b = document.createElement('button'); b.textContent = t; b.setAttribute('role', 'radio'); b.setAttribute('aria-label', v + ' times speed'); press(b, v === 1, 'aria-checked'); b.onclick = () => { st.speed = v; for (const o of $('speed').children) press(o, o === b, 'aria-checked'); }; $('speed').append(b); }
  $('play').onclick = () => setPlay(!st.play); $('back').onclick = () => step(-1); $('fwd').onclick = () => step(1); $('seek').oninput = e => { setPlay(false); st.drag = true; st.S.seek(+e.target.value); st.acc = st.fade = st.tail = 0; }; $('seek').onchange = () => { st.drag = false; };
  const flip = (id, f) => { const b = $(id); b.onclick = () => { const on = b.getAttribute('aria-pressed') !== 'true'; press(b, on); f(on); }; }; flip('boxes', on => { st.boxes = on; }); flip('notes', on => { $('note').hidden = !on; $('note').style.display = on ? '' : 'none'; }); flip('sound', on => sfx.toggle(on)); flip('flash', on => { st.calm = !on; }); press($('flash'), !st.calm);
  addEventListener('keydown', e => { if (e.ctrlKey || e.metaKey || e.altKey) return; const typing = e.key === ' ' && e.target.tagName === 'BUTTON', k = { ' ': 'play', h: 'boxes', m: 'sound', n: 'notes' }[e.key]; if (k && !typing) { e.preventDefault(); $(k).click(); } else if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { e.preventDefault(); step(e.key === 'ArrowRight' ? 1 : -1); } else if ('1234'.includes(e.key)) $('speed').children[e.key - 1].click(); });
  document.addEventListener('click', e => { if (e.detail) e.target.closest('button')?.blur(); }); addEventListener('hashchange', () => open(location.hash.slice(1)));
  new ResizeObserver(([e]) => { const w = Math.round(e.contentRect.width * devicePixelRatio), h = Math.round(e.contentRect.height * devicePixelRatio); if (w > 0) R.size(w, h); }).observe($('stage'));
  open(params.get('scene') || location.hash.slice(1) || 'i.combo'); if (calmer.matches) setPlay(false); if (params.get('t')) { setPlay(false); st.S.seek(+params.get('t')); } st.last = performance.now(); requestAnimationFrame(frame);
})();
