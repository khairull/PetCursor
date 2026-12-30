use crate::maths::{PI_F32, random_range, wrap_angle};
use crate::pose::{Act, Animator};
use crate::rig::Rig;
use crate::toys::Plaything;
use glam::DVec2;

#[derive(Debug, Clone, Copy, Default)]
pub struct MouseSample {
    pub p: DVec2,
    pub left: bool,
    pub right: bool,
    pub other: bool,
    pub left_clicks: i32,
    pub right_clicks: i32,
    pub other_clicks: i32,
    pub scroll: f64,
    pub volume: Option<f32>,
    pub busy: bool,
    pub small: bool,
    pub typed: bool,
    pub music_beat: bool,
    pub perch_y: Option<f64>,
    pub away_spot: Option<DVec2>,
}

pub struct Follower {
    pub anim: Animator,
    pub pos: DVec2,
    pub size: f64,
    pub cursor_distance: f64,
    pub allow_sleep: bool,
    pub toy: Plaything,
    pub random_acts: Vec<Act>,
    pub calm: f64,
    play_from: f64,
    play_for: f64,
    pub shrink: f64,
    pub idle: f64,
    pub gap: f64,
    pub cue: Option<Act>,
    last: Option<DVec2>,
    trail: Option<DVec2>,
    down_at: Option<DVec2>,
    velocity: f64,
    scroll_idle: f64,
    dir_x: f64,
    run_x: f64,
    run_start: f64,
    clock: f64,
    cooldown: f64,
    next_stretch: f64,
    next_trick: f64,
    wanted: f32,
    dragging: bool,
    was_away: bool,
    away_offset: DVec2,
    away_timer: f64,
    away_next_move: f64,
    away_facing: f32,
    away_act: Act,
    reversals: Vec<(f64, f64)>,
}

impl Default for Follower {
    fn default() -> Self {
        Self::new()
    }
}

impl Follower {
    pub fn new() -> Self {
        Self {
            anim: Animator::default(),
            pos: DVec2::new(400.0, 400.0),
            size: 1.0,
            cursor_distance: 33.0,
            allow_sleep: true,
            toy: Plaything::None,
            random_acts: vec![
                Act::Play,
                Act::Knead,
                Act::Sneeze,
                Act::ChaseTail,
                Act::Backflip,
                Act::Jump,
                Act::Yawn,
                Act::Wave,
                Act::Dance,
            ],
            calm: 0.0,
            play_from: 2.5,
            play_for: 16.0,
            shrink: 1.0,
            idle: 0.0,
            gap: 0.0,
            cue: None,
            last: None,
            trail: None,
            down_at: None,
            velocity: 0.0,
            scroll_idle: 9.0,
            dir_x: 0.0,
            run_x: 0.0,
            run_start: 0.0,
            clock: 0.0,
            cooldown: 0.0,
            next_stretch: 14.0,
            next_trick: 9.0,
            wanted: -2.3,
            dragging: false,
            was_away: false,
            away_offset: DVec2::ZERO,
            away_timer: 0.0,
            away_next_move: 2.0,
            away_facing: -0.8,
            away_act: Act::Play,
            reversals: Vec::new(),
        }
    }

    pub fn jump(&mut self, p: DVec2) {
        self.pos = p;
        self.last = Some(p);
        self.trail = None;
    }

