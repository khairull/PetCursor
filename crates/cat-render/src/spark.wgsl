struct Spark {
    ab: vec4<f32>,
    color: vec4<f32>,
    shape: vec4<f32>,
};

struct View {
    rect: vec4<f32>, // origin_x, origin_y, width, height
};

@group(0) @binding(0) var<storage, read> sparks: array<Spark>;
@group(0) @binding(1) var<uniform> view: View;

struct VertOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) p: vec2<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
    @location(2) @interpolate(flat) ab: vec4<f32>,
    @location(3) @interpolate(flat) shape: vec4<f32>,
};

@vertex
fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> VertOut {
    let q = sparks[i];
    let a = q.ab.xy;
    let b = q.ab.zw;
    let diff = b - a;
    let l = length(diff);
    let d = select(vec2<f32>(1.0, 0.0), diff / l, l > 0.001);
    let r = max(q.shape.x, q.shape.y);
    let pad = select(r * 1.65 + 2.5, r * 4.2 + 3.5, q.shape.z == 0.0);
    let cx = select(-1.0, 1.0, (v & 1u) != 0u);
    let cy = select(-1.0, 1.0, (v & 2u) != 0u);
    let p = select(a, b, cx > 0.0) + d * cx * pad + vec2<f32>(-d.y, d.x) * cy * pad;
    let ndc = (p - view.rect.xy) / view.rect.zw * 2.0 - 1.0;

    var o: VertOut;
    o.pos = vec4<f32>(ndc, 0.0, 1.0);
    o.p = p;
    o.color = q.color;
    o.ab = q.ab;
    o.shape = q.shape;
    return o;
}

