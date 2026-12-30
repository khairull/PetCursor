struct Prim {
    a: vec4<f32>,
    b: vec4<f32>,
    sh: vec4<f32>,
    up: vec4<f32>,
    info: vec4<f32>,
};

struct Uniforms {
    view: vec4<f32>,
    headC: vec4<f32>,
    headF: vec4<f32>,
    headL: vec4<f32>,
    headU: vec4<f32>,
    fur: vec4<f32>,
    fur2: vec4<f32>,
    eye: vec4<f32>,
    pupil: vec4<f32>,
    outline: vec4<f32>,
    lineC: vec4<f32>,
    inner: vec4<f32>,
    acc: vec4<f32>,
    p1: vec4<f32>,
    p2: vec4<f32>,
    p3: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var<uniform> pr: array<Prim, 100>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32(i & 2u), f32((i << 1u) & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn cross2(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.y - a.y * b.x;
}

fn cone(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let ba = b - a;
    let l2 = dot(ba, ba);
    let dr = ra - rb;
    if (l2 <= dr * dr + 1e-4) {
        return min(length(p - a) - ra, length(p - b) - rb);
    }
    let l = sqrt(l2);
    let d = ba / l;
    let q = p - a;
    let w = vec2<f32>(abs(cross2(d, q)), dot(d, q));
    let s = dr / l;
    let c = sqrt(1.0 - s * s);
    let k = dot(w, vec2<f32>(-s, c));
    if (k < 0.0) {
        return length(w) - ra;
    }
    if (k > c * l) {
        return length(w - vec2<f32>(0.0, l)) - rb;
    }
    return dot(w, vec2<f32>(c, s)) - ra;
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) {
        return min(a, b);
    }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn cover(d: f32, aa: f32) -> f32 {
    return clamp(0.5 - d / aa, 0.0, 1.0);
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(41.3, 289.1))) * 43758.5);
}

