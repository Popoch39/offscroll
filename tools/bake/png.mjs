// The smallest PNG writer that will do: 8-bit RGB, one filter per row.
import { crc32, deflateSync } from 'node:zlib';

function chunk(type, data) {
  const out = Buffer.alloc(data.length + 12); out.writeUInt32BE(data.length, 0); out.write(type, 4, 'latin1'); data.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, data.length + 8)), data.length + 8); return out;
}

export function encodePng(w, h, rgb) {
  const stride = w * 3, raw = Buffer.alloc((stride + 1) * h);
  for (let y = 0; y < h; y++) {
    // Paint varies slowly down the page, so the difference with the row above packs best. The first row has none.
    const o = y * (stride + 1), s = y * stride; raw[o] = y ? 2 : 0;
    for (let x = 0; x < stride; x++) raw[o + 1 + x] = y ? rgb[s + x] - rgb[s + x - stride] : rgb[s + x];
  }
  const head = Buffer.alloc(13); head.writeUInt32BE(w, 0); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}
