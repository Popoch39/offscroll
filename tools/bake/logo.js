'use strict';
// The Offscroll logo as one part of the atlas: the letters in ink, the stroke that leaves them in pigment.
// The outlines come from design/brand, where `node src/build.mjs logos` writes them.

const LOGO_PARTS = (() => {
  const { box: [left, top, width, height], paths } = LOGO_PATHS.stacked, W = 1000, k = W / width, H = Math.ceil(height * k);
  const fill = (P, data) => {
    const c = document.createElement('canvas'); c.width = P.W; c.height = P.H; const g = c.getContext('2d');
    g.setTransform(P.s * k, 0, 0, P.s * k, P.tx - left * k * P.s, P.ty - top * k * P.s); g.fill(new Path2D(data));
    const d = g.getImageData(0, 0, P.W, P.H).data; return i => d[i * 4 + 3] / 255;
  };
  const draw = P => { const ink = fill(P, paths.ink), red = fill(P, paths.red); for (let i = 0; i < P.K.length; i++) { P.K[i] = 1.7 * ink(i); P.V[i] = 1.15 * red(i); } };
  return [{ name: 'logo', ch: 'V', s: 1.4, x0: -4, y0: -4, x1: W + 4, y1: H + 4, draw }];
})();
