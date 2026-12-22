// Halves a mip level: each texel is the average of the four above it.

@group(0) @binding(0) var source: texture_2d<f32>;

@vertex
fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy) * 2;
    let last = vec2i(textureDimensions(source)) - 1;
    return 0.25 * (textureLoad(source, min(p, last), 0)
        + textureLoad(source, min(p + vec2i(1, 0), last), 0)
        + textureLoad(source, min(p + vec2i(0, 1), last), 0)
        + textureLoad(source, min(p + vec2i(1, 1), last), 0));
}
