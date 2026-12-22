// Every quad of a frame goes through this one shader, so a frame is one draw call in painter's order.
// Colours are sRGB-encoded values, blended as they are: the art was painted and tuned that way.

// Two neighbouring pixels of a 2x2 block always belong to the same quad, so the flat mode never splits a block.
diagnostic(off, derivative_uniformity);

struct Globals {
    view: vec4f, // clip position = paint position * view.xy + view.zw
    size: vec2f, // pixels
    negative: f32,
    time: f32,
    pigments: array<vec4f, 8>,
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
    if globals.negative > 0.0 {
        // White ink on a black sheet, with the pigment glowing.
        let glow = PAPER * exp(-2.6 * absorption) * 1.12;
        var flash = mix(PAPER * 0.98, NIGHT, smoothstep(0.0, 1.0, ink));
        flash = mix(flash, glow, smoothstep(0.12, 0.75, 1.0 - pigment) * mix(0.35, 1.0, ink));
        color = mix(color, flash, globals.negative);
    }
    return vec4f(color * alpha, alpha);
}

fn part(in: Varyings, absorption: vec3f) -> vec4f {
    // Two sharper looks at the part, each a quarter of a pixel off the centre: fine lines stay crisp when a part is drawn
    // small, without the staircase that a sharper mip level alone would give its edges.
    let aside = (dpdx(in.uv) + dpdy(in.uv)) * 0.25;
    let texel = (textureSampleBias(atlas, atlas_sampler, in.uv + aside, in.tag.z, -0.7)
        + textureSampleBias(atlas, atlas_sampler, in.uv - aside, in.tag.z, -0.7)) * 0.5;
    var alpha = texel.b;
    if alpha < 0.003 {
        discard;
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
        let haze = mix(vec3f(0.63, 0.61, 0.57), vec3f(0.3), globals.negative);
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
    var alpha = coverage(edge - side, pixel_size(v));
    let dry = in.params.z + smoothstep(0.62, 1.0, side) * 0.28;
    alpha *= smoothstep(dry - 0.09, dry + 0.05, bristles * 1.02 + 0.02) * in.params.x;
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
    if in.params.y > 0.5 {
        return paint(1.0, 0.055, absorption, alpha);
    }
    if in.params.y < 0.0 {
        return paint(1.0, 1.0, absorption, alpha);
    }
    return paint(0.07, 1.0, absorption, alpha);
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

@fragment
fn fragment(in: Varyings) -> @location(0) vec4f {
    let absorption = globals.pigments[in.tag.y].rgb;
    switch in.tag.x {
        case ATLAS: { return part(in, absorption); }
        case STROKE: { return stroke(in, absorption); }
        case DROP: { return drop(in, absorption); }
        case BLOOM: { return bloom(in, absorption); }
        case GLINT: { return glint(in, absorption); }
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
