struct Globals {
    size: vec2<f32>,
    time: f32,
    scale: f32,
    cover: f32,
    aspect: f32,
    spare_b: f32,
    spare_c: f32,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var photo: texture_2d<f32>;
@group(0) @binding(2) var smooth_sampler: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) shape: vec4<f32>,
}

struct Varying {
    @builtin(position) position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) half: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) shape: vec4<f32>,
    @location(4) pixel: vec2<f32>,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32, instance: Instance) -> Varying {
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u)) * 2.0 - 1.0;
    let half = instance.rect.zw * 0.5;
    let centre = instance.rect.xy + half;
    let local = corner * (half + instance.shape.z);
    let pixel = centre + local;
    var out: Varying;
    let ndc = pixel / globals.size * 2.0 - 1.0;
    out.position = vec4<f32>(ndc.x, -ndc.y, 0.0, 1.0);
    out.local = local;
    out.half = half;
    out.color = instance.color;
    out.shape = instance.shape;
    out.pixel = pixel;
    return out;
}

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

fn box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + r;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn note(in: Varying) -> vec4<f32> {
    let radius = min(in.shape.y, min(in.half.x, in.half.y));
    let d = box(in.local, in.half, radius);
    let inside = clamp(0.5 - d, 0.0, 1.0);
    let live = in.shape.w;
    let across = in.local.x / in.half.x;
    let shine = 0.72 + 0.28 * (1.0 - across * across);
    let rim = exp(-abs(d) * 0.55 / globals.scale) * 0.55;
    let core = in.color.rgb * shine + vec3<f32>(rim) * (0.5 + live * 0.5);
    let reach = in.shape.z;
    let fall = clamp(1.0 - max(d, 0.0) / reach, 0.0, 1.0);
    let halo = fall * fall * fall * (0.22 + 0.5 * live) * (1.0 - inside);
    let alpha = in.color.a;
    return vec4<f32>((core * inside + in.color.rgb * halo) * alpha, inside * alpha * 0.96);
}

fn spark(in: Varying) -> vec4<f32> {
    let r = length(in.local) / (in.half.x + in.shape.z);
    let fall = clamp(1.0 - r, 0.0, 1.0);
    let light = pow(fall, 3.0) + pow(fall, 14.0) * 2.0;
    let color = mix(in.color.rgb, vec3<f32>(1.0), pow(fall, 8.0));
    return vec4<f32>(color * light * in.color.a, 0.0);
}

fn beam(in: Varying) -> vec4<f32> {
    let up = clamp((in.half.y - in.local.y) / (2.0 * in.half.y), 0.0, 1.0);
    let x = in.local.x / (in.half.x + in.shape.z);
    let sway = 0.85 + 0.15 * sin(globals.time * 9.0 + in.pixel.x * 0.07);
    let light = exp(-x * x * (4.0 + 9.0 * up)) * pow(1.0 - up, 2.4) * sway;
    let flare = exp(-up * 26.0) * exp(-x * x * 5.0);
    let color = in.color.rgb * light * 0.75 + vec3<f32>(1.0) * flare * 0.85;
    return vec4<f32>(color * in.color.a, 0.0);
}

fn backdrop(in: Varying) -> vec4<f32> {
    let uv = in.pixel / globals.size;
    let horizon = pow(uv.y, 3.0);
    var color = vec3<f32>(0.012, 0.013, 0.019) + in.color.rgb * (0.012 + 0.075 * horizon);
    let cell = in.pixel / (46.0 * globals.scale) + vec2<f32>(0.0, globals.time * 0.10);
    let id = floor(cell);
    let seed = hash(id);
    let spot = fract(cell) - vec2<f32>(0.5) - (vec2<f32>(seed, hash(id + 7.0)) - 0.5) * 0.7;
    let twinkle = 0.5 + 0.5 * sin(globals.time * (0.6 + seed) + seed * 40.0);
    let dust = smoothstep(0.045, 0.0, length(spot)) * step(0.55, seed) * twinkle;
    color += (in.color.rgb * 0.5 + 0.25) * dust * 0.28;
    let grain = (hash(in.pixel + fract(globals.time) * 61.0) - 0.5) / 255.0;
    return vec4<f32>(color + grain, 1.0);
}

fn picture(in: Varying) -> vec4<f32> {
    let screen = globals.size.x / globals.size.y;
    var uv = in.pixel / globals.size - 0.5;
    if screen > globals.aspect {
        uv.y *= globals.aspect / screen;
    } else {
        uv.x *= screen / globals.aspect;
    }
    let c = textureSampleLevel(photo, smooth_sampler, uv + 0.5, 0.0);
    return vec4<f32>(c.rgb * c.a, 1.0);
}

fn paint(in: Varying) -> vec4<f32> {
    let kind = i32(in.shape.x);
    if kind == 0 {
        return note(in);
    }
    if kind == 1 {
        return spark(in);
    }
    if kind == 2 {
        return beam(in);
    }
    if kind == 3 {
        return backdrop(in);
    }
    if kind == 5 {
        return picture(in);
    }
    return vec4<f32>(in.color.rgb * in.color.a, in.color.a);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    let c = paint(in);
    if globals.cover < 0.5 {
        return c;
    }
    let light = clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let peak = max(light.r, max(light.g, light.b));
    return vec4<f32>(light, clamp(max(c.a, peak), 0.0, 1.0));
}
