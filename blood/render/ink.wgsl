// Every quad of a frame goes through this one shader, so a frame is one draw call in painter's order.
// Colours are sRGB-encoded values, blended as they are: the art was painted and tuned that way.

// Two neighbouring pixels of a 2x2 block always belong to the same quad, so the flat mode never splits a block.
diagnostic(off, derivative_uniformity);

struct Globals {
    view: vec4f, // clip position = paint position * view.xy + view.zw
    size: vec2f, // pixels
    negative: f32,
    time: f32,
    dawn: vec4f, // centre and radius of the hole in the negative, pixels
    pigments: array<vec4f, 11>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var atlas: texture_2d_array<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;
@group(0) @binding(3) var noise: texture_2d<f32>;
@group(0) @binding(4) var paper: texture_2d<f32>;
@group(0) @binding(5) var tile_sampler: sampler;

const PAPER = vec3f(0.941, 0.91, 0.839);
const NIGHT = vec3f(0.055, 0.05, 0.062);

const ATLAS = 0u;
const STROKE = 1u;
const DROP = 2u;
const BLOOM = 3u;
const MIST = 4u;
const SHEET = 5u;
const OUTLINE = 6u;
const GLINT = 8u;
const SMOKE = 9u;
const SPLAT = 10u;
const SHOCK = 11u;

// How much of the negative this pixel shows.
var<private> night: f32;

struct Varyings {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) params: vec4f,
    @location(2) at: vec2f,
    @location(3) @interpolate(flat) seed: f32,
    @location(4) @interpolate(flat) tag: vec4u,
}

@vertex
fn vertex(
    @location(0) at: vec2f,
    @location(1) uv: vec2f,
    @location(2) params: vec4f,
    @location(3) seed: f32,
    @location(4) tag: vec4u,
) -> Varyings {
    let clip = vec4f(at * globals.view.xy + globals.view.zw, 0.0, 1.0);
    return Varyings(clip, uv, params, at, seed, tag);
}

// 1 below `lo`, 0 above `hi`.
fn falling(lo: f32, hi: f32, x: f32) -> f32 {
    return 1.0 - smoothstep(lo, hi, x);
}

fn grain(p: vec2f) -> f32 {
    return textureSample(noise, tile_sampler, p).r;
}

// Size of a screen pixel, in units of `x`.
fn pixel_size(x: f32) -> f32 {
    return max(length(vec2f(dpdx(x), dpdy(x))), 1e-6);
}

// How much of the pixel lies inside an edge `distance` away.
fn coverage(distance: f32, pixel: f32) -> f32 {
    return clamp(distance / pixel + 0.5, 0.0, 1.0);
}

// Colour of a layer of ink and pigment over paper, premultiplied. Transmittance 1 lets all the paper through.
fn paint(ink: f32, pigment: f32, absorption: vec3f, alpha: f32) -> vec4f {
    var color = PAPER * ink * pow(vec3f(max(pigment, 0.003)), absorption);
    if night > 0.0 {
        // White ink on a black sheet, with the pigment glowing.
        let glow = PAPER * exp(-2.6 * absorption) * 1.12;
        var flash = mix(PAPER * 0.98, NIGHT, smoothstep(0.0, 1.0, ink));
        flash = mix(flash, glow, smoothstep(0.12, 0.75, 1.0 - pigment) * mix(0.35, 1.0, ink));
        color = mix(color, flash, night);
    }
    return vec4f(color * alpha, alpha);
}