fn shade(at: vec2<f32>) -> vec4<f32> {
    let s = max(u.view.x, 0.01);
    let aa = 1.3 / s;
    let p = vec2<f32>(at.x, u.view.y - at.y) / s;
    let n = i32(u.view.z);

    var D: f32 = 1e3;
    var best: f32 = -1e4;
    var nearest: f32 = 1e3;
    var S: f32 = 1e3;
    var dh: f32 = 1e3;
    var headZ: f32 = -1e4;
    var dl: f32 = 1e3;
    var legZ: f32 = -1e4;
    var leg_idx: i32 = -1;
    var dTail: f32 = 1e3;
    var tailZ: f32 = -1e4;
    var dAcc: f32 = 1e3;
    var accZ: f32 = -1e4;
    var dEar: f32 = 1e3;
    var dEar2: f32 = 1e3;
    var contact: f32 = 1e3;
    var win: i32 = 0;
    var near_idx: i32 = 0;
    var wt: f32 = 0.0;
    var nt: f32 = 0.0;
    var nrm: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

    for (var i: i32 = 0; i < n; i = i + 1) {
        let q = pr[i];
        let d = cone(p, q.a.xy, q.b.xy, q.a.w, q.b.w);
        D = smin(D, d, q.up.w);
        let ba = q.b.xy - q.a.xy;
        let t = clamp(dot(p - q.a.xy, ba) / max(dot(ba, ba), 1e-3), 0.0, 1.0);
        let r = mix(q.a.w, q.b.w, t);
        let z = mix(q.a.z, q.b.z, t);
        let part = i32(q.info.x);
        if (d < nearest) {
            nearest = d;
            near_idx = i;
            nt = t;
        }
        if (d < 0.0) {
            let off = p - mix(q.a.xy, q.b.xy, t);
            let h = sqrt(max(r * r - dot(off, off), 0.0));
            let zz = z + h;
            if (zz > best) {
                best = zz;
                win = i;
                wt = t;
                nrm = vec3<f32>(off, h) / r;
            }
        }
        if (part == 2) {
            if (d < dh) {
                dh = d;
                headZ = z;
            }
        }
        if ((part >= 3 && part <= 7) && d > 0.0 && d < dl) {
            dl = d;
            legZ = z;
            leg_idx = i;
        }
        if (part == 9 && d > 0.0 && d < dTail) {
            dTail = d;
            tailZ = z;
        }
        if ((part == 10 || part == 11) && d > 0.0 && d < dAcc) {
            dAcc = d;
            accZ = z;
        }
        if (part == 8) {
            if (q.info.w > 0.0) {
                dEar = min(dEar, d);
            } else {
                dEar2 = min(dEar2, d);
            }
        }
        let gy = vec2<f32>(1.0, 2.1);
        let ds = cone(p * gy, q.sh.xy * gy, q.sh.zw * gy, q.a.w * 0.85, q.b.w * 0.85);
        S = smin(S, ds, 6.0);
        if (part == 7) {
            contact = min(contact, ds);
        }
    }

    if (best < -9e3) {
        win = near_idx;
        wt = nt;
    }
    let w = pr[win];
    let part = i32(w.info.x);
    let pat = i32(u.p1.x);
    let T = mix(w.info.y, w.info.z, wt);
    let dorsal = dot(nrm, w.up.xyz);
    let vF = u.headF.xyz;
    let vL = u.headL.xyz;
    let vU = u.headU.xyz;
    let hq = (p - u.headC.xy) / u.headC.w;
    let hh = 1.0 - dot(hq, hq);
    let hv = vec3<f32>(hq, sqrt(max(hh, 0.0)));
    let f = dot(hv, vF);
    let l = dot(hv, vL);
    let uu = dot(hv, vU);
    let isHead = (part == 2 || part == 12);

    var col: vec3<f32> = u.fur.rgb;
    var m: f32 = 0.0;
    let light_dir = normalize(vec3<f32>(-0.36, 0.62, 0.70));
    let ndl = dot(nrm, light_dir);

    if (part <= 9 || part == 12) {
        if (pat == 1) {
            if (part == 0 || part == 1) {
                let stripe_pos = (T + select(0.0, 0.08, part == 1) + 0.036 * sin(dorsal * 4.5)) * 4.8;
                let band = abs(fract(stripe_pos) - 0.5) * 2.0;
                let dorsal_mask = smoothstep(-0.22, 0.44, dorsal);
                let end_fade = smoothstep(0.01, 0.08, T) * smoothstep(1.0, 0.90, T);
                m = smoothstep(0.46, 0.62, band) * dorsal_mask * end_fade;
            } else if (part == 9) {
                let b = abs(fract(T * 5.2) - 0.5) * 2.0;
                m = max(smoothstep(0.54, 0.68, b), smoothstep(0.86, 0.96, T) * 0.85);
            } else if (part >= 3 && part <= 6) {
                let b = abs(fract(T * 3.8 + 0.22) - 0.5) * 2.0;
                m = smoothstep(0.64, 0.78, b) * smoothstep(0.16, 0.34, T);
            } else if (part == 2 && hh > 0.0) {
                for (var k: i32 = -1; k <= 1; k = k + 1) {
                    let fk = f32(k);
                    let len = select(0.42, 0.29, k == 0);
                    let fan = fk * (0.18 + max(0.0, uu - 0.30) * 0.11);
                    let w_stripe = select(0.040, 0.046, k == 0);
                    m = max(m, (1.0 - smoothstep(w_stripe * 0.6, w_stripe * 1.15, abs(l - fan))) * smoothstep(len, len + 0.09, uu) * smoothstep(0.98, 0.84, uu));
                }
                let cheek_x = smoothstep(0.58, 0.72, abs(l)) * smoothstep(0.99, 0.88, abs(l));
                if (cheek_x > 0.01) {
                    let c1 = 1.0 - smoothstep(0.024, 0.052, abs(uu - 0.01 - abs(l) * 0.04));
                    let c2 = 1.0 - smoothstep(0.024, 0.052, abs(uu + 0.20 + abs(l) * 0.03));
                    m = max(m, max(c1, c2) * cheek_x);
                }
            }
        } else if (pat == 2) {
            if (part == 0) { m = smoothstep(0.12, 0.2, -dorsal - 0.1); }
            if (part == 1) { m = smoothstep(0.0, 0.1, -dorsal - 0.15); }
            if (part == 7) { m = 1.0; }
            if (part == 4 || part == 6) { m = smoothstep(0.72, 0.76, T); }
            if (part == 9) { m = smoothstep(0.74, 0.76, T); }
            if (part == 2 && hh > 0.0 && f > 0.0) {
                m = max(
                    smoothstep(0.0, 0.06, 0.50 - length(vec2<f32>(l * 0.95, uu + 0.52))),
                    smoothstep(0.0, 0.03, 0.10 - abs(l) - max(0.0, uu) * 0.12) * step(uu, 0.7) * step(-0.5, uu) * select(1.0, 0.0, u.p3.z == 1.0)
                );
            }
            if (part == 12) { m = step(dorsal, 0.25); }
        } else if (pat == 3) {
            let p_aa = max(aa / max(u.headC.w, 1.0) * 1.4, 0.04);
            if (part == 0) { m = smoothstep(0.30, 0.54, sin(T * 6.5 + 1.2) * 0.7 + dorsal * 0.75); }
            if (part == 2 && hh > 0.0) { m = smoothstep(-p_aa, p_aa, l * 1.1 + uu * 0.55 - 0.28 + 0.06 * sin(uu * 9.0)); }
            if (part == 8) { m = select(0.0, 1.0, w.info.w > 0.0); }
            if (part == 9) { m = smoothstep(0.31, 0.39, T); }
            if (part == 5) { m = smoothstep(0.34, 0.26, T); }
            if (u.p3.z == 4.0 && part == 8) { m = 1.0; }
        } else if (pat == 4) {
            if (part >= 7 && part <= 9) { m = 1.0; }
            if (part == 4 || part == 6) { m = smoothstep(0.45, 1.0, T); }
            if (part == 2 && hh > 0.0) {
                m = 1.0 - smoothstep(0.45, 0.95, length(vec2<f32>(l, uu + 0.22)) + select(0.0, 1.0, f < 0.0));
            }
            if (part == 12) { m = 1.0; }
        } else if (pat == 5) {
            let g = select(vec2<f32>(T * 4.0 + f32(part) * 3.1, dorsal * 2.1 + 9.0), vec2<f32>(l, uu) * 2.6 + 7.0, part == 2);
            let c = floor(g);
            let o = fract(g) - 0.5;
            let r = hash(c);
            m = select(0.0, 1.0 - smoothstep(0.2, 0.28, length(o - (r - 0.5) * 0.3)), r > 0.3);
            if (part == 2 && f > 0.3 && uu < 0.25) { m = 0.0; }
            if (part == 7) { m = 0.0; }
        } else if (pat >= 6) {
            if (part <= 1 || (part >= 3 && part <= 7)) { m = 1.0; }
            if (part == 2 && hh > 0.0 && f > 0.0) {
                let se = aa / u.headC.w;
                if (pat == 6) {
                    m = cover(max(abs(uu - 0.03) - 0.27 + 0.10 * abs(l) - 0.05 * smoothstep(0.12, 0.0, abs(l)), abs(l) - 0.93), se * 1.5);
                } else {
                    m = 1.0 - cover(length(vec2<f32>(l * 0.92, uu + 0.62)) - 0.46, se * 1.5);
                }
            } else if (part == 2 && pat == 7) {
                m = 1.0;
            }
            if (part == 2 && pat == 6 && hh > 0.0 && f <= 0.0) {
                m = 1.0 - smoothstep(0.08, 0.12, abs(uu - 0.03));
            }
            if (part == 8 && pat == 7) { m = 1.0; }
        }
        col = mix(col, u.fur2.rgb, clamp(m, 0.0, 1.0));
        if (pat >= 6) {
            var ac = 0.0;
            if (part == 7) { ac = 1.0; }
            else if (part == 4 || part == 6) { ac = smoothstep(0.70, 0.74, T); }
            else if (part == 0) { ac = 1.0 - smoothstep(0.055, 0.075, abs(T - 0.30)); }
            let suit_spec = pow(clamp(ndl, 0.0, 1.0), 3.6) * 0.14 * ac;
            col = mix(col, min(u.acc.rgb + vec3<f32>(suit_spec), vec3<f32>(1.0)), ac);
        }
        if (u.p3.z == 1.0 && part == 7 && pat < 6) { col = u.inner.rgb; }
        if (u.p3.z == 3.0 && part == 12) { col = u.fur2.rgb; }
        if (part == 8 && u.p3.z != 4.0) {
            let d = select(dEar2, dEar, w.info.w > 0.0);
            let low = select(smoothstep(0.10, 0.48, T), 1.0, u.p3.z == 3.0);
            let ear_lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
            let inner_col = select(u.inner.rgb, max(u.inner.rgb, vec3<f32>(0.18, 0.19, 0.24)), ear_lum < 0.15);
            col = mix(col, inner_col, smoothstep(2.4, -2.6, d + 2.8) * smoothstep(0.15, 0.4, vF.z) * low * 0.92);
        }
    } else if (part == 10) {
        let acc_lum = dot(u.acc.rgb, vec3<f32>(0.299, 0.587, 0.114));
        if (acc_lum < 0.16) {
            // Plush dark velvet shading (Kopiah / dark Glasses)
            let v_t = smoothstep(-0.35, 0.72, ndl);
            let v_hi = pow(clamp(ndl, 0.0, 1.0), 3.0) * 0.10 + smoothstep(0.45, 0.92, nrm.y) * 0.06;
            col = mix(vec3<f32>(0.04, 0.045, 0.06), vec3<f32>(0.165, 0.175, 0.215), v_t) + vec3<f32>(v_hi, v_hi * 0.98, v_hi * 1.04);
        } else {
            // Cozy cel-shaded colored/metallic accessory (Cape, Bow, Collar, Scarf, Orange, Crown)
            let a_t = smoothstep(-0.40, 0.55, ndl);
            let a_hi = pow(clamp(ndl, 0.0, 1.0), 4.0) * 0.16;
            col = min(u.acc.rgb * mix(0.80, 1.08, a_t) + vec3<f32>(a_hi), vec3<f32>(1.0));
        }
    } else if (part == 11) {
        let w_t = smoothstep(-0.35, 0.58, ndl);
        let w_hi = pow(clamp(ndl, 0.0, 1.0), 5.0) * 0.22;
        col = min(vec3<f32>(0.985, 0.98, 0.96) * mix(0.86, 1.02, w_t) + vec3<f32>(w_hi), vec3<f32>(1.0));
    } else if (part == 13 || part == 14) {
        let tk = i32(u.p3.w);
        let t_shade = mix(0.82, 1.10, smoothstep(-0.40, 0.55, ndl));
        let t_hi = pow(clamp(ndl, 0.0, 1.0), 4.2) * 0.16;
        if (tk == 2) {
            col = select(vec3<f32>(0.64, 0.65, 0.70), vec3<f32>(0.97, 0.58, 0.66), part == 13) * t_shade + vec3<f32>(t_hi * 0.7);
        } else if (tk == 3) {
            let barb = sin(T * 24.0) * 0.055;
            col = (select(vec3<f32>(0.98, 0.80, 0.24), vec3<f32>(0.18, 0.76, 0.94), part == 13) + vec3<f32>(barb)) * t_shade + vec3<f32>(t_hi);
        } else if (tk == 4) {
            let scales = smoothstep(0.45, 0.85, sin(nrm.x * 16.0 + nrm.y * 8.0)) * 0.06;
            col = (select(vec3<f32>(0.99, 0.80, 0.28), vec3<f32>(0.96, 0.49, 0.19), part == 13) + vec3<f32>(scales)) * t_shade + vec3<f32>(t_hi);
        } else {
            let knit = sin(nrm.x * 10.0 + nrm.y * 5.0) * 0.11 + cos(nrm.x * 5.0 - nrm.y * 9.0) * 0.055;
            col = (vec3<f32>(0.82, 0.22, 0.35) + vec3<f32>(knit)) * t_shade + vec3<f32>(t_hi * 0.85);
        }
        col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    if (part == 11 && u.p2.z < 5.0 && u.p3.w == 1.0 && i32(u.p3.w) == 0) {
        col = vec3<f32>(0.95, 0.75, 0.25) * mix(0.8, 1.05, clamp(nrm.y + 0.7, 0.0, 1.0));
    }

    // Cozy 2D soft cel-shading & warm ambient depth
    let base_lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    let dark_coat = select(0.0, 1.0 - smoothstep(0.05, 0.18, base_lum), part <= 9 || part == 12);
    let shade_t = smoothstep(-0.42, 0.58, ndl);
    let warm_shadow = mix(vec3<f32>(0.88, 0.81, 0.79), vec3<f32>(0.92, 0.90, 0.93), smoothstep(0.76, 0.92, base_lum));
    let warm_shade = mix(warm_shadow, vec3<f32>(1.04, 1.02, 0.98), shade_t);
    col = col * mix(vec3<f32>(1.0), warm_shade, smoothstep(0.03, 0.22, base_lum) * select(0.0, 1.0, part <= 9 || part == 12));
    let top_rim = smoothstep(0.45, 0.92, nrm.y) * smoothstep(-7.0, -1.5, D) * 0.045 * smoothstep(0.05, 0.25, base_lum) * select(0.0, 1.0, part <= 9 || part == 12);
    col = min(col + vec3<f32>(top_rim, top_rim * 0.96, top_rim * 0.88), vec3<f32>(1.0));
    if (part == 7) {
        let paw_ao = smoothstep(0.45, -0.55, nrm.y);
        col = col * mix(1.0, 0.91, paw_ao * smoothstep(0.05, 0.25, base_lum));
    }

    // Obsidian-to-charcoal-gray 3D gradient for dark coats (Midnight / Tuxedo black fur)
    if (dark_coat > 0.001) {
        let dark_base = vec3<f32>(0.032, 0.035, 0.048);
        let dark_mid = vec3<f32>(0.125, 0.135, 0.168);
        let dark_hi = vec3<f32>(0.215, 0.230, 0.275);
        let dark_ndl = smoothstep(-0.35, 0.72, ndl);
        let dark_spec = pow(clamp(ndl, 0.0, 1.0), 2.6);
        let top_rim_dark = smoothstep(0.35, 0.90, nrm.y) * smoothstep(-8.0, -1.0, D);
        let head_boost = select(0.0, 0.028, isHead || part == 8);
        let paw_boost = select(0.0, 0.022 * smoothstep(-0.2, 0.7, nrm.y), part == 7);
        let dark_lit = mix(dark_base, dark_mid, dark_ndl)
            + (dark_hi - dark_mid) * (dark_spec * 0.55 + top_rim_dark * 0.65)
            + vec3<f32>((head_boost * dark_ndl) + paw_boost);
        col = mix(col, max(col, dark_lit), dark_coat);
    }

    // Crisp soft-gray anatomical separation lines for dark coats
    let dark_line_col = vec3<f32>(0.34, 0.37, 0.44);
    let line_col = mix(u.lineC.rgb, dark_line_col, dark_coat);

    if (!isHead && part != 8 && part < 10 && headZ > best && dh > 0.0) {
        let chin_vis = smoothstep(0.10, 0.38, vF.z);
        col *= mix(1.0, 0.86, smoothstep(5.5, 0.0, dh) * 0.65 * chin_vis * smoothstep(0.04, 0.22, base_lum));
        let jaw_dir = dot(normalize(p - u.headC.xy), normalize(vec2<f32>(-vF.x, -0.45)));
        let bright_jaw = cover(abs(dh - 0.5) - 0.3, aa) * 0.52 * smoothstep(0.12, 0.4, vF.z) * smoothstep(-0.35, 0.75, jaw_dir);
        let dark_jaw = cover(abs(dh - 0.55) - 0.42, aa) * 0.78 * smoothstep(-0.65, 0.35, jaw_dir);
        col = mix(col, line_col, mix(bright_jaw, dark_jaw, dark_coat));
    }
    if (part < 8 && !isHead && win != leg_idx && legZ + 1.5 > best && dl < 2.2) {
        let bright_leg = cover(abs(dl - 0.4) - 0.25, aa) * 0.40 * step(dl, 2.0) * step(best, legZ + 2.0);
        let dark_leg = cover(abs(dl - 0.48) - 0.34, aa) * 0.70;
        col = mix(col, line_col, mix(bright_leg, dark_leg, dark_coat));
    }
    if (part < 9 && !isHead && tailZ + 1.0 > best && dTail < 2.0 && dark_coat > 0.01) {
        col = mix(col, dark_line_col, cover(abs(dTail - 0.45) - 0.32, aa) * 0.65 * dark_coat);
    }
    if (part < 10 && accZ > best && dAcc < 5.0) {
        col *= mix(1.0, 0.85, smoothstep(4.5, 0.0, dAcc) * 0.65 * smoothstep(0.04, 0.22, base_lum));
        col = mix(col, line_col, cover(abs(dAcc - 0.4) - 0.28, aa) * mix(0.32, 0.58, dark_coat));
    }

    if (isHead && hh > 0.0 && f > 0.0) {
        // Subtle rosy cheek blush (auto-suppressed on dark coats like Midnight)
        let cheek_d = length(vec2<f32>((abs(l) - 0.60) / 0.20, (uu + 0.19) / 0.11));
        let blush = smoothstep(1.0, 0.0, cheek_d) * 0.22 * smoothstep(0.18, 0.45, base_lum);
        col = mix(col, vec3<f32>(0.98, 0.52, 0.48), blush);

        let es = 0.245 * u.p2.w;
        let ex = 0.43;
        let e = vec2<f32>(abs(l) - ex, uu - 0.03) / es;
        let fw = max(aa / u.headC.w / es * 1.1 / max(0.3, abs(f)), 0.02);
        let face_col = col;
        if (abs(l) < 1.0) {
            var mode = i32(u.p1.z);
            let open = u.p1.w;
            if (mode == 0 && open < 0.25) { mode = 2; }
            if (mode == 0 || mode == 4) {
                let g = vec2<f32>(e.x, e.y / mix(0.4, 1.0, open));
                let r = length(g);
                // Subtle soft eye socket rim for crisp separation
                col = mix(col, col * 0.78, cover(r - 1.07, fw * 1.4) * smoothstep(0.05, 0.25, base_lum));
                // Rich gradient iris (deeper top, luminous warm lower crescent)
                let iris_col = mix(u.eye.rgb * 0.85, min(u.eye.rgb * 1.12, vec3<f32>(1.0)), smoothstep(0.35, -0.75, g.y));
                col = mix(col, iris_col, cover(r - 1.0, fw));
                // Glossy pupil with subtle warm lower bounce glow
                let p_cov = cover(r - u.p3.y, fw);
                let p_glow = cover(length(g - vec2<f32>(0.05, -0.35)) - u.p3.y * 0.45, fw * 1.6) * 0.16;
                let pupil_col = mix(u.pupil.rgb, max(u.eye.rgb, vec3<f32>(0.25)), p_glow);
                col = mix(col, pupil_col, p_cov);
                // Dual crisp specular catchlights
                let gl = select(0.17, 0.24, u.p3.y > 0.8);
                col = mix(col, vec3<f32>(1.0), cover(length(g - vec2<f32>(-0.26, 0.30)) - gl, fw));
                col = mix(col, vec3<f32>(1.0), cover(length(g - vec2<f32>(0.25, -0.25)) - gl * 0.46, fw) * 0.78);
                if (mode == 4) {
                    let slant_y = 0.48 + e.x * 0.52;
                    let lid_cov = cover(slant_y - e.y, fw * 1.2) * cover(r - 1.08, fw);
                    col = mix(col, face_col, lid_cov);
                    let brow_d = max(abs(e.y - slant_y) - 0.16, abs(e.x) - 1.08);
                    let brow_col = select(u.pupil.rgb, vec3<f32>(0.92, 0.42, 0.34), base_lum < 0.12);
                    col = mix(col, brow_col, cover(brow_d, fw));
                }
            } else if (mode == 3) {
                let r = length(e);
                let a = atan2(e.y, e.x) / 6.28318 * select(-1.0, 1.0, l > 0.0);
                let sp = abs(fract(r * 2.1 - a - u.view.w * 1.5) - 0.5) * 2.0;
                col = mix(col, u.eye.rgb, cover(r - 1.05, fw) * smoothstep(0.35, 0.6, sp));
            } else {
                let sg = select(-1.0, 1.0, mode == 1);
                let g = vec2<f32>(e.x, e.y * sg + 0.45);
                let arc_d = max(abs(length(g) - 1.0) - 0.15, -(g.y - 0.24));
                var ec = select(u.pupil.rgb, u.eye.rgb, dot(abs(u.eye.rgb - u.fur.rgb), vec3<f32>(1.0)) > 0.5 && u.p3.y < 0.8);
                if (dot(abs(ec - u.fur.rgb), vec3<f32>(1.0)) < 0.3) {
                    ec = u.eye.rgb;
                }
                col = mix(col, ec, cover(arc_d, fw));
            }
        }
        let fa = aa / u.headC.w * 1.2;
        if (u.p2.x > 0.03) {
            // Cute kawaii rounded open mouth (no sharp vampire fangs on any pet)
            let k = u.p2.x;
            let g = vec2<f32>(l, uu + 0.42);
            let upper_lip = 0.095 * k + 0.018 * cos(clamp(l * 16.0, -3.14159, 3.14159));
            let mth = max(length(g / vec2<f32>(0.175, 0.245 * k)) - 1.0, (g.y - upper_lip) / 0.18) * 0.18;
            col = mix(col, vec3<f32>(0.56, 0.16, 0.23), cover(mth, fa));
            let tongue_d = (length((g + vec2<f32>(0.0, 0.155 * k)) / vec2<f32>(0.125, 0.115)) - 1.0) * 0.115;
            col = mix(col, vec3<f32>(0.98, 0.58, 0.64), cover(max(mth, tongue_d), fa));
            if (u.p3.z == 4.0) {
                let b_tooth = (length(vec2<f32>(l / 0.052, (g.y - 0.058 * k) / 0.044)) - 1.0) * 0.045;
                col = mix(col, vec3<f32>(0.99, 0.99, 1.0), cover(max(b_tooth, mth), fa) * step(0.32, k));
            }
        }
        if (u.p2.y >= 0.0) {
            let g = vec2<f32>(l, uu - 0.52);
            let r = length(g);
            let a = atan2(g.x, g.y) / 6.28318;
            let cell = floor(a * 8.0 + 0.5);
            let ca = cell / 8.0 * 6.28318;
            let c = vec2<f32>(sin(ca), cos(ca)) * 0.155;
            let on = fract(cell / 8.0 - u.p2.y);
            let sc = select(vec3<f32>(1.0), vec3<f32>(0.1), dot(u.fur.rgb, vec3<f32>(0.33)) > 0.5);
            col = mix(col, sc, cover(length(g - c) - 0.036, fa) * mix(0.15, 1.0, on * on) * step(r, 0.3));
        }
    }

    if ((u.p2.z > 0.0 || u.p3.z == 1.0 || u.p3.z == 4.0) && isHead && vF.z > -0.25) {
        let reach = select(select(select(0.97, 1.12, u.p3.z == 3.0), 1.36, u.p3.z == 4.0), 1.34, u.p3.z == 1.0);
        let c = u.headC.xy + (vF.xy * reach - vU.xy * select(0.26, 0.24, reach > 1.05)) * u.headC.w;
        let g = (p - c) / u.headC.w;
        let nc = select(vec3<f32>(0.96, 0.56, 0.58), vec3<f32>(0.1, 0.07, 0.07), reach > 1.05);
        let w2 = select(0.088, 0.15, reach > 1.05) * max(0.55, abs(vF.z));
        let h2 = select(0.064, 0.11, reach > 1.05);
        let n_cov = cover((length(g / vec2<f32>(w2, h2)) - 1.0) * h2, aa / u.headC.w);
        col = mix(col, nc, n_cov);
        let n_hi = cover(length(g - vec2<f32>(-0.025, 0.024)) - select(0.022, 0.032, reach > 1.05), aa / u.headC.w);
        col = mix(col, vec3<f32>(1.0), n_hi * n_cov * select(0.46, 0.62, reach > 1.05));
    }

    let inside = cover(D, aa);
    let ow = u.p1.y * 1.12;
    let rim = cover(D - ow, aa);
    let shadow = u.p3.x * (0.85 * smoothstep(9.0, -12.0, S) + 0.75 * smoothstep(8.0, -5.0, contact));
    let halo = 0.10 * smoothstep(ow + 3.5, ow, D);
    var c = vec4<f32>(0.0, 0.0, 0.0, max(shadow, halo));
    c = c * (1.0 - rim) + vec4<f32>(u.outline.rgb, 1.0) * rim;
    c = c * (1.0 - inside) + vec4<f32>(col, 1.0) * inside;
    return c;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = shade(pos.xy);
    let e = fwidth(c.rgb);
    if (max(e.x, max(e.y, e.z)) < 0.06) {
        return c;
    }
    return (
        shade(pos.xy + vec2<f32>(-0.125, -0.375))
        + shade(pos.xy + vec2<f32>(0.375, -0.125))
        + shade(pos.xy + vec2<f32>(-0.375, 0.125))
        + shade(pos.xy + vec2<f32>(0.125, 0.375))
    ) * 0.25;
}
