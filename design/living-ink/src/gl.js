'use strict';
// Renderer: one atlas, one program, one draw call. Everything on screen is a quad in painter's order.
// Colour is resolved in the shader from ink and pigment transmittance, so palettes and the KO negative are free.

const PIGMENTS = {
  cinnabar: [.13, 1.72, 2.5], malachite: [2.3, .52, .66], indigo: [2.5, 1.35, .42], ochre: [.22, .82, 2.5], plum: [.95, 2.3, 1.05], moss: [1.5, .72, 2.3], rust: [.55, 1.5, 2.4], slate: [1.7, 1.25, .95],
  gold: [.14, .6, 2.5], // Brame's own ochre: the lacquer that mends him
};
const MODE = { ATLAS: 0, STROKE: 1, DROP: 2, BLOOM: 3, MIST: 4, SKY: 5, LINE: 6 };

const VS = `#version 300 es
layout(location=0) in vec4 aPos; layout(location=1) in vec4 aP; layout(location=2) in vec4 aM;
uniform vec4 uView; out vec2 vUV; out vec4 vP; flat out vec4 vM; out vec2 vW;
void main(){ vUV=aPos.zw; vP=aP; vM=aM; vW=aPos.xy; gl_Position=vec4(aPos.xy*uView.xy+uView.zw,0.,1.); }`;
const FS = `#version 300 es
precision highp float; precision highp int;
in vec2 vUV; in vec4 vP; flat in vec4 vM; in vec2 vW; out vec4 o;
uniform sampler2D uAtlas,uNoise,uPaper; uniform vec2 uRes; uniform float uInv,uTime; uniform vec3 uPig[4];
const vec3 PAPER=vec3(.941,.91,.839);
vec4 paint(float xk,float xp,vec3 pe,float a){
  vec3 c=PAPER*xk*pow(vec3(max(xp,.003)),pe);
  if(uInv>0.){ vec3 n=mix(PAPER*.98,vec3(.055,.05,.062),smoothstep(0.,1.,xk)); vec3 pc=PAPER*exp(-2.6*pe)*1.12; n=mix(n,pc,smoothstep(.12,.75,1.-xp)*mix(.35,1.,xk)); c=mix(c,n,uInv); }
  return vec4(c*a,a);
}
float N(vec2 p){ return texture(uNoise,p).r; }
void main(){
  int mode=int(vM.x+.5); vec3 pe=uPig[int(vM.y+.5)]; float al=vP.x, tp=vP.y; o=vec4(0.);
  if(mode==0){
    vec4 t=texture(uAtlas,vUV); float a=t.b; if(a<.003) discard; float xk=min(1.,t.r/a), xp=min(1.,t.g/a);
    if(tp>0.){ xp=mix(xp,mix(1.,.05,1.-xk),tp); xk=mix(xk,1.,tp); } else if(tp<0.){ xk=1.; xp=1.; }
    if(vP.w>0.){ float n=N(vW*.0021)*.7+N(vW*.009)*.3; float k=smoothstep(vP.w*1.2-.12,vP.w*1.2-.02,n); float e=smoothstep(vP.w*1.2+.1,vP.w*1.2-.02,n); xk*=1.-e*.85*step(.01,vP.w); a*=k; }
    o=paint(xk,xp,pe,a*al); if(vP.z>0.) o.rgb=mix(o.rgb,mix(vec3(.63,.61,.57),vec3(.3),uInv)*o.a,vP.z*.42);
  } else if(mode==1){
    float s=vUV.x,v=vUV.y,sd=vM.z,dry=vP.z; float n=N(vec2(v*.21+sd,s*.00042+sd))*.5+N(vec2(v*.62+sd*1.7,s*.0011))*.32+N(vW*.006)*.18;
    float e=1.-.1*N(vec2(s*.004,sd+step(0.,v)*.5)); float aa=fwidth(v)*1.2+.01; float a=smoothstep(e,e-aa,abs(v)); float d=dry+smoothstep(.62,1.,abs(v))*.28;
    a*=smoothstep(d-.09,d+.05,n*1.02+.02)*al; float tone=.82+.35*(N(vec2(v*.3+sd*3.,s*.0006))-.5); 
    o= tp>.5 ? paint(1.,exp(-2.6*tone),pe,a) : paint(exp(-2.4*tone*vP.w),1.,pe,a);
  } else if(mode==2){
    float x=vUV.x,y=vUV.y; float t=mix(1.,.06,smoothstep(.45,-1.,x)*vP.z); float d=length(vec2(x,y/t)); float a=smoothstep(1.,1.-fwidth(d)*1.5-.02,d)*al;
    o= tp>.5 ? paint(1.,.055,pe,a) : tp<0. ? paint(1.,1.,pe,a) : paint(.07,1.,pe,a);
  } else if(mode==3){
    vec2 q=vUV; float sd=vM.z; float n=(N(q*.13+sd)-.5)*.42+(N(q*.42+sd*2.)-.5)*.12+(N(q*1.7+sd)-.5)*.05; float f=length(q)+n; float g=vP.z-f; if(g<0.) discard;
    float dens=(.32*smoothstep(0.,.02,g)*(.55+.9*N(q*.3+sd*4.))+.75*exp(-g*26.)+.2*exp(-g*7.))*vP.w; float a=(1.-exp(-dens*2.3))*al*smoothstep(0.,.012,g);
    o= tp>.5 ? paint(1.,.05,pe,a) : paint(.05,1.,pe,a);
  } else if(mode==4){
    vec2 q=vUV; float n=N(q*vec2(.35,.9)+vec2(uTime*.0035,0.)+vM.z)*.6+N(q*vec2(.8,2.1)-vec2(uTime*.006,.3)+vM.z)*.4; float a=smoothstep(.38,.85,n)*al*smoothstep(0.,.35,q.y)*smoothstep(1.,.6,q.y);
    o=paint(1.,1.,pe,a);
  } else if(mode==5){
    vec2 u=gl_FragCoord.xy/uRes; float g=texture(uPaper,u).r; vec2 e=u*2.-1.; vec4 c=paint(1.,1.,pe,1.); o=vec4(c.rgb*(.86+g*.28)*(1.-.09*pow(dot(e,e)*.5,1.4)),1.);
  } else { vec4 c=vec4(vM.y>1.5?PAPER:vM.y>.5?vec3(.86,.12,.1):vec3(.1,.35,.85),1.); o=c*al; }
}`;