@fragment
fn fs(in: VertOut) -> @location(0) vec4<f32> {
    let a = in.ab.xy;
    let b = in.ab.zw;
    let p = in.p;
    let aa = max(length(fwidth(p)) * 0.65, 0.25);
    let r = in.shape.x;
    let A = in.color.a;
    let col = in.color.rgb;
    let kind = i32(in.shape.z);

    // Lightning bolt halo & segment
    if (kind == 0) {
        let ba = b - a;
        let t = clamp(dot(p - a, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
        let w = mix(in.shape.x, in.shape.y, t);
        let d = length(p - a - ba * t);
        let edge = clamp(0.5 - (d - w * 1.32 - 0.5) / aa, 0.0, 1.0);
        let glow = 0.42 * exp(-d * d / (w * w * 5.8 + 2.5)) * step(0.05, w);
        let al = max(edge, glow) * A;
        let tint = mix(col, min(col * 1.2 + vec3<f32>(0.25), vec3<f32>(1.0)), edge * 0.55);
        return vec4<f32>(tint * al, al);
    }
    // Electric bright white core
    if (kind == 7) {
        let ba = b - a;
        let t = clamp(dot(p - a, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
        let al = clamp(0.5 - (length(p - a - ba * t) - mix(in.shape.x, in.shape.y, t) * 0.62) / aa, 0.0, 1.0) * A;
        return vec4<f32>(al);
    }

    let q = (p - a) / max(r, 0.01);
    let e = aa / max(r, 0.01);
    let cs = cos(in.shape.w);
    let sn = sin(in.shape.w);
    let g = vec2<f32>(q.x * cs + q.y * sn, -q.x * sn + q.y * cs);

    // Flame: 3-tone cozy cel-shaded teardrop
    if (kind == 1) {
        let d = length(vec2<f32>(q.x * (1.0 + max(0.0, q.y) * 0.58), q.y * select(1.0, 0.76, q.y > 0.0)));
        let al = smoothstep(1.0, 0.76, d) * A;
        let outer_ember = col * 0.90 + vec3<f32>(0.08, -0.05, -0.05);
        let mid_orange = mix(col, vec3<f32>(1.0, 0.68, 0.16), 0.45);
        let hot_core = vec3<f32>(1.0, 0.97, 0.76);
        let inner_d = length(q + vec2<f32>(0.0, 0.20));
        let fc = mix(
            mix(clamp(outer_ember, vec3<f32>(0.0), vec3<f32>(1.0)), mid_orange, smoothstep(0.95, 0.48, d)),
            hot_core,
            smoothstep(0.52, 0.14, inner_d)
        );
        return vec4<f32>(fc * al, al);
    }
    // Snowflake: crisp crystalline 6-point flake with icy glow
    if (kind == 2) {
        let s6 = 3.14159 / 3.0;
        let an = abs(fract(atan2(g.y, g.x) / s6 + 0.5) - 0.5) * s6;
        let h = length(g) * vec2<f32>(cos(an), sin(an));
        var d = max(h.y - 0.085, h.x - 1.0);
        let n = h - vec2<f32>(0.50, 0.0);
        d = min(d, max(abs(n.y - n.x) - 0.085, max(n.x - 0.28, -n.x)));
        let in1 = clamp(0.5 - d / e, 0.0, 1.0);
        let rim = clamp(0.5 - (d - 0.14) / e, 0.0, 1.0) * 0.88;
        let aura = 0.24 * exp(-dot(g, g) * 2.8);
        let al = max(max(in1, rim), aura) * A;
        let center_hi = smoothstep(0.42, 0.08, length(g));
        let fc = mix(col, vec3<f32>(0.96, 0.99, 1.0), max(in1 * 0.9, center_hi));
        return vec4<f32>(fc * al, al);
    }
    // Star: crisp golden 4-point starburst with radiant halo
    if (kind == 3) {
        let h = abs(g);
        let d = (sqrt(h.x) + sqrt(h.y)) - 1.0;
        let al = clamp(0.5 - d / (e * 1.35 + 0.02), 0.0, 1.0);
        let rim = clamp(0.5 - (d - 0.12) / (e * 1.6 + 0.02), 0.0, 1.0) * 0.55;
        let glow = 0.30 * exp(-dot(g, g) * 4.2);
        let k = max(max(al, rim), glow) * A;
        let fc = mix(col, vec3<f32>(1.0, 0.99, 0.90), smoothstep(-0.22, -0.68, d));
        return vec4<f32>(fc * k, k);
    }
    // Shockwave ring with soft inner bloom
    if (kind == 4) {
        let h = vec2<f32>(q.x, q.y / 0.5);
        let d = abs(length(h) - 0.86) - 0.095;
        let al = clamp(0.5 - d / (e * 1.45), 0.0, 1.0) * A * 0.92;
        let bloom = 0.26 * exp(-d * d * 18.0) * A;
        let k = max(al, bloom);
        let fc = mix(col, vec3<f32>(1.0), al * 0.35);
        return vec4<f32>(fc * k, k);
    }
    // Smoke / Dust puff: cozy rounded cel-shaded cloud
    if (kind == 5) {
        let d = min(
            length(g - vec2<f32>(0.24, 0.10)) / 0.72,
            min(
                length(g + vec2<f32>(0.32, -0.06)) / 0.62,
                length(g + vec2<f32>(0.0, 0.28)) / 0.66
            )
        );
        let al = smoothstep(1.0, 0.62, d) * A;
        let shade_k = smoothstep(-0.48, 0.58, q.y);
        let fc = mix(col * 0.82, min(col * 1.15, vec3<f32>(1.0)), shade_k);
        return vec4<f32>(fc * al, al);
    }

    // Rock / Pebble: faceted cel-shaded stone with crisp white sticker rim
    let d = max(max(abs(g.x), abs(g.y)), (abs(g.x) + abs(g.y)) * 0.72) - 0.80;
    let inn = clamp(0.5 - (d + 0.16) / e, 0.0, 1.0);
    let all = clamp(0.5 - d / e, 0.0, 1.0) * A;
    let facet = smoothstep(-0.35, 0.45, q.y - q.x * 0.4);
    let stone_col = mix(col * 0.72, min(col * 1.18, vec3<f32>(1.0)), facet);
    return vec4<f32>(mix(vec3<f32>(0.985, 0.98, 0.96), stone_col, inn) * all, all);
}
