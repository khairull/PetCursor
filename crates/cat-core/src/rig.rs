use crate::maths::{PI_F32, clamp01};
use crate::pose::{EyeMode, Pose};
use crate::style::{Accessory, Animal, Style};
use crate::toys::Plaything;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Prim {
    pub a: Vec4,
    pub b: Vec4,
    pub sh: Vec4,
    pub up: Vec4,
    pub info: Vec4,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Uniforms {
    pub view: Vec4,
    pub head_c: Vec4,
    pub head_f: Vec4,
    pub head_l: Vec4,
    pub head_u: Vec4,
    pub neck_c: Vec4,
    pub neck_f: Vec4,
    pub neck_l: Vec4,
    pub neck_u: Vec4,
    pub back_c: Vec4,
    pub back_f: Vec4,
    pub back_l: Vec4,
    pub back_u: Vec4,
    pub fur: Vec4,
    pub fur2: Vec4,
    pub eye: Vec4,
    pub pupil: Vec4,
    pub outline: Vec4,
    pub line: Vec4,
    pub inner: Vec4,
    pub acc: Vec4,
    pub acc_head: Vec4,
    pub acc_face: Vec4,
    pub acc_back: Vec4,
    pub p1: Vec4,
    pub p2: Vec4,
    pub p3: Vec4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Body = 0,
    Neck = 1,
    Head = 2,
    Foreleg = 3,
    Forelow = 4,
    Hindleg = 5,
    Hindlow = 6,
    Paw = 7,
    Ear = 8,
    Tail = 9,
    Acc = 10,
    White = 11,
    Muzzle = 12,
    ToyA = 13,
    ToyB = 14,
    Lens = 15,
}

#[derive(Debug, Clone, Default)]
pub struct RigFrame {
    pub prims: Vec<Prim>,
    pub u: Uniforms,
    pub head: Vec2,
    pub ear_top: Vec2,
    pub paw: Vec2,
}

pub struct Rig {
    o: RigFrame,
    pose: Pose,
    ch: f32,
    sh: f32,
    cx: f32,
    sx: f32,
    cy: f32,
    sy: f32,
    cam_s: f32,
    cam_c: f32,
    cam_pitch: f32,
    rolling: bool,
    f: Vec3,
    l: Vec3,
    u: Vec3,
    hs: f32,
}

impl Rig {
    pub const CANVAS_W: f32 = 240.0;
    pub const CANVAS_H: f32 = 220.0;
    pub const ORIGIN_X: f32 = 120.0;
    pub const ORIGIN_Y: f32 = 58.0;
    pub const CAM_PITCH_DEFAULT: f32 = 0.4335;
    const CAM_S: f32 = 0.42;
    const CAM_C: f32 = 0.9075;
    const ORBIT_PIVOT_Z: f32 = 34.0;

    pub fn project_ground(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y * Self::CAM_S)
    }

    fn new(p: Pose, heading: f32, cam_pitch: f32) -> Self {
        let clamped_pitch = cam_pitch.clamp(-1.45, 1.45);
        let is_default = (clamped_pitch - Self::CAM_PITCH_DEFAULT).abs() < 1e-4;
        let (cam_s, cam_c) = if is_default {
            (Self::CAM_S, Self::CAM_C)
        } else {
            (clamped_pitch.sin(), clamped_pitch.cos())
        };
        Self {
            o: RigFrame {
                prims: Vec::with_capacity(80),
                ..Default::default()
            },
            pose: p,
            ch: heading.cos(),
            sh: heading.sin(),
            cx: p.roll_x.cos(),
            sx: p.roll_x.sin(),
            cy: p.roll_y.cos(),
            sy: p.roll_y.sin(),
            cam_s,
            cam_c,
            cam_pitch: clamped_pitch,
            rolling: p.roll_x.abs() > 0.01 || p.roll_y.abs() > 0.01,
            f: Vec3::ZERO,
            l: Vec3::ZERO,
            u: Vec3::ZERO,
            hs: 1.0,
        }
    }

    fn rot(&self, v: Vec3) -> Vec3 {
        if !self.rolling {
            return v;
        }
        let a = Vec3::new(
            v.x * self.cy + v.z * self.sy,
            v.y,
            -v.x * self.sy + v.z * self.cy,
        );
        Vec3::new(
            a.x,
            a.y * self.cx - a.z * self.sx,
            a.y * self.sx + a.z * self.cx,
        )
    }

    fn world(&self, mut q: Vec3) -> Vec3 {
        const PIVOT: f32 = 23.0;
        q.z -= PIVOT;
        q = self.rot(q);
        q.z += PIVOT;
        q.x *= 1.0 - self.pose.squash * 0.5;
        q.y *= 1.0 - self.pose.squash * 0.5;
        q.z = q.z * (1.0 + self.pose.squash) + self.pose.lift;
        Vec3::new(
            q.x * self.ch - q.y * self.sh,
            q.x * self.sh + q.y * self.ch,
            q.z,
        )
    }

    fn view_dir(&self, d: Vec3) -> Vec3 {
        let q = self.rot(d);
        let w = Vec3::new(
            q.x * self.ch - q.y * self.sh,
            q.x * self.sh + q.y * self.ch,
            q.z,
        );
        Vec3::new(
            w.x,
            w.y * self.cam_s + w.z * self.cam_c,
            -w.y * self.cam_c + w.z * self.cam_s,
        )
    }

    fn proj(&self, w: Vec3) -> Vec3 {
        let pz = w.z - Self::ORBIT_PIVOT_Z;
        Vec3::new(
            w.x + Self::ORIGIN_X,
            w.y * self.cam_s + pz * self.cam_c + Self::ORIGIN_Y + Self::ORBIT_PIVOT_Z * Self::CAM_C,
            -w.y * self.cam_c + pz * self.cam_s,
        )
    }

    fn ground(&self, w: Vec3) -> Vec2 {
        Vec2::new(
            w.x + w.z * 0.24 + Self::ORIGIN_X,
            (w.y - w.z * 0.02) * Self::CAM_S + Self::ORIGIN_Y - 1.0,
        )
    }

    fn flat(&self, p: Vec3) -> Vec2 {
        let q = self.proj(self.world(p));
        Vec2::new(q.x, q.y)
    }

    fn h(&self, f: f32, l: f32, u: f32) -> Vec3 {
        self.pose.head + (self.f * f + self.l * l + self.u * u) * self.hs
    }

    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        a: Vec3,
        ra: f32,
        b: Vec3,
        rb: f32,
        part: Part,
        k: f32,
        up: Option<Vec3>,
        t0: f32,
        t1: f32,
        side: f32,
    ) {
        let wa = self.world(a);
        let wb = self.world(b);
        let ga = self.ground(wa);
        let gb = self.ground(wb);
        let pa = self.proj(wa);
        let pb = self.proj(wb);
        let vd = self.view_dir(up.unwrap_or(Vec3::Z));
        self.o.prims.push(Prim {
            a: Vec4::new(pa.x, pa.y, pa.z, ra),
            b: Vec4::new(pb.x, pb.y, pb.z, rb),
            sh: Vec4::new(ga.x, ga.y, gb.x, gb.y),
            up: Vec4::new(vd.x, vd.y, vd.z, k),
            info: Vec4::new(part as i32 as f32, t0, t1, side),
        });
    }

    fn leg(&mut self, root: Vec3, paw: Vec3, front: bool, is_cat: bool) {
        let knee = root.lerp(paw, 0.52) + Vec3::new(if front { -1.5 } else { 4.2 }, 0.0, 0.0);
        let foot = paw + Vec3::new(if is_cat { 4.0 } else { 3.2 }, 0.0, 0.0);
        let (r_root, r_knee, r_paw, r_foot, k_root, k_low) = if is_cat {
            if front {
                // Dainty slender kitten front legs with cute rounded paws
                (6.2, 5.1, 4.7, 5.1, 3.6, 2.8)
            } else {
                // Soft plump kitten haunch curving into a compact hind paw
                (8.6, 5.8, 4.9, 5.1, 4.8, 3.0)
            }
        } else {
            (
                if front { 8.0 } else { 9.4 },
                6.7,
                6.0,
                6.0,
                6.0,
                4.0,
            )
        };
        self.add(
            root,
            r_root,
            knee,
            r_knee,
            if front { Part::Foreleg } else { Part::Hindleg },
            k_root,
            None,
            0.0,
            0.5,
            0.0,
        );
        self.add(
            knee,
            r_knee,
            paw,
            r_paw,
            if front { Part::Forelow } else { Part::Hindlow },
            k_low,
            None,
            0.5,
            1.0,
            0.0,
        );
        self.add(paw, r_paw + 0.2, foot, r_foot, Part::Paw, 1.8, None, 0.0, 1.0, 0.0);
    }

    pub fn build(
        pose: Pose,
        s: &Style,
        heading: f32,
        eyes: EyeMode,
        spinner: f32,
        time: f32,
        shadow: f32,
    ) -> RigFrame {
        Self::new(pose, heading, Self::CAM_PITCH_DEFAULT)
            .run(s, eyes, spinner, time, shadow, None)
    }

    pub fn build_with_toy(
        pose: Pose,
        s: &Style,
        heading: f32,
        eyes: EyeMode,
        spinner: f32,
        time: f32,
        shadow: f32,
        toy: Option<(Plaything, f32, f32)>,
    ) -> RigFrame {
        Self::new(pose, heading, Self::CAM_PITCH_DEFAULT)
            .run(s, eyes, spinner, time, shadow, toy)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_with_toy_and_pitch(
        pose: Pose,
        s: &Style,
        heading: f32,
        eyes: EyeMode,
        spinner: f32,
        time: f32,
        shadow: f32,
        toy: Option<(Plaything, f32, f32)>,
        cam_pitch: f32,
    ) -> RigFrame {
        Self::new(pose, heading, cam_pitch).run(s, eyes, spinner, time, shadow, toy)
    }

    fn run(
        mut self,
        s: &Style,
        eyes: EyeMode,
        spinner: f32,
        time: f32,
        shadow: f32,
        toy: Option<(Plaything, f32, f32)>,
    ) -> RigFrame {
        let is_cat = s.animal == Animal::Cat;
        let axis = (self.pose.chest - self.pose.hip).normalize_or_zero();
        let dorsal = (Vec3::new(-axis.z, 0.0, axis.x) + Vec3::new(0.0, 0.0, 0.001)).normalize();
        // Petite cute baby kitten proportions: cozy compact torso with soft fluffy shoulders
        let hr = self.pose.hip_r * s.chub * if is_cat { 0.93 } else { 1.0 };
        let cr = self.pose.chest_r * s.chub * if is_cat { 0.90 } else { 1.0 };
        self.add(
            self.pose.hip,
            hr,
            self.pose.chest,
            cr,
            Part::Body,
            0.0,
            Some(dorsal),
            0.0,
            1.0,
            0.0,
        );
        if is_cat {
            // Soft fluffy kitten chest puff directly below chin tuck
            self.add(
                self.pose.chest + Vec3::new(1.8, 0.0, -3.2),
                cr * 0.80,
                self.pose.chest + Vec3::new(3.2, 0.0, -5.0),
                cr * 0.72,
                Part::Body,
                5.5,
                Some(dorsal),
                0.7,
                1.0,
                0.0,
            );
        }

        let (cyaw, syaw) = (self.pose.head_yaw.cos(), self.pose.head_yaw.sin());
        let (cp, sp) = (self.pose.head_pitch.cos(), self.pose.head_pitch.sin());
        let (cr2, sr) = (self.pose.head_roll.cos(), self.pose.head_roll.sin());
        self.f = Vec3::new(cyaw * cp, syaw * cp, sp);
        let l0 = Vec3::new(-syaw, cyaw, 0.0);
        let u0 = self.f.cross(l0);
        self.l = l0 * cr2 + u0 * sr;
        self.u = u0 * cr2 - l0 * sr;
        self.hs = s.head * if is_cat { 1.13 } else { 1.1 };

        let neck_end = self.pose.chest.lerp(self.pose.head, if is_cat { 0.54 } else { 0.6 });
        self.add(
            self.pose.chest,
            cr * if is_cat { 0.82 } else { 0.92 },
            neck_end,
            (if is_cat { 10.6 } else { 13.0 }) * self.hs,
            Part::Neck,
            if is_cat { 5.6 } else { 9.0 },
            Some(dorsal),
            0.0,
            1.0,
            0.0,
        );
        let r_head = 19.0 * self.hs;
        let head_u = self.u;
        if is_cat {
            // Adorable real baby kitten head: round domed skull + soft chubby cheeks + subtle delicate kitten snout!
            self.add(
                self.h(-2.0, 0.0, 2.2),
                17.5 * self.hs,
                self.h(1.6, 0.0, -0.8),
                16.8 * self.hs,
                Part::Head,
                6.0,
                Some(head_u),
                0.0,
                1.0,
                0.0,
            );
            // Soft chubby lower kitten cheeks (gives cute slightly-wider round baby-kitten face!)
            self.add(
                self.h(2.2, -5.6, -4.0),
                12.6 * self.hs,
                self.h(2.2, 5.6, -4.0),
                12.6 * self.hs,
                Part::Head,
                7.6,
                Some(head_u),
                0.2,
                0.8,
                0.0,
            );
            // Subtle, gentle baby-kitten muzzle slope (NO awkward thumb bump at 3/4 view; sweet kitten profile!)
            self.add(
                self.h(7.4, 0.0, -4.8),
                8.4 * self.hs,
                self.h(11.4, 0.0, -5.2),
                6.7 * self.hs,
                Part::Head,
                6.2,
                Some(head_u),
                0.5,
                1.0,
                0.0,
            );
        } else {
            self.add(
                self.h(-1.5, 0.0, 2.0),
                18.0 * self.hs,
                self.h(3.0, 0.0, -3.0),
                16.0 * self.hs,
                Part::Head,
                8.0,
                Some(head_u),
                0.0,
                1.0,
                0.0,
            );
        }

        let fox = s.animal == Animal::Fox;
        if fox || s.animal == Animal::Dog {
            self.add(
                self.h(8.0, 0.0, -6.0),
                10.0 * self.hs,
                self.h(if fox { 23.0 } else { 19.0 }, 0.0, -7.0),
                (if fox { 3.2 } else { 7.0 }) * self.hs,
                Part::Muzzle,
                5.0,
                Some(head_u),
                0.0,
                1.0,
                0.0,
            );
        }
        if s.animal == Animal::Bear {
            self.add(
                self.h(8.0, 0.0, -6.0),
                9.0 * self.hs,
                self.h(15.0, 0.0, -6.0),
                7.0 * self.hs,
                Part::Muzzle,
                3.0,
                Some(head_u),
                0.0,
                1.0,
                0.0,
            );
        }

        let e = s.ears;
        let back = self.pose.ear_back;
        let head_f = self.f;
        for side in [1.0_f32, -1.0] {
            match s.animal {
                Animal::Bunny => {
                    let flop = 0.12 + back * 0.7;
                    let mid = self.h(-3.0 - 18.0 * flop, side * 9.0, 12.0 + 22.0 * e);
                    let tip = self.h(
                        -4.0 - 46.0 * flop,
                        side * (11.0 + 6.0 * flop),
                        10.0 + 46.0 * e * (1.0 - flop * 0.5),
                    );
                    self.add(
                        self.h(-1.0, side * 7.0, 11.0),
                        6.0,
                        mid,
                        7.2,
                        Part::Ear,
                        5.0,
                        Some(head_f),
                        0.0,
                        0.5,
                        side,
                    );
                    self.add(
                        mid,
                        7.2,
                        tip,
                        3.6,
                        Part::Ear,
                        3.0,
                        Some(head_f),
                        0.5,
                        1.0,
                        side,
                    );
                }
                Animal::Bear => {
                    self.add(
                        self.h(-2.0, side * 12.0, 12.0),
                        7.0 * e,
                        self.h(-3.0 - 4.0 * back, side * 14.0, 17.0),
                        7.0 * e,
                        Part::Ear,
                        2.0,
                        Some(head_f),
                        0.0,
                        1.0,
                        side,
                    );
                }
                Animal::Dog => {
                    let mid = self.h(-3.0 - 6.0 * back, side * 20.0, 6.0);
                    let tip = self.h(-2.0 - 12.0 * back, side * 21.0, 6.0 - 15.0 * e);
                    self.add(
                        self.h(-2.0, side * 13.0, 12.0),
                        6.0,
                        mid,
                        7.5 * e,
                        Part::Ear,
                        3.0,
                        Some(head_f),
                        0.0,
                        0.5,
                        side,
                    );
                    self.add(
                        mid,
                        7.5 * e,
                        tip,
                        6.0 * e,
                        Part::Ear,
                        2.0,
                        Some(head_f),
                        0.5,
                        1.0,
                        side,
                    );
                }
                Animal::Cat => {
                    // Wide-set, softly-rounded triangular baby kitten ears perked slightly FORWARD (crisp from ALL 360°!)
                    let tall = (18.0 - 5.0 * back) * e * (1.0 - self.pose.tuck * 0.50);
                    let mid = self.h(
                        -0.6 - 4.2 * back,
                        side * (11.8 + 2.0 * back),
                        10.8 + tall * 0.52,
                    );
                    let tip = self.h(
                        0.4 - 9.0 * back,
                        side * (14.4 + 4.5 * back),
                        10.6 + tall,
                    );
                    self.add(
                        self.h(-1.2, side * 8.8, 10.0),
                        6.8 * self.hs,
                        mid,
                        4.8 * self.hs,
                        Part::Ear,
                        4.5,
                        Some(head_f),
                        0.0,
                        0.5,
                        side,
                    );
                    self.add(
                        mid,
                        4.8 * self.hs,
                        tip,
                        (2.1 + self.pose.tuck * 2.0) * self.hs,
                        Part::Ear,
                        3.4,
                        Some(head_f),
                        0.5,
                        1.0,
                        side,
                    );
                }
                _ => {
                    let tall = (24.0 - 6.0 * back) * e * (1.0 - self.pose.tuck * 0.55);
                    let mid = self.h(-2.5 - 4.0 * back, side * (11.0 + 2.0 * back), 9.0 + tall * 0.5);
                    let tip = self.h(-4.0 - 11.0 * back, side * (13.0 + 6.0 * back), 9.0 + tall);
                    self.add(
                        self.h(-2.0, side * 9.0, 7.0),
                        10.5,
                        mid,
                        6.9,
                        Part::Ear,
                        6.0,
                        Some(head_f),
                        0.0,
                        0.5,
                        side,
                    );
                    self.add(
                        mid,
                        6.9,
                        tip,
                        1.5 + self.pose.tuck * 3.0,
                        Part::Ear,
                        5.0,
                        Some(head_f),
                        0.5,
                        1.0,
                        side,
                    );
                }
            }
        }

        self.leg(self.pose.chest + Vec3::new(0.0, 5.8, -3.0), self.pose.fl, true, is_cat);
        self.leg(self.pose.chest + Vec3::new(0.0, -5.8, -3.0), self.pose.fr, true, is_cat);
        self.leg(self.pose.hip + Vec3::new(-1.0, 6.8, -3.0), self.pose.hl, false, is_cat);
        self.leg(self.pose.hip + Vec3::new(-1.0, -6.8, -3.0), self.pose.hr, false, is_cat);

        // Tail
        let mut tp = self.pose.hip + self.pose.tail_base;
        let mut el = self.pose.tail_up;
        let mut sd = self.pose.tail_side;
        if s.animal == Animal::Bunny || s.animal == Animal::Bear {
            let n = self.pose.hip + Vec3::new(-hr * 0.95, 0.0, 4.0);
            let part = if s.animal == Animal::Bunny {
                Part::White
            } else {
                Part::Tail
            };
            self.add(
                n,
                7.0 * s.tail,
                n + Vec3::new(-1.0, 0.0, 1.0),
                7.0 * s.tail,
                part,
                1.0,
                None,
                0.0,
                1.0,
                0.0,
            );
        } else {
            const N: usize = 18;
            let base_len = if is_cat { 50.0 } else { 60.0 };
            let seg = base_len * s.tail * (1.0 - self.pose.tuck * 0.55) / N as f32;
            let rad = |t: f32| -> f32 {
                if is_cat {
                    // Plush softly-fluffy kitten tail tapering gracefully to a soft rounded tip
                    let swell = (PI_F32 * (0.14 + t * 0.80).min(1.0)).sin();
                    5.6 - 1.9 * t + (s.fluff - 0.72) * 3.0 * swell + if t == 0.0 { 0.9 } else { 0.0 }
                } else {
                    5.2 - 2.2 * t
                        + (s.fluff - 1.0) * 4.2 * (PI_F32 * (0.12 + t * 0.86).min(1.0)).sin()
                        + if t == 0.0 { 0.8 } else { 0.0 }
                }
            };
            for i in 0..N {
                let mut q = tp
                    + Vec3::new(-el.cos() * sd.cos(), el.cos() * sd.sin(), el.sin()) * seg;
                if !self.rolling {
                    q.z = q.z.max(4.5);
                }
                let t0 = i as f32 / N as f32;
                let t1 = (i + 1) as f32 / N as f32;
                self.add(
                    tp,
                    rad(t0),
                    q,
                    rad(t1),
                    Part::Tail,
                    if i == 0 { 7.0 } else { 1.5 },
                    Some(Vec3::new(-1.0, 0.0, 0.0)),
                    t0,
                    t1,
                    0.0,
                );
                tp = q;
                let w = i as f32 / (N - 1) as f32;
                let share = 7.0 / N as f32 * (0.55 + 0.9 * w);
                el += self.pose.tail_curl * 1.16 * share;
                sd += (self.pose.tail_side_curl
                    + self.pose.tail_wave * (time * 3.2 - w * 3.4).sin())
                    * share;
            }
        }

        // Accessories: encode active 4-slot 3D analytical SDF IDs & independent colors into Uniforms!
        // Rendered directly in cat.wgsl with true 3D raymarching & per-pixel Z-depth occlusion.
        let worn_accessories = s.effective_accessories();
        let default_acc_vec = Style::hex_vec(&s.accessory_color);
        let mut acc_neck_col = default_acc_vec;
        let mut acc_head_col = default_acc_vec;
        let mut acc_face_col = default_acc_vec;
        let mut acc_back_col = default_acc_vec;
        let mut head_acc_id = 0.0_f32;
        let mut face_acc_id = 0.0_f32;
        let mut neck_acc_id = 0.0_f32;
        let mut back_acc_id = 0.0_f32;

        for item in &worn_accessories {
            let clean = item.color.trim();
            let eff_hex = if clean.is_empty() || clean.eq_ignore_ascii_case("auto") {
                item.kind.default_color_hex()
            } else {
                clean
            };
            let item_col = Style::hex_vec(eff_hex);
            match item.kind {
                Accessory::Kopiah => { head_acc_id = 1.0; acc_head_col = item_col; }
                Accessory::Cap => { head_acc_id = 2.0; acc_head_col = item_col; }
                Accessory::Cowboy => { head_acc_id = 3.0; acc_head_col = item_col; }
                Accessory::Crown => { head_acc_id = 4.0; acc_head_col = item_col; }
                Accessory::Beanie => { head_acc_id = 5.0; acc_head_col = item_col; }
                Accessory::Headphone => { head_acc_id = 6.0; acc_head_col = item_col; }
                Accessory::GlassesRound => { face_acc_id = 1.0; acc_face_col = item_col; }
                Accessory::GlassesSquare => { face_acc_id = 2.0; acc_face_col = item_col; }
                Accessory::GlassesShades => { face_acc_id = 3.0; acc_face_col = item_col; }
                Accessory::GlassesHeart => { face_acc_id = 4.0; acc_face_col = item_col; }
                Accessory::Bow => { neck_acc_id = 1.0; acc_neck_col = item_col; }
                Accessory::Tie => { neck_acc_id = 2.0; acc_neck_col = item_col; }
                Accessory::Collar => { neck_acc_id = 3.0; acc_neck_col = item_col; }
                Accessory::Scarf => { neck_acc_id = 4.0; acc_neck_col = item_col; }
                Accessory::Cape => { back_acc_id = 1.0; acc_back_col = item_col; }
                Accessory::Wings => { back_acc_id = 2.0; acc_back_col = item_col; }
                Accessory::Backpack => { back_acc_id = 3.0; acc_back_col = item_col; }
                Accessory::Orange | Accessory::None => {}
            }
        }

        let mut toy_kind = 0.0_f32;
        if let Some((t_kind, t_time, t_show)) = toy {
            if t_show > 0.04 && t_kind != Plaything::None {
                let spot = t_kind.at(t_time);
                let p = spot.p;
                let k = t_show;
                toy_kind = match t_kind {
                    Plaything::Mouse => 2.0,
                    Plaything::Feather => 3.0,
                    Plaything::Fish => 4.0,
                    _ => 1.0,
                };
                match t_kind {
                    Plaything::Mouse => {
                        let dir = if spot.back { -1.0 } else { 1.0 };
                        let tail = p + Vec3::new(-6.0 * dir, (t_time * 9.0).sin() * 3.0, 1.0);
                        self.add(p + Vec3::new(-4.0 * dir, 0.0, 0.0), 5.2 * k, p + Vec3::new(4.5 * dir, 0.0, -0.5), 3.0 * k, Part::ToyB, 2.0, None, 0.0, 1.0, 0.0);
                        self.add(p + Vec3::new(1.5 * dir, 2.8, 3.5), 2.3 * k, p + Vec3::new(1.5 * dir, 3.2, 4.0), 2.1 * k, Part::ToyA, 0.0, None, 0.0, 1.0, 0.0);
                        self.add(p + Vec3::new(1.5 * dir, -2.8, 3.5), 2.3 * k, p + Vec3::new(1.5 * dir, -3.2, 4.0), 2.1 * k, Part::ToyA, 0.0, None, 0.0, 1.0, 0.0);
                        self.add(p + Vec3::new(-4.0 * dir, 0.0, 0.0), 1.3 * k, tail, 0.9 * k, Part::ToyA, 0.0, None, 0.0, 1.0, 0.0);
                    }
                    Plaything::Feather => {
                        let tilt = spot.turn;
                        let dir = Vec3::new(tilt.cos(), tilt.sin(), 0.7).normalize();
                        self.add(p - dir * 8.0, 1.2 * k, p + dir * 2.0, 1.5 * k, Part::White, 0.0, None, 0.0, 1.0, 0.0);
                        self.add(p - dir * 2.0, 3.2 * k, p + dir * 7.0, 4.8 * k, Part::ToyA, 2.0, None, 0.0, 1.0, 0.0);
                        self.add(p + dir * 5.0, 4.2 * k, p + dir * 10.0, 1.8 * k, Part::ToyB, 2.0, None, 0.0, 1.0, 0.0);
                    }
                    Plaything::Fish => {
                        let s = spot.turn.sin();
                        let c = spot.turn.cos();
                        let fwd = Vec3::new(c, s, 0.0);
                        let up = Vec3::new(-s * 0.3, 0.0, 1.0);
                        self.add(p - fwd * 5.0, 4.0 * k, p + fwd * 5.0, 5.4 * k, Part::ToyA, 3.0, None, 0.0, 1.0, 0.0);
                        self.add(p + fwd * 4.0, 4.8 * k, p + fwd * 8.0, 2.8 * k, Part::ToyA, 2.0, None, 0.0, 1.0, 0.0);
                        self.add(p - fwd * 5.0, 2.2 * k, p - fwd * 10.5 + up * 3.5, 3.2 * k, Part::ToyB, 1.0, None, 0.0, 1.0, 0.0);
                        self.add(p - fwd * 5.0, 2.2 * k, p - fwd * 10.5 - up * 3.0, 3.0 * k, Part::ToyB, 1.0, None, 0.0, 1.0, 0.0);
                    }
                    _ => {
                        // Yarn ball + trailing thread
                        self.add(p, 8.8 * k, p + Vec3::new(0.2, 0.2, 0.2), 8.8 * k, Part::ToyA, 0.0, None, 0.0, 1.0, 0.0);
                        self.add(p + Vec3::new(-4.0, 3.0, -4.0), 1.6 * k, p + Vec3::new(-14.0, 6.0, -7.0), 1.4 * k, Part::ToyB, 0.0, None, 0.0, 1.0, 0.0);
                    }
                }
            }
        }

        let hc = self.proj(self.world(self.h(1.2, 0.0, 0.0)));
        // Orthonormal 3D Neck coordinate frame (centered at collar ring around throat)
        let neck_pos = self.pose.chest.lerp(self.pose.head, 0.42);
        let neck_u_raw = (self.pose.head - self.pose.chest).normalize_or_zero();
        let neck_u_dir = if neck_u_raw.length_squared() > 0.01 { neck_u_raw } else { Vec3::Z };
        let neck_l_dir = Vec3::Y;
        let neck_f_dir = neck_l_dir.cross(neck_u_dir).normalize_or_zero();
        let nc = self.proj(self.world(neck_pos));
        let neck_scale = s.chub.max(self.hs);
        let wind = (self.pose.lift * 0.08 + self.pose.squash.abs() * 3.0).clamp(0.15, 1.0);

        // Orthonormal 3D Back coordinate frame (centered on mid-spine)
        let back_pos = self.pose.chest.lerp(self.pose.hip, 0.45);
        let back_f_raw = (self.pose.chest - self.pose.hip).normalize_or_zero();
        let back_f_dir = if back_f_raw.length_squared() > 0.01 { back_f_raw } else { Vec3::X };
        let back_l_dir = Vec3::Y;
        let back_u_dir = back_f_dir.cross(back_l_dir).normalize_or_zero();
        let bc = self.proj(self.world(back_pos));

        let fur = Style::hex_vec(&s.fur);
        let lum = fur.x * 0.3 + fur.y * 0.59 + fur.z * 0.11;
        let line_ch = |x: f32| if lum < 0.25 { x + (1.0 - x) * 0.26 } else { x * 0.72 };

        self.o.u.head_c = Vec4::new(hc.x, hc.y, hc.z, r_head);
        self.o.u.head_f = Vec4::from((self.view_dir(self.f), head_acc_id));
        self.o.u.head_l = Vec4::from((self.view_dir(self.l), face_acc_id));
        self.o.u.head_u = Vec4::from((self.view_dir(self.u), neck_acc_id));
        self.o.u.neck_c = Vec4::new(nc.x, nc.y, nc.z, neck_scale);
        self.o.u.neck_f = Vec4::from((self.view_dir(neck_f_dir), back_acc_id));
        self.o.u.neck_l = Vec4::from((self.view_dir(neck_l_dir), self.hs));
        self.o.u.neck_u = Vec4::from((self.view_dir(neck_u_dir), wind));
        self.o.u.back_c = Vec4::new(bc.x, bc.y, bc.z, hr);
        self.o.u.back_f = Vec4::from((self.view_dir(back_f_dir), 0.0));
        self.o.u.back_l = Vec4::from((self.view_dir(back_l_dir), 0.0));
        self.o.u.back_u = Vec4::from((self.view_dir(back_u_dir), 0.0));
        self.o.u.fur = fur;
        self.o.u.fur2 = Style::hex_vec(&s.fur2);
        self.o.u.eye = Style::hex_vec(&s.eye);
        self.o.u.pupil = Style::hex_vec(&s.pupil);
        self.o.u.outline = Style::hex_vec(&s.outline);
        self.o.u.inner = Style::hex_vec(&s.inner);
        self.o.u.acc = acc_neck_col;
        self.o.u.acc_head = acc_head_col;
        self.o.u.acc_face = acc_face_col;
        self.o.u.acc_back = acc_back_col;
        self.o.u.line = Vec4::new(line_ch(fur.x), line_ch(fur.y), line_ch(fur.z), 1.0);
        self.o.u.p1 = Vec4::new(
            s.pattern as i32 as f32,
            3.4 * s.outline_width,
            eyes as i32 as f32,
            self.pose.eye_open,
        );
        self.o.u.p2 = Vec4::new(
            self.pose.mouth,
            spinner,
            if s.nose { 1.0 } else { 0.0 },
            s.eye_size,
        );
        let shadow_tilt_fade =
            (1.0 - ((self.cam_pitch - Self::CAM_PITCH_DEFAULT).abs() / 0.55)).clamp(0.0, 1.0);
        self.o.u.p3 = Vec4::new(
            0.17 * shadow * shadow_tilt_fade,
            s.pupil_size,
            s.animal as i32 as f32,
            toy_kind,
        );
        self.o.u.view.z = self.o.prims.len() as f32;
        self.o.u.view.w = time;
        self.o.head = Vec2::new(hc.x, hc.y);
        self.o.ear_top = Vec2::new(
            hc.x,
            self.flat(self.h(-4.0, 13.0, 38.0))
                .y
                .max(self.flat(self.h(-4.0, -13.0, 38.0)).y),
        );
        self.o.paw = self.flat(
            self.pose
                .fl
                .lerp(self.pose.fr, clamp01((self.pose.fr.x - self.pose.fl.x) / 12.0 + 0.5))
                + Vec3::new(5.0, 0.0, -4.0),
        );

        self.o
    }
}
