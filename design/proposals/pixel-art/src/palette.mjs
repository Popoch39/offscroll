import { mat } from './engine.mjs';
// Every ramp shifts hue as it lightens: shadows lean violet, lights lean yellow or mint.
export const MATS = {
  // Pell
  skin: mat(['#4a1a34', '#7d3038', '#b0533f', '#d9804f', '#f3b074'], { line: '#2e0f2b', rim: '#ffe2a8', gain: 1.0, off: 0.07 }),
  hair: mat(['#17123a', '#251d57', '#3b3480', '#5a5bb0', '#8f9be0'], { line: '#0d0a26', rim: '#ff9fb0', gain: 0.82, spec: 0.35, shin: 14 }),
  white: mat(['#4a4f8c', '#7d8cc4', '#b3c7e6', '#e4f0f7', '#ffffff'], { line: '#23214f', rim: '#fff3c9', gain: 1.12 }),
  teal: mat(['#0c2f5c', '#0e5a86', '#159aa8', '#3fcfb8', '#a6f5cf'], { line: '#0a1838', rim: '#fff3c9' }),
  pink: mat(['#5a1055', '#9c1b62', '#e0306f', '#ff6a80', '#ffb3a3'], { line: '#360a3c', rim: '#ffe9b8', gain: 1.08 }),
  navy: mat(['#131338', '#1e2354', '#2f3c7d', '#4a62a8', '#7a9ad4'], { line: '#0a0a24', rim: '#ff9fb0', gain: 0.85 }),
  wrap: mat(['#5b4468', '#93748a', '#c9a99a', '#efd9b4', '#fff6d6'], { line: '#2f1c3c', rim: '#ffffff' }),
  wood: mat(['#3a1830', '#6b2f33', '#a35a38', '#d8934a', '#f7cf7c'], { line: '#210c22', rim: '#fff3c9' }),
  // Kite sail, drawn in flat paper tones that still take light
  sailA: mat(['#0f4a80', '#1277a0', '#1fb0bd', '#5fe0c6', '#b9fbd8'], { line: '#0a1838', rim: '#ffffff', gain: 0.74 }),
  sailB: mat(['#6d78b8', '#9fb2dc', '#d2e2f2', '#f6fbff', '#ffffff'], { line: '#23214f', rim: '#ffffff', gain: 0.92 }),
  sailC: mat(['#7a1560', '#b8226a', '#ee3f78', '#ff7a8a', '#ffb9a8'], { line: '#360a3c', rim: '#ffffff', gain: 0.74 }),
  sailD: mat(['#131338', '#1e2354', '#2b3570', '#3f5398', '#5f7cc0'], { line: '#0a0a24' }),
  // Face paint-ins
  eyeW: mat(['#c9d6ee', '#ffffff'], { flat: false, prio: 3, line: '#23214f' }),
  iris: mat(['#0f9fae', '#4df0c4'], { prio: 3, line: '#0a1838' }),
  eyeY: mat(['#e08a1e', '#ffd34d', '#fff6b0'], { prio: 3, line: '#130920' }),
  ink: mat(['#1a0d2e'], { flat: true, prio: 3 }),
  glint: mat(['#ffffff'], { flat: true, prio: 6 }),
  tooth: mat(['#fffaf0'], { flat: true, prio: 3 }),
  mouth: mat(['#7a1440'], { flat: true, prio: 3 }),
  paint: mat(['#c02468', '#e0306f', '#ff6a80'], { prio: 1.5 }),
  brow: mat(['#17123a', '#251d57'], { prio: 3 }),
  // Bourdon
  fur: mat(['#1f0f2b', '#3b1a38', '#602c42', '#8c4a48', '#b8745a', '#e0a878'], { line: '#130920', rim: '#ffc46b', gain: 0.84 }),
  furD: mat(['#170b24', '#2b132f', '#46203b', '#683340', '#8f5049'], { line: '#0f0719', rim: '#ffb060', gain: 0.95 }),
  muzzle: mat(['#4d2c4c', '#855663', '#bb8a80', '#e3bd9d', '#fae5c0'], { line: '#2a1432', rim: '#fff0c0' }),
  nose: mat(['#1d0f2a', '#3a2040', '#5e3a58', '#8b6278'], { line: '#130920', spec: 0.5, shin: 18 }),
  horn: mat(['#3c2a50', '#6e5670', '#a88e8c', '#dcc7a4', '#fff2cc'], { line: '#1f122f', rim: '#ffe2a0', spec: 0.25, shin: 12 }),
  bell: mat(['#33122f', '#6a2430', '#a54a26', '#dd8a26', '#ffc84a', '#fff3a6'], { line: '#1e0a22', rim: '#fff3a6', spec: 0.55, shin: 26, gain: 0.72, metal: 0.17 }),
  bellIn: mat(['#1b0a22', '#33122f', '#57202f', '#7d3a2a'], { line: '#120618' }),
  bellHot: mat(['#57202f', '#a5342a', '#e8641e', '#ffa02e', '#ffe066'], { line: '#33122f', off: 0.24 }),
  patina: mat(['#12304a', '#1d5a62', '#3a9280', '#7ccf9d', '#c8f5bd'], { line: '#1e0a22', rim: '#e8ffd0', spec: 0.3 }),
  red: mat(['#3a0b2e', '#6e1232', '#a8202f', '#dc4530', '#ff8748'], { line: '#22061f', rim: '#ffd27a' }),
  saffron: mat(['#6b2430', '#a84a22', '#e08a1e', '#ffc23c', '#ffec8a'], { line: '#3a0b2e', rim: '#fff6c0' }),
  cream: mat(['#5b4468', '#93748a', '#c9a99a', '#efd9b4', '#fff6d6'], { line: '#2f1c3c', rim: '#ffffff' }),
  hoof: mat(['#150b22', '#2a1a38', '#4a3454', '#766079'], { line: '#0d0618', rim: '#ffc46b', spec: 0.4 }),
  glow: mat(['#ff9a2e', '#ffe066', '#fffbd0'], { prio: 2.5, gain: 1.6, noLine: true }),
  rope: mat(['#4a2338', '#85503e', '#c08a52', '#ecc983'], { line: '#2a1028', rim: '#fff3c9', gain: 1.25, off: 0.08 }),
};
