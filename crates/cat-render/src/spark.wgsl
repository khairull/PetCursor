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
    let pad = select(r * 1.5 + 2.0, r * 4.0 + 3.0, q.shape.z == 0.0);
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
    let aa = length(fwidth(p)) * 0.7;
    let r = in.shape.x;
    let A = in.color.a;
    let col = in.color.rgb;
    let kind = i32(in.shape.z);

    if (kind == 0) {
        let ba = b - a;
        let t = clamp(dot(p - a, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
        let w = mix(in.shape.x, in.shape.y, t);
        let d = length(p - a - ba * t);
        let edge = clamp(0.5 - (d - w * 1.25 - 0.5) / aa, 0.0, 1.0);
        let glow = 0.34 * exp(-d * d / (w * w * 5.0 + 2.0)) * step(0.05, w);
        let al = max(edge, glow) * A;
        return vec4<f32>(col * al, al);
    }
    if (kind == 7) {
        let ba = b - a;
        let t = clamp(dot(p - a, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
        let al = clamp(0.5 - (length(p - a - ba * t) - mix(in.shape.x, in.shape.y, t) * 0.55) / aa, 0.0, 1.0) * A;
        return vec4<f32>(al);
    }

    let q = (p - a) / max(r, 0.01);
    let e = aa / max(r, 0.01);
    let cs = cos(in.shape.w);
    let sn = sin(in.shape.w);
    let g = vec2<f32>(q.x * cs + q.y * sn, -q.x * sn + q.y * cs);

    if (kind == 1) {
        let d = length(vec2<f32>(q.x * (1.0 + max(0.0, q.y) * 0.55), q.y * select(1.0, 0.78, q.y > 0.0)));
        let al = smoothstep(1.0, 0.72, d) * A;
        return vec4<f32>(mix(col, vec3<f32>(1.0, 0.96, 0.72), smoothstep(0.62, 0.1, length(q + vec2<f32>(0.0, 0.22)))) * al, al);
    }
    if (kind == 2) {
        let s6 = 3.14159 / 3.0;
        let an = abs(fract(atan2(g.y, g.x) / s6 + 0.5) - 0.5) * s6;
        let h = length(g) * vec2<f32>(cos(an), sin(an));
        var d = max(h.y - 0.09, h.x - 1.0);
        let n = h - vec2<f32>(0.52, 0.0);
        d = min(d, max(abs(n.y - n.x) - 0.09, max(n.x - 0.26, -n.x)));
        let in1 = clamp(0.5 - d / e, 0.0, 1.0);
        let rim = clamp(0.5 - (d - 0.13) / e, 0.0, 1.0) * 0.85;
        let al = max(in1, rim) * A;
        return vec4<f32>(mix(col, vec3<f32>(1.0), in1) * al, al);
    }
    if (kind == 3) {
        let h = abs(g);
        let d = (sqrt(h.x) + sqrt(h.y)) - 1.0;
        let al = clamp(0.5 - d / (e * 1.5 + 0.02), 0.0, 1.0);
        let glow = 0.25 * exp(-dot(g, g) * 5.0);
        let k = max(al, glow) * A;
        return vec4<f32>(mix(col, vec3<f32>(1.0), smoothstep(-0.35, -0.75, d)) * k, k);
    }
    if (kind == 4) {
        let h = vec2<f32>(q.x, q.y / 0.5);
        let d = abs(length(h) - 0.86) - 0.09;
        let al = clamp(0.5 - d / (e * 1.6), 0.0, 1.0) * A * 0.9;
        return vec4<f32>(col * al, al);
    }
    if (kind == 5) {
        let d = min(
            length(g - vec2<f32>(0.25, 0.1)) / 0.72,
            min(
                length(g + vec2<f32>(0.32, -0.08)) / 0.62,
                length(g + vec2<f32>(0.0, 0.28)) / 0.66
            )
        );
        let al = smoothstep(1.0, 0.55, d) * A;
        return vec4<f32>(col * al, al);
    }

    let d = max(max(abs(g.x), abs(g.y)), (abs(g.x) + abs(g.y)) * 0.72) - 0.8;
    let inn = clamp(0.5 - (d + 0.16) / e, 0.0, 1.0);
    let all = clamp(0.5 - d / e, 0.0, 1.0) * A;
    return vec4<f32>(mix(vec3<f32>(0.98, 0.97, 0.95), col * select(0.85, 1.12, q.y > 0.0), inn) * all, all);
}