// DirectX refuses a function whose `discard` is not followed by a `return`: "not all control paths return a value".
fn part(in: Varyings, absorption: vec3f) -> vec4f {
    // Two sharper looks at the part, each a quarter of a pixel off the centre: fine lines stay crisp when a part is drawn
    // small, without the staircase that a sharper mip level alone would give its edges.
    let aside = (dpdx(in.uv) + dpdy(in.uv)) * 0.25;
    let texel = (textureSampleBias(atlas, atlas_sampler, in.uv + aside, in.tag.z, -0.7)
        + textureSampleBias(atlas, atlas_sampler, in.uv - aside, in.tag.z, -0.7)) * 0.5;
    var alpha = texel.b;
    if alpha < 0.003 {
        discard;
        return vec4f(0.0);
    }
    var ink = min(1.0, texel.r / alpha);
    var pigment = min(1.0, texel.g / alpha);
    let to_pigment = in.params.y;
    if to_pigment > 0.0 {
        pigment = mix(pigment, mix(1.0, 0.05, 1.0 - ink), to_pigment);
        ink = mix(ink, 1.0, to_pigment);
    } else if to_pigment < 0.0 {
        ink = mix(ink, 1.0, -to_pigment);
        pigment = mix(pigment, 1.0, -to_pigment);
    }
    let dissolve = in.params.w;
    if dissolve > 0.0 {
        // The paint breaks up along the noise, with a wet dark rim where it is being eaten.
        let front = dissolve * 1.2;
        let n = grain(in.at * 0.0021) * 0.7 + grain(in.at * 0.009) * 0.3;
        ink *= 1.0 - falling(front - 0.02, front + 0.1, n) * 0.85;
        alpha *= smoothstep(front - 0.12, front - 0.02, n);
    }
    var color = paint(ink, pigment, absorption, alpha * in.params.x);
    let far = in.params.z;
    if far > 0.0 {
        let haze = mix(vec3f(0.63, 0.61, 0.57), vec3f(0.3), night);
        color = vec4f(mix(color.rgb, haze * color.a, far * 0.42), color.a);
    }
    return color;
}

fn stroke(in: Varyings, absorption: vec3f) -> vec4f {
    let s = in.uv.x;
    let v = in.uv.y;
    let seed = in.seed;
    let bristles = grain(vec2f(v * 0.21 + seed, s * 0.00042 + seed)) * 0.5
        + grain(vec2f(v * 0.62 + seed * 1.7, s * 0.0011)) * 0.32
        + grain(in.at * 0.006) * 0.18;
    let side = abs(v);
    let edge = 1.0 - 0.1 * grain(vec2f(s * 0.004, seed + step(0.0, v) * 0.5));
    let pixel = pixel_size(v);
    var alpha = coverage(edge - side, pixel);
    // The edges dry first. A stroke a few pixels wide has no room for that: it would only turn into a staircase.
    let dry = in.params.z + smoothstep(0.62, 1.0, side) * 0.28 * falling(0.2, 0.7, pixel);
    let blur = min(pixel, 1.0) * 0.16;
    alpha *= smoothstep(dry - 0.09 - blur, dry + 0.05 + blur, bristles * 1.02 + 0.02) * in.params.x;
    let tone = 0.82 + 0.35 * (grain(vec2f(v * 0.3 + seed * 3.0, s * 0.0006)) - 0.5);
    if in.params.y > 0.5 {
        return paint(1.0, exp(-2.6 * tone), absorption, alpha);
    }
    return paint(exp(-2.4 * tone * in.params.w), 1.0, absorption, alpha);
}

fn drop(in: Varyings, absorption: vec3f) -> vec4f {
    let taper = mix(1.0, 0.06, falling(-1.0, 0.45, in.uv.x) * in.params.z);
    let d = length(vec2f(in.uv.x, in.uv.y / taper));
    let alpha = coverage(1.0 - d, pixel_size(d)) * in.params.x;
    // The light a wet drop catches near its head.
    let light = in.params.w * falling(0.1, 0.24, length((in.uv - vec2f(0.4, -0.34)) * vec2f(0.6, 1.0)));
    if in.params.y > 0.5 {
        return paint(1.0, mix(0.055, 0.8, light), absorption, alpha);
    }
    if in.params.y < 0.0 {
        return paint(1.0, 1.0, absorption, alpha);
    }
    return paint(mix(0.07, 0.75, light), 1.0, absorption, alpha);
}

fn bloom(in: Varyings, absorption: vec3f) -> vec4f {
    let q = in.uv;
    let seed = in.seed;
    let ragged = (grain(q * 0.13 + seed) - 0.5) * 0.42
        + (grain(q * 0.42 + seed * 2.0) - 0.5) * 0.12
        + (grain(q * 1.7 + seed) - 0.5) * 0.05;
    let inside = in.params.z - length(q) - ragged;
    if inside < 0.0 {
        discard;
        return vec4f(0.0);
    }
    // Pigment pools at the drying front.
    let density = (0.32 * smoothstep(0.0, 0.02, inside) * (0.55 + 0.9 * grain(q * 0.3 + seed * 4.0))
        + 0.75 * exp(-inside * 26.0)
        + 0.2 * exp(-inside * 7.0)) * in.params.w;
    let alpha = (1.0 - exp(-density * 2.3)) * in.params.x * smoothstep(0.0, 0.012, inside);
    if in.params.y > 0.5 {
        return paint(1.0, 0.05, absorption, alpha);
    }
    return paint(0.05, 1.0, absorption, alpha);
}