class Renderer {
  constructor(canvas) {
    this.cv = canvas; const gl = this.gl = canvas.getContext('webgl2', { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: false });
    if (!gl) throw new Error('WebGL2 is not available');
    const sh = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(o)); return o; }, p = this.prog = gl.createProgram();
    gl.attachShader(p, sh(gl.VERTEX_SHADER, VS)); gl.attachShader(p, sh(gl.FRAGMENT_SHADER, FS)); gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p)); gl.useProgram(p);
    this.u = {}; for (const n of ['uView', 'uAtlas', 'uNoise', 'uPaper', 'uRes', 'uInv', 'uTime', 'uPig']) this.u[n] = gl.getUniformLocation(p, n);
    this.maxQ = 24000; this.buf = new Float32Array(this.maxQ * 48); this.n = 0; this.vb = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, this.vb); gl.bufferData(gl.ARRAY_BUFFER, this.buf.byteLength, gl.DYNAMIC_DRAW);
    for (let i = 0; i < 3; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 4, gl.FLOAT, false, 48, i * 16); }
    const ix = new Uint32Array(this.maxQ * 6); for (let i = 0, j = 0, v = 0; i < this.maxQ; i++, v += 4) { ix[j++] = v; ix[j++] = v + 1; ix[j++] = v + 2; ix[j++] = v + 2; ix[j++] = v + 1; ix[j++] = v + 3; }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, ix, gl.STATIC_DRAW);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.uniform1i(this.u.uAtlas, 0); gl.uniform1i(this.u.uNoise, 1); gl.uniform1i(this.u.uPaper, 2);
    this.parts = {}; this.inv = 0; this.alpha = 1; this.toPig = 0; this.far = 0; this.dis = 0; this.pig = 0; this.setPigments(['cinnabar', 'malachite', 'cinnabar', 'gold']); this.m = [1, 0, 0, 1, 0, 0]; this.A = new Float64Array(400); this.noise();
  }
  setPigments(names) { this.gl.uniform3fv(this.u.uPig, names.flatMap(n => PIGMENTS[n].map(v => v / 2.5))); }
  tex(unit, src, repeat, w, h) {
    const gl = this.gl, t = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, t);
    if (w) gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, w, h, 0, gl.RED, gl.UNSIGNED_BYTE, src); else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, src);
    gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    const wr = repeat ? gl.REPEAT : gl.CLAMP_TO_EDGE; gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wr); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wr); return t;
  }
  noise() {
    // Smooth value noise, tileable, flattened to a uniform distribution so dryness thresholds are linear.
    const S = 256, C = 32, r = rng(11), g = new Float32Array(C * C).map(() => r()), v = new Float32Array(S * S), g2 = new Float32Array(C * C * 4).map(() => r());
    const at = (G, c, x, y) => { const xi = Math.floor(x), yi = Math.floor(y); let fx = x - xi, fy = y - yi; fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy); const q = (i, j) => G[((yi + j) % c) * c + (xi + i) % c]; return lerp(lerp(q(0, 0), q(1, 0), fx), lerp(q(0, 1), q(1, 1), fx), fy); };
    for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) v[y * S + x] = at(g, C, x / S * C, y / S * C) * .7 + at(g2, C * 2, x / S * C * 2, y / S * C * 2) * .3;
    const o = [...v.keys()].sort((a, b) => v[a] - v[b]), b = new Uint8Array(S * S); o.forEach((k, i) => { b[k] = i / (S * S) * 255; }); this.tex(1, b, true, S, S);
    const W = 1024, H = 576, p = new Uint8Array(W * H); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { const n = (fbm(x * .009, y * .009) - .5) * .5 + (noise(x * .9, y * .8) - .5) * .28 + (noise(x * .11, y * .62 + 40) - .5) * .2 + (noise(x * .05 + y * .9, y * .05 - x * .03) > .93 ? -.12 : 0); p[y * W + x] = clamp(.5 + n) * 255; } this.tex(2, p, false, W, H);
  }
  // Shelf-packs baked parts into one texture.
  pack(list) {
    const S = 4096, c = document.createElement('canvas'), L = [...list].sort((a, b) => b.img.height - a.img.height); let x = 2, y = 2, row = 0;
    for (const p of L) { if (x + p.img.width + 4 > S) { x = 2; y += row + 4; row = 0; } p.ax = x; p.ay = y; x += p.img.width + 4; row = Math.max(row, p.img.height); }
    const H = 2 ** Math.ceil(Math.log2(y + row + 2)); if (H > S) throw new Error('Atlas overflow: ' + H); c.width = S; c.height = H; const g = c.getContext('2d'); g.fillStyle = '#000'; g.fillRect(0, 0, S, H);
    for (const p of L) { g.drawImage(p.img, p.ax, p.ay); const s = p.s || 1; this.parts[p.name] = { x0: p.x0, y0: p.y0, x1: p.x1, y1: p.y1, U: (p.ax - p.x0 * s) / S, V: (p.ay - p.y0 * s) / H, su: s / S, sv: s / H }; p.img = null; }
    this.gl.pixelStorei(this.gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, this.gl.NONE); this.tex(0, c, false); this.atlasSize = [S, H];
  }
  size(w, h) { if (this.cv.width !== w || this.cv.height !== h) { this.cv.width = w; this.cv.height = h; } this.gl.viewport(0, 0, w, h); }
  begin(cam) { const { width: w, height: h } = this.cv, z = cam.zoom * Math.min(h / 1440, w / 2560); this.n = 0; this.scale = z; this.view = [2 * z / w, -2 * z / h, -cam.x * 2 * z / w, cam.y * 2 * z / h]; this.cam = cam; this.halfW = w / z / 2; this.halfH = h / z / 2; this.m = [1, 0, 0, 1, 0, 0]; this.reset(); }
  reset() { this.alpha = 1; this.toPig = this.far = this.dis = 0; }
  end(time) { const gl = this.gl, u = this.u; gl.uniform4fv(u.uView, this.view); gl.uniform2f(u.uRes, this.cv.width, this.cv.height); gl.uniform1f(u.uInv, this.inv); gl.uniform1f(u.uTime, time); gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.buf, 0, this.n * 48); gl.drawElements(gl.TRIANGLES, this.n * 6, gl.UNSIGNED_INT, 0); }

  // corners: 0 top-left, 1 top-right, 2 bottom-left, 3 bottom-right (in part space)
  quad(x0, y0, u0, v0, x1, y1, u1, v1, x2, y2, u2, v2, x3, y3, u3, v3, mode, e = 0, p2 = this.far, p3 = this.dis, q2 = p2) {
    if (this.n >= this.maxQ) return; const b = this.buf, m = this.m; let i = this.n++ * 48; const a = this.alpha, t = this.toPig, g = this.pig;
    const put = (x, y, u, v, z) => { b[i] = m[0] * x + m[2] * y + m[4]; b[i + 1] = m[1] * x + m[3] * y + m[5]; b[i + 2] = u; b[i + 3] = v; b[i + 4] = a; b[i + 5] = t; b[i + 6] = z; b[i + 7] = p3; b[i + 8] = mode; b[i + 9] = g; b[i + 10] = e; b[i + 11] = 0; i += 12; };
    put(x0, y0, u0, v0, p2); put(x1, y1, u1, v1, q2); put(x2, y2, u2, v2, p2); put(x3, y3, u3, v3, q2);
  }
  sprite(name, x, y, ang = 0, sx = 1, sy = sx) {
    const p = this.parts[name], c = Math.cos(ang * D2R), s = Math.sin(ang * D2R), X = (a, b) => x + a * sx * c - b * sy * s, Y = (a, b) => y + a * sx * s + b * sy * c, uu = v => p.U + v * p.su, vv = v => p.V + v * p.sv;
    this.quad(X(p.x0, p.y0), Y(p.x0, p.y0), uu(p.x0), vv(p.y0), X(p.x1, p.y0), Y(p.x1, p.y0), uu(p.x1), vv(p.y0), X(p.x0, p.y1), Y(p.x0, p.y1), uu(p.x0), vv(p.y1), X(p.x1, p.y1), Y(p.x1, p.y1), uu(p.x1), vv(p.y1), MODE.ATLAS);
  }
  // Bends a straight part along a polyline. pts: flat xy list; u0..u1: the stretch of the part laid on it; w: width scale (number or f(t)).
  ribbon(name, pts, n, u0, u1, w = 1, flip = 1) {
    const p = this.parts[name], wf = typeof w === 'function'; let tot = 0, d = 0, px, py, qx, qy, pu, L = 0;
    for (let i = 1; i < n; i++) tot += Math.hypot(pts[i * 2] - pts[i * 2 - 2], pts[i * 2 + 1] - pts[i * 2 - 1]); if (tot < .01) return; const k = (u1 - u0) / tot, a0 = p.y0 * flip, a1 = p.y1 * flip;
    const row = (x, y, tx, ty, u, t) => { const s = wf ? w(t) : w, nx = -ty * s, ny = tx * s, ax = x + nx * a0, ay = y + ny * a0, bx = x + nx * a1, by = y + ny * a1, U = p.U + u * p.su; if (L++) this.quad(px, py, pu, p.V + p.y0 * p.sv, ax, ay, U, p.V + p.y0 * p.sv, qx, qy, pu, p.V + p.y1 * p.sv, bx, by, U, p.V + p.y1 * p.sv, MODE.ATLAS); px = ax; py = ay; qx = bx; qy = by; pu = U; };
    for (let i = 0; i < n; i++) {
      const a = Math.max(0, i - 1) * 2, b = Math.min(n - 1, i + 1) * 2, x = pts[i * 2], y = pts[i * 2 + 1]; let tx = pts[b] - pts[a], ty = pts[b + 1] - pts[a + 1]; const l = Math.hypot(tx, ty) || 1; tx /= l; ty /= l;
      if (i) d += Math.hypot(x - pts[i * 2 - 2], y - pts[i * 2 - 1]);
      if (!i && p.x0 < u0) { const e = (u0 - p.x0) / Math.max(.4, k) * (k > 1 ? 1 : 1); row(x - tx * e, y - ty * e, tx, ty, p.x0, 0); }
      row(x, y, tx, ty, u0 + d * k, d / tot);
      if (i === n - 1 && p.x1 > u1) { const e = p.x1 - u1; row(x + tx * e, y + ty * e, tx, ty, p.x1, 1); }
    }
  }
  // Warped cloth: f(u, v) returns a point for u, v in 0..1 over the box u0..u1, v0..v1 of the part.
  patch(name, nx, ny, box, f) {
    const p = this.parts[name], [a, b, c, d] = box, U = t => p.U + lerp(a, b, t) * p.su, V = t => p.V + lerp(c, d, t) * p.sv; let up = null;
    for (let j = 0; j <= ny; j++) { const r = []; for (let i = 0; i <= nx; i++) r.push(f(i / nx, j / ny)); if (up) for (let i = 0; i < nx; i++) { const q = [i / nx, (i + 1) / nx, (j - 1) / ny, j / ny]; this.quad(up[i][0], up[i][1], U(q[0]), V(q[2]), up[i + 1][0], up[i + 1][1], U(q[1]), V(q[2]), r[i][0], r[i][1], U(q[0]), V(q[3]), r[i + 1][0], r[i + 1][1], U(q[1]), V(q[3]), MODE.ATLAS); } up = r; }
  }
  // Live brush stroke. rows: flat [x, y, halfWidth, dryness, length] list.
  stroke(rows, n, seed, tone = 1) {
    let pax, pay, pbx, pby, ps, pd; for (let i = 0; i < n; i++) {
      const j = i * 5, a = Math.max(0, i - 1) * 5, b = Math.min(n - 1, i + 1) * 5; let tx = rows[b] - rows[a], ty = rows[b + 1] - rows[a + 1]; const l = Math.hypot(tx, ty) || 1, w = rows[j + 2]; tx *= w / l; ty *= w / l;
      const x = rows[j], y = rows[j + 1], ax = x + ty, ay = y - tx, bx = x - ty, by = y + tx, s = rows[j + 4], d = rows[j + 3];
      if (i) this.quad(pax, pay, ps, -1, ax, ay, s, -1, pbx, pby, ps, 1, bx, by, s, 1, MODE.STROKE, seed, pd, tone, d); pax = ax; pay = ay; pbx = bx; pby = by; ps = s; pd = d;
    }
  }
  box(x, y, w, h, ang, mode, e, p2, p3) { const c = Math.cos(ang * D2R), s = Math.sin(ang * D2R); this.quad(x - w * c + h * s, y - w * s - h * c, -1, -1, x + w * c + h * s, y + w * s - h * c, 1, -1, x - w * c - h * s, y - w * s + h * c, -1, 1, x + w * c - h * s, y + w * s + h * c, 1, 1, mode, e, p2, p3); }
  screenQuad(mode, e = 0, y0 = -1, y1 = 1, sx = 1) { const { x, y } = this.cam, w = this.halfW, a = y + y0 * this.halfH, b = y + y1 * this.halfH, o = x * .0004 * sx; this.quad(x - w, a, o, 0, x + w, a, o + sx, 0, x - w, b, o, 1, x + w, b, o + sx, 1, mode, e); }
  circle(x, y, r, red, a) { const al = this.alpha; this.alpha = a; const pg = this.pig; this.pig = red ? 1 : 0; let q = null; for (let i = 0; i <= 28; i++) { const t = i / 28 * TAU, c = Math.cos(t), s = Math.sin(t), n = [x + c * r, y + s * r, x + c * (r - 5), y + s * (r - 5)]; if (q) { this.quad(q[0], q[1], 0, 0, n[0], n[1], 0, 0, q[2], q[3], 0, 0, n[2], n[3], 0, 0, MODE.LINE); this.alpha = a * .3; this.quad(q[2], q[3], 0, 0, n[2], n[3], 0, 0, x, y, 0, 0, x, y, 0, 0, MODE.LINE); this.alpha = a; } q = n; } this.alpha = al; this.pig = pg; }
}
