use crate::maths::{PI_F32, frac, random_range, smooth};
use crate::pose::Pose;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Plaything {
    None,
    Any,
    Yarn,
    Mouse,
    Feather,
    Fish,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Spot {
    pub p: Vec3,
    pub turn: f32,
    pub back: bool,
}

impl Plaything {
    pub const REAL: [Plaything; 4] = [
        Plaything::Yarn,
        Plaything::Mouse,
        Plaything::Feather,
        Plaything::Fish,
    ];

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "none" => Self::None,
            "any" => Self::Any,
            "mouse" => Self::Mouse,
            "feather" => Self::Feather,
            "fish" => Self::Fish,
            _ => Self::Yarn,
        }
    }

    pub fn pick(self) -> Self {
        match self {
            Self::Any => {
                let idx = (random_range(0.0, 4.0) as usize).min(3);
                Self::REAL[idx]
            }
            Self::None => Self::Yarn,
            other => other,
        }
    }

    fn bat(t: f32) -> (f32, f32, bool) {
        let c = t / 0.75;
        let n = c as i32;
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let q = frac(c);
        let high = n % 5 == 4;
        (side, q, high)
    }

    pub fn at(self, t: f32) -> Spot {
        let mut s = Spot::default();
        match self {
            Self::Mouse => {
                let u = t % 5.6;
                let g = 2.0 * PI_F32 * smooth(u / 2.8);
                s.p = Vec3::new(48.0 + 7.0 * (2.0 * g).sin(), 22.0 * g.sin(), 5.0);
                s.back = u < 2.8 && g.cos() < 0.0;
                if u > 3.1 && u < 4.6 {
                    s.p.y = (t * 42.0).sin() * 0.7;
                    s.turn = (t * 31.0).sin() * 0.05;
                }
            }
            Self::Feather => {
                s.p = Vec3::new(
                    44.0 + 3.0 * (t * 2.3).sin(),
                    16.0 * (t * 1.9).sin(),
                    45.0 + 9.0 * (t * 3.1).sin(),
                );
                s.turn = 0.45 * (t * 1.9 + 1.2).sin() + 0.12 * (t * 9.0).sin();
            }
            Self::Fish => {
                let u = t % 6.4;
                let floor = Vec3::new(42.0, 0.0, 6.0);
                let held = Vec3::new(-1.0, 0.0, 53.0);
                if u < 2.1 {
                    let q = frac(u / 0.7);
                    let hop = 4.0 * q * (1.0 - q);
                    s.p = floor + Vec3::new(0.0, 0.0, 13.0 * hop);
                    s.turn = (q * 2.0 * PI_F32).sin() * 0.5;
                } else if u < 5.4 {
                    let k = smooth((u - 2.1) / 0.4);
                    s.p = floor.lerp(held, k)
                        + Vec3::new(
                            0.0,
                            (t * 15.0).sin() * 0.8 * k,
                            (t * 15.0).sin() * 1.2 * k + 10.0 * (k * PI_F32).sin(),
                        );
                    s.turn = k * (0.25 + (t * 15.0).sin() * 0.09);
                } else {
                    let k = smooth((u - 5.4) / 0.5);
                    s.p = held.lerp(floor, k) + Vec3::new(0.0, 0.0, 10.0 * (k * PI_F32).sin());
                    s.turn = (1.0 - k) * 0.25;
                }
            }
            _ => {
                let (a, q, high) = Self::bat(t);
                let e = 1.0 - (1.0 - q) * (1.0 - q);
                s.p = Vec3::new(
                    42.0,
                    a * 12.0 * (1.0 - 2.0 * e),
                    8.5 + (if high { 34.0 } else { 4.0 }) * 4.0 * q * (1.0 - q),
                );
                s.turn = -s.p.y / 8.5;
            }
        }
        s
    }

    pub fn apply_pose(self, p: &mut Pose, t: f32) {
        let spot = self.at(t);
        let y = spot.p.y;
        let z = spot.p.z;
        p.tail_base = Vec3::new(-13.0, 0.0, -4.0);
        p.tail_up = 0.35;
        p.tail_curl = 0.1;
        p.tail_side = (t * 5.0).sin() * 0.6;
        p.tail_side_curl = (t * 5.0 - 0.9).sin() * 0.12;

        match self {
            Self::Mouse => {
                let u = t % 5.6;
                p.tail_base = Vec3::new(-11.0, 0.0, 5.0);
                p.tail_up = 1.0;
                if u < 2.8 {
                    let w = if u > 1.7 { 1.0 } else { 0.3 };
                    p.hip = Vec3::new(-15.0, (t * 17.0).sin() * 2.6 * w, 33.0);
                    p.chest = Vec3::new(9.0, 0.0, 20.0);
                    p.head = Vec3::new(20.0, y * 0.22, 35.0);
                    p.head_pitch = -0.12;
                    p.head_yaw = y * 0.034;
                    p.fl = Vec3::new(25.0, 6.0, 5.0);
                    p.fr = Vec3::new(25.0, -6.0, 5.0);
                    p.tail_side = (t * 9.0).sin() * 0.5;
                } else if u < 3.1 {
                    p.lift = 15.0 * ((u - 2.8) / 0.3 * PI_F32).sin();
                    p.squash = 0.07;
                    p.hip = Vec3::new(-10.0, 0.0, 35.0);
                    p.chest = Vec3::new(15.0, 0.0, 33.0);
                    p.head = Vec3::new(28.0, 0.0, 49.0);
                    p.head_pitch = -0.25;
                    p.fl = Vec3::new(36.0, 6.0, 20.0);
                    p.fr = Vec3::new(36.0, -6.0, 20.0);
                } else if u < 4.6 {
                    let b = (t * 12.0).sin() * 1.3;
                    p.hip = Vec3::new(-13.0, 0.0, 36.0);
                    p.chest = Vec3::new(15.0, 0.0, 21.0);
                    p.head = Vec3::new(25.0, 0.0, 38.0 + b);
                    p.head_pitch = -0.3 + b * 0.04;
                    p.head_roll = (t * 6.0).sin() * 0.12;
                    p.fl = Vec3::new(42.0, 6.0, 7.0);
                    p.fr = Vec3::new(42.0, -6.0, 7.0);
                    p.squash = if u < 3.25 { -0.1 } else { 0.0 };
                    p.tail_side = (t * 11.0).sin() * 0.5;
                } else {
                    p.hip = Vec3::new(-14.0, 0.0, 28.0);
                    p.chest = Vec3::new(6.0, 0.0, 29.0);
                    p.head = Vec3::new(17.0, 0.0, 51.0);
                    p.head_roll = 0.2;
                    p.head_pitch = -0.1;
                    p.fl = Vec3::new(24.0, 7.0, 5.0);
                    p.fr = Vec3::new(20.0, -7.0, 5.0);
                }
            }
            Self::Feather => {
                let c = t / 0.7;
                let q = frac(c);
                let jump = (c as i32) % 4 == 3;
                let left = y > 0.0;
                p.hip = Vec3::new(-9.0, 0.0, 18.0);
                p.chest = Vec3::new(3.0, 0.0, 38.0);
                p.head = Vec3::new(9.0, y * 0.18, 63.0);
                p.hip_r = 18.0;
                p.chest_r = 14.0;
                p.fl = Vec3::new(13.0, 6.0, 5.0);
                p.fr = Vec3::new(13.0, -6.0, 5.0);
                p.hl = Vec3::new(3.0, 11.0, 5.0);
                p.hr = Vec3::new(3.0, -11.0, 5.0);
                p.head_yaw = y * 0.03;
                p.head_pitch = 0.1 + (z - 47.0) * 0.02;
                p.head_roll = y * 0.01;
                if jump && q < 0.6 {
                    let k = (q / 0.6 * PI_F32).sin();
                    p.lift = 9.0 * k;
                    p.hip.z += 8.0 * k;
                    p.squash = 0.06 * k;
                    p.fl = Vec3::new(31.0, y + 5.0, z - 8.0);
                    p.fr = Vec3::new(31.0, y - 5.0, z - 8.0);
                } else {
                    let to = if q < 0.45 {
                        Vec3::new(30.0, y, z - 6.0 + 6.0 * (q / 0.45 * PI_F32).cos())
                    } else {
                        Vec3::new(23.0, if left { 8.0 } else { -8.0 }, 27.0)
                    };
                    if left {
                        p.fl = to;
                    } else {
                        p.fr = to;
                    }
                }
            }
            Self::Fish => {
                let u = t % 6.4;
                if u < 2.1 {
                    let q = frac(u / 0.7);
                    let left = ((u / 0.7) as i32) % 2 == 0;
                    crouch(p);
                    p.head.z += (z - 6.0) * 0.35;
                    p.head_pitch = -0.3 + (z - 6.0) * 0.025;
                    let paw = if q < 0.25 {
                        Vec3::new(38.0, if left { 3.0 } else { -3.0 }, 9.0)
                    } else {
                        Vec3::new(
                            28.0,
                            if left { 7.0 } else { -7.0 },
                            5.0 + 14.0 * smooth((q - 0.6) / 0.3),
                        )
                    };
                    if left {
                        p.fl = paw;
                    } else {
                        p.fr = paw;
                    }
                } else if u < 5.4 {
                    let k = (t * 15.0).sin() * 6.0;
                    p.roll_x = PI_F32 * 0.92;
                    p.lift = 2.0;
                    p.hip = Vec3::new(-16.0, 0.0, 33.0);
                    p.chest = Vec3::new(12.0, 0.0, 34.0);
                    p.head = Vec3::new(31.0, 0.0, 33.0);
                    p.head_pitch = -0.6;
                    p.head_yaw = 0.3;
                    p.fl = Vec3::new(13.0, 9.0, -4.0);
                    p.fr = Vec3::new(13.0, -9.0, -4.0);
                    p.hl = Vec3::new(-15.0 + k, 7.0, -2.0);
                    p.hr = Vec3::new(-15.0 - k, -7.0, -2.0);
                    p.tail_up = 0.0;
                    p.tail_curl = 0.03;
                    p.tail_base = Vec3::new(-13.0, 0.0, 0.0);
                } else {
                    crouch(p);
                }
            }
            _ => {
                let (a, q, high) = Self::bat(t);
                crouch(p);
                p.head.y = y * 0.3;
                p.head_yaw = y * 0.035;
                p.head_roll = -y * 0.008;
                if high {
                    p.head.z += (z - 8.0) * 0.3;
                    p.head_pitch += (z - 8.0) * 0.022;
                }
                let hit = Vec3::new(36.0, a * (12.0 - 10.0 * (q / 0.25).min(1.0)), 11.0);
                let wait = Vec3::new(30.0, -a * 13.0, 7.0 + 11.0 * smooth((q - 0.45) / 0.3));
                if q < 0.35 {
                    if a > 0.0 {
                        p.fl = hit;
                    } else {
                        p.fr = hit;
                    }
                }
                if q > 0.45 {
                    if a > 0.0 {
                        p.fr = wait;
                    } else {
                        p.fl = wait;
                    }
                }
            }
        }
    }

    pub fn happy(self, t: f32) -> bool {
        match self {
            Self::Mouse => (t % 5.6) > 3.2 && (t % 5.6) < 4.6,
            Self::Fish => (t % 6.4) > 2.6 && (t % 6.4) < 5.3,
            _ => false,
        }
    }
}

fn crouch(p: &mut Pose) {
    p.hip = Vec3::new(-11.0, 0.0, 18.0);
    p.chest = Vec3::new(6.0, 0.0, 30.0);
    p.head = Vec3::new(17.0, 0.0, 50.0);
    p.hip_r = 18.0;
    p.chest_r = 14.0;
    p.head_pitch = -0.22;
    p.fl = Vec3::new(19.0, 7.0, 5.0);
    p.fr = Vec3::new(19.0, -7.0, 5.0);
    p.hl = Vec3::new(-1.0, 11.0, 5.0);
    p.hr = Vec3::new(-1.0, -11.0, 5.0);
}