    pub fn step(&mut self, dt: f64, m: MouseSample) {
        self.clock += dt;
        self.cooldown -= dt;
        self.cue = None;

        let from = self.last.unwrap_or(m.p);
        self.last = Some(m.p);
        let dx = m.p.x - from.x;
        let moved = m.p.distance(from);
        let was_idle = self.idle;

        if moved > 3.0 || m.left_clicks + m.right_clicks + m.other_clicks > 0 || m.scroll != 0.0 {
            if m.away_spot.is_none() {
                self.idle = 0.0;
            } else {
                self.idle += dt;
            }
        } else {
            self.idle += dt;
        }
        if self.idle < was_idle {
            self.next_stretch = random_range(12.0, 17.0);
            self.next_trick = random_range(7.0, 12.0);
        }
        if self.idle == 0.0 || (m.typed && m.away_spot.is_none()) {
            if self.calm > 0.0 {
                self.play_from = random_range(2.2, 3.8);
                self.play_for = random_range(14.0, 20.0);
            }
            self.calm = 0.0;
        } else {
            self.calm += dt;
        }

        let target_shrink = if m.small { 0.62 } else { 1.0 };
        self.shrink += (target_shrink - self.shrink) * (1.0 - (-12.0 * dt).exp());
        let k = self.size * self.shrink;
        let act = self.anim.act;

        // Shake / Petting detection
        if dx != 0.0 {
            if dx * self.dir_x < 0.0 {
                if self.run_x.abs() > 14.0 && self.clock - self.run_start < 0.6 {
                    self.reversals.push((
                        self.clock,
                        self.run_x.abs() / (self.clock - self.run_start).max(0.01),
                    ));
                }
                self.run_x = 0.0;
                self.run_start = self.clock;
            }
            if self.run_x == 0.0 {
                self.run_start = self.clock - dt;
            }
            self.run_x += dx;
            self.dir_x = dx;
        }
        self.reversals.retain(|(at, _)| self.clock - *at <= 1.3);
        let mut shake = None;
        if self.reversals.len() >= 5 && self.cooldown <= 0.0 && !m.left {
            let avg_speed: f64 =
                self.reversals.iter().map(|(_, s)| *s).sum::<f64>() / self.reversals.len() as f64;
            shake = Some(if avg_speed > 1100.0 {
                Act::Fall
            } else {
                Act::Purr
            });
            self.reversals.clear();
            self.cooldown = 3.0;
        }

        let is_away = m.away_spot.is_some();
        let away_changed = is_away != self.was_away;
        self.was_away = is_away;
        if is_away {
            if away_changed {
                self.away_offset = DVec2::ZERO;
                self.away_timer = 0.0;
                self.away_next_move = random_range(1.6, 2.8);
                self.away_facing = if random_range(0.0, 2.0) < 1.0 { -0.8 } else { -2.35 };
                self.away_act = Act::Play;
            } else {
                self.away_timer += dt;
            }
        }

        // Heading & position
        let active_p = m.away_spot.map_or(m.p, |spot| spot + self.away_offset);
        let to = active_p - self.pos;
        let dist = to.length();
        let tail = self.trail.unwrap_or(active_p);
        let p_vec = active_p - tail;
        let leash = p_vec.length();
        let reach_leash = 12.0 * k;
        self.trail = Some(tail);

        if leash > reach_leash {
            self.trail = Some(active_p - p_vec / leash * reach_leash);
            self.wanted = (p_vec.y / 0.62).atan2(p_vec.x) as f32;
        } else if is_away {
            self.wanted = self.away_facing;
        } else if self.idle > 0.35 && !m.left && act != Act::Fall && act != Act::Purr {
            self.wanted = if self.wanted.cos() <= 0.0 {
                -2.35
            } else {
                -0.8
            };
        }

        let locked = (act == Act::Fall || act == Act::Purr) && !self.anim.finished();
        if !locked {
            let mut turn = wrap_angle(self.wanted - self.anim.heading);
            if turn.abs() > 2.2
                && self.wanted.sin() < 0.4
                && (self.anim.heading + turn * 0.5).sin() > 0.1
            {
                turn -= if turn > 0.0 { 2.0 * PI_F32 } else { -2.0 * PI_F32 };
            }
            let max_turn = dt as f32 * 15.0;
            let now = (turn * (1.0 - (-18.0 * dt as f32).exp())).clamp(-max_turn, max_turn);
            self.anim.heading = wrap_angle(self.anim.heading + now);
            self.anim.turn_rate +=
                (now / dt as f32 - self.anim.turn_rate) * (1.0 - (-20.0 * dt as f32).exp());
        } else {
            self.anim.turn_rate = 0.0;
        }

        let gap_d = self.cursor_distance.clamp(8.0, 150.0) as f32;
        let g = Rig::project_ground(self.anim.heading.cos() * gap_d, self.anim.heading.sin() * gap_d);
        let (target_x, target_y) = if act == Act::ChaseTail && !self.anim.finished() {
            let a = (self.anim.heading + self.anim.spin()) as f64;
            (
                active_p.x + a.cos() * 16.0 * k,
                active_p.y + a.sin() * 10.0 * k,
            )
        } else if m.away_spot.is_some() {
            (active_p.x, active_p.y)
        } else {
            let tx = m.p.x - g.x as f64 * k;
            let ty = if let Some(py) = m.perch_y {
                if self.idle > 4.0 && !m.left && !m.busy {
                    py
                } else {
                    m.p.y - (g.y as f64 * k - 1.0)
                }
            } else {
                m.p.y - (g.y as f64 * k - 1.0)
            };
            (tx, ty)
        };
        let ex = target_x - self.pos.x;
        let ey = target_y - self.pos.y;
        let err = (ex * ex + ey * ey).sqrt();
        let mut speed = 0.0;
        self.gap = dist;

        let pull_in = if locked {
            (1.0 - 90.0 / err.max(1.0)).max(0.0)
        } else {
            1.0
        };
        if pull_in > 0.0 {
            let f = (1.0 - (-(if m.left { 22.0 } else { 11.0 }) * dt).exp()) * pull_in;
            self.pos.x += ex * f;
            self.pos.y += ey * f;
            speed = err * f / dt;
        }

        let unit = speed / k;
        let push = (unit - self.velocity) * (1.0 - (-9.0 * dt).exp());
        self.velocity += push;
        self.anim.push = ((push / dt) as f32 / 2200.0).clamp(-1.0, 1.0);

        // Action selection
        self.anim.held = m.left || m.right || m.other;
        if m.left_clicks > 0 {
            self.down_at = Some(m.p);
        }
        if !m.left {
            self.down_at = None;
            self.dragging = false;
        } else if let Some(d) = self.down_at {
            if m.p.distance(d) > 6.0 {
                self.dragging = true;
            }
        }
        self.scroll_idle = if m.scroll != 0.0 {
            0.0
        } else {
            self.scroll_idle + dt
        };
        let moving = unit > 26.0 || err > 9.0 * k;

        if is_away && !away_changed && !moving && self.away_timer >= self.away_next_move {
            self.away_next_move = self.away_timer + random_range(2.0, 4.2);
            self.away_offset = DVec2::new(
                random_range(-42.0, 42.0) * k,
                random_range(-24.0, 28.0) * k,
            );
            let facings = [-2.65_f32, -2.25, -1.57, -0.85, -0.45];
            let fi = (random_range(0.0, facings.len() as f64) as usize).min(facings.len() - 1);
            self.away_facing = facings[fi];
            if self.random_acts.is_empty() {
                self.away_act = Act::Sit;
            } else {
                let ai = (random_range(0.0, self.random_acts.len() as f64) as usize)
                    .min(self.random_acts.len() - 1);
                self.away_act = self.random_acts[ai];
            }
            if self.away_act == Act::Play {
                self.anim.toys = if self.toy != Plaything::None {
                    self.toy
                } else {
                    Plaything::Yarn
                };
            }
            if self.away_act.duration().is_some() {
                self.anim.play(self.away_act, true);
            }
        }

        if away_changed {
            self.anim.play(Act::Jump, true);
            self.cue = Some(Act::Jump);
        } else if let Some(s) = shake {
            if s == Act::Fall {
                self.anim.heading = if self.anim.heading.cos() <= 0.0 {
                    -2.75
                } else {
                    -0.4
                };
                self.wanted = self.anim.heading;
            }
            self.anim.play(s, true);
            self.cue = Some(s);
        } else if m.away_spot.is_none() && m.left_clicks > 0 {
            self.anim.play(Act::LeftPaw, true);
            self.cue = Some(Act::LeftPaw);
        } else if m.away_spot.is_none() && m.right_clicks > 0 {
            self.anim.play(Act::RightPaw, true);
            self.cue = Some(Act::RightPaw);
        } else if m.away_spot.is_none() && m.other_clicks > 0 {
            self.anim.play(Act::BothPaws, true);
            self.cue = Some(Act::BothPaws);
        } else if m.away_spot.is_none() && self.dragging {
            self.anim.play(Act::Drag, false);
        } else if let Some(v) = m.volume {
            self.anim.loudness = v;
            let again = act == Act::Meow;
            self.anim.play(Act::Meow, true);
            self.cue = Some(Act::Meow);
            if again {
                self.anim.step(0.13);
            }
        } else if act.duration().is_some()
            && !self.anim.finished()
            && !(moving && (act == Act::Stretch || act == Act::Wake) && dist > 70.0 * k)
        {
            // Keep playing current timed action
        } else if self.scroll_idle < 0.32 && (m.scroll.abs() > 0.0 || act == Act::Roll) {
            if act != Act::Roll {
                self.cue = Some(Act::Roll);
            }
            self.anim.play(Act::Roll, false);
        } else if !is_away && unit > 950.0 && self.idle > 1.5 && self.cooldown <= 0.0 {
            self.cooldown = 3.5;
            self.anim.play(Act::Startle, true);
        } else if moving {
            if act == Act::Sleep && self.anim.t > 3.0 && dist < 90.0 * k {
                self.anim.play(Act::Wake, false);
            } else if is_away {
                if err > 65.0 * k {
                    if act == Act::Run && err > 180.0 * k && self.anim.t > 0.45 {
                        self.anim.play(Act::Jump, true);
                    } else {
                        self.anim.play(Act::Run, false);
                    }
                } else {
                    self.anim.play(Act::Walk, false);
                }
            } else {
                let run_thresh = if act == Act::Run { 190.0 } else { 260.0 };
                self.anim.play(
                    if unit > run_thresh {
                        Act::Run
                    } else {
                        Act::Walk
                    },
                    false,
                );
            }
        } else if m.away_spot.is_none() && m.busy {
            self.anim.play(Act::Loading, false);
        } else if m.music_beat && self.idle > 0.5 {
            self.anim.play(Act::Dance, false);
        } else if act == Act::Sleep && self.idle < 0.1 {
            self.anim.play(Act::Wake, false);
        } else if is_away {
            if self.away_act == Act::Play {
                self.anim.toys = if self.toy != Plaything::None {
                    self.toy
                } else {
                    Plaything::Yarn
                };
            }
            self.anim.play(self.away_act, false);
        } else if self.idle > (if self.toy == Plaything::None { 40.0 } else { 80.0 })
            && self.allow_sleep
        {
            self.anim.play(Act::Sleep, false);
        } else if self.idle > self.next_trick && self.idle < 30.0 {
            self.next_trick = self.idle + random_range(10.0, 18.0);
            let idle_pool: Vec<Act> = self
                .random_acts
                .iter()
                .copied()
                .filter(|&a| a != Act::Play)
                .collect();
            if !idle_pool.is_empty() {
                let ri = (random_range(0.0, idle_pool.len() as f64) as usize)
                    .min(idle_pool.len() - 1);
                self.anim.play(idle_pool[ri], true);
            }
        } else if self.toy != Plaything::None && self.calm > self.play_from {
            self.anim.toys = self.toy;
            if self.calm < self.play_from + self.play_for {
                self.anim.play(Act::Play, false);
            } else {
                self.play_from = self.calm + random_range(8.0, 14.0);
                self.play_for = random_range(14.0, 20.0);
                self.anim.play(Act::Sit, false);
            }
        } else if self.idle > 6.0 {
            if self.idle > self.next_stretch {
                self.next_stretch = self.idle + random_range(14.0, 24.0);
                self.anim.play(Act::Stretch, true);
            } else {
                self.anim.play(Act::Sit, false);
            }
        } else {
            self.anim.play(Act::Idle, false);
        }

        self.anim.gait = if self.anim.act == Act::ChaseTail {
            2.8
        } else if self.anim.act == Act::Run {
            (unit / 120.0).clamp(2.0, 3.4) as f32
        } else {
            (unit / 55.0).clamp(1.1, 2.6) as f32
        };
        if m.scroll != 0.0 {
            self.anim.roll_speed = (m.scroll.abs() as f32 * 1.1 + 4.0).clamp(4.0, 16.0)
                * if m.scroll > 0.0 { -1.0 } else { 1.0 };
        }
        self.anim.step(dt as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    use crate::style::Style;

    #[test]
    fn follower_walks_and_runs_toward_cursor() {
        let mut f = Follower::new();
        f.jump(DVec2::new(0.0, 0.0));
        let mut sample = MouseSample {
            p: DVec2::new(500.0, 0.0),
            ..Default::default()
        };
        for _ in 0..20 {
            f.step(1.0 / 60.0, sample);
            sample.p.x += 10.0;
        }
        assert!(matches!(f.anim.act, Act::Walk | Act::Run));
        assert!(f.pos.x > 100.0);
    }

    #[test]
    fn follower_clicks_trigger_paws() {
        let mut f = Follower::new();
        f.jump(DVec2::new(100.0, 100.0));
        f.step(
            1.0 / 60.0,
            MouseSample {
                p: DVec2::new(100.0, 100.0),
                left_clicks: 1,
                ..Default::default()
            },
        );
        assert_eq!(f.anim.act, Act::LeftPaw);
        assert_eq!(f.cue, Some(Act::LeftPaw));
    }

    #[test]
    fn rig_builds_valid_prims_within_limit() {
        let f = Follower::new();
        for style in Style::builtins() {
            let frame = Rig::build(
                f.anim.pose,
                &style,
                f.anim.heading,
                f.anim.eyes(),
                0.0,
                0.5,
                1.0,
            );
            assert!(
                !frame.prims.is_empty() && frame.prims.len() <= 100,
                "style {} produced {} prims",
                style.id,
                frame.prims.len()
            );
        }
    }

    #[test]
    fn lang_loads_all_embedded_languages() {
        let mut lang = Lang::new();
        assert_eq!(lang.all().len(), 2);
        assert_eq!(lang.get("move.walk", &[]), "Walk");
        lang.use_lang("id");
        assert_eq!(lang.get("move.walk", &[]), "Jalan");
    }
}
