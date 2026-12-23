'use strict';
// Paints and packs what these scenes need: Kawara, his two opponents and the stage.
const K_PIGMENTS = ['indigo', 'cinnabar', 'malachite', 'gold', 'plum', 'moss', 'rust', 'slate'];
const kPigments = (R, k = 'indigo') => R.setPigments(['cinnabar', 'malachite', 'cinnabar', k]);
async function loadKawara(canvas, onProgress = () => {}, silhouette = false) {
  const R = new Renderer(canvas), parts = [...ZIBEL_PARTS, ...GHANTA_PARTS, ...WORLD_PARTS, ...KAWARA_PARTS]; let mark = performance.now();
  for (let i = 0; i < parts.length; i++) { parts[i].img = bakePart(parts[i]); if (performance.now() - mark > 24) { onProgress((i + 1) / parts.length); await new Promise(r => setTimeout(r)); mark = performance.now(); } }
  if (silhouette) for (const p of parts) { const x = p.img.getContext('2d'), im = x.getImageData(0, 0, p.img.width, p.img.height); for (let i = 0; i < im.data.length; i += 4) im.data[i] = 0; x.putImageData(im, 0, 0); }
  R.pack(parts); kPigments(R); onProgress(1); return R;
}
