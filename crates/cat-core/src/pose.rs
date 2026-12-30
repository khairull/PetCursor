use crate::maths::{PI_F32, clamp01, frac, random_range, smooth, wrap_angle};
use crate::toys::Plaything;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Idle,
    Walk,
    Run,
    Sit,
    Loading,
    Sleep,
    Wake,
    LeftPaw,
    RightPaw,
    BothPaws,
    Drag,
    Fall,
    Purr,
    Stretch,
    Meow,
    Roll,
    Play,
    Pet,
    Dizzy,
    Angry,
    Jump,
    Startle,
    Sneeze,
    Dance,
    Knead,
    ChaseTail,
    Backflip,
    Yawn,
    Wave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EyeMode {
    Open = 0,
    Happy = 1,
    Closed = 2,
    Dizzy = 3,
    Angry = 4,
}

impl Act {
    pub fn duration(self) -> Option<f32> {
        match self {
            Self::LeftPaw | Self::RightPaw => Some(0.42),
            Self::BothPaws => Some(0.5),
            Self::Fall => Some(2.6),
            Self::Purr => Some(2.0),
            Self::Stretch => Some(1.3),
            Self::Wake => Some(0.9),
            Self::Meow => Some(1.1),
            Self::Pet => Some(1.6),
            Self::Dizzy => Some(2.8),
            Self::Angry => Some(2.2),
            Self::Jump => Some(1.05),
            Self::Startle => Some(1.15),
            Self::Sneeze => Some(1.45),
            Self::Backflip => Some(1.25),
            Self::Knead => Some(2.4),
            Self::ChaseTail => Some(2.2),
            Self::Yawn => Some(1.6),
            Self::Wave => Some(1.4),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Pose {
    pub hip: Vec3,
    pub chest: Vec3,
    pub head: Vec3,
    pub fl: Vec3,
    pub fr: Vec3,
    pub hl: Vec3,
    pub hr: Vec3,
    pub tail_base: Vec3,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub head_roll: f32,
    pub ear_back: f32,
    pub tail_up: f32,
    pub tail_curl: f32,
    pub tail_side: f32,
    pub tail_side_curl: f32,
    pub roll_x: f32,
    pub roll_y: f32,
    pub lift: f32,
    pub hip_r: f32,
    pub chest_r: f32,
    pub eye_open: f32,
    pub mouth: f32,
    pub tuck: f32,
    pub squash: f32,
    pub tail_wave: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self::REST
    }
}

impl Pose {
    pub const REST: Self = Self {
        hip: Vec3::new(-17.0, 0.0, 33.0),
        chest: Vec3::new(11.0, 0.0, 34.0),
        head: Vec3::new(23.0, 0.0, 58.0),
        fl: Vec3::new(13.0, 7.0, 5.0),
        fr: Vec3::new(13.0, -7.0, 5.0),
        hl: Vec3::new(-20.0, 7.5, 5.0),
        hr: Vec3::new(-20.0, -7.5, 5.0),
        tail_base: Vec3::new(-11.0, 0.0, 7.0),
        head_yaw: 0.0,
        head_pitch: 0.24,
        head_roll: 0.0,
        ear_back: 0.0,
        tail_up: 0.98,
        tail_curl: 0.135,
        tail_side: 0.0,
        tail_side_curl: 0.0,
        roll_x: 0.0,
        roll_y: 0.0,
        lift: 0.0,
        hip_r: 14.5,
        chest_r: 13.5,
        eye_open: 1.0,
        mouth: 0.0,
        tuck: 0.0,
        squash: 0.0,
        tail_wave: 0.1,
    };

    const SPEED: Self = Self {
        hip: Vec3::splat(1.0),
        chest: Vec3::splat(1.0),
        head: Vec3::splat(0.82),
        fl: Vec3::splat(1.5),
        fr: Vec3::splat(1.5),
        hl: Vec3::splat(1.5),
        hr: Vec3::splat(1.5),
        tail_base: Vec3::splat(1.0),
        head_yaw: 0.8,
        head_pitch: 0.8,
        head_roll: 0.7,
        ear_back: 0.95,
        tail_up: 0.55,
        tail_curl: 0.42,
        tail_side: 0.5,
        tail_side_curl: 0.4,
        roll_x: 0.8,
        roll_y: 0.8,
        lift: 1.0,
        hip_r: 1.0,
        chest_r: 1.0,
        eye_open: 2.0,
        mouth: 1.4,
        tuck: 1.2,
        squash: 0.9,
        tail_wave: 0.6,
    };

    const CALM: Self = Self {
        hip: Vec3::splat(0.68),
        chest: Vec3::splat(0.68),
        head: Vec3::splat(0.55),
        fl: Vec3::splat(1.0),
        fr: Vec3::splat(1.0),
        hl: Vec3::splat(1.0),
        hr: Vec3::splat(1.0),
        tail_base: Vec3::splat(1.0),
        head_yaw: 0.6,
        head_pitch: 0.5,
        head_roll: 0.5,
        ear_back: 0.35,
        tail_up: 0.75,
        tail_curl: 0.7,
        tail_side: 0.5,
        tail_side_curl: 0.55,
        roll_x: 0.8,
        roll_y: 1.0,
        lift: 0.8,
        hip_r: 0.6,
        chest_r: 0.6,
        eye_open: 1.0,
        mouth: 0.7,
        tuck: 1.0,
        squash: 0.34,
        tail_wave: 1.0,
    };

    pub fn spring(a: &mut Pose, v: &mut Pose, goal: Pose, rate: f32, dt: f32) {
        let steps = ((dt * 240.0).ceil() as usize).max(1);
        let h = dt / steps as f32;
        let x: &mut [f32] = bytemuck::bytes_of_mut(a)
            .chunks_exact_mut(4)
            .map(|_| 0.0)
            .collect::<Vec<_>>()
            .leak(); // wait - let's use cast_slice_mut directly!
        let _ = x;
        let xf: &mut [f32] = bytemuck::cast_slice_mut(std::slice::from_mut(a));
        let uf: &mut [f32] = bytemuck::cast_slice_mut(std::slice::from_mut(v));
        let gf: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&goal));
        let sf: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&Self::SPEED));
        let cf: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&Self::CALM));

        for i in 0..xf.len() {
            let w = rate * sf[i];
            for _ in 0..steps {
                uf[i] = (uf[i] + w * w * h * (gf[i] - xf[i])) / (1.0 + 2.0 * cf[i] * w * h);
                xf[i] += uf[i] * h;
            }
        }
    }
}