// How far inside a four-pointed star, whose rays are `reach` long and `width` wide at the centre.
fn star(q: vec2f, reach: f32, width: f32) -> f32 {
    let p = abs(q);
    let taper = max(1.0 - p / max(reach, 1e-3), vec2f(0.0));
    let rays = width * taper * taper - p.yx;
    return max(rays.x, rays.y);
}

fn glint(in: Varyings, absorption: vec3f) -> vec4f {
    let q = in.uv;
    let age = in.params.z;
    // Snaps open, then its rays draw back in.
    let open = 1.0 - pow(1.0 - min(age / 0.25, 1.0), 3.0);
    let size = open * falling(0.3, 1.0, age);
    let diagonal = vec2f(q.x + q.y, q.y - q.x) * 0.7071;
    let rim = max(star(q, size, 0.25 * size), star(diagonal, 0.55 * size, 0.18 * size));
    let light = max(star(q, 0.88 * size, 0.2 * size), star(diagonal, 0.46 * size, 0.13 * size));
    // Past the tip of a ray the distance is 0 along its axis, which must not count as half a pixel.
    let edge = clamp(rim / pixel_size(rim), 0.0, 1.0);
    let lit = clamp(light / pixel_size(light), 0.0, 1.0);
    let halo = 0.4 * size * pow(max(1.0 - length(q) / 0.6, 0.0), 2.0);
    let around = paint(1.0, 0.055, absorption, max(edge, halo));
    let core = paint(1.0, 1.0, absorption, lit);
    return (core + around * (1.0 - core.a)) * in.params.x;
}

fn smoke(in: Varyings, absorption: vec3f) -> vec4f {
    let r = length(in.uv);
    if r > 1.0 {
        discard;
        return vec4f(0.0);
    }
    let age = in.params.z;
    let seed = in.seed;
    // The billow turns on itself as it ages: the noise is read through another, slower noise.
    let slow = in.uv * 0.055 + seed;
    let bend = vec2f(grain(slow + vec2f(0.0, age * 0.03)), grain(slow + vec2f(0.37, 0.61 - age * 0.03))) - 0.5;
    let q = in.uv + bend * (0.5 + 0.9 * age);
    let billow = grain(q * 0.1 + seed * 1.7) * 0.62 + grain(q * 0.27 - bend * 0.1 + seed) * 0.38;
    // Eaten from its rim and through its thin parts.
    let inside = (1.0 - r) * 1.15 + (billow - 0.5) * 0.95 - 0.16 - age * 0.62;
    if inside < 0.0 {
        discard;
        return vec4f(0.0);
    }
    let body = smoothstep(0.0, 0.05 + 0.4 * age, inside) * falling(0.72, 1.0, r);
    let folds = 0.5 + 0.7 * grain(q * 0.2 + bend * 0.25 + seed * 3.0);
    let density = in.params.w * (folds + 0.5 * exp(-inside * 14.0) * (1.0 - age));
    let alpha = (1.0 - exp(-density * 2.2)) * body * in.params.x;
    if in.params.y > 0.5 {
        return paint(1.0, 0.055, absorption, alpha);
    }
    return paint(0.09, 1.0, absorption, alpha);
}

fn hash(n: f32) -> f32 {
    return fract(sin(n * 91.345 + 4.7) * 47453.5453);
}

