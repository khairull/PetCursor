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
    pub fur: Vec4,
    pub fur2: Vec4,
    pub eye: Vec4,
    pub pupil: Vec4,
    pub outline: Vec4,
    pub line: Vec4,
    pub inner: Vec4,
    pub acc: Vec4,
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
    const CAM_S: f32 = 0.42;
    const CAM_C: f32 = 0.9075;

    pub fn project_ground(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y * Self::CAM_S)
    }

    fn new(p: Pose, heading: f32) -> Self {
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
            w.y * Self::CAM_S + w.z * Self::CAM_C,
            -w.y * Self::CAM_C + w.z * Self::CAM_S,
        )
    }

    fn proj(w: Vec3) -> Vec3 {
        Vec3::new(
            w.x + Self::ORIGIN_X,
            w.y * Self::CAM_S + w.z * Self::CAM_C + Self::ORIGIN_Y,
            -w.y * Self::CAM_C + w.z * Self::CAM_S,
        )
    }

    fn ground(w: Vec3) -> Vec2 {
        Vec2::new(
            w.x + w.z * 0.24 + Self::ORIGIN_X,
            (w.y - w.z * 0.02) * Self::CAM_S + Self::ORIGIN_Y - 1.0,
        )
    }

    fn flat(&self, p: Vec3) -> Vec2 {
        let q = Self::proj(self.world(p));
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
        let ga = Self::ground(wa);
        let gb = Self::ground(wb);
        let pa = Self::proj(wa);
        let pb = Self::proj(wb);
        let vd = self.view_dir(up.unwrap_or(Vec3::Z));
        self.o.prims.push(Prim {
            a: Vec4::new(pa.x, pa.y, pa.z, ra),
            b: Vec4::new(pb.x, pb.y, pb.z, rb),
            sh: Vec4::new(ga.x, ga.y, gb.x, gb.y),
            up: Vec4::new(vd.x, vd.y, vd.z, k),
            info: Vec4::new(part as i32 as f32, t0, t1, side),
        });
    }

    fn leg(&mut self, root: Vec3, paw: Vec3, front: bool) {
        let knee = root.lerp(paw, 0.52) + Vec3::new(if front { -2.0 } else { 4.0 }, 0.0, 0.0);
        let foot = paw + Vec3::new(3.2, 0.0, 0.0);
        self.add(
            root,
            if front { 8.0 } else { 9.4 },
            knee,
            6.7,
            if front { Part::Foreleg } else { Part::Hindleg },
            6.0,
            None,
            0.0,
            0.5,
            0.0,
        );
        self.add(
            knee,
            6.7,
            paw,
            6.0,
            if front { Part::Forelow } else { Part::Hindlow },
            4.0,
            None,
            0.5,
            1.0,
            0.0,
        );
        self.add(paw, 6.2, foot, 6.0, Part::Paw, 2.0, None, 0.0, 1.0, 0.0);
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
        Self::new(pose, heading).run(s, eyes, spinner, time, shadow, None)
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
        Self::new(pose, heading).run(s, eyes, spinner, time, shadow, toy)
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
        let axis = (self.pose.chest - self.pose.hip).normalize_or_zero();
        let dorsal = (Vec3::new(-axis.z, 0.0, axis.x) + Vec3::new(0.0, 0.0, 0.001)).normalize();
        let hr = self.pose.hip_r * s.chub;
        let cr = self.pose.chest_r * s.chub;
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

        let (cyaw, syaw) = (self.pose.head_yaw.cos(), self.pose.head_yaw.sin());
        let (cp, sp) = (self.pose.head_pitch.cos(), self.pose.head_pitch.sin());
        let (cr2, sr) = (self.pose.head_roll.cos(), self.pose.head_roll.sin());
        self.f = Vec3::new(cyaw * cp, syaw * cp, sp);
        let l0 = Vec3::new(-syaw, cyaw, 0.0);
        let u0 = self.f.cross(l0);
        self.l = l0 * cr2 + u0 * sr;
        self.u = u0 * cr2 - l0 * sr;
        self.hs = s.head * 1.1;

        let neck_end = self.pose.chest.lerp(self.pose.head, 0.6);
        self.add(
            self.pose.chest,
            cr * 0.92,
            neck_end,
            13.0 * self.hs,
            Part::Neck,
            9.0,
            Some(dorsal),
            0.0,
            1.0,
            0.0,
        );
        let r_head = 19.0 * self.hs;
        let head_u = self.u;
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

        self.leg(self.pose.chest + Vec3::new(0.0, 6.0, -3.0), self.pose.fl, true);
        self.leg(self.pose.chest + Vec3::new(0.0, -6.0, -3.0), self.pose.fr, true);
        self.leg(self.pose.hip + Vec3::new(-1.0, 7.0, -3.0), self.pose.hl, false);
        self.leg(self.pose.hip + Vec3::new(-1.0, -7.0, -3.0), self.pose.hr, false);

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
            let seg = 60.0 * s.tail * (1.0 - self.pose.tuck * 0.55) / N as f32;
            let rad = |t: f32| -> f32 {
                5.2 - 2.2 * t
                    + (s.fluff - 1.0) * 4.2 * (PI_F32 * (0.12 + t * 0.86).min(1.0)).sin()
                    + if t == 0.0 { 0.8 } else { 0.0 }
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

        // Accessories
        match s.accessory {
            Accessory::Collar | Accessory::Bow => {
                let n = self.pose.chest.lerp(self.pose.head, 0.42);
                let f = (self.pose.head - self.pose.chest).normalize_or_zero();
                let fw = (Vec3::new(f.z, 0.0, -f.x) + Vec3::new(0.001, 0.0, 0.0)).normalize();
                let r = 12.6 * s.chub.max(self.hs);
                let mut prev = n + fw * (r * 0.9);
                for i in 1..=10 {
                    let a = i as f32 / 10.0 * 2.0 * PI_F32;
                    let q = n + (fw * (a.cos() * 0.9) + Vec3::Y * a.sin()) * r;
                    self.add(prev, 2.6, q, 2.6, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
                let c = n + fw * (r + 2.5) - f;
                if s.accessory == Accessory::Collar {
                    self.add(
                        c - f * 2.5,
                        4.0,
                        c - f * 3.0,
                        4.0,
                        Part::White,
                        0.0,
                        None,
                        0.0,
                        1.0,
                        0.0,
                    );
                } else {
                    for y in [1.0_f32, -1.0] {
                        self.add(
                            c + Vec3::new(0.0, y, 0.0),
                            1.6,
                            c + Vec3::new(0.0, y * 8.5, 0.0) + f * 0.5,
                            5.0,
                            Part::Acc,
                            0.0,
                            None,
                            0.0,
                            1.0,
                            0.0,
                        );
                    }
                    self.add(
                        c + fw * 2.0,
                        2.6,
                        c + fw * 2.0,
                        2.5,
                        Part::White,
                        0.0,
                        None,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
            Accessory::Kopiah => {
                // Indonesian black velvet Kopiah / Peci sitting neatly on top of the head
                let r_bot = 10.5 * self.hs;
                let r_top = 9.4 * self.hs;
                self.add(
                    self.h(-3.2, 0.0, 14.5),
                    r_bot,
                    self.h(2.2, 0.0, 14.5),
                    r_bot,
                    Part::Acc,
                    2.0,
                    None,
                    0.0,
                    1.0,
                    0.0,
                );
                self.add(
                    self.h(-2.8, 0.0, 21.5),
                    r_top,
                    self.h(1.8, 0.0, 21.5),
                    r_top,
                    Part::Acc,
                    2.0,
                    None,
                    0.0,
                    1.0,
                    0.0,
                );
                self.add(
                    self.h(-0.5, 0.0, 14.5),
                    r_bot,
                    self.h(-0.5, 0.0, 21.5),
                    r_top,
                    Part::Acc,
                    3.0,
                    None,
                    0.0,
                    1.0,
                    0.0,
                );
            }
            Accessory::Cape => {
                let back = (self.pose.hip - self.pose.chest).normalize_or_zero();
                let n = self.pose.chest.lerp(self.pose.head, 0.32);
                let stride = ((self.pose.fl.x - 13.0).abs() * 0.025).clamp(0.0, 0.55);
                let wind = (self.pose.lift * 0.055 + self.pose.squash.abs() * 2.4 + stride).clamp(0.12, 1.0);
                let sitting = if self.pose.hip.z < 21.0 { 1.0 } else { 0.0 };
                let sway = self.pose.head_yaw * 3.5;

                // 5 overlapping cloth strips + continuous horizontal hem (19 prims total)
                let mut prev_d: Option<Vec3> = None;
                for i in 0..5 {
                    let y = -1.0 + (i as f32 / 2.0);
                    let edge = y.abs();
                    let hem_len = 1.0 + (1.0 - edge) * 0.16;
                    let freq = 4.5 + 11.0 * wind;
                    let amp = 0.8 + 4.4 * wind;
                    let w1 = (time * freq - 0.6 + y * 0.35).sin() * amp * 0.35;
                    let w2 = (time * freq - 1.5 + y * 0.35).sin() * amp * 0.75;
                    let w3 = (time * freq - 2.4 + y * 0.35).sin() * amp * 1.1;

                    let a = n + Vec3::new(-2.5, y * 6.5, 2.8);
                    let b = self.pose.chest.lerp(self.pose.hip, 0.52)
                        + dorsal * (hr * 0.82 + 2.0 + 4.5 * wind)
                        + back * (2.0 + 3.0 * wind)
                        + Vec3::new(0.0, y * 9.5 + sway * 0.3, w1);
                    let mut c = self.pose.hip
                        + dorsal * (hr * 0.85 + 2.0 + 8.0 * wind - sitting * 2.5)
                        + back * (7.0 + 11.0 * wind) * hem_len
                        + Vec3::new(0.0, y * 11.0 + sway * 0.7, w2);
                    let mut d = c
                        + back * (8.0 + 13.0 * wind) * hem_len
                        + Vec3::new(0.0, y * 2.0 + sway * 0.5, (-4.5 + 10.0 * wind) + w3);
                    if !self.rolling {
                        let min_back_z = (self.pose.hip.z + hr * 0.25).max(8.0);
                        c.z = c.z.max(min_back_z);
                        d.z = d.z.max((self.pose.hip.z - 3.0).max(6.0));
                    }
                    let r_scale = 1.0 - edge * 0.12;
                    self.add(a, 4.2 * r_scale, b, 4.7 * r_scale, Part::Acc, 2.5, None, 0.0, 1.0, 0.0);
                    self.add(b, 4.7 * r_scale, c, 5.0 * r_scale, Part::Acc, 2.5, None, 0.0, 1.0, 0.0);
                    self.add(c, 5.0 * r_scale, d, 4.0 * r_scale, Part::Acc, 2.5, None, 0.0, 1.0, 0.0);
                    if let Some(pd) = prev_d {
                        self.add(pd, 4.0, d, 4.0, Part::Acc, 2.5, None, 0.0, 1.0, 0.0);
                    }
                    prev_d = Some(d);
                }
                let f = (self.pose.head - self.pose.chest).normalize_or_zero();
                let fw = (Vec3::new(f.z, 0.0, -f.x) + Vec3::new(0.001, 0.0, 0.0)).normalize();
                let r = 12.4 * s.chub.max(self.hs);
                let o = self.pose.chest.lerp(self.pose.head, 0.4);
                let mut prev = o + fw * (r * 0.9);
                for i in 1..=10 {
                    let g = i as f32 / 10.0 * 2.0 * PI_F32;
                    let q = o + (fw * (g.cos() * 0.9) + Vec3::Y * g.sin()) * r;
                    self.add(prev, 2.8, q, 2.8, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
            }
            Accessory::Orange => {
                // Cute tangerine / jeruk sitting on top of the Capybara's head
                self.add(
                    self.h(1.0, 0.0, 19.5),
                    6.5 * self.hs,
                    self.h(1.0, 0.0, 21.0),
                    6.2 * self.hs,
                    Part::Acc,
                    1.0,
                    None,
                    0.0,
                    1.0,
                    0.0,
                );
                // Tiny stem on top
                self.add(
                    self.h(1.0, 0.0, 26.0),
                    1.4 * self.hs,
                    self.h(2.5, 2.0, 28.5),
                    1.8 * self.hs,
                    Part::White,
                    0.0,
                    None,
                    0.0,
                    1.0,
                    0.0,
                );
            }
            Accessory::Glasses => {
                // Cute round glasses frames around the eyes
                for side in [1.0_f32, -1.0] {
                    let center = self.h(18.6, side * 7.8, 0.5);
                    let mut prev = center + self.u * 4.7 * self.hs;
                    for i in 1..=12 {
                        let a = i as f32 / 12.0 * 2.0 * PI_F32;
                        let q = center + (self.u * a.cos() + self.l * a.sin()) * 4.7 * self.hs;
                        self.add(prev, 1.25 * self.hs, q, 1.25 * self.hs, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                        prev = q;
                    }
                    // Temple arm going back toward the ear
                    self.add(
                        center + self.l * side * 4.6 * self.hs,
                        1.05 * self.hs,
                        self.h(2.5, side * 16.5, 2.0),
                        1.05 * self.hs,
                        Part::Acc,
                        0.0,
                        None,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
                // Nose bridge
                self.add(
                    self.h(18.8, 3.2, 0.8),
                    1.2 * self.hs,
                    self.h(18.8, -3.2, 0.8),
                    1.2 * self.hs,
                    Part::Acc,
                    0.0,
                    None,
                    0.0,
                    1.0,
                    0.0,
                );
            }
            Accessory::Crown => {
                // Royal crown sitting on top of the head
                let base_z = 16.5;
                let mut prev = self.h(0.5, 7.5, base_z);
                for i in 1..=8 {
                    let a = i as f32 / 8.0 * 2.0 * PI_F32;
                    let q = self.h(0.5 + 7.5 * a.sin(), 7.5 * a.cos(), base_z);
                    self.add(prev, 2.1 * self.hs, q, 2.1 * self.hs, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
                for (df, dl) in [(5.5, 0.0), (-5.5, 0.0), (0.0, 6.2), (0.0, -6.2), (4.0, 4.4), (4.0, -4.4)] {
                    self.add(
                        self.h(0.5 + df * 0.8, dl * 0.8, base_z),
                        2.0 * self.hs,
                        self.h(0.5 + df, dl, base_z + 7.5),
                        1.3 * self.hs,
                        Part::Acc,
                        0.0,
                        None,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
            Accessory::Scarf => {
                // Cozy neck scarf with hanging tail
                let n = self.pose.chest.lerp(self.pose.head, 0.42);
                let f = (self.pose.head - self.pose.chest).normalize_or_zero();
                let fw = (Vec3::new(f.z, 0.0, -f.x) + Vec3::new(0.001, 0.0, 0.0)).normalize();
                let r = 13.5 * s.chub.max(self.hs);
                let mut prev = n + fw * (r * 0.9);
                for i in 1..=10 {
                    let a = i as f32 / 10.0 * 2.0 * PI_F32;
                    let q = n + (fw * (a.cos() * 0.9) + Vec3::Y * a.sin()) * r;
                    self.add(prev, 4.2, q, 4.2, Part::Acc, 1.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
                let knot = n + fw * (r + 1.5) + Vec3::new(0.0, 3.0, -1.0);
                let tail_end = knot + Vec3::new(5.0, 5.5, -14.0 + (time * 3.0).sin() * 1.5);
                self.add(knot, 4.2, tail_end, 3.4, Part::Acc, 1.0, None, 0.0, 1.0, 0.0);
            }
            Accessory::None => {}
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

        let hc = Self::proj(self.world(self.h(1.2, 0.0, 0.0)));
        let fur = Style::hex_vec(&s.fur);
        let lum = fur.x * 0.3 + fur.y * 0.59 + fur.z * 0.11;
        let line_ch = |x: f32| if lum < 0.25 { x + (1.0 - x) * 0.26 } else { x * 0.72 };

        self.o.u.head_c = Vec4::new(hc.x, hc.y, hc.z, r_head);
        self.o.u.head_f = Vec4::from((self.view_dir(self.f), 0.0));
        self.o.u.head_l = Vec4::from((self.view_dir(self.l), 0.0));
        self.o.u.head_u = Vec4::from((self.view_dir(self.u), 0.0));
        self.o.u.fur = fur;
        self.o.u.fur2 = Style::hex_vec(&s.fur2);
        self.o.u.eye = Style::hex_vec(&s.eye);
        self.o.u.pupil = Style::hex_vec(&s.pupil);
        self.o.u.outline = Style::hex_vec(&s.outline);
        self.o.u.inner = Style::hex_vec(&s.inner);
        self.o.u.acc = Style::hex_vec(&s.accessory_color);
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
        self.o.u.p3 = Vec4::new(0.17 * shadow, s.pupil_size, s.animal as i32 as f32, toy_kind);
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