pub struct Animator {
    pub act: Act,
    pub t: f32,
    pub time: f32,
    pub pose: Pose,
    motion: Pose,
    pub turn_rate: f32,
    pub push: f32,
    pub heading: f32,
    pub phase: f32,
    pub gait: f32,
    pub held: bool,
    pub roll_angle: f32,
    pub roll_speed: f32,
    pub loudness: f32,
    blink_at: f32,
    twitch_at: f32,
    pub toys: Plaything,
    pub toy: Plaything,
    pub toy_time: f32,
    pub toy_show: f32,
}

impl Default for Animator {
    fn default() -> Self {
        Self {
            act: Act::Idle,
            t: 0.0,
            time: 0.0,
            pose: Pose::REST,
            motion: Pose::zeroed(),
            turn_rate: 0.0,
            push: 0.0,
            heading: -2.3,
            phase: 0.0,
            gait: 1.3,
            held: false,
            roll_angle: 0.0,
            roll_speed: 5.0,
            loudness: 0.7,
            blink_at: 2.0,
            twitch_at: 3.0,
            toys: Plaything::Yarn,
            toy: Plaything::Yarn,
            toy_time: 0.0,
            toy_show: 0.0,
        }
    }
}

impl Animator {
    pub fn finished(&self) -> bool {
        self.act.duration().is_some_and(|d| self.t >= d)
    }

    pub fn play(&mut self, a: Act, restart: bool) {
        if a == self.act && !restart {
            return;
        }
        if (self.act == Act::Run && (a == Act::Idle || a == Act::Walk)) || self.act == Act::Roll {
            self.motion.squash -= 2.6;
        } else if self.act == Act::Run {
            self.motion.squash -= 1.6;
        } else if self.act == Act::Sit || self.act == Act::Sleep {
            self.motion.squash -= 1.4;
        } else if self.act == Act::Meow || self.act == Act::Purr || self.act == Act::Pet {
            self.motion.squash += 1.8;
        } else if self.act == Act::Dizzy {
            self.motion.squash -= 1.8;
        } else if self.act == Act::Angry || a == Act::Startle {
            self.motion.squash += 2.2;
        } else if a == Act::Jump {
            self.motion.squash -= 1.4;
        } else if a == Act::Sneeze {
            self.motion.squash += 0.9;
        } else if self.act == Act::BothPaws {
            self.motion.squash += 2.4;
        } else if self.act == Act::Stretch || self.act == Act::Wake {
            self.motion.squash += 1.0;
        }
        self.act = a;
        self.t = 0.0;
        if a == Act::Roll {
            self.roll_angle = 0.0;
        }
        if a == Act::Play {
            self.toy = self.toys.pick();
        }
    }

    pub fn seek(&mut self, x: f32) {
        self.t = x;
        self.toy_time = x;
        self.toy_show = if self.act == Act::Play { 1.0 } else { 0.0 };
        self.time = x;
        self.phase = x * self.gait;
        self.roll_angle = x * self.roll_speed;
        self.pose = self.target();
        self.motion = Pose::zeroed();
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        if self.held
            && matches!(self.act, Act::LeftPaw | Act::RightPaw | Act::BothPaws)
            && self.t > 0.16
        {
            self.t = 0.16;
        } else {
            self.t += dt;
        }
        if let Some(d) = self.act.duration() {
            if self.t > d {
                self.t = d;
            }
        }
        if self.act == Act::Play {
            self.toy_time = self.t;
        }
        let target_show = if self.act == Act::Play { 1.0 } else { 0.0 };
        let show_rate = if self.act == Act::Play { -9.0 } else { -16.0 };
        self.toy_show += (target_show - self.toy_show) * (1.0 - (show_rate * dt).exp());
        self.phase = frac(self.phase + self.gait * dt);
        if self.act == Act::Roll {
            self.roll_angle += self.roll_speed * dt;
        }
        if self.time > self.blink_at + 0.16 {
            self.blink_at = self.time + random_range(1.8, 4.5) as f32;
        }
        if self.time > self.twitch_at + 0.25 {
            self.twitch_at = self.time + random_range(2.5, 6.0) as f32;
        }

        let rate = match self.act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws | Act::Backflip => 46.0,
            Act::Walk | Act::Run | Act::Drag | Act::Roll | Act::ChaseTail => 34.0,
            Act::Sleep | Act::Sit | Act::Loading => 11.0,
            Act::Play | Act::Dance | Act::Knead | Act::Yawn | Act::Wave => 24.0,
            Act::Dizzy | Act::Angry => 26.0,
            Act::Jump | Act::Startle | Act::Sneeze => 36.0,
            _ => 19.0,
        };