// Union of two shapes that flow into each other, as liquids do.
fn merge(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn splat(in: Varyings, absorption: vec3f) -> vec4f {
    let open = in.params.z;
    let dried = in.params.w;
    let q = in.uv;
    let r = length(q);
    if r > 1.05 {
        discard;
        return vec4f(0.0);
    }
    const ARMS = 13.0;
    let turn = (atan2(q.y, q.x) / 6.2831853 + 0.5) * ARMS;
    let ragged = (grain(q * 0.07 + in.seed) - 0.5) * 0.3 + (grain(q * 0.2 + in.seed) - 0.5) * 0.07;
    var d = r - (0.33 + ragged) * open;
    // Only the arm of this sector and its two neighbours can reach the pixel.
    for (var i = -1.0; i <= 1.0; i += 1.0) {
        let cell = floor(turn) + i;
        let id = cell - floor(cell / ARMS) * ARMS + in.seed * 17.0;
        // Most arms stay short, a few fly far.
        let chance = hash(id);
        let long = (0.34 + 0.6 * chance * chance * chance + 0.1 * hash(id + 3.1)) * open;
        let toward = ((cell + 0.5 + (hash(id + 7.7) - 0.5) * 0.7) / ARMS - 0.5) * 6.2831853;
        let axis = vec2f(cos(toward), sin(toward));
        let along = dot(q, axis);
        let across = abs(dot(q, vec2f(-axis.y, axis.x)));
        let size = hash(id + 1.3);
        let bead = (0.01 + 0.04 * size * size) * open;
        // A neck that thins toward the bead it feeds, and lets go of it as the splash dries.
        let neck = mix(0.08, 0.005, pow(clamp(along / max(long, 0.01), 0.0, 1.0), 0.7)) * (1.0 - dried * 0.8);
        let arm = max(across - neck, max(along - long, -along));
        d = merge(d, arm, 0.07);
        d = merge(d, length(q - axis * long) - bead, 0.02);
    }
    var alpha = coverage(-d, pixel_size(d));
    let n = grain(q * 0.16 + in.seed * 2.0) * 0.65 + grain(q * 0.7 + in.seed) * 0.35;
    let front = dried * 1.2;
    alpha *= smoothstep(front - 0.12, front - 0.02, n) * in.params.x;
    // Pools darker at the rim, and catches the light while it is wet.
    let pool = exp(d * 22.0);
    let light = falling(0.0, 0.05, abs(length(q + vec2f(0.03, 0.05)) - 0.2 * open)) * smoothstep(0.62, 0.8, n)
        * falling(0.05, 0.35, dried) * 0.7;
    if in.params.y > 0.5 {
        return paint(1.0, mix(mix(0.11, 0.045, pool), 0.75, light), absorption, alpha);
    }
    return paint(mix(mix(0.14, 0.05, pool), 0.7, light), 1.0, absorption, alpha);
}

fn shock(in: Varyings, absorption: vec3f) -> vec4f {
    let r = length(in.uv);
    if r > 1.0 {
        discard;
        return vec4f(0.0);
    }
    let age = in.params.z;
    let way = in.uv / max(r, 1e-3);
    let ahead = 0.5 + 0.5 * way.x;
    let pixel = pixel_size(r);
    // Under a pixel and a half the front gets lighter instead of thinner, or it would fall between pixels.
    let wanted = in.params.w * mix(0.12, 1.0, ahead * ahead) * (1.0 - 0.75 * age);
    let thick = max(wanted, 1.5 * pixel);
    let edge = 0.99 - 0.04 * grain(way * 0.045 + in.seed);
    let depth = (edge - r) / max(thick, 1e-3);
    if depth < -0.2 || depth > 1.0 {
        discard;
        return vec4f(0.0);
    }
    // Bristles run along the front, and it breaks up from behind.
    let bristles = grain(vec2f(depth * 0.16, 0.0) + way * 0.05 + in.seed) * 0.6
        + grain(vec2f(depth * 0.4, 0.3) + way * 0.16 + in.seed * 2.0) * 0.4;
    let dry = age * 0.95 + depth * 0.6 - 0.16;
    let alpha = coverage(edge - r, pixel) * smoothstep(dry - 0.08, dry + 0.05, bristles) * (wanted / thick)
        * falling(0.75, 1.0, age) * smoothstep(0.0, 0.5, ahead + 0.35 - 0.5 * age) * in.params.x;
    if in.params.y > 0.5 {
        return paint(1.0, 0.06, absorption, alpha);
    }
    if in.params.y < 0.0 {
        return paint(1.0, 1.0, absorption, alpha);
    }
    return paint(0.09, 1.0, absorption, alpha);
}

fn mist(in: Varyings, absorption: vec3f) -> vec4f {
    let q = in.uv;
    let n = grain(q * vec2f(0.35, 0.9) + vec2f(globals.time * 0.0035, 0.0) + in.seed) * 0.6
        + grain(q * vec2f(0.8, 2.1) - vec2f(globals.time * 0.006, 0.3) + in.seed) * 0.4;
    let band = smoothstep(0.0, 0.35, q.y) * falling(0.6, 1.0, q.y);
    return paint(1.0, 1.0, absorption, smoothstep(0.38, 0.85, n) * band * in.params.x);
}

fn capsule(in: Varyings) -> vec4f {
    let d = length(vec2f(max(abs(in.uv.x) - in.seed, 0.0), in.uv.y));
    let pixel = pixel_size(d);
    var alpha = coverage(1.0 - d, pixel);
    if in.tag.x == OUTLINE {
        alpha *= mix(0.28, 1.0, clamp((d - 1.0) / pixel + 3.0, 0.0, 1.0));
    }
    alpha *= in.params.x;
    return vec4f(in.params.yzw * alpha, alpha);
}

// The paper comes back through the negative as a stain does: from one point, with a ragged front.
fn negative_at(at: vec2f) -> f32 {
    if globals.negative <= 0.0 || globals.dawn.z <= 0.0 {
        return globals.negative;
    }
    let p = (at - globals.dawn.xy) / globals.size.y;
    let front = globals.dawn.z / globals.size.y;
    // The ragged part moves the front by less than a quarter. Away from it there is nothing to read.
    let far = length(p);
    if far * 0.76 > front + 0.004 {
        return globals.negative;
    }
    if far * 1.24 < front - 0.002 {
        return 0.0;
    }
    // Read from blurred levels: the finest grain would leave islands ahead of the front.
    let ragged = (textureSampleLevel(noise, tile_sampler, p * 0.35 + 0.37, 3.5).r - 0.5) * 0.42
        + (textureSampleLevel(noise, tile_sampler, p * 1.3 + 0.61, 2.0).r - 0.5) * 0.05;
    return globals.negative * smoothstep(-0.002, 0.004, far * (1.0 + ragged) - front);
}

// Painted parts alone. They cover most of the screen, and a shader without the effects runs on twice as many pixels at once.
@fragment
fn fragment_part(in: Varyings) -> @location(0) vec4f {
    night = negative_at(in.clip.xy);
    return part(in, globals.pigments[in.tag.y].rgb);
}

// The two effects with the longest code, kept out of the way of the mist and the strokes.
@fragment
fn fragment_cloud(in: Varyings) -> @location(0) vec4f {
    night = negative_at(in.clip.xy);
    let absorption = globals.pigments[in.tag.y].rgb;
    if in.tag.x == SPLAT {
        return splat(in, absorption);
    }
    return smoke(in, absorption);
}

// Everything else.
@fragment
fn fragment(in: Varyings) -> @location(0) vec4f {
    night = negative_at(in.clip.xy);
    let absorption = globals.pigments[in.tag.y].rgb;
    switch in.tag.x {
        case STROKE: { return stroke(in, absorption); }
        case DROP: { return drop(in, absorption); }
        case BLOOM: { return bloom(in, absorption); }
        case GLINT: { return glint(in, absorption); }
        case SHOCK: { return shock(in, absorption); }
        case MIST: { return mist(in, absorption); }
        case SHEET: { return paint(1.0, 1.0, absorption, in.params.x); }
        default: { return capsule(in); }
    }
}

@vertex
fn sheet_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// The grain of the sheet and a soft vignette, laid over the finished frame.
// The blend state computes 2 * colour * frame, so 0.5 leaves the frame unchanged.
@fragment
fn sheet_fragment(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let u = at.xy / globals.size;
    let from_center = (at.xy - globals.size * 0.5) / globals.size.y;
    let tooth = textureSampleLevel(paper, tile_sampler, from_center * vec2f(0.5625, 1.0) + 0.5, 0.0).r;
    let e = u * 2.0 - 1.0;
    let vignette = 1.0 - 0.09 * pow(dot(e, e) * 0.5, 1.4);
    return vec4f(vec3f((0.86 + tooth * 0.28) * vignette * 0.5), 1.0);
}
