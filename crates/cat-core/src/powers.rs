use crate::maths::{PI_F32, random_range};
use crate::pose::Act;
use crate::style::{Power, Style};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec4};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Spark {
    pub ab: Vec4,    // x1, y1, x2, y2
    pub color: Vec4, // r, g, b, a
    pub shape: Vec4, // ra, rb, kind, turn
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glow {
    Bolt = 0,
    Flame = 1,
    Flake = 2,
    Star = 3,
    Ring = 4,
    Smoke = 5,
    Rock = 6,
    Core = 7,
}

#[derive(Clone)]
struct Bit {
    p: Vec2,
    v: Vec2,
    age: f64,
    life: f64,
    r: f32,
    grow: f32,
    turn: f32,
    spin: f32,
    kind: Glow,
    color: Vec4,
    fall: f32,
    floor: f32,
}

#[derive(Clone)]
struct ArcPath {
    pts: Vec<Vec2>,
    age: f64,
    life: f64,
    w: f32,
    color: Vec4,
}

pub struct Powers {
    bits: Vec<Bit>,
    arcs: Vec<ArcPath>,
    trail: Vec<(Vec2, f64, bool)>,
    clock: f64,
    owed: f32,
    next_idle: f64,
    strands: Vec<Vec<f32>>,
    strand_at: f64,
    kind: Power,
}

impl Default for Powers {
    fn default() -> Self {
        Self::new()
    }
}

impl Powers {
    pub fn new() -> Self {
        Self {
            bits: Vec::new(),
            arcs: Vec::new(),
            trail: Vec::new(),
            clock: 0.0,
            owed: 0.0,
            next_idle: 1.5,
            strands: Vec::new(),
            strand_at: 0.0,
            kind: Power::None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.bits.is_empty() && self.arcs.is_empty() && !self.trail.iter().any(|(_, _, on)| *on)
    }

    pub fn clear(&mut self) {
        self.bits.clear();
        self.arcs.clear();
        self.trail.clear();
    }

    fn rf(a: f32, b: f32) -> f32 {
        random_range(a as f64, b as f64) as f32
    }

    fn color_alpha(hex: &str, a: f32) -> Vec4 {
        let mut c = Style::hex_vec(hex);
        c.w = a;
        c
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt: f64,
        power: Power,
        s: &Style,
        feet: Vec2,
        k: f32,
        act: Act,
        cue: Option<Act>,
        paw: Vec2,
        drift: Vec2,
        quiet: bool,
    ) {
        if power != self.kind {
            self.clear();
            self.kind = power;
        }
        self.clock += dt;
        let d = dt as f32;
        let main = Self::color_alpha(&s.accent, 1.0);
        let second = Self::color_alpha(&s.accessory_color, 1.0);

        let f_damp = (-2.2 * dt).exp() as f32;
        for b in &mut self.bits {
            b.age += dt;
            b.v.y -= b.fall * k * d;
            b.p += (b.v + drift) * d;
            if b.fall > 0.0 && b.p.y < b.floor {
                b.p.y = b.floor;
                b.v.y *= -0.35;
                b.v.x *= 0.6;
            }
            b.v.x *= f_damp;
            if b.fall == 0.0 {
                b.v.y *= f_damp;
            }
            b.r += b.grow * k * d;
            b.turn += b.spin * d;
        }
        self.bits.retain(|b| b.age < b.life && b.r > 0.0);

        for a in &mut self.arcs {
            a.age += dt;
            for pt in &mut a.pts {
                *pt += drift * d;
            }
        }
        self.arcs.retain(|a| a.age < a.life);

        for (pt, _, _) in &mut self.trail {
            *pt += drift * d;
        }
        self.trail.retain(|(_, t, _)| self.clock - *t <= 0.34);

        if power == Power::None || quiet {
            return;
        }

        let last = self.trail.last().map(|(p, _, _)| *p).unwrap_or(feet);
        let delta = feet - last;
        let dist = delta.length();
        let speed = dist / d.max(0.001) / k.max(0.01);
        let fast = act == Act::Run || ((act == Act::Drag || act == Act::Walk) && speed > 170.0);
        self.trail.push((feet, self.clock, fast));
        let body = Vec2::new(feet.x, feet.y + 30.0 * k);

        if fast && power != Power::Lightning && dist < 600.0 {
            let div = match power {
                Power::Fire => 3.2,
                Power::Shadow => 4.5,
                _ => 6.0,
            };
            self.owed += (dist / k / div + 0.25).min(16.0);
            while self.owed >= 1.0 {
                self.owed -= 1.0;
                let u = Self::rf(0.0, 1.0);
                let at = Vec2::new(
                    last.x + delta.x * u + Self::rf(-9.0, 9.0) * k,
                    last.y + delta.y * u + Self::rf(8.0, 48.0) * k,
                );
                match power {
                    Power::Fire => self.flame(at, k, main, second),
                    Power::Ice => {
                        if Self::rf(0.0, 1.0) < 0.55 {
                            self.bits.push(Bit {
                                p: at,
                                v: Vec2::new(Self::rf(-20.0, 20.0) * k, Self::rf(-25.0, 15.0) * k),
                                age: 0.0,
                                life: Self::rf(0.6, 1.1) as f64,
                                r: Self::rf(3.0, 6.5) * k,
                                grow: -1.0,
                                turn: Self::rf(0.0, 3.0),
                                spin: Self::rf(-2.0, 2.0),
                                kind: Glow::Flake,
                                color: main,
                                fall: 0.0,
                                floor: f32::NEG_INFINITY,
                            });
                        } else {
                            self.bits.push(Bit {
                                p: Vec2::new(at.x, feet.y + Self::rf(-2.0, 5.0) * k),
                                v: Vec2::ZERO,
                                age: 0.0,
                                life: 0.9,
                                r: Self::rf(4.0, 8.0) * k,
                                grow: -4.0,
                                turn: 0.0,
                                spin: 0.0,
                                kind: Glow::Smoke,
                                color: Self::color_alpha("EAF8FF", 0.55),
                                fall: 0.0,
                                floor: f32::NEG_INFINITY,
                            });
                        }
                    }
                    Power::Quake => {
                        if Self::rf(0.0, 1.0) < 0.35 {
                            self.rock(
                                Vec2::new(at.x, feet.y + 3.0 * k),
                                k,
                                Vec2::new(Self::rf(-60.0, 60.0) * k, Self::rf(60.0, 150.0) * k),
                                feet.y + Self::rf(-6.0, 4.0) * k,
                            );
                        } else {
                            self.bits.push(Bit {
                                p: Vec2::new(at.x, feet.y + Self::rf(0.0, 6.0) * k),
                                v: Vec2::new(Self::rf(-14.0, 14.0) * k, Self::rf(5.0, 24.0) * k),
                                age: 0.0,
                                life: 0.55,
                                r: Self::rf(4.0, 8.0) * k,
                                grow: 12.0,
                                turn: 0.0,
                                spin: 0.0,
                                kind: Glow::Smoke,
                                color: Self::color_alpha("CBB79C", 0.5),
                                fall: 0.0,
                                floor: f32::NEG_INFINITY,
                            });
                        }
                    }
                    Power::Shadow => self.smoke(at, k, main, second),
                    Power::Stars => self.bits.push(Bit {
                        p: at,
                        v: Vec2::new(Self::rf(-18.0, 18.0) * k, Self::rf(-18.0, 18.0) * k),
                        age: 0.0,
                        life: Self::rf(0.5, 1.0) as f64,
                        r: Self::rf(6.0, 13.0) * k,
                        grow: -7.0,
                        turn: Self::rf(-0.4, 0.4),
                        spin: Self::rf(-1.0, 1.0),
                        kind: Glow::Star,
                        color: if Self::rf(0.0, 1.0) < 0.65 { main } else { second },
                        fall: 0.0,
                        floor: f32::NEG_INFINITY,
                    }),
                    _ => {}
                }
            }
        }

        if self.clock - self.strand_at > 0.045 {
            self.strand_at = self.clock;
            self.strands = (0..4)
                .map(|_| (0..64).map(|_| Self::rf(-1.0, 1.0)).collect())
                .collect();
        }

        if let Some(c) = cue {
            if matches!(c, Act::LeftPaw | Act::RightPaw | Act::BothPaws) {
                let big = if c == Act::BothPaws { 1.5 } else { 1.0 };
                self.burst(paw, k, main, second, big, feet.y);
            } else if matches!(c, Act::Meow | Act::Fall) {
                self.burst(body, k, main, second, 1.3, feet.y);
            }
        }

        if (act == Act::Idle || act == Act::Sit) && self.clock > self.next_idle {
            self.next_idle = self.clock + Self::rf(0.35, 1.1) as f64;
            let side = if Self::rf(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
            let at = Vec2::new(
                body.x + side * Self::rf(16.0, 34.0) * k,
                body.y + Self::rf(-18.0, 26.0) * k,
            );
            match power {
                Power::Lightning => {
                    let c = if Self::rf(0.0, 1.0) < 0.5 { main } else { second };
                    self.arc(
                        at,
                        Vec2::new(
                            at.x + side * Self::rf(8.0, 20.0) * k,
                            at.y + Self::rf(-20.0, 20.0) * k,
                        ),
                        k,
                        0.16,
                        c,
                        k,
                    );
                }
                Power::Fire => self.flame(at, k * 0.7, main, second),
                Power::Ice => self.bits.push(Bit {
                    p: Vec2::new(at.x, at.y + 26.0 * k),
                    v: Vec2::new(Self::rf(-6.0, 6.0) * k, -22.0 * k),
                    age: 0.0,
                    life: 1.6,
                    r: 4.0 * k,
                    grow: -1.5,
                    turn: 0.0,
                    spin: 1.0,
                    kind: Glow::Flake,
                    color: main,
                    fall: 0.0,
                    floor: f32::NEG_INFINITY,
                }),
                Power::Shadow => self.smoke(
                    Vec2::new(at.x, feet.y + 6.0 * k),
                    k * 0.8,
                    main,
                    second,
                ),
                Power::Stars => self.bits.push(Bit {
                    p: at,
                    v: Vec2::new(0.0, 9.0 * k),
                    age: 0.0,
                    life: 0.9,
                    r: 9.0 * k,
                    grow: -5.0,
                    turn: 0.0,
                    spin: 0.8,
                    kind: Glow::Star,
                    color: main,
                    fall: 0.0,
                    floor: f32::NEG_INFINITY,
                }),
                _ => {}
            }
        }
    }

    fn flame(&mut self, p: Vec2, k: f32, a: Vec4, b: Vec4) {
        self.bits.push(Bit {
            p,
            v: Vec2::new(Self::rf(-14.0, 14.0) * k, Self::rf(28.0, 85.0) * k),
            age: 0.0,
            life: Self::rf(0.3, 0.62) as f64,
            r: Self::rf(9.0, 17.0) * k,
            grow: -20.0,
            turn: 0.0,
            spin: 0.0,
            kind: Glow::Flame,
            color: if Self::rf(0.0, 1.0) < 0.6 { a } else { b },
            fall: 0.0,
            floor: f32::NEG_INFINITY,
        });
    }

    fn smoke(&mut self, p: Vec2, k: f32, a: Vec4, b: Vec4) {
        let mut c = if Self::rf(0.0, 1.0) < 0.7 { b } else { a };
        c.w = 0.55;
        self.bits.push(Bit {
            p,
            v: Vec2::new(Self::rf(-16.0, 16.0) * k, Self::rf(2.0, 26.0) * k),
            age: 0.0,
            life: Self::rf(0.5, 0.95) as f64,
            r: Self::rf(9.0, 16.0) * k,
            grow: 12.0,
            turn: Self::rf(0.0, 6.0),
            spin: Self::rf(-2.0, 2.0),
            kind: Glow::Smoke,
            color: c,
            fall: 0.0,
            floor: f32::NEG_INFINITY,
        });
    }

    fn rock(&mut self, p: Vec2, k: f32, v: Vec2, floor: f32) {
        self.bits.push(Bit {
            p,
            v,
            age: 0.0,
            life: Self::rf(0.55, 0.9) as f64,
            r: Self::rf(4.0, 8.0) * k,
            grow: -1.0,
            turn: Self::rf(0.0, 6.0),
            spin: Self::rf(-9.0, 9.0),
            kind: Glow::Rock,
            color: Self::color_alpha("8B7B6B", 1.0),
            fall: 620.0,
            floor,
        });
    }

    fn arc(&mut self, a: Vec2, b: Vec2, w: f32, life: f64, color: Vec4, k: f32) {
        let n = 7;
        let d = b - a;
        let l = d.length().max(1.0);
        let pts = (0..=n)
            .map(|i| {
                let u = i as f32 / n as f32;
                let j = if i == 0 || i == n {
                    0.0
                } else {
                    Self::rf(-1.0, 1.0) * (9.0 * k).min(l * 0.2)
                };
                Vec2::new(a.x + d.x * u - d.y / l * j, a.y + d.y * u + d.x / l * j)
            })
            .collect();
        self.arcs.push(ArcPath {
            pts,
            age: 0.0,
            life,
            w,
            color,
        });
    }

    fn burst(&mut self, p: Vec2, k: f32, a: Vec4, b: Vec4, big: f32, floor: f32) {
        let around = |n: usize| -> Vec<(f32, usize)> {
            let off = Self::rf(0.0, 6.0);
            (0..n)
                .map(|i| {
                    (
                        off + i as f32 / n as f32 * 2.0 * PI_F32 + Self::rf(-0.2, 0.2),
                        i,
                    )
                })
                .collect()
        };

        match self.kind {
            Power::Lightning => {
                for (g, i) in around((7.0 * big) as usize) {
                    let l = Self::rf(26.0, 52.0) * k * big;
                    self.arc(
                        p,
                        Vec2::new(p.x + g.cos() * l, p.y + g.sin() * l * 0.75),
                        1.5 * k,
                        Self::rf(0.14, 0.3) as f64,
                        if i % 2 == 0 { a } else { b },
                        k,
                    );
                }
                self.bits.push(Bit {
                    p,
                    v: Vec2::ZERO,
                    age: 0.0,
                    life: 0.22,
                    r: 6.0 * k,
                    grow: 130.0 * big,
                    turn: 0.0,
                    spin: 0.0,
                    kind: Glow::Ring,
                    color: a,
                    fall: 0.0,
                    floor: f32::NEG_INFINITY,
                });
            }
            Power::Fire => {
                for (g, _) in around((16.0 * big) as usize) {
                    self.flame(p, k, a, b);
                    if let Some(last) = self.bits.last_mut() {
                        last.v = Vec2::new(
                            g.cos() * Self::rf(50.0, 130.0) * k * big,
                            g.sin() * Self::rf(30.0, 80.0) * k * big + 35.0 * k,
                        );
                    }
                }
            }
            Power::Ice => {
                for (g, _) in around((8.0 * big) as usize) {
                    let l = Self::rf(16.0, 30.0) * k * big;
                    self.arcs.push(ArcPath {
                        pts: vec![p, Vec2::new(p.x + g.cos() * l, p.y + g.sin() * l * 0.7)],
                        age: 0.0,
                        life: 0.4,
                        w: 2.6 * k,
                        color: a,
                    });
                }
                for (g, _) in around((8.0 * big) as usize) {
                    self.bits.push(Bit {
                        p,
                        v: Vec2::new(
                            g.cos() * Self::rf(40.0, 110.0) * k,
                            g.sin() * Self::rf(30.0, 80.0) * k + 20.0 * k,
                        ),
                        age: 0.0,
                        life: 0.75,
                        r: Self::rf(4.0, 7.0) * k,
                        grow: -3.0,
                        turn: 0.0,
                        spin: Self::rf(-4.0, 4.0),
                        kind: Glow::Flake,
                        color: a,
                        fall: 0.0,
                        floor: f32::NEG_INFINITY,
                    });
                }
            }
            Power::Quake => {
                for i in 0..2 {
                    self.bits.push(Bit {
                        p,
                        v: Vec2::ZERO,
                        age: 0.0,
                        life: 0.42 + i as f64 * 0.14,
                        r: (4.0 + i as f32 * -2.0) * k + 1.0,
                        grow: (120.0 - i as f32 * 35.0) * big,
                        turn: 0.0,
                        spin: 0.0,
                        kind: Glow::Ring,
                        color: if i == 0 { a } else { b },
                        fall: 0.0,
                        floor: f32::NEG_INFINITY,
                    });
                }
                for (g, _) in around((9.0 * big) as usize) {
                    self.rock(
                        p,
                        k,
                        Vec2::new(
                            g.cos() * Self::rf(50.0, 130.0) * k,
                            Self::rf(110.0, 230.0) * k * big,
                        ),
                        floor + Self::rf(-10.0, 4.0) * k,
                    );
                }
            }
            Power::Shadow => {
                for (g, _) in around((12.0 * big) as usize) {
                    self.smoke(p, k, a, b);
                    if let Some(last) = self.bits.last_mut() {
                        last.v = Vec2::new(
                            g.cos() * Self::rf(40.0, 100.0) * k * big,
                            g.sin() * Self::rf(25.0, 60.0) * k * big,
                        );
                    }
                }
            }
            Power::Stars => {
                for (g, i) in around((12.0 * big) as usize) {
                    self.bits.push(Bit {
                        p,
                        v: Vec2::new(
                            g.cos() * Self::rf(60.0, 150.0) * k * big,
                            g.sin() * Self::rf(50.0, 110.0) * k * big,
                        ),
                        age: 0.0,
                        life: Self::rf(0.45, 0.8) as f64,
                        r: Self::rf(8.0, 15.0) * k,
                        grow: -9.0,
                        turn: Self::rf(-0.5, 0.5),
                        spin: Self::rf(-2.0, 2.0),
                        kind: Glow::Star,
                        color: if i % 3 == 0 { b } else { a },
                        fall: 0.0,
                        floor: f32::NEG_INFINITY,
                    });
                }
            }
            Power::None => {}
        }
    }

    pub fn sparks(&self, s: &Style, k: f32) -> Vec<Spark> {
        let mut out = Vec::new();
        let mut cores = Vec::new();
        let main = Self::color_alpha(&s.accent, 1.0);
        let second = Self::color_alpha(&s.accessory_color, 1.0);

        let mut push_seg = |a: Vec2, b: Vec2, ra: f32, rb: f32, c: Vec4, kind: Glow, turn: f32| {
            let sp = Spark {
                ab: Vec4::new(a.x, a.y, b.x, b.y),
                color: c,
                shape: Vec4::new(ra, rb, kind as i32 as f32, turn),
            };
            out.push(sp);
            if kind == Glow::Bolt {
                let mut q = sp;
                q.shape.z = Glow::Core as i32 as f32;
                cores.push(q);
            }
        };

        if self.kind == Power::Lightning && self.trail.len() > 2 && self.strands.len() == 4 {
            let mut path: Vec<(Vec2, f64)> = Vec::new();
            let mut carry = 0.0_f32;
            let gap = 13.0 * k;
            for i in (1..self.trail.len()).rev() {
                if !self.trail[i].2 {
                    continue;
                }
                let a = self.trail[i].0;
                let b = self.trail[i - 1].0;
                let l = a.distance(b);
                if l <= 0.01 || l >= 900.0 {
                    continue;
                }
                while carry <= l && path.len() < 62 {
                    let u = carry / l;
                    path.push((a.lerp(b, u), self.clock - self.trail[i].1));
                    carry += gap;
                }
                carry -= l;
            }
            if path.len() > 1 {
                for (n, high) in [50.0_f32, 34.0, 20.0, 8.0].into_iter().enumerate() {
                    let at = |i: usize| -> Vec2 {
                        let j = self.strands[n][i];
                        let out_f = (i as f32 / 3.0).min(1.0);
                        Vec2::new(
                            path[i].0.x + self.strands[(n + 1) % 4][i] * 6.0 * k * out_f,
                            path[i].0.y + (high + j * 11.0 * out_f) * k,
                        )
                    };
                    for i in 0..(path.len() - 1) {
                        let f = (1.0 - path[i].1 as f32 / 0.34).max(0.0);
                        let g = (1.0 - path[i + 1].1 as f32 / 0.34).max(0.0);
                        if f <= 0.02 {
                            break;
                        }
                        let mut c = if n % 2 == 0 { main } else { second };
                        c.w = (f * 1.6).min(1.0);
                        let w = if n == 1 { 3.0 } else { 2.0 };
                        push_seg(at(i), at(i + 1), w * k * f, w * k * g, c, Glow::Bolt, 0.0);
                        if i > 1 && self.strands[(n + 2) % 4][i].abs() > 0.86 {
                            let q = at(i);
                            push_seg(
                                q,
                                Vec2::new(
                                    q.x + self.strands[n][i + 1] * 18.0 * k,
                                    q.y + self.strands[(n + 3) % 4][i] * 20.0 * k,
                                ),
                                1.1 * k * f,
                                0.3 * k,
                                c,
                                Glow::Bolt,
                                0.0,
                            );
                        }
                    }
                }
            }
        }

        for b in &self.bits {
            let u = (b.age / b.life) as f32;
            let mut c = b.color;
            c.w *= ((1.0 - u) * if b.kind == Glow::Smoke { 1.2 } else { 2.2 }).min(1.0);
            push_seg(b.p, b.p, b.r, b.r, c, b.kind, b.turn);
        }

        for a in &self.arcs {
            let f = (1.0 - a.age / a.life) as f32;
            let mut c = a.color;
            c.w = (f * 1.8).min(1.0);
            let n = (a.pts.len() - 1) as f32;
            for i in 0..(a.pts.len() - 1) {
                push_seg(
                    a.pts[i],
                    a.pts[i + 1],
                    a.w * (1.0 - i as f32 / n * 0.8),
                    a.w * (1.0 - (i + 1) as f32 / n * 0.8),
                    c,
                    Glow::Bolt,
                    0.0,
                );
            }
        }

        out.extend(cores);
        out
    }
}