        if !matches!(self.act, Act::Roll | Act::Backflip) && self.pose.roll_y.abs() > PI_F32 {
            self.pose.roll_y = wrap_angle(self.pose.roll_y);
            self.motion.roll_y = 0.0;
        }
        let goal = self.target();
        Pose::spring(&mut self.pose, &mut self.motion, goal, rate, dt.min(0.05));
        if matches!(self.act, Act::Roll | Act::Backflip) {
            self.pose.roll_y = goal.roll_y;
            self.motion.roll_y = 0.0;
        }
        self.pose.squash = self.pose.squash.clamp(-0.22, 0.2);
        self.pose.eye_open = clamp01(self.pose.eye_open);
        self.pose.mouth = self.pose.mouth.max(0.0);
        self.pose.tuck = clamp01(self.pose.tuck);
        self.pose.ear_back = self.pose.ear_back.clamp(-0.15, 1.0);
        if self.act != Act::Roll {
            self.pose.tail_up = self.pose.tail_up.max(-0.35);
            self.pose.tail_curl = self.pose.tail_curl.max(-0.12);
        }
    }

    pub fn eyes(&self) -> EyeMode {
        match self.act {
            Act::Sleep => {
                if self.t > 0.8 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            Act::Purr | Act::Meow | Act::Pet | Act::Dance | Act::Knead => EyeMode::Happy,
            Act::Jump => {
                if self.t > 0.18 && self.t < 0.78 {
                    EyeMode::Happy
                } else {
                    EyeMode::Open
                }
            }
            Act::Sneeze => {
                if self.t < 0.92 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            Act::Startle => EyeMode::Open,
            Act::Fall | Act::Dizzy => EyeMode::Dizzy,
            Act::Angry => EyeMode::Angry,
            Act::Play => {
                if self.toy.happy(self.t) {
                    EyeMode::Happy
                } else {
                    EyeMode::Open
                }
            }
            Act::Wake => {
                if self.t < 0.55 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            Act::Stretch => {
                if self.t > 0.35 && self.t < 0.95 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            _ => EyeMode::Open,
        }
    }

    pub fn spin(&self) -> f32 {
        match self.act {
            Act::Purr => smooth(self.t / 2.0) * 2.0 * PI_F32,
            Act::Fall => smooth(self.t / 0.8) * 4.0 * PI_F32,
            Act::ChaseTail => smooth(self.t / 2.2) * 6.0 * PI_F32,
            _ => 0.0,
        }
    }

    fn view_side(&self) -> f32 {
        if self.heading.cos() <= 0.0 { 1.0 } else { -1.0 }
    }

    fn foot(p: f32, amp: f32, lift: f32) -> Vec3 {
        let p = frac(p);
        if p < 0.55 {
            Vec3::new(amp * (1.0 - 2.0 * p / 0.55), 0.0, 0.0)
        } else {
            let q = (p - 0.55) / 0.45;
            Vec3::new(amp * (-1.0 + 2.0 * smooth(q)), 0.0, lift * (PI_F32 * q).sin())
        }
    }

    fn target(&self) -> Pose {
        let mut p = Pose::REST;
        let breathe = (self.time * 2.4).sin();
        match self.act {
            Act::Idle | Act::Purr | Act::Meow | Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                p.head.z += breathe * 0.7;
                p.chest.z += breathe * 0.4;
                p.tail_up += (self.time * 1.7).sin() * 0.14;
                p.tail_curl += (self.time * 1.7 - 0.9).sin() * 0.1;
                p.tail_side = (self.time * 1.1).sin() * 0.3;
            }
            Act::Walk => self.walk(&mut p),
            Act::Run => self.run(&mut p),
            Act::Sit => self.sit(&mut p),
            Act::Pet => {
                self.sit(&mut p);
                let w = self.time * 4.4;
                // Blissful nuzzle into owner's hand: head tilted up & swaying warmly
                p.head.z += 2.5 + w.sin() * 1.4;
                p.head.x += 2.2;
                p.head.y = (self.time * 38.0).sin() * 0.45 + (w * 0.85).sin() * 2.4;
                p.chest.y = -(self.time * 38.0).sin() * 0.35;
                p.head_pitch = 0.44 + (w * 0.9).sin() * 0.08;
                p.head_roll = (w * 0.95).sin() * 0.24;
                p.head_yaw = (w * 0.75).sin() * 0.22;
                p.ear_back = 0.28 + (self.time * 5.2).sin() * 0.08;
                p.squash = 0.04 + (w * 1.05).sin() * 0.03;
                // Happy lifted swaying tail
                p.tail_base = Vec3::new(-11.0, 0.0, 2.0);
                p.tail_up = 1.12 + (self.time * 2.8).sin() * 0.14;
                p.tail_curl = 0.26;
                p.tail_side = (self.time * 3.6).sin() * 0.65;
                p.tail_side_curl = 0.18;
                p.tail_wave = 0.16;
                // Cute alternating front-paw kneading ("making biscuits")
                let k = (self.time * 5.4).sin();
                p.fl.z += k.max(0.0) * 4.5;
                p.fr.z += (-k).max(0.0) * 4.5;
                // Soft contented smile/chirp
                p.mouth = 0.16 * (self.time * 3.2).sin().max(0.0);
            }
            Act::Dizzy => {
                self.sit(&mut p);
                if self.t < 2.25 {
                    let w = self.time * 6.5;
                    // Comical drunken side-to-side dizzy wobble
                    p.head.y = w.sin() * 6.2;
                    p.head.z += (w * 0.5).cos() * 2.2 - 1.5;
                    p.chest.y = (w - 0.6).sin() * 3.6;
                    p.head_roll = w.sin() * 0.48;
                    p.head_yaw = (self.time * 5.2).cos() * 0.42;
                    p.head_pitch = 0.06 + (self.time * 4.8).sin() * 0.16;
                    p.ear_back = 0.55;
                    p.squash = w.cos() * 0.05;
                    p.mouth = 0.36 + (self.time * 7.0).sin().abs() * 0.18;
                    p.tail_up = 0.45;
                    p.tail_side = -w.sin() * 0.65;
                    p.tail_wave = 0.18;
                } else {
                    // Funny rapid head-shake recovery!
                    let shake = self.time * 28.0;
                    p.head_yaw = shake.sin() * 0.45;
                    p.head_roll = shake.cos() * 0.24;
                    p.ear_back = 0.35;
                    p.mouth = 0.0;
                }
            }
            Act::Angry => {
                // Cute puffed-up grumpy stance: arched back, flat ears, swishing tail, stomping paws!
                let w = self.time * 11.0;
                p.hip = Vec3::new(-15.0, 0.0, 38.0 + (w * 0.5).sin() * 1.4);
                p.chest = Vec3::new(11.0, 0.0, 39.0 + (w * 0.5).cos() * 1.2);
                p.head = Vec3::new(23.0, (w * 0.7).sin() * 2.2, 51.0);
                p.hip_r = 16.5;
                p.chest_r = 15.5;
                p.head_pitch = -0.16;
                p.head_roll = (w * 0.8).sin() * 0.14;
                p.head_yaw = (w * 0.65).sin() * 0.22;
                p.ear_back = 0.95;
                p.squash = 0.05 + (w * 0.5).sin() * 0.03;
                // Alternating grumpy front-paw stomps
                let stomp = (self.time * 14.0).sin();
                p.fl = Vec3::new(14.0, 7.0, 5.0 + stomp.max(0.0) * 7.5);
                p.fr = Vec3::new(14.0, -7.0, 5.0 + (-stomp).max(0.0) * 7.5);
                p.hl = Vec3::new(-18.0, 7.5, 5.0);
                p.hr = Vec3::new(-18.0, -7.5, 5.0);
                // Rapidly swishing puffed tail
                p.tail_up = 1.38;
                p.tail_curl = 0.12;
                p.tail_side = (self.time * 12.0).sin() * 0.85;
                p.tail_wave = 0.32;
                // Cute grumpy scolding meow bursts
                p.mouth = 0.58 * (self.time * 5.2).sin().max(0.0);
            }
            Act::Jump => {
                if self.t < 0.22 {
                    // Springy crouch anticipation before liftoff
                    let u = smooth(self.t / 0.22);
                    p.hip = Vec3::new(-16.0, 0.0, 25.0 - 4.0 * u);
                    p.chest = Vec3::new(11.0, 0.0, 24.0 - 5.0 * u);
                    p.head = Vec3::new(24.0, 0.0, 44.0 - 6.0 * u);
                    p.head_pitch = 0.32 * u;
                    p.squash = -0.18 * u;
                    p.tail_up = 0.55;
                } else if self.t < 0.74 {
                    // High joyful parabolic leap into the air!
                    let u = (self.t - 0.22) / 0.52;
                    let arc = (u * PI_F32).sin();
                    p.lift = arc * 28.0;
                    p.hip = Vec3::new(-18.0, 0.0, 34.0 - 2.0 * arc);
                    p.chest = Vec3::new(12.0, 0.0, 38.0 + 4.0 * arc);
                    p.head = Vec3::new(24.0, 0.0, 62.0 + 3.0 * arc);
                    p.head_pitch = 0.38 * arc;
                    p.fl = Vec3::new(22.0 + 6.0 * arc, 7.0, 14.0 + 10.0 * arc);
                    p.fr = Vec3::new(22.0 + 6.0 * arc, -7.0, 14.0 + 10.0 * arc);
                    p.hl = Vec3::new(-28.0 - 6.0 * arc, 7.5, 4.0 + 5.0 * arc);
                    p.hr = Vec3::new(-28.0 - 6.0 * arc, -7.5, 4.0 + 5.0 * arc);
                    p.squash = 0.14 * arc;
                    p.tail_up = 1.25;
                    p.tail_curl = 0.18;
                    p.mouth = 0.28 * arc;
                } else {
                    // Cushioned bouncy landing squash
                    let u = (self.t - 0.74) / 0.31;
                    let land = (u * PI_F32).sin();
                    p.squash = -0.16 * land;
                    p.chest.z -= 5.0 * land;
                    p.head.z -= 6.0 * land;
                    p.tail_up = 1.05;
                }
            }
            Act::Startle => {
                if self.t < 0.50 {
                    // Classic cartoon arched-back spook jump!
                    let u = self.t / 0.50;
                    let arc = (u * PI_F32).sin();
                    p.lift = arc * 24.0;
                    p.hip = Vec3::new(-12.0, 0.0, 41.0 + 3.0 * arc);
                    p.chest = Vec3::new(9.0, 0.0, 43.0 + 4.0 * arc);
                    p.head = Vec3::new(19.0, 0.0, 56.0 + 4.0 * arc);
                    p.hip_r = 16.5;
                    p.chest_r = 15.8;
                    p.fl = Vec3::new(12.0, 7.5, 2.0);
                    p.fr = Vec3::new(12.0, -7.5, 2.0);
                    p.hl = Vec3::new(-15.0, 8.0, 2.0);
                    p.hr = Vec3::new(-15.0, -8.0, 2.0);
                    p.head_pitch = 0.08;
                    p.ear_back = 0.95;
                    p.squash = 0.12 * arc;
                    p.tail_up = 1.55;
                    p.tail_curl = 0.04;
                    p.tail_wave = 0.25;
                    p.mouth = 0.85 * arc.max(0.45);
                } else {
                    // Startled shiver & nervous look-around after landing
                    let fade = (1.0 - (self.t - 0.50) / 0.65).clamp(0.0, 1.0);
                    let shiv = (self.time * 42.0).sin() * fade;
                    p.hip = Vec3::new(-14.0, 0.0, 36.0 + 3.0 * fade);
                    p.chest = Vec3::new(11.0, shiv * 0.9, 36.0 + 3.0 * fade);
                    p.head = Vec3::new(22.0, shiv * 1.6, 56.0);
                    p.head_yaw = (self.time * 9.0).sin() * 0.36 * fade;
                    p.ear_back = 0.65 * fade;
                    p.tail_up = 1.15 + 0.3 * fade;
                    p.tail_side = (self.time * 10.0).sin() * 0.45 * fade;
                    p.mouth = 0.22 * fade;
                }
            }
            Act::Sneeze => {
                if self.t < 0.68 {
                    // "Ah... ah... ahhh..." inhaling wind-up!
                    let u = smooth(self.t / 0.68);
                    let quiver = (self.time * 28.0).sin() * 1.1 * u;
                    p.hip = Vec3::new(-15.0, 0.0, 31.0);
                    p.chest = Vec3::new(9.0 - 2.0 * u, 0.0, 35.0 + 3.0 * u);
                    p.head = Vec3::new(19.0 - 3.5 * u, quiver, 60.0 + 6.5 * u);
                    p.head_pitch = 0.24 + 0.56 * u;
                    p.head_roll = (self.time * 14.0).sin() * 0.12 * u;
                    p.ear_back = 0.55 * u;
                    p.squash = 0.12 * u;
                    p.mouth = 0.26 * u;
                    p.tail_up = 0.85;
                } else if self.t < 0.94 {
                    // "HACHOO!!" explosive adorable forward sneeze!
                    let u = (self.t - 0.68) / 0.26;
                    let burst = (u * PI_F32).sin();
                    p.lift = 11.0 * burst;
                    p.hip = Vec3::new(-14.0, 0.0, 34.0);
                    p.chest = Vec3::new(16.0, 0.0, 27.0);
                    p.head = Vec3::new(33.0, 0.0, 44.0);
                    p.head_pitch = -0.54;
                    p.fl = Vec3::new(18.0, 7.0, 5.0 + 8.0 * burst);
                    p.fr = Vec3::new(18.0, -7.0, 5.0 + 8.0 * burst);
                    p.ear_back = 0.95;
                    p.squash = -0.16;
                    p.mouth = 0.95;
                    p.tail_up = 1.42;
                } else {
                    // Cute rapid head-shake recovery after sneezing
                    let fade = (1.0 - (self.t - 0.94) / 0.51).clamp(0.0, 1.0);
                    let shake = self.time * 32.0;
                    p.head_yaw = shake.sin() * 0.44 * fade;
                    p.head_roll = shake.cos() * 0.24 * fade;
                    p.ear_back = 0.35 * fade;
                    p.mouth = 0.0;
                }
            }
            Act::Play => self.toy.apply_pose(&mut p, self.t),
            Act::Loading => {
                self.sit(&mut p);
                p.head_roll = (self.time * 2.6).sin() * 0.2;
                p.head.y = -(self.time * 2.6).sin() * 2.5;
            }
            Act::Sleep => {
                if self.t < 0.45 {
                    self.sit(&mut p);
                } else {
                    self.loaf(&mut p);
                }
            }
            Act::Wake => {
                if self.t < 0.12 {
                    self.loaf(&mut p);
                } else if self.t < 0.65 {
                    self.bow(&mut p);
                }
            }
            Act::Stretch => {
                if self.t < 1.1 {
                    self.bow(&mut p);
                    p.tail_up += (self.time * 6.0).sin() * 0.1;
                }
            }
            Act::Drag => {
                self.walk(&mut p);
                let (hl, hr) = (p.hl, p.hr);
                self.bow(&mut p);
                p.hl = hl;
                p.hr = hr;
                p.hip = Vec3::new(-13.0, 0.0, 35.0);
                p.chest = Vec3::new(15.0, 0.0, 24.0);
                p.head = Vec3::new(25.0, 0.0, 41.0);
                p.fl = Vec3::new(32.0, 5.0, 7.0);
                p.fr = Vec3::new(32.0, -5.0, 7.0);
            }
            Act::Roll => {
                p.hip = Vec3::new(-6.0, 0.0, 21.0);
                p.chest = Vec3::new(6.0, 0.0, 23.0);
                p.head = Vec3::new(9.0, 0.0, 27.0);
                p.hip_r = 18.5;
                p.chest_r = 18.0;
                p.fl = Vec3::new(12.0, 5.0, 11.0);
                p.fr = Vec3::new(12.0, -5.0, 11.0);
                p.hl = Vec3::new(3.0, 7.0, 7.0);
                p.hr = Vec3::new(3.0, -7.0, 7.0);
                p.head_pitch = -0.7;
                p.ear_back = 0.8;
                p.tuck = 1.0;
                p.tail_base = Vec3::new(-13.0, 0.0, -4.0);
                p.tail_up = -1.2;
                p.tail_curl = 0.62;
                p.tail_wave = 0.0;
                p.roll_y = self.roll_angle;
            }
            Act::Fall => {
                p.tail_up = 0.5;
                if self.t < 0.8 {
                    self.run(&mut p);
                    p.head.z += 4.0;
                } else if self.t < 2.15 {
                    let k = (self.time * 9.0).sin() * 1.5;
                    p.roll_x = PI_F32 * 0.9;
                    p.lift = 2.0;
                    p.hip = Vec3::new(-16.0, 0.0, 33.0);
                    p.chest = Vec3::new(12.0, 0.0, 34.0);
                    p.head = Vec3::new(34.0, 0.0, 37.0);
                    p.head_pitch = -0.85;
                    p.head_yaw = 0.35 * self.view_side();
                    p.fl = Vec3::new(14.0 + k, 8.0, 1.0);
                    p.fr = Vec3::new(10.0 - k, -8.0, 1.0);
                    p.hl = Vec3::new(-20.0 - k, 8.0, 1.0);
                    p.hr = Vec3::new(-16.0 + k, -8.0, 1.0);
                    p.tail_up = 0.0;
                    p.tail_curl = 0.02;
                } else {
                    self.loaf(&mut p);
                    p.head.z += 8.0;
                }
            }
            Act::Dance => {
                let w = self.time * 9.5;
                let bounce = w.sin().abs();
                p.hip = Vec3::new(-9.0, w.cos() * 2.2, 19.0 + bounce * 4.0);
                p.chest = Vec3::new(5.0, -w.cos() * 2.0, 41.0 + bounce * 5.0);
                p.head = Vec3::new(10.0, w.cos() * 2.5, 65.0 + bounce * 5.5);
                p.head_roll = w.cos() * 0.24;
                p.head_pitch = 0.2 + w.sin() * 0.14;
                p.fl = Vec3::new(22.0, 8.0, 22.0 + (w.sin() * 11.0).max(0.0));
                p.fr = Vec3::new(22.0, -8.0, 22.0 + (-w.sin() * 11.0).max(0.0));
                p.hl = Vec3::new(4.0, 11.0, 5.0);
                p.hr = Vec3::new(4.0, -11.0, 5.0);
                p.squash = (bounce - 0.5) * 0.12;
                p.tail_up = 0.85 + w.sin() * 0.25;
                p.tail_side = w.cos() * 0.7;
            }
            Act::Knead => {
                let w = self.time * 7.0;
                let l_push = w.sin().max(0.0);
                let r_push = (-w.sin()).max(0.0);
                p.hip = Vec3::new(-10.0, 0.0, 18.0);
                p.chest = Vec3::new(8.0, 0.0, 28.0 - (l_push + r_push) * 2.0);
                p.head = Vec3::new(18.0, 0.0, 50.0 - (l_push + r_push) * 1.5);
                p.head_pitch = -0.15;
                p.fl = Vec3::new(24.0, 6.0, 5.0 + l_push * 7.0);
                p.fr = Vec3::new(24.0, -6.0, 5.0 + r_push * 7.0);
                p.hl = Vec3::new(-2.0, 10.5, 5.0);
                p.hr = Vec3::new(-2.0, -10.5, 5.0);
                p.squash = -0.04 + (l_push + r_push) * 0.04;
                p.tail_side = (self.time * 2.0).sin() * 0.4;
            }
            Act::ChaseTail => {
                self.run(&mut p);
                p.head_yaw = 1.35;
                p.head_roll = 0.22;
                p.head_pitch = 0.32;
                p.head.y = 13.0;
                p.chest.y = 6.5;
                p.hip.y = -4.5;
                p.tail_up = 0.45;
                p.tail_side = 1.55;
                p.tail_side_curl = 0.65;
                p.mouth = 0.45;
            }
            Act::Backflip => {
                let u = (self.t / 1.25).clamp(0.0, 1.0);
                if u < 0.28 {
                    let u1 = smooth(u / 0.28);
                    p.lift = 0.0;
                    p.roll_y = 0.0;
                    p.squash = -0.22 * u1;
                    p.hip += Vec3::new(-4.0 * u1, 0.0, -11.0 * u1);
                    p.chest += Vec3::new(-5.0 * u1, 0.0, -9.0 * u1);
                    p.head += Vec3::new(-6.0 * u1, 0.0, -10.0 * u1);
                    p.fl = Vec3::new(6.0, 7.0, 5.0);
                    p.fr = Vec3::new(6.0, -7.0, 5.0);
                    p.head_pitch = -0.35 * u1;
                    p.ear_back = 0.65 * u1;
                    p.tail_up = 0.98 - 0.78 * u1;
                } else if u < 0.36 {
                    let p_up = (u - 0.28) / 0.08;
                    p.lift = 18.0 * p_up;
                    p.roll_y = -0.15 * p_up;
                    p.squash = 0.14 * p_up;
                    p.head_pitch = -0.42;
                    p.ear_back = 0.7;
                    p.tail_up = 0.3;
                } else if u <= 0.84 {
                    let u2 = (u - 0.36) / 0.48;
                    let arc = (u2 * PI_F32).sin();
                    p.lift = 18.0 + 42.0 * arc;
                    p.roll_y = -0.15 - smooth(u2) * (2.0 * PI_F32 - 0.15);
                    p.tuck = 1.0;
                    p.fl = Vec3::new(8.0, 6.0, 14.0);
                    p.fr = Vec3::new(8.0, -6.0, 14.0);
                    p.hl = Vec3::new(-10.0, 7.0, 14.0);
                    p.hr = Vec3::new(-10.0, -7.0, 14.0);
                    p.ear_back = 0.7;
                    p.tail_up = 0.3;
                    p.squash = 0.08 * arc;
                } else {
                    let u3 = (u - 0.84) / 0.16;
                    let land = (u3 * PI_F32).sin();
                    p.lift = 0.0;
                    p.roll_y = -2.0 * PI_F32;
                    p.squash = -0.18 * land;
                    p.hip.z -= 5.0 * land;
                    p.chest.z -= 4.0 * land;
                    p.ear_back = 0.2 * (1.0 - u3);
                }
            }
            Act::Yawn => {
                self.sit(&mut p);
                let u = (self.t / 1.6).clamp(0.0, 1.0);
                let open = (u * PI_F32).sin();
                p.mouth = open * 1.45;
                p.eye_open = 1.0 - open * 0.85;
                p.head_pitch = -0.32 * open;
                p.ear_back = 0.4 * open;
            }
            Act::Wave => {
                self.sit(&mut p);
                let wave = (self.t * 11.0).sin();
                p.fl = Vec3::new(20.0, 10.0 + wave * 7.5, 44.0);
                p.head_roll = 0.14;
                p.eye_open = 0.45;
                p.mouth = 0.35;
                p.tail_side = wave * 0.35;
            }
        }

        match self.act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let both = self.act == Act::BothPaws;
                let hit = 0.07;
                if self.t < hit {
                    let up = Vec3::new(25.0, 0.0, 32.0);
                    p.squash = 0.07;
                    if both {
                        p.lift = 9.0;
                        p.fl = up + Vec3::new(4.0, 6.0, -6.0);
                        p.fr = up + Vec3::new(4.0, -6.0, -6.0);
                        p.chest.z += 6.0;
                        p.head += Vec3::new(0.0, 0.0, 5.0);
                    } else {
                        p.chest += Vec3::new(0.0, 0.0, 4.0);
                        p.head += Vec3::new(-2.0, 0.0, 4.0);
                        if self.act == Act::LeftPaw {
                            p.fl = up + Vec3::new(0.0, 7.0, 0.0);
                        } else {
                            p.fr = up + Vec3::new(0.0, -7.0, 0.0);
                        }
                    }
                } else if self.t < 0.3 {
                    p.chest = Vec3::new(16.0, 0.0, 26.0);
                    p.head = Vec3::new(28.0, 0.0, 45.0);
                    p.head_pitch = 0.05;
                    if both || self.act == Act::LeftPaw {
                        p.fl = Vec3::new(32.0, 4.0, 5.0);
                    }
                    if both || self.act == Act::RightPaw {
                        p.fr = Vec3::new(32.0, -4.0, 5.0);
                    }
                    p.tail_up = 1.5;
                    p.squash = if both { -0.12 } else { -0.07 };
                }
            }
            Act::Meow => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.8) / 0.25));
                p.squash = 0.07 * k;
                p.head_pitch = 0.24 + 0.3 * k;
                p.head.z += 3.0 * k;
                p.mouth = k;
                p.ear_back = 0.35 * k;
            }
            Act::Purr => {
                p.head.y = (self.time * 40.0).sin() * 0.5;
                p.hip.y = -(self.time * 40.0).sin() * 0.5;
                p.head_pitch = 0.22;
                let f = self.phase;
                p.fl += Self::foot(f, 3.0, 4.0);
                p.hr += Self::foot(f, 3.0, 4.0);
                p.fr += Self::foot(f + 0.5, 3.0, 4.0);
                p.hl += Self::foot(f + 0.5, 3.0, 4.0);
            }
            _ => {}
        }

        let look = wrap_angle(-PI_F32 / 2.0 - self.heading);
        match self.act {
            Act::Sit | Act::Loading | Act::Sleep => {
                p.head_yaw = look.clamp(-0.5, 0.5);
                if self.act != Act::Sit {
                    let vs = self.view_side();
                    p.tail_side *= vs;
                    p.tail_side_curl *= vs;
                }
            }
            Act::Idle => {
                p.head_yaw = look.clamp(-0.25, 0.25);
            }
            _ => {}
        }

        if matches!(self.act, Act::Idle | Act::Walk | Act::Run) {
            let lean = self.push * 6.0;
            let bend = (self.turn_rate * 0.09).clamp(-1.0, 1.0);
            p.chest.x -= lean * 0.4;
            p.head.x -= lean;
            p.head.z -= lean.abs() * 0.3;
            p.hip.z -= (-lean).max(0.0) * 0.6;
            p.ear_back += self.push.max(0.0) * 0.5;
            p.tail_up -= self.push * 0.12;
            p.tail_side -= bend * 0.8;
            p.tail_side_curl -= bend * 0.05;
            p.head_yaw += bend * 0.35;
            p.head_roll -= bend * 0.16;
            p.head.y += bend * 3.0;
            p.hip.y -= bend * 2.0;
        }

        if matches!(
            self.act,
            Act::Idle | Act::Sit | Act::Walk | Act::Loading | Act::Play
        ) {
            if self.time > self.blink_at {
                p.eye_open = 0.0;
            }
            if self.time > self.twitch_at {
                p.ear_back += 0.3;
            }
        }
        p
    }

    fn walk(&self, p: &mut Pose) {
        let a = 11.0;
        let w = self.phase * 2.0 * PI_F32;
        p.fl += Self::foot(self.phase, a, 8.0);
        p.hr += Self::foot(self.phase + 0.08, a, 7.0);
        p.fr += Self::foot(self.phase + 0.5, a, 8.0);
        p.hl += Self::foot(self.phase + 0.58, a, 7.0);
        let bob = (w * 2.0).sin() * 1.6;
        p.hip.z += bob;
        p.chest.z -= bob * 0.6;
        p.head.z -= bob * 0.5;
        p.head.x += (w * 2.0 + 0.6).sin() * 0.9;
        p.hip.y = w.sin() * 1.2;
        p.chest.y = -w.sin();
        p.tail_up = 0.95 + (w * 2.0).sin() * 0.07;
        p.tail_side = w.sin() * 0.32;
        p.tail_curl = 0.15;
        p.tail_wave = 0.14;
        p.squash = (w * 2.0 + 0.5).sin() * 0.022;
        p.head_roll = w.sin() * 0.045;
    }

    fn run(&self, p: &mut Pose) {
        let w = self.phase * 2.0 * PI_F32;
        let (s, c) = (w.sin(), w.cos());
        p.hip = Vec3::new(-18.0 - s * 4.0, 0.0, 29.0 + c * 4.0);
        p.chest = Vec3::new(12.0 + s * 4.0, 0.0, 30.0 - c * 3.0);
        p.head = Vec3::new(27.0 + s * 3.0, 0.0, 50.0 - c * 2.5);
        p.lift = s.max(0.0) * 7.0;
        p.fl = Vec3::new(14.0 + s * 20.0, 6.0, 5.0 + c.max(0.0) * 9.0);
        p.fr = Vec3::new(
            14.0 + (w - 0.5).sin() * 20.0,
            -6.0,
            5.0 + (w - 0.5).cos().max(0.0) * 9.0,
        );
        p.hl = Vec3::new(-17.0 - s * 19.0, 6.5, 5.0 + (-c).max(0.0) * 7.0);
        p.hr = Vec3::new(
            -17.0 - (w - 0.4).sin() * 19.0,
            -6.5,
            5.0 + (-(w - 0.4).cos()).max(0.0) * 7.0,
        );
        p.squash = s * 0.05;
        p.tail_up = 0.6 + c * 0.2;
        p.tail_curl = 0.07 + s * 0.05;
        p.tail_wave = 0.16;
        p.ear_back = 0.35;
        p.hip_r = 13.5;
        p.chest_r = 12.5;
    }

    fn sit(&self, p: &mut Pose) {
        let b = (self.time * 2.1).sin();
        p.hip = Vec3::new(-8.0, 0.0, 17.0);
        p.chest = Vec3::new(4.0, 0.0, 36.5 + b * 0.5);
        p.head = Vec3::new(9.5, 0.0, 60.0 + b * 0.8);
        p.hip_r = 18.0 + b * 0.2;
        p.chest_r = 14.2;
        p.fl = Vec3::new(12.0, 5.2, 5.0);
        p.fr = Vec3::new(12.0, -5.2, 5.0);
        p.hl = Vec3::new(4.0, 10.5, 5.0);
        p.hr = Vec3::new(4.0, -10.5, 5.0);
        p.tail_base = Vec3::new(-13.0, 0.0, -8.0);
        p.tail_up = 0.08;
        p.tail_curl = 0.14 + (self.time * 1.3).sin().max(0.0) * 0.05;
        p.tail_side = 0.42 + (self.time * 0.9).sin() * 0.08;
        p.tail_side_curl = 0.22 + (self.time * 0.9 - 0.8).sin() * 0.05;
        p.tail_wave = 0.0;
    }

    fn loaf(&self, p: &mut Pose) {
        let b = (self.time * 1.6).sin();
        p.hip = Vec3::new(-12.0, 0.0, 15.0 + b * 0.5);
        p.chest = Vec3::new(6.0, 0.0, 14.0);
        p.head = Vec3::new(17.0, 3.0, 20.0 + b * 0.5);
        p.hip_r = 16.0 + b * 0.5;
        p.chest_r = 14.0;
        p.fl = Vec3::new(14.0, 7.0, 5.0);
        p.fr = Vec3::new(14.0, -7.0, 5.0);
        p.hl = Vec3::new(-6.0, 11.0, 5.0);
        p.hr = Vec3::new(-6.0, -11.0, 5.0);
        p.head_pitch = 0.1;
        p.head_roll = 0.13;
        p.tail_base = Vec3::new(-13.0, 0.0, -9.0);
        p.tail_up = 0.0;
        p.tail_curl = 0.0;
        p.tail_side = 1.0;
        p.tail_side_curl = 0.42;
        p.tail_wave = 0.0;
    }

    fn bow(&self, p: &mut Pose) {
        p.hip = Vec3::new(-14.0, 0.0, 37.0);
        p.chest = Vec3::new(15.0, 0.0, 19.0);
        p.head = Vec3::new(24.0, 0.0, 34.0);
        p.head_pitch = 0.2;
        p.fl = Vec3::new(35.0, 6.0, 5.0);
        p.fr = Vec3::new(35.0, -6.0, 5.0);
        p.tail_up = 1.2;
        p.tail_curl = 0.1;
    }
}
