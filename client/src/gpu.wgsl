// The CPU canvas's sampling, per pixel. Blending is left to the pipelines.
@group(0) @binding(0) var<uniform> screen: vec4<f32>;
@group(1) @binding(0) var sheet: texture_2d_array<f32>;

struct Quad {
    @location(0) bounds: vec4<u32>,
    @location(1) dst: vec4<f32>,
    @location(2) src: vec4<f32>,
    @location(3) turn: vec4<f32>,
    @location(4) tint: vec4<u32>,
    // The page is in the bits from 8 up.
    @location(5) mode: u32,
    // The texture's left, top, width and height on its page.
    @location(6) area: vec4<u32>,
}
struct Varying {
    @builtin(position) at: vec4<f32>,
    @location(0) @interpolate(flat) dst: vec4<f32>,
    @location(1) @interpolate(flat) src: vec4<f32>,
    @location(2) @interpolate(flat) turn: vec4<f32>,
    @location(3) @interpolate(flat) tint: vec4<u32>,
    @location(4) @interpolate(flat) mode: u32,
    @location(5) @interpolate(flat) area: vec4<u32>,
}

@vertex
fn vertex(@builtin(vertex_index) i: u32, q: Quad) -> Varying {
    var corners = array<vec2<u32>, 6>(vec2(0u, 0u), vec2(1u, 0u), vec2(0u, 1u), vec2(0u, 1u), vec2(1u, 0u), vec2(1u, 1u));
    let c = corners[i];
    let x = f32(select(q.bounds.x, q.bounds.z, c.x == 1u));
    let y = f32(select(q.bounds.y, q.bounds.w, c.y == 1u));
    var out: Varying;
    out.at = vec4(x / screen.x * 2.0 - 1.0, 1.0 - y / screen.y * 2.0, 0.0, 1.0);
    out.dst = q.dst;
    out.src = q.src;
    out.turn = q.turn;
    out.tint = q.tint;
    out.mode = q.mode;
    out.area = q.area;
    return out;
}

fn texel(v: Varying, x: u32, y: u32) -> vec4<f32> {
    let size = v.area.zw;
    // RTTEX rows start at the bottom.
    let at = vec2(min(x, size.x - 1u), size.y - 1u - min(y, size.y - 1u));
    let color = floor(textureLoad(sheet, v.area.xy + at, v.mode >> 8u, 0) * 255.0 + 0.5);
    if (v.mode & 16u) != 0u {
        return vec4(floor(color.rgb * color.a / 255.0 + 0.5), color.a);
    }
    return color;
}

fn tinted(color: vec4<f32>, tint: vec4<u32>) -> vec4<f32> {
    return vec4<f32>((vec4<u32>(color) * tint + 127u) / 255u) / 255.0;
}

@fragment
fn fragment(v: Varying) -> @location(0) vec4<f32> {
    let kind = v.mode & 7u;
    if kind == 5u {
        // The layer holds premultiplied colour and coverage, pixel for pixel with the frame.
        let under = textureLoad(sheet, vec2<u32>(v.at.xy), 0u, 0);
        if under.a == 0.0 {
            discard;
        }
        let color = vec4(under.rgb / under.a, 1.0);
        let changed = vec3(dot(v.dst, color), dot(v.src, color), dot(v.turn, color));
        return vec4(clamp(changed, vec3(0.0), vec3(1.0)), under.a * f32(v.tint.a) / 255.0);
    }
    if kind == 0u {
        return vec4<f32>(v.tint) / 255.0;
    }
    let flipped = (v.mode & 8u) != 0u;
    let dst = v.dst;
    let src = v.src;
    if kind == 4u {
        let d = v.at.xy - v.turn.zw;
        var u = (v.turn.z + v.turn.y * d.x + v.turn.x * d.y - dst.x) / dst.z;
        let t = (v.turn.w - v.turn.x * d.x + v.turn.y * d.y - dst.y) / dst.w;
        if u < 0.0 || u >= 1.0 || t < 0.0 || t >= 1.0 {
            discard;
        }
        if flipped {
            u = 1.0 - u;
        }
        let sx = clamp(floor(src.x + u * src.z - 0.5 + 0.5), src.x, src.x + src.z - 1.0);
        let sy = clamp(floor(src.y + t * src.w - 0.5 + 0.5), src.y, src.y + src.w - 1.0);
        let size = v.area.zw;
        if u32(sx) >= size.x || u32(sy) >= size.y {
            discard;
        }
        return tinted(texel(v, u32(sx), u32(sy)), v.tint);
    }
    var u = (v.at.x - dst.x) / dst.z;
    if flipped {
        u = 1.0 - u;
    }
    let sx = clamp(src.x + u * src.z - 0.5, src.x, max(src.x + src.z - 1.0, src.x));
    let sy = clamp(src.y + ((v.at.y - dst.y) / dst.w) * src.w - 0.5, src.y, max(src.y + src.w - 1.0, src.y));
    if kind == 1u {
        // GPU division is inexact: a sample that lands on a tie must still round up.
        return tinted(texel(v, u32(floor(sx + 0.501)), u32(floor(sy + 0.501))), v.tint);
    }
    var a = texel(v, u32(floor(sx)), u32(floor(sy)));
    var b = texel(v, u32(ceil(sx)), u32(floor(sy)));
    var c = texel(v, u32(floor(sx)), u32(ceil(sy)));
    var d = texel(v, u32(ceil(sx)), u32(ceil(sy)));
    if kind == 3u {
        a = vec4(floor(a.rgb * a.a / 255.0 + 0.5), a.a);
        b = vec4(floor(b.rgb * b.a / 255.0 + 0.5), b.a);
        c = vec4(floor(c.rgb * c.a / 255.0 + 0.5), c.a);
        d = vec4(floor(d.rgb * d.a / 255.0 + 0.5), d.a);
    }
    let fx = fract(sx);
    let fy = fract(sy);
    let value = (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy;
    return tinted(floor(value + 0.5), v.tint);
}
