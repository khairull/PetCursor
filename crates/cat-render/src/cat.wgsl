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
    neckC: vec4<f32>,
    neckF: vec4<f32>,
    neckL: vec4<f32>,
    neckU: vec4<f32>,
    backC: vec4<f32>,
    backF: vec4<f32>,
    backL: vec4<f32>,
    backU: vec4<f32>,
    fur: vec4<f32>,
    fur2: vec4<f32>,
    eye: vec4<f32>,
    pupil: vec4<f32>,
    outline: vec4<f32>,
    lineC: vec4<f32>,
    inner: vec4<f32>,
    acc: vec4<f32>,
    accHead: vec4<f32>,
    accFace: vec4<f32>,
    accBack: vec4<f32>,
    p1: vec4<f32>,
    p2: vec4<f32>,
    p3: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var<uniform> pr: array<Prim, 160>;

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

// === Analytical 3D SDF Primitives for True 360-Degree Sculpted Accessories ===

fn sdRoundBox2(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn sdRoundBox3(p: vec3<f32>, b: vec3<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec3<f32>(r);
    return length(max(q, vec3<f32>(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0) - r;
}

fn sdCapsule3(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
    return length(pa - ba * h) - r;
}

fn sdHeart2(p_in: vec2<f32>) -> f32 {
    var p = vec2<f32>(abs(p_in.x), p_in.y + 0.56);
    if (p.y + p.x > 1.0) {
        return sqrt(dot(p - vec2<f32>(0.25, 0.75), p - vec2<f32>(0.25, 0.75))) - sqrt(2.0) / 4.0;
    }
    let d1 = dot(p - vec2<f32>(0.0, 1.0), p - vec2<f32>(0.0, 1.0));
    let m = 0.5 * max(p.x + p.y, 0.0);
    let d2 = dot(p - vec2<f32>(m, m), p - vec2<f32>(m, m));
    return sqrt(min(d1, d2)) * sign(p.x - p.y);
}

// Returns vec2(signed_dist, mat_id):
// mat_id: 0 = main slot color, 1 = white/pearl, 2 = gold metallic, 3 = dark lens, 4 = dark leather/trim, 5 = ruby gem, 6 = sapphire gem, 7 = rich darker shade of main color
fn mapHeadAcc(q: vec3<f32>, id: i32) -> vec2<f32> {
    var d: f32 = 1e3;
    var mat: f32 = 0.0;
    let c = q - vec3<f32>(-1.8, 0.0, 0.0);

    if (id == 1) {
        // KOPIAH / SONGKOK: classic tall flat-topped oval Indonesian velvet prayer cap (NO visor!)
        // Proud height sitting cleanly between the ears so it's unmistakable from every angle
        let r_oval = (length(c.xy / vec2<f32>(11.2, 8.6)) - 1.0) * 8.6;
        let dv = abs(q.z - 23.6) - 5.6;
        let body = length(max(vec2<f32>(r_oval, dv), vec2<f32>(0.0))) + min(max(r_oval, dv), 0.0) - 0.85;
        // Classic subtle recessed oval crease on the flat top crown
        let top_groove = max(abs(r_oval + 1.0) - 0.55, abs(q.z - 29.4) - 0.45);
        d = max(body, -top_groove * 0.35);
        mat = 0.0;
        // Subtle traditional velvet piping / metallic thread edge along top rim so dark Kopiah pops cleanly even on black coats
        let pip = max(abs(r_oval + 0.1) - 0.45, abs(q.z - 29.0) - 0.35);
        if (pip < d + 0.18 && q.z > 28.2) {
            mat = 7.0;
        }
    } else if (id == 2) {
        // TOPI / BASEBALL CAP: crisp hemisphere dome + bold curved forward visor + top button!
        let dome_s = length(q - vec3<f32>(-2.0, 0.0, 16.0)) - 14.2;
        let dome = max(dome_s, 17.6 - q.z);
        // Clean curved forward visor projecting boldly over forehead (x in 7..25)
        let vx = q.x - 11.8;
        let vy = q.y;
        let v_plan = max((length(vec2<f32>(vx / 13.6, vy / 11.6)) - 1.0) * 11.6, 6.8 - q.x);
        let z_visor = 18.2 - 0.024 * vy * vy - 0.15 * max(q.x - 8.5, 0.0);
        let v_slab = (abs(q.z - z_visor) - 1.05) * 0.78;
        let visor = length(max(vec2<f32>(v_plan, v_slab), vec2<f32>(0.0))) + min(max(v_plan, v_slab), 0.0) - 0.35;
        d = smin(dome, visor, 0.85);
        mat = 0.0;
        if (visor < dome - 0.25 && q.x > 11.0) {
            mat = 7.0;
        }
        let btn = length(q - vec3<f32>(-2.0, 0.0, 30.6)) - 1.75;
        if (btn < d) { d = btn; mat = 1.0; }
    } else if (id == 3) {
        // TOPI KOBOI / COWBOY HAT: true curved saddle brim + pinched cattleman crown + leather band + gold buckle!
        let z_brim = 20.0 + 0.024 * c.y * c.y - 0.010 * c.x * c.x;
        let b_plan = (length(c.xy / vec2<f32>(22.8, 20.8)) - 1.0) * 20.8;
        let b_slab = (abs(q.z - z_brim) - 1.1) * 0.72;
        let brim = length(max(vec2<f32>(b_plan, b_slab), vec2<f32>(0.0))) + min(max(b_plan, b_slab), 0.0) - 0.4;

        // Tapered pinched western crown with center-top cattleman crease
        let z_rel = clamp((q.z - 19.6) / 11.6, 0.0, 1.0);
        let crx = mix(11.8, 8.2, z_rel);
        let cry = mix(10.0, 6.4, z_rel);
        let c_rad = (length(c.xy / vec2<f32>(crx, cry)) - 1.0) * cry;
        let top_crease = 31.0 - 2.8 * exp(-(c.y * c.y) / 14.0) - 0.016 * c.x * c.x;
        let c_vert = max(19.4 - q.z, (q.z - top_crease) * 0.8);
        let crown = length(max(vec2<f32>(c_rad, c_vert), vec2<f32>(0.0))) + min(max(c_rad, c_vert), 0.0) - 0.95;

        d = smin(brim, crown, 1.1);
        mat = 0.0;

        // Contrasting dark leather hatband around crown base
        let band_r = (length(c.xy / vec2<f32>(12.1, 10.3)) - 1.0) * 10.3;
        let band = max(abs(band_r) - 0.65, abs(q.z - 21.8) - 1.35);
        if (band < d) { d = band; mat = 4.0; }

        // Crisp golden western buckle on front of hatband
        let buck = sdRoundBox3(q - vec3<f32>(10.6, 0.0, 21.8), vec3<f32>(0.9, 2.3, 1.65), 0.35);
        if (buck < d) { d = buck; mat = 2.0; }
    } else if (id == 4) {
        // MAHKOTA / ROYAL CROWN: gleaming circlet with 5 crisp royal peaks + pearls + colorful jewels!
        let rad = length(c.xy);
        let ang = atan2(c.y, c.x);
        let peak_z = 24.4 + 5.8 * pow(abs(cos(2.5 * ang)), 1.55);
        let wall = max(abs(rad - 9.8) - 1.25, max(18.8 - q.z, (q.z - peak_z) * 0.72));
        let base_ring = length(vec2<f32>(rad - 10.1, q.z - 19.3)) - 1.15;
        d = min(wall - 0.35, base_ring);
        mat = 0.0;
        // 5 pearl orbs perched cleanly on the 5 peaks
        let sector = round(ang / 1.256637) * 1.256637;
        let tip_p = vec3<f32>(-1.8 + cos(sector) * 9.9, sin(sector) * 9.9, 30.6);
        let orb = length(q - tip_p) - 1.65;
        if (orb < d) { d = orb; mat = 1.0; }
        // Center sapphire gem + flanking ruby gems on front band
        let g_mid = length(q - vec3<f32>(9.3, 0.0, 21.5)) - 1.75;
        if (g_mid < d) { d = g_mid; mat = 6.0; }
        let g_side = length(vec3<f32>(q.x - 7.1, abs(q.y) - 5.8, q.z - 21.5)) - 1.4;
        if (g_side < d) { d = g_side; mat = 5.0; }
    } else if (id == 5) {
        // KUPLUK / KNIT BEANIE: chunky ribbed folded cuff + cozy knit dome + big fluffy pom-pom!
        let ang = atan2(c.y, c.x);
        let rib = 0.35 * sin(ang * 18.0);
        let cuff = length(vec2<f32>(length(c.xy) - 11.8, q.z - 18.4)) - (2.75 + rib);
        let dome_s = length((q - vec3<f32>(-1.8, 0.0, 17.2)) / vec3<f32>(1.0, 1.0, 1.08)) - (13.0 + rib * 0.55);
        let dome = max(dome_s, 18.2 - q.z);
        d = smin(cuff, dome, 0.8);
        mat = 0.0;
        if (cuff < dome - 0.15) { mat = 7.0; }
        let pom = length(q - vec3<f32>(-1.8, 0.0, 32.6)) - 4.7;
        if (pom < d) { d = pom; mat = 1.0; }
    } else if (id == 6) {
        // HEADPHONE: sits PROPERLY on left & right sides of head (x = -3.2, y = +/-19.8) — ZERO covering eyes!
        let hp = q - vec3<f32>(-3.2, 0.0, 2.2);
        // Smooth arching headband raised cleanly over crown so it's visible from all 360 deg
        let band_r = length(hp.yz) - 20.8;
        let band = max(sdRoundBox2(vec2<f32>(hp.x, band_r), vec2<f32>(2.3, 1.55), 0.75), -hp.z - 1.2);
        // Symmetrical left & right 3D ear-cup housings + plush dark inner cushions + metallic accents
        let ay = abs(hp.y);
        let cup_d = length(vec2<f32>(hp.x / 5.7, (hp.z + 1.2) / 6.9)) - 1.0;
        let outer_cup = length(max(vec2<f32>(cup_d * 5.9, abs(ay - 19.9) - 2.1), vec2<f32>(0.0)))
            + min(max(cup_d * 5.9, abs(ay - 19.9) - 2.1), 0.0) - 0.9;
        let pad = length(max(vec2<f32>(cup_d * 5.4, abs(ay - 17.6) - 1.3), vec2<f32>(0.0)))
            + min(max(cup_d * 5.4, abs(ay - 17.6) - 1.3), 0.0) - 0.75;
        let cap_disc = length(vec2<f32>(hp.x, hp.z + 1.2)) - 3.0;
        let disc = max(cap_disc, abs(ay - 22.1) - 0.65);
        d = smin(band, outer_cup, 0.85);
        mat = 0.0;
        if (pad < d) { d = pad; mat = 4.0; }
        if (disc < d) { d = disc; mat = 1.0; }
    }

    return vec2<f32>(d, mat);
}

fn mapFaceAcc(q: vec3<f32>, id: i32) -> vec2<f32> {
    var d: f32 = 1e3;
    var mat: f32 = 0.0;

    // Gently curved face-hugging surface so lenses frame eyes accurately without floating off cheeks at 3/4 view!
    // Eye centers on head sphere are at q.y = +/-7.8, q.z = +0.55, q.x ~ 16.3
    let x_surf = 17.5 - 0.020 * q.y * q.y;
    let ey = abs(q.y) - 7.8;
    let ez = q.z - 0.55;
    let e2 = vec2<f32>(ey, ez);
    let dx = (abs(q.x - x_surf) - 0.72) * 0.82;

    var rim2d: f32 = 1e3;
    var lens2d: f32 = 1e3;
    if (id == 1) {
        // Round spectacles (crisp hollow circular frames)
        rim2d = abs(length(e2) - 4.75) - 0.92;
    } else if (id == 2) {
        // Square/rectangular spectacles (crisp hollow frames)
        rim2d = abs(sdRoundBox2(e2, vec2<f32>(5.2, 3.85), 0.9)) - 0.92;
    } else if (id == 3) {
        // Cool Wayfarer Sunglasses (bold colored frame + 100% solid glossy dark 3D lens!)
        let shp = sdRoundBox2(vec2<f32>(ey, ez + 0.02 * ey), vec2<f32>(5.45, 4.0), 1.35);
        rim2d = abs(shp) - 1.0;
        lens2d = shp + 0.25;
    } else if (id == 4) {
        // Crisp Heart-shaped spectacles (cute unmistakable hollow heart frames)
        rim2d = abs(sdHeart2(e2 / 6.7) * 6.7) - 0.92;
    }

    let frame = length(max(vec2<f32>(rim2d, dx), vec2<f32>(0.0))) + min(max(rim2d, dx), 0.0) - 0.22;
    d = frame;
    mat = 0.0;

    if (id == 3) {
        let l_dx = (abs(q.x - (x_surf - 0.15)) - 0.55) * 0.82;
        let lens = length(max(vec2<f32>(lens2d, l_dx), vec2<f32>(0.0)))
            + min(max(lens2d, l_dx), 0.0);
        if (lens < d) { d = lens; mat = 3.0; }
    }

    // Sleek 3D nose bridge joining left & right frames
    let bridge_z = select(1.2, 2.4, id == 3);
    let bridge = sdCapsule3(q, vec3<f32>(17.4, -3.1, bridge_z), vec3<f32>(17.4, 3.1, bridge_z), 0.78);
    if (bridge < d) { d = bridge; mat = 0.0; }

    // Thin 3D temple arms sweeping smoothly back along the sides of the head toward the ears!
    let arm_p = vec3<f32>(q.x, abs(q.y), q.z);
    let arm = sdCapsule3(arm_p, vec3<f32>(14.6, 12.6, 1.5), vec3<f32>(-1.5, 17.2, 2.2), 0.72);
    if (arm < d) { d = arm; mat = 0.0; }

    return vec2<f32>(d, mat);
}

fn mapNeckAcc(qn: vec3<f32>, id: i32, time: f32) -> vec2<f32> {
    var d: f32 = 1e3;
    var mat: f32 = 0.0;

    if (id == 1) {
        // BOW TIE: sleek neck ribbon + plump knot + bold, unmistakable flared butterfly ribbon wings!
        let band = length(vec2<f32>(length(qn.xy / vec2<f32>(0.95, 1.0)) - 12.5, qn.z)) - 1.3;
        let ay = abs(qn.y);
        let wing_h = mix(1.6, 5.4, clamp((ay - 1.2) / 9.2, 0.0, 1.0));
        let wing = sdRoundBox3(
            vec3<f32>(qn.x - 13.8, ay - 5.9, qn.z + 1.2),
            vec3<f32>(1.45, 4.9, wing_h),
            0.75
        );
        let knot = sdRoundBox3(qn - vec3<f32>(14.6, 0.0, -1.2), vec3<f32>(1.75, 2.1, 2.4), 0.75);
        d = min(band, min(wing, knot));
        mat = 0.0;
        if (knot <= d + 0.02) { mat = 7.0; }
    } else if (id == 2) {
        // LONG FORMAL NECKTIE: slim collar band + sharp Windsor knot + proud flat tapered silk blade!
        let band = length(vec2<f32>(length(qn.xy / vec2<f32>(0.95, 1.0)) - 12.5, qn.z)) - 1.15;
        // Windsor knot sitting proudly at throat
        let kz = clamp((qn.z + 3.0) / 3.8, 0.0, 1.0);
        let kw = mix(1.7, 3.2, kz);
        let knot = sdRoundBox3(qn - vec3<f32>(13.8, 0.0, -0.9), vec3<f32>(1.55, kw, 2.1), 0.55);
        // Flat thin blade hanging clearly down the chest (z from -2.2 down to -20.5)
        let t_down = clamp((-2.2 - qn.z) / 18.3, 0.0, 1.0);
        let blade_w = select(
            mix(1.55, 4.15, t_down / 0.78),
            mix(4.15, 0.35, (t_down - 0.78) / 0.22),
            t_down > 0.78
        );
        let blade_x = 14.0 - t_down * 0.6;
        let blade = sdRoundBox3(
            vec3<f32>(qn.x - blade_x, qn.y, qn.z + 11.35),
            vec3<f32>(0.95, blade_w, 9.2),
            0.4
        );
        d = min(band, smin(knot, blade, 0.45));
        mat = 0.0;
        if (knot < blade - 0.15) { mat = 7.0; }
    } else if (id == 3) {
        // PET BELL COLLAR: crisp rounded leather collar strap around neck + gleaming metallic gold bell!
        let r_col = length(qn.xy / vec2<f32>(0.96, 1.0)) - 12.6;
        let strap = sdRoundBox2(vec2<f32>(r_col, qn.z), vec2<f32>(1.45, 2.1), 0.65);
        d = strap;
        mat = 0.0;
        let bell_p = qn - vec3<f32>(14.4, 0.0, -4.6);
        let bell = length(bell_p) - 3.85;
        let groove = max(abs(bell_p.z + 0.35) - 0.38, length(bell_p) - 4.05);
        let bell_fin = max(bell, -groove * 0.4);
        if (bell_fin < d) { d = bell_fin; mat = 2.0; }
    } else if (id == 4) {
        // COZY SCARF: plush wrapped neck ring + prominent hanging front tail with crisp white stripes!
        let ring = length(vec2<f32>(length(qn.xy / vec2<f32>(0.96, 1.0)) - 12.9, qn.z)) - 2.95;
        let sway = sin(time * 3.6) * 1.1 * clamp((-1.5 - qn.z) / 16.0, 0.0, 1.0);
        let tail = sdRoundBox3(
            vec3<f32>(qn.x - 13.4, qn.y - 5.2 - sway, qn.z + 10.2),
            vec3<f32>(1.25, 3.35, 8.8),
            0.65
        );
        d = smin(ring, tail, 1.0);
        mat = 0.0;
        if (tail < ring && (abs(qn.z + 14.2) < 0.95 || abs(qn.z + 17.0) < 0.95)) {
            mat = 1.0;
        }
    }

    return vec2<f32>(d, mat);
}

fn mapBackAcc(qb: vec3<f32>, id: i32, hr: f32, wind: f32, time: f32, has_neck: bool) -> vec2<f32> {
    var d: f32 = 1e3;
    var mat: f32 = 0.0;

    if (id == 1) {
        // JUBAH KAIN TIPIS / THIN FLOWING SILK CAPE: true 0.72-thin heroic flowing fabric sheet!
        // Sweeps seamlessly from shoulders (+13.0) back past rump (-29.5) with gentle flowing waves
        let t_back = clamp((13.0 - qb.x) / 42.5, 0.0, 1.0);
        let half_w = mix(8.4, 18.2, pow(t_back, 0.85));
        let wave = (0.9 + 2.6 * wind) * sin(qb.x * 0.20 + time * (4.0 + 6.0 * wind) + qb.y * 0.13) * t_back;
        let z_base = hr * 1.05 + 3.4 - 4.8 * t_back * (1.0 - wind * 0.85) + 4.8 * wind * t_back;
        let z_arch = -0.017 * qb.y * qb.y * (1.0 - 0.55 * t_back);
        let z_sheet = z_base + z_arch + wave;

        let dx = max(qb.x - 13.0, -29.5 - qb.x);
        let dy = abs(qb.y) - half_w;
        let plan = length(max(vec2<f32>(dx, dy), vec2<f32>(0.0))) + min(max(dx, dy), 0.0) - 1.3;
        let thick = (abs(qb.z - z_sheet) - 0.72) * 0.70;
        d = length(max(vec2<f32>(plan, thick), vec2<f32>(0.0))) + min(max(plan, thick), 0.0) - 0.2;
        mat = 0.0;

        // Golden decorative hem trim line at bottom edge + golden collar clasp
        if (qb.x < -26.5) { mat = 2.0; }
        if (!has_neck) {
            let clasp = sdCapsule3(qb, vec3<f32>(13.0, -7.2, hr * 0.85 + 1.2), vec3<f32>(13.0, 7.2, hr * 0.85 + 1.2), 1.25);
            if (clasp < d) { d = clasp; mat = 2.0; }
        }
    } else if (id == 2) {
        // SAYAP MALAIKAT / SCULPTED 3D FEATHERED ANGEL WINGS: sweeping UPWARD & OUTWARD majestically!
        let flap = sin(time * 5.2) * 0.16;
        let cf = cos(flap);
        let sf = sin(flap);
        // Mirror left/right symmetrically and pivot cleanly at upper shoulder blades
        let root = vec3<f32>(4.0, 7.2, hr * 0.72 + 2.5);
        let p0 = vec3<f32>(qb.x - root.x, abs(qb.y) - root.y, qb.z - root.z);
        // Rotate around X axis by flap
        let wy = p0.y * cf + p0.z * sf;
        let wz = -p0.y * sf + p0.z * cf;
        let wx = p0.x;
        let wp = vec3<f32>(wx, wy, wz);

        // Build 4 graceful curved feathered plumes fanning UPWARD (+Z), OUTWARD (+Y), and slightly BACKWARD (-X)!
        // Primary wing arch bone (upper leading edge)
        let arch = sdCapsule3(wp, vec3<f32>(1.5, 0.0, 0.5), vec3<f32>(-4.0, 12.0, 15.5), 2.5);
        let tip1 = sdCapsule3(wp, vec3<f32>(-4.0, 12.0, 15.5), vec3<f32>(-12.5, 22.5, 21.5), 1.9);
        // Layered feathered plumes cascading downward along trailing edge
        let pl1 = sdCapsule3(wp, vec3<f32>(-3.0, 10.0, 12.5), vec3<f32>(-14.0, 20.5, 14.5), 2.1);
        let pl2 = sdCapsule3(wp, vec3<f32>(-2.5, 7.5, 8.5), vec3<f32>(-14.5, 17.5, 7.8), 2.1);
        let pl3 = sdCapsule3(wp, vec3<f32>(-2.0, 4.5, 4.5), vec3<f32>(-13.0, 13.0, 1.8), 2.0);
        let pl4 = sdCapsule3(wp, vec3<f32>(-1.0, 2.0, 1.5), vec3<f32>(-9.5, 8.0, -2.5), 1.9);

        let upper_w = smin(arch, tip1, 2.2);
        let mid_w = smin(pl1, pl2, 2.2);
        let low_w = smin(pl3, pl4, 2.0);
        let wing_3d = smin(upper_w, smin(mid_w, low_w, 2.2), 2.4);
        // Gently flatten front-to-back into a sleek sculpted feathered wing silhouette
        d = wing_3d;
        mat = 0.0;
    } else if (id == 3) {
        // TAS RANSEL / MINI 3D ADVENTURE BACKPACK: bold rounded pack + pocket + gold zip + handle + straps!
        let pack_c = vec3<f32>(-3.4, 0.0, hr * 0.92 + 7.4);
        let body = sdRoundBox3(qb - pack_c, vec3<f32>(9.0, 10.2, 6.8), 2.6);
        let pocket = sdRoundBox3(qb - (pack_c + vec3<f32>(-8.2, 0.0, -1.6)), vec3<f32>(3.0, 7.6, 3.9), 1.4);
        let handle_p = qb - (pack_c + vec3<f32>(7.8, 0.0, 5.5));
        let top_handle = max(length(vec2<f32>(length(handle_p.yz) - 3.6, handle_p.x)) - 1.0, -handle_p.z);
        // Contrasting dark shoulder straps hugging left & right shoulders cleanly
        let sp = vec3<f32>(qb.x, abs(qb.y), qb.z);
        let strap = sdCapsule3(sp, vec3<f32>(6.5, 8.4, hr * 0.86 + 3.0), vec3<f32>(12.8, 11.2, 1.0), 1.35);
        d = smin(body, pocket, 0.9);
        mat = 0.0;
        if (pocket < body - 0.15) { mat = 7.0; }
        if (top_handle < d) { d = top_handle; mat = 4.0; }
        if (strap < d) { d = strap; mat = 4.0; }
        // Gleaming metallic gold zipper bar & front clasp
        let zip_bar = sdRoundBox3(qb - (pack_c + vec3<f32>(-10.8, 0.0, 0.9)), vec3<f32>(0.85, 5.2, 0.85), 0.35);
        if (zip_bar < d) { d = zip_bar; mat = 2.0; }
    }

    return vec2<f32>(d, mat);
}

fn shadeAccColor(base_rgb: vec3<f32>, mat: i32, nrm: vec3<f32>) -> vec3<f32> {
    let ndl = dot(nrm, normalize(vec3<f32>(-0.34, 0.56, 0.75)));
    let lit = smoothstep(-0.38, 0.62, ndl);
    let hi = pow(clamp(ndl, 0.0, 1.0), 4.5) * 0.24;
    let rim = pow(1.0 - max(nrm.z, 0.0), 2.4) * 0.18;

    if (mat == 1) {
        // Soft pearl / white accent (button, pom-pom, stripe, headphone cap)
        return clamp(vec3<f32>(0.97, 0.96, 0.95) * mix(0.80, 1.03, lit) + vec3<f32>(hi * 0.8), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (mat == 2) {
        // Gleaming metallic gold (bell, cowboy buckle, cape clasp, backpack zipper)
        let g_spec = pow(clamp(ndl, 0.0, 1.0), 7.5) * 0.48;
        return clamp(vec3<f32>(0.97, 0.77, 0.24) * mix(0.66, 1.12, lit) + vec3<f32>(g_spec, g_spec * 0.92, g_spec * 0.55), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (mat == 3) {
        // Glossy 100% opaque dark tinted sunglasses lens with crisp diagonal reflection glint!
        let glint = smoothstep(0.64, 0.92, dot(nrm, normalize(vec3<f32>(-0.48, 0.72, 0.50)))) * 0.62;
        return clamp(mix(vec3<f32>(0.04, 0.05, 0.09), vec3<f32>(0.16, 0.19, 0.29), lit) + vec3<f32>(glint), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (mat == 4) {
        // Rich dark leather / charcoal trim (cowboy hatband, headphone cushions, backpack straps)
        return clamp(vec3<f32>(0.22, 0.15, 0.12) * mix(0.68, 1.16, lit) + vec3<f32>(hi * 0.5 + rim * 0.35), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (mat == 5) {
        // Ruby gem
        return clamp(vec3<f32>(0.94, 0.16, 0.34) * mix(0.75, 1.15, lit) + vec3<f32>(hi * 1.4), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (mat == 6) {
        // Sapphire gem
        return clamp(vec3<f32>(0.18, 0.54, 0.98) * mix(0.75, 1.15, lit) + vec3<f32>(hi * 1.4), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (mat == 7) {
        // Subtle darker/contrasting tone of user color (cap visor, beanie cuff, bow knot, kopiah piping, backpack pocket)
        let lum7 = dot(base_rgb, vec3<f32>(0.299, 0.587, 0.114));
        if (lum7 < 0.16) {
            // Subtle silver-velvet sheen edge for dark black Kopiah/accessories so shape pops even on black fur!
            return clamp(vec3<f32>(0.28, 0.30, 0.36) * mix(0.78, 1.18, lit) + vec3<f32>(hi * 0.6), vec3<f32>(0.0), vec3<f32>(1.0));
        }
        return clamp(base_rgb * 0.78 * mix(0.74, 1.12, lit) + vec3<f32>(hi * 0.9 + rim * 0.35), vec3<f32>(0.0), vec3<f32>(1.0));
    }

    // Main user-colored fabric / leather / velvet material
    let lum = dot(base_rgb, vec3<f32>(0.299, 0.587, 0.114));
    if (lum < 0.16) {
        // Plush matte black velvet (Kopiah / black frames) with distinct soft rim highlight
        return clamp(mix(vec3<f32>(0.06, 0.065, 0.085), vec3<f32>(0.23, 0.245, 0.29), lit) + vec3<f32>(rim * 0.75 + hi * 0.45), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return clamp(base_rgb * mix(0.74, 1.10, lit) + vec3<f32>(hi + rim * 0.38), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn shade(at: vec2<f32>) -> vec4<f32> {
    let s = max(u.view.x, 0.01);
    let aa = 1.0 / s;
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

    let do_shadow = u.p3.x > 0.01;
    let gy = vec2<f32>(1.0, 2.1);
    let p_gy = p * gy;

    for (var i: i32 = 0; i < n; i = i + 1) {
        let q = pr[i];
        let max_r = max(q.a.w, q.b.w);
        let pad = max_r + q.up.w + 8.5;
        let lo = min(q.a.xy, q.b.xy) - vec2<f32>(pad);
        let hi = max(q.a.xy, q.b.xy) + vec2<f32>(pad);
        let part = i32(q.info.x);

        if (p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y) {
            let d = cone(p, q.a.xy, q.b.xy, q.a.w, q.b.w);
            D = smin(D, d, q.up.w);
            let ba = q.b.xy - q.a.xy;
            let t = clamp(dot(p - q.a.xy, ba) / max(dot(ba, ba), 1e-3), 0.0, 1.0);
            let r = mix(q.a.w, q.b.w, t);
            let z = mix(q.a.z, q.b.z, t);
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
        }

        if (do_shadow) {
            let spad = max_r * 0.85 + 16.0;
            let s_a = q.sh.xy * gy;
            let s_b = q.sh.zw * gy;
            let slo = min(s_a, s_b) - vec2<f32>(spad);
            let shi = max(s_a, s_b) + vec2<f32>(spad);
            if (p_gy.x >= slo.x && p_gy.x <= shi.x && p_gy.y >= slo.y && p_gy.y <= shi.y) {
                let ds = cone(p_gy, s_a, s_b, q.a.w * 0.85, q.b.w * 0.85);
                S = smin(S, ds, 6.0);
                if (part == 7) {
                    contact = min(contact, ds);
                }
            }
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
            let low = select(smoothstep(0.12, 0.50, T), 1.0, u.p3.z == 3.0);
            let ear_lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
            let cat_inner = select(
                mix(u.inner.rgb, vec3<f32>(0.97, 0.68, 0.72), 0.35),
                vec3<f32>(0.34, 0.23, 0.26),
                ear_lum < 0.15
            );
            let other_inner = select(u.inner.rgb, max(u.inner.rgb, vec3<f32>(0.18, 0.19, 0.24)), ear_lum < 0.15);
            let inner_col = select(other_inner, cat_inner, u.p3.z == 0.0);
            let front_cup = smoothstep(0.08, 0.42, vF.z);
            col = mix(col, inner_col, smoothstep(2.2, -2.5, d + 2.4) * front_cup * low * 0.92);
        }
    } else if (part == 10) {
        let slot = i32(round(w.info.w));
        var ac_rgb = u.acc.rgb;
        if (slot == 1) {
            ac_rgb = u.accHead.rgb;
        } else if (slot == 2) {
            ac_rgb = u.accFace.rgb;
        } else if (slot == 3) {
            ac_rgb = u.accBack.rgb;
        }
        let acc_lum = dot(ac_rgb, vec3<f32>(0.299, 0.587, 0.114));
        if (acc_lum < 0.16) {
            // Plush dark velvet shading (Kopiah / dark Glasses / dark Cape)
            let v_t = smoothstep(-0.35, 0.72, ndl);
            let v_hi = pow(clamp(ndl, 0.0, 1.0), 3.0) * 0.10 + smoothstep(0.45, 0.92, nrm.y) * 0.06;
            col = mix(vec3<f32>(0.04, 0.045, 0.06), vec3<f32>(0.165, 0.175, 0.215), v_t) + vec3<f32>(v_hi, v_hi * 0.98, v_hi * 1.04);
        } else {
            // Cozy cel-shaded colored/metallic accessory (Cape, Bow, Collar, Glasses, Kopiah)
            let a_t = smoothstep(-0.40, 0.55, ndl);
            let a_hi = pow(clamp(ndl, 0.0, 1.0), 4.0) * 0.16;
            col = min(ac_rgb * mix(0.80, 1.08, a_t) + vec3<f32>(a_hi), vec3<f32>(1.0));
        }
    } else if (part == 11) {
        let w_t = smoothstep(-0.35, 0.58, ndl);
        let w_hi = pow(clamp(ndl, 0.0, 1.0), 5.0) * 0.22;
        col = min(vec3<f32>(0.985, 0.98, 0.96) * mix(0.86, 1.02, w_t) + vec3<f32>(w_hi), vec3<f32>(1.0));
    } else if (part == 15) {
        // Glossy tinted dark sunglasses lens with diagonal catchlight streak
        let g_t = smoothstep(-0.30, 0.72, ndl);
        let glint = smoothstep(0.60, 0.90, dot(nrm, normalize(vec3<f32>(-0.45, 0.75, 0.48)))) * 0.42;
        col = mix(vec3<f32>(0.05, 0.06, 0.09), vec3<f32>(0.18, 0.21, 0.28), g_t) + vec3<f32>(glint);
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
        let is_cat = u.p3.z == 0.0;
        // Subtle rosy cheek blush (soft warm pink on light coats, subtle peach-plum on dark)
        let cheek_d = length(vec2<f32>((abs(l) - select(0.60, 0.62, is_cat)) / 0.21, (uu + select(0.19, 0.24, is_cat)) / 0.12));
        let blush = smoothstep(1.0, 0.0, cheek_d) * select(0.22, 0.26, is_cat) * smoothstep(0.16, 0.42, base_lum);
        col = mix(col, vec3<f32>(0.98, 0.52, 0.52), blush);

        // Cute baby kitten proportions: slightly bigger & lower-set sparkling eyes leaving a high sweet forehead!
        let es = select(0.245, 0.268, is_cat) * u.p2.w;
        let ex = select(0.43, 0.44, is_cat);
        let ey_off = select(0.03, -0.02, is_cat);
        let e = vec2<f32>(abs(l) - ex, uu - ey_off) / es;
        let fw = max(aa / u.headC.w / es * 1.1 / max(0.3, abs(f)), 0.02);
        let face_col = col;
        if (abs(l) < 1.0) {
            var mode = i32(u.p1.z);
            let open = u.p1.w;
            if (mode == 0 && open < 0.25) { mode = 2; }
            if (mode == 0 || mode == 4) {
                let g = vec2<f32>(e.x, e.y / mix(0.4, 1.0, open));
                let r = length(g);
                // Soft upper eyelid lash curve on baby kitten eyes for unmistakable warmth & cuteness!
                if (is_cat) {
                    let lash_d = max(abs(length(vec2<f32>(g.x * 0.94, g.y - 0.06)) - 1.04) - 0.09, -g.y + 0.12);
                    let lash_col = select(vec3<f32>(0.10, 0.08, 0.09), vec3<f32>(0.02, 0.02, 0.03), dark_coat > 0.5);
                    col = mix(col, lash_col, cover(lash_d, fw * 1.2) * 0.78);
                }
                // Subtle soft eye socket rim for crisp separation
                col = mix(col, col * 0.78, cover(r - 1.07, fw * 1.4) * smoothstep(0.05, 0.25, base_lum));
                // Rich jewel-like gradient iris (deeper top, luminous warm lower crescent)
                let iris_col = mix(u.eye.rgb * 0.78, min(u.eye.rgb * 1.16, vec3<f32>(1.0)), smoothstep(0.38, -0.78, g.y));
                col = mix(col, iris_col, cover(r - 1.0, fw));
                // Glossy pupil with subtle warm lower bounce glow
                let p_cov = cover(r - u.p3.y, fw);
                let p_glow = cover(length(g - vec2<f32>(0.05, -0.35)) - u.p3.y * 0.48, fw * 1.6) * 0.20;
                let pupil_col = mix(u.pupil.rgb, max(u.eye.rgb, vec3<f32>(0.25)), p_glow);
                col = mix(col, pupil_col, p_cov);
                // Triple crisp sparkling catchlights for big soulful baby kitten eyes!
                let gl = select(0.17, 0.24, u.p3.y > 0.8);
                col = mix(col, vec3<f32>(1.0), cover(length(g - vec2<f32>(-0.27, 0.30)) - gl * select(1.0, 1.12, is_cat), fw));
                col = mix(col, vec3<f32>(1.0), cover(length(g - vec2<f32>(0.26, -0.26)) - gl * 0.50, fw) * 0.84);
                if (is_cat) {
                    col = mix(col, vec3<f32>(1.0), cover(length(g - vec2<f32>(-0.46, 0.04)) - gl * 0.28, fw) * 0.65);
                }
                if (mode == 4) {
                    // Cute furrowed grumpy V-eyelid & brow angled inward toward the nose!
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

        // Delicate cute kitten whiskers & classic ':3' cat smile (for Animal::Cat!)
        if (is_cat && f > 0.08) {
            let line_ink = select(
                vec3<f32>(0.24, 0.17, 0.16),
                vec3<f32>(0.54, 0.57, 0.64),
                dark_coat > 0.45
            );
            // 3 delicate curved kitten whiskers on left & right muzzle pads
            let wl = abs(l);
            if (wl > 0.44 && wl < 0.94) {
                let t_w = (wl - 0.44) / 0.50;
                let w1 = abs((uu + 0.24) - (0.04 * t_w - 0.02 * t_w * t_w));
                let w2 = abs((uu + 0.32) - (-0.01 * t_w - 0.03 * t_w * t_w));
                let w3 = abs((uu + 0.40) - (-0.06 * t_w - 0.03 * t_w * t_w));
                let wd = min(w1, min(w2, w3)) - 0.011 * (1.0 - 0.35 * t_w);
                let w_cov = cover(wd, fa * 0.9) * smoothstep(0.44, 0.50, wl) * smoothstep(0.94, 0.84, wl);
                col = mix(col, line_ink, w_cov * select(0.55, 0.48, dark_coat > 0.45));
            }
            // Adorable ':3' kitten mouth right under the nose when closed
            if (u.p2.x <= 0.03) {
                let mg = vec2<f32>(abs(l) - 0.072, uu + 0.365);
                let arc3 = max(abs(length(mg) - 0.074) - 0.013, mg.y - 0.012);
                let stem = max(abs(l) - 0.012, max(uu + 0.365, -(uu + 0.295)));
                let smile_d = min(arc3, stem);
                col = mix(col, line_ink, cover(smile_d, fa * 0.95) * select(0.75, 0.62, dark_coat > 0.45));
            }
        }

        if (u.p2.x > 0.03) {
            // Cute kawaii rounded open mouth (no scary sharp vampire fangs on any pet!)
            let k = u.p2.x;
            let g = vec2<f32>(l, uu + select(0.42, 0.43, is_cat));
            let upper_lip = 0.095 * k + 0.018 * cos(clamp(l * 16.0, -3.14159, 3.14159));
            let mth = max(length(g / vec2<f32>(0.175, 0.245 * k)) - 1.0, (g.y - upper_lip) / 0.18) * 0.18;
            // Warm berry interior & soft rounded pastel-pink tongue
            col = mix(col, vec3<f32>(0.56, 0.16, 0.23), cover(mth, fa));
            let tongue_d = (length((g + vec2<f32>(0.0, 0.155 * k)) / vec2<f32>(0.125, 0.115)) - 1.0) * 0.115;
            col = mix(col, vec3<f32>(0.98, 0.58, 0.64), cover(max(mth, tongue_d), fa));
            // Tiny adorable rounded bunny buck-tooth ONLY for Bunny (u.p3.z == 4.0)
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

    if ((u.p2.z > 0.0 || u.p3.z == 0.0 || u.p3.z == 1.0 || u.p3.z == 4.0) && isHead && vF.z > -0.25) {
        let is_cat_nose = u.p3.z == 0.0;
        let reach = select(select(select(select(0.97, 0.98, is_cat_nose), 1.12, u.p3.z == 3.0), 1.36, u.p3.z == 4.0), 1.34, u.p3.z == 1.0);
        let c = u.headC.xy + (vF.xy * reach - vU.xy * select(select(0.26, 0.26, is_cat_nose), 0.24, reach > 1.05)) * u.headC.w;
        let g = (p - c) / u.headC.w;
        let cat_nc = select(
            vec3<f32>(0.97, 0.56, 0.62),
            vec3<f32>(0.36, 0.24, 0.28),
            u.p2.z <= 0.0 && dark_coat > 0.45
        );
        let nc = select(select(vec3<f32>(0.96, 0.56, 0.58), cat_nc, is_cat_nose), vec3<f32>(0.1, 0.07, 0.07), reach > 1.05);
        let w2 = select(select(0.088, 0.095, is_cat_nose), 0.15, reach > 1.05) * max(0.55, abs(vF.z));
        let h2 = select(select(0.064, 0.068, is_cat_nose), 0.11, reach > 1.05);
        // Cute soft inverted heart/triangle shape for kitten nose!
        let tri_taper = select(1.0, mix(1.12, 0.58, clamp((-g.y + h2) / (2.0 * h2), 0.0, 1.0)), is_cat_nose);
        let n_cov = cover((length(g / vec2<f32>(w2 * tri_taper, h2)) - 1.0) * h2, aa / u.headC.w);
        col = mix(col, nc, n_cov);
        let n_hi = cover(length(g - vec2<f32>(-0.025, 0.022)) - select(0.022, 0.032, reach > 1.05), aa / u.headC.w);
        col = mix(col, vec3<f32>(1.0), n_hi * n_cov * select(0.52, 0.62, reach > 1.05));
    }

    // === True 3D Raymarched Analytical SDF Accessories with Exact Per-Pixel Z-Depth Occlusion ===
    var acc_hit: bool = false;
    var acc_z: f32 = -1e4;
    var acc_col: vec3<f32> = vec3<f32>(0.0);
    var acc_min_d: f32 = 1e3;
    let pet_z_stop = select(-1e4, best - 1.2, D <= 0.0);

    let head_acc_id = i32(round(u.headF.w));
    let face_acc_id = i32(round(u.headL.w));
    let neck_acc_id = i32(round(u.headU.w));
    let back_acc_id = i32(round(u.neckF.w));
    let hs_acc = max(u.neckL.w, 0.5);

    // 1) HEAD & FACE 3D Raymarch (shared head local orthonormal frame)
    if ((head_acc_id > 0 || face_acc_id > 0) && length(p - u.headC.xy) < 46.0 * hs_acc) {
        let hF = normalize(u.headF.xyz);
        let hL = normalize(u.headL.xyz);
        let hU = normalize(u.headU.xyz);
        let r_bound = 38.0 * hs_acc;
        var z_cur = u.headC.z + r_bound;
        let z_end = max(u.headC.z - r_bound, pet_z_stop);
        for (var step_i: i32 = 0; step_i < 42; step_i = step_i + 1) {
            if (z_cur < z_end) { break; }
            let dv = vec3<f32>(p.x - u.headC.x, p.y - u.headC.y, z_cur - u.headC.z);
            let q = vec3<f32>(dot(dv, hF), dot(dv, hL), dot(dv, hU)) / hs_acc;
            var res = vec2<f32>(1e3, 0.0);
            var slot_is_face = false;
            if (head_acc_id > 0) {
                res = mapHeadAcc(q, head_acc_id);
            }
            if (face_acc_id > 0) {
                let rf = mapFaceAcc(q, face_acc_id);
                if (rf.x < res.x) {
                    res = rf;
                    slot_is_face = true;
                }
            }
            acc_min_d = min(acc_min_d, res.x * hs_acc);
            if (res.x < 0.06) {
                // One extra half-step refinement for razor-sharp normals
                z_cur -= res.x * hs_acc * 0.5;
                if (z_cur > acc_z) {
                    let dv2 = vec3<f32>(p.x - u.headC.x, p.y - u.headC.y, z_cur - u.headC.z);
                    let q2 = vec3<f32>(dot(dv2, hF), dot(dv2, hL), dot(dv2, hU)) / hs_acc;
                    let eps = 0.18;
                    let e1 = vec3<f32>(eps, -eps, -eps);
                    let e2 = vec3<f32>(-eps, -eps, eps);
                    let e3 = vec3<f32>(-eps, eps, -eps);
                    let e4 = vec3<f32>(eps, eps, eps);
                    var n_loc: vec3<f32>;
                    if (slot_is_face) {
                        n_loc = normalize(
                            e1 * mapFaceAcc(q2 + e1, face_acc_id).x
                            + e2 * mapFaceAcc(q2 + e2, face_acc_id).x
                            + e3 * mapFaceAcc(q2 + e3, face_acc_id).x
                            + e4 * mapFaceAcc(q2 + e4, face_acc_id).x
                        );
                    } else {
                        n_loc = normalize(
                            e1 * mapHeadAcc(q2 + e1, head_acc_id).x
                            + e2 * mapHeadAcc(q2 + e2, head_acc_id).x
                            + e3 * mapHeadAcc(q2 + e3, head_acc_id).x
                            + e4 * mapHeadAcc(q2 + e4, head_acc_id).x
                        );
                    }
                    let n_view = normalize(hF * n_loc.x + hL * n_loc.y + hU * n_loc.z);
                    let base_rgb = select(u.accHead.rgb, u.accFace.rgb, slot_is_face);
                    acc_hit = true;
                    acc_z = z_cur;
                    acc_col = shadeAccColor(base_rgb, i32(round(res.y)), n_view);
                }
                break;
            }
            z_cur -= max(res.x * hs_acc * 0.58, 0.22);
        }
    }

    // 2) NECK 3D Raymarch (Collar, Bow, Long Tie, Scarf — back half auto-occluded behind neck!)
    let ns_acc = max(u.neckC.w, 0.5);
    if (neck_acc_id > 0 && length(p - u.neckC.xy) < 38.0 * ns_acc) {
        let nF = normalize(u.neckF.xyz);
        let nL = normalize(u.neckL.xyz);
        let nU = normalize(u.neckU.xyz);
        let r_bound = 30.0 * ns_acc;
        var z_cur = u.neckC.z + r_bound;
        let z_end = max(u.neckC.z - r_bound, pet_z_stop);
        for (var step_i: i32 = 0; step_i < 36; step_i = step_i + 1) {
            if (z_cur < z_end) { break; }
            let dv = vec3<f32>(p.x - u.neckC.x, p.y - u.neckC.y, z_cur - u.neckC.z);
            let q = vec3<f32>(dot(dv, nF), dot(dv, nL), dot(dv, nU)) / ns_acc;
            let res = mapNeckAcc(q, neck_acc_id, u.view.w);
            acc_min_d = min(acc_min_d, res.x * ns_acc);
            if (res.x < 0.06) {
                z_cur -= res.x * ns_acc * 0.5;
                if (z_cur > acc_z) {
                    let dv2 = vec3<f32>(p.x - u.neckC.x, p.y - u.neckC.y, z_cur - u.neckC.z);
                    let q2 = vec3<f32>(dot(dv2, nF), dot(dv2, nL), dot(dv2, nU)) / ns_acc;
                    let eps = 0.18;
                    let e1 = vec3<f32>(eps, -eps, -eps);
                    let e2 = vec3<f32>(-eps, -eps, eps);
                    let e3 = vec3<f32>(-eps, eps, -eps);
                    let e4 = vec3<f32>(eps, eps, eps);
                    let n_loc = normalize(
                        e1 * mapNeckAcc(q2 + e1, neck_acc_id, u.view.w).x
                        + e2 * mapNeckAcc(q2 + e2, neck_acc_id, u.view.w).x
                        + e3 * mapNeckAcc(q2 + e3, neck_acc_id, u.view.w).x
                        + e4 * mapNeckAcc(q2 + e4, neck_acc_id, u.view.w).x
                    );
                    let n_view = normalize(nF * n_loc.x + nL * n_loc.y + nU * n_loc.z);
                    acc_hit = true;
                    acc_z = z_cur;
                    acc_col = shadeAccColor(u.acc.rgb, i32(round(res.y)), n_view);
                }
                break;
            }
            z_cur -= max(res.x * ns_acc * 0.58, 0.22);
        }
    }

    // 3) BACK 3D Raymarch (Thin Silk Cape, Angel Wings, Mini Backpack)
    if (back_acc_id > 0 && length(p - u.backC.xy) < 58.0) {
        let bF = normalize(u.backF.xyz);
        let bL = normalize(u.backL.xyz);
        let bU = normalize(u.backU.xyz);
        let hr_acc = max(u.backC.w, 12.0);
        let wind_acc = u.neckU.w;
        let has_neck = neck_acc_id > 0;
        let r_bound = 52.0;
        var z_cur = u.backC.z + r_bound;
        let z_end = max(u.backC.z - r_bound, pet_z_stop);
        for (var step_i: i32 = 0; step_i < 44; step_i = step_i + 1) {
            if (z_cur < z_end) { break; }
            let dv = vec3<f32>(p.x - u.backC.x, p.y - u.backC.y, z_cur - u.backC.z);
            let q = vec3<f32>(dot(dv, bF), dot(dv, bL), dot(dv, bU));
            let res = mapBackAcc(q, back_acc_id, hr_acc, wind_acc, u.view.w, has_neck);
            acc_min_d = min(acc_min_d, res.x);
            if (res.x < 0.06) {
                z_cur -= res.x * 0.5;
                if (z_cur > acc_z) {
                    let dv2 = vec3<f32>(p.x - u.backC.x, p.y - u.backC.y, z_cur - u.backC.z);
                    let q2 = vec3<f32>(dot(dv2, bF), dot(dv2, bL), dot(dv2, bU));
                    let eps = 0.20;
                    let e1 = vec3<f32>(eps, -eps, -eps);
                    let e2 = vec3<f32>(-eps, -eps, eps);
                    let e3 = vec3<f32>(-eps, eps, -eps);
                    let e4 = vec3<f32>(eps, eps, eps);
                    let n_loc = normalize(
                        e1 * mapBackAcc(q2 + e1, back_acc_id, hr_acc, wind_acc, u.view.w, has_neck).x
                        + e2 * mapBackAcc(q2 + e2, back_acc_id, hr_acc, wind_acc, u.view.w, has_neck).x
                        + e3 * mapBackAcc(q2 + e3, back_acc_id, hr_acc, wind_acc, u.view.w, has_neck).x
                        + e4 * mapBackAcc(q2 + e4, back_acc_id, hr_acc, wind_acc, u.view.w, has_neck).x
                    );
                    let n_view = normalize(bF * n_loc.x + bL * n_loc.y + bU * n_loc.z);
                    acc_hit = true;
                    acc_z = z_cur;
                    acc_col = shadeAccColor(u.accBack.rgb, i32(round(res.y)), n_view);
                }
                break;
            }
            z_cur -= max(res.x * 0.58, 0.24);
        }
    }

    // Exact per-pixel Z-depth merge with pet body + unified crisp sticker outline!
    var final_D = D;
    if (acc_hit) {
        final_D = min(D, -2.0 * aa);
    } else if (acc_min_d < 1e2) {
        final_D = min(D, acc_min_d);
    }
    if (acc_hit && (D > 0.0 || acc_z > best - 0.35)) {
        // 100% solid accessory shading with exact 3D occlusion against the pet!
        col = acc_col;
    }

    let inside = cover(final_D, aa);
    let ow = u.p1.y * 1.12;
    let rim = cover(final_D - ow, aa);
    let shadow = u.p3.x * (0.85 * smoothstep(9.0, -12.0, S) + 0.75 * smoothstep(8.0, -5.0, contact));
    let halo = 0.10 * smoothstep(ow + 3.5, ow, final_D);
    var c = vec4<f32>(0.0, 0.0, 0.0, max(shadow, halo));
    c = c * (1.0 - rim) + vec4<f32>(u.outline.rgb, 1.0) * rim;
    c = c * (1.0 - inside) + vec4<f32>(col, 1.0) * inside;
    return c;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    // Analytical SDF anti-aliasing inside shade() is crisp on mobile HiDPI
    // while avoiding the 5x fragment cost of 2x2 SSAA on tile GPUs.
    return shade(pos.xy);
}
