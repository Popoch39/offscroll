'use strict';
// Just enough RON to read data/: structs become objects, tuples and lists arrays, and `Name(...)` becomes { tag, value }.
function parseRon(text) {
  const re = /\/\/[^\n]*|\s+|"((?:[^"\\]|\\.)*)"|([A-Za-z_]\w*)|(-?(?:\d+\.?\d*|\.\d+))|([(){}\[\],:])/y, T = [];
  while (re.lastIndex < text.length) { const at = re.lastIndex, m = re.exec(text); if (!m) throw new Error('RON: unexpected "' + text.slice(at, at + 20) + '"'); if (m[1] !== undefined) T.push(['s', m[1]]); else if (m[2]) T.push(['w', m[2]]); else if (m[3]) T.push(['n', +m[3]]); else if (m[4]) T.push([m[4]]); }
  let i = 0; const is = c => T[i] && T[i][0] === c, eat = c => { if (!is(c)) throw new Error('RON: expected ' + c + ' at token ' + i); i++; };
  const items = (end, one) => { while (!is(end)) { one(); if (is(',')) i++; else break; } eat(end); };
  function value() {
    const [k, v] = T[i++];
    if (k === 's' || k === 'n') return v;
    if (k === 'w') { if (v === 'true' || v === 'false') return v === 'true'; return is('(') ? { tag: v, value: value() } : v; }
    if (k === '[') { const a = []; items(']', () => a.push(value())); return a; }
    if (k === '{') { const o = {}; items('}', () => { const key = value(); eat(':'); o[key] = value(); }); return o; }
    if (k === '(') { if (T[i + 1] && T[i][0] === 'w' && T[i + 1][0] === ':') { const o = {}; items(')', () => { const key = T[i++][1]; eat(':'); o[key] = value(); }); return o; } const a = []; items(')', () => a.push(value())); return a; }
    throw new Error('RON: unexpected ' + k);
  }
  return value();
}
if (typeof module !== 'undefined') module.exports = { parseRon };
