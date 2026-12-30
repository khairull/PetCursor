use cat_core::maths::{random_range, wrap_angle};
use cat_core::{Act, Animator, Plaything, Power, Powers, Rig, RigFrame, Spark, Style};
use glam::{Vec2, Vec4};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum KeyboardMode {
    /// Pet perches cleanly above the soft keyboard toolbar without wandering.
    SitOnKeyboard = 0,
    /// Pet smoothly hides while the soft keyboard is visible.
    HideOnKeyboard = 1,
}

impl KeyboardMode {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::HideOnKeyboard,
            _ => Self::SitOnKeyboard,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SoundCue {
    None = 0,
    Tap = 1,
    Purr = 2,
    Fall = 3,
    Meow = 4,
    Roll = 5,
    Dizzy = 6,
}

#[derive(Debug, Clone)]
pub struct FrameOutput {
    pub win_x_px: f32,
    pub win_y_px: f32,
    pub win_w_px: u32,
    pub win_h_px: u32,
    pub alpha: f32,
    pub sound_cue: SoundCue,
    pub recommended_fps: f32,
    pub render_scale: f32,
    pub roll_deg: f32,
    pub is_sleeping: bool,
    pub rig: RigFrame,
    pub sparks: Vec<Spark>,
    pub spark_view: Vec4,
}

const IDLE_PAUSE_SECS: f32 = 2.0;
const SLEEP_AFTER_SECS: f32 = 5.0;

pub struct MobilePetEngine {
    pub anim: Animator,
    pub style: Style,
    pub screen_w_dp: f32,
    pub screen_h_dp: f32,
    pub density: f32,
    pub bottom_inset_dp: f32,
    pub top_inset_dp: f32,

    /// Keyboard state in dp (top edge of IME measured from top of screen)
    pub keyboard_visible: bool,
    pub keyboard_top_dp: f32,
    pub is_landscape: bool,
    pub keyboard_mode: KeyboardMode,

    /// Pet position in dp (anchor at feet/origin, free 2D across safe screen area)
    pub pos_x_dp: f32,
    pub pos_y_dp: f32,
    pub pet_size: f32,
    pub shading: bool,
    pub allow_naps: bool,

    /// Tap-driven movement by default; optional continuous 2D auto-roaming via Settings
    auto_roaming: bool,
    roam_cooldown: f32,
    target_x_dp: f32,
    target_y_dp: f32,
    idle_time: f32,
    no_tap_secs: f32,
    wanted_heading: f32,
    moving: bool,
    excited_run: bool,
    laser_chase: bool,
    laser_active_timer: f32,
    laser_trick_cooldown: f32,
    laser_roll_timer: f32,
    pounce_timer: f32,
    outside_touch_cooldown: f32,

    /// Touch drag & gentle toss physics
    dragging: bool,
    tossing: bool,
    toss_hit_edge: bool,
    angry_after_dizzy: bool,
    vx_dp: f32,
    vy_dp: f32,
    toss_timer: f32,

    /// Visibility fade (0..1)
    alpha: f32,
    user_hidden: bool,
    fullscreen_hidden: bool,

    /// Device reactions (zero-permission & opt-in)
    battery_pct: i32,
    is_charging: bool,
    shake_timer: f32,

    /// v1.1 Toys & Powers
    powers: Powers,
    active_power: Power,
    power_color_tint: Option<Vec4>,
    toy_choice: Plaything,
    power_burst_pending: bool,
    preview_burst_timer: f32,
    prev_pos_x_dp: f32,
    prev_pos_y_dp: f32,

    /// Pending one-shot sound cue for this frame
    pending_cue: SoundCue,

    /// Petting (elus) sound pacing
    pet_sound_cooldown: f32,
    pet_stroke_count: u32,

    /// Preview mode (used in Studio live preview; disables screen roaming)
    pub preview_mode: bool,
    /// Interactive 360° yaw & vertical pitch orbit angles for Studio preview
    pub preview_yaw: f32,
    pub preview_pitch: f32,
    /// Optional locked continuous action in Studio preview (e.g. Sleep, Walk, Run, Roll, Sit, Play)
    pub preview_act_lock: Option<Act>,
}

impl MobilePetEngine {
    pub fn new(screen_w_dp: f32, screen_h_dp: f32, density: f32) -> Self {
        let w = screen_w_dp.max(240.0);
        let h = screen_h_dp.max(320.0);
        let d = density.max(1.0);
        let start_x = w * 0.5;
        let start_y = h * 0.65;

        let mut anim = Animator::default();
        anim.toys = Plaything::Yarn;
        anim.play(Act::Sit, true);

        Self {
            anim,
            style: Style::default(),
            screen_w_dp: w,
            screen_h_dp: h,
            density: d,
            bottom_inset_dp: 48.0,
            top_inset_dp: 40.0,
            keyboard_visible: false,
            keyboard_top_dp: h,
            is_landscape: w > h,
            keyboard_mode: KeyboardMode::SitOnKeyboard,
            pos_x_dp: start_x,
            pos_y_dp: start_y,
            pet_size: 1.0,
            shading: true,
            allow_naps: true,
            auto_roaming: false,
            roam_cooldown: 1.8,
            target_x_dp: start_x,
            target_y_dp: start_y,
            idle_time: 0.0,
            no_tap_secs: 0.0,
            wanted_heading: -1.1,
            moving: false,
            excited_run: false,
            laser_chase: false,
            laser_active_timer: 0.0,
            laser_trick_cooldown: 0.4,
            laser_roll_timer: 0.0,
            pounce_timer: 0.0,
            outside_touch_cooldown: 0.0,
            dragging: false,
            tossing: false,
            toss_hit_edge: false,
            angry_after_dizzy: false,
            vx_dp: 0.0,
            vy_dp: 0.0,
            toss_timer: 0.0,
            alpha: 1.0,
            user_hidden: false,
            fullscreen_hidden: false,
            battery_pct: 80,
            is_charging: false,
            shake_timer: 0.0,
            powers: Powers::new(),
            active_power: Power::None,
            power_color_tint: None,
            toy_choice: Plaything::Yarn,
            power_burst_pending: false,
            preview_burst_timer: 0.0,
            prev_pos_x_dp: start_x,
            prev_pos_y_dp: start_y,
            pending_cue: SoundCue::None,
            pet_sound_cooldown: 0.0,
            pet_stroke_count: 0,
            preview_mode: false,
            preview_yaw: -0.85,
            preview_pitch: Rig::CAM_PITCH_DEFAULT,
            preview_act_lock: None,
        }
    }

    pub fn trigger_preview_action(&mut self, action: &str) {
        let lower = action.trim().to_ascii_lowercase();
        let (act, is_looping, sound) = match lower.as_str() {
            "sit" | "idle" => (Act::Sit, true, SoundCue::None),
            "sleep" => (Act::Sleep, true, SoundCue::None),
            "walk" => (Act::Walk, true, SoundCue::None),
            "run" => (Act::Run, true, SoundCue::None),
            "roll" | "salto" => (Act::Roll, true, SoundCue::Roll),
            "play" => (Act::Play, true, SoundCue::Tap),
            "jump" | "lompat" => (Act::Jump, false, SoundCue::Tap),
            "startle" | "kaget" => (Act::Startle, false, SoundCue::Tap),
            "sneeze" | "bersin" => (Act::Sneeze, false, SoundCue::Tap),
            "stretch" | "geliat" => (Act::Stretch, false, SoundCue::None),
            "meow" => (Act::Meow, false, SoundCue::Meow),
            "pet" | "manja" => (Act::Pet, false, SoundCue::Purr),
            "dizzy" | "pusing" => (Act::Dizzy, false, SoundCue::Dizzy),
            "angry" | "marah" => (Act::Angry, false, SoundCue::Meow),
            "fall" | "rebahan" => (Act::Fall, false, SoundCue::Fall),
            _ => (Act::Sit, true, SoundCue::None),
        };
        self.anim.gait = match act {
            Act::Run => 2.75,
            Act::Walk => 1.55,
            Act::Roll => 1.8,
            _ => 1.3,
        };
        if act == Act::Roll {
            self.anim.roll_speed = 6.2;
        }
        self.preview_act_lock = if is_looping { Some(act) } else { None };
        self.anim.play(act, true);
        if sound != SoundCue::None {
            self.pending_cue = sound;
        }
        if self.active_power != Power::None {
            self.power_burst_pending = true;
        }
    }

    pub fn orbit_preview(&mut self, delta_yaw: f32, delta_pitch: f32) {
        if !delta_yaw.is_finite() || !delta_pitch.is_finite() {
            return;
        }
        self.preview_yaw = wrap_angle(self.preview_yaw + delta_yaw);
        self.preview_pitch = (self.preview_pitch + delta_pitch).clamp(-1.42, 1.42);
    }

    pub fn reset_preview_orbit(&mut self) {
        self.preview_yaw = -0.85;
        self.preview_pitch = Rig::CAM_PITCH_DEFAULT;
    }

    pub fn update_screen(
        &mut self,
        screen_w_dp: f32,
        screen_h_dp: f32,
        density: f32,
        top_inset_dp: f32,
        bottom_inset_dp: f32,
    ) {
        self.screen_w_dp = screen_w_dp.max(240.0);
        self.screen_h_dp = screen_h_dp.max(320.0);
        self.density = density.max(1.0);
        self.top_inset_dp = top_inset_dp.max(24.0);
        self.bottom_inset_dp = bottom_inset_dp.max(16.0);
        self.is_landscape = self.screen_w_dp > self.screen_h_dp;
        self.clamp_position();
    }

    pub fn set_keyboard(&mut self, visible: bool, keyboard_top_dp: f32, is_landscape: bool) {
        let was_visible = self.keyboard_visible;
        self.keyboard_visible = visible;
        self.keyboard_top_dp = keyboard_top_dp.clamp(0.0, self.screen_h_dp);
        self.is_landscape = is_landscape;

        if visible && !was_visible && self.keyboard_mode == KeyboardMode::SitOnKeyboard {
            let safe_bottom = self.active_floor_y();
            // Perch cleanly above the keyboard + paste/settings toolbar and stay calm
            self.pos_y_dp = safe_bottom;
            self.target_y_dp = safe_bottom;
            self.target_x_dp = self.pos_x_dp;
            self.moving = false;
            self.excited_run = false;
            self.tossing = false;
            self.wanted_heading = -1.25;
            self.idle_time = 0.0;
            self.anim.play(Act::Sit, true);
        }
    }

    pub fn set_keyboard_mode(&mut self, mode: KeyboardMode) {
        self.keyboard_mode = mode;
        if self.keyboard_visible && mode == KeyboardMode::SitOnKeyboard {
            let floor = self.active_floor_y();
            if self.pos_y_dp > floor {
                self.pos_y_dp = floor;
            }
            if self.target_y_dp > floor {
                self.target_y_dp = floor;
            }
        }
    }

    pub fn set_user_hidden(&mut self, hidden: bool) {
        self.user_hidden = hidden;
    }

    pub fn set_fullscreen_hidden(&mut self, hidden: bool) {
        self.fullscreen_hidden = hidden;
    }

    pub fn set_toy(&mut self, name: &str) {
        let toy = Plaything::from_str_lossy(name);
        let changed = toy != self.toy_choice;
        self.toy_choice = toy;
        self.anim.toys = toy;
        if toy == Plaything::None {
            if self.anim.act == Act::Play {
                self.anim.play(if self.preview_mode { Act::Idle } else { Act::Sit }, true);
            }
        } else if self.preview_mode {
            // Show the selected toy live in Studio preview!
            if changed || self.anim.act == Act::Idle {
                self.anim.play(Act::Play, true);
            }
        } else if changed && !self.dragging && !self.moving {
            // Briefly play with the newly selected toy on screen too!
            self.idle_time = IDLE_PAUSE_SECS;
            self.anim.play(Act::Play, true);
        }
    }

    pub fn set_power(&mut self, name: &str) {
        let p = match name.to_ascii_lowercase().as_str() {
            "lightning" => Power::Lightning,
            "fire" => Power::Fire,
            "ice" => Power::Ice,
            "quake" => Power::Quake,
            "shadow" => Power::Shadow,
            "stars" => Power::Stars,
            _ => Power::None,
        };
        if p != self.active_power {
            self.active_power = p;
            self.powers.clear();
            if p != Power::None {
                self.power_burst_pending = true;
                self.preview_burst_timer = 0.0;
            }
        }
    }

    /// Sets an optional custom hex color (`"RRGGBB"` or `"#RRGGBB"`) to tint all GPU power sparks.
    /// Pass `""` or `"auto"` to use each power's built-in palette.
    pub fn set_power_color(&mut self, hex: &str) {
        let clean = hex.trim().trim_start_matches('#');
        let next = if clean.is_empty() || clean.eq_ignore_ascii_case("auto") || clean.len() < 6 {
            None
        } else {
            Some(Style::hex_vec(clean))
        };
        if next != self.power_color_tint {
            self.power_color_tint = next;
            if self.active_power != Power::None {
                self.power_burst_pending = true;
            }
        }
    }

    /// Triggered by accelerometer shake (v1.1): pet tumbles playfully with roll sound!
    pub fn on_shake(&mut self) {
        if self.dragging || self.should_hide() || self.shake_timer > 0.0 {
            return;
        }
        self.idle_time = 0.0;
        self.no_tap_secs = 0.0;
        self.moving = false;
        self.tossing = false;
        self.shake_timer = 1.35;
        self.anim.play(Act::Roll, true);
        self.pending_cue = SoundCue::Roll;
    }

    /// Triggered by local-only NotificationListenerService (v1.1 opt-in):
    /// pet perks up happily and glances toward the top status bar!
    pub fn on_notification(&mut self) {
        if self.dragging || self.should_hide() || self.keyboard_visible {
            return;
        }
        self.idle_time = 0.0;
        self.wanted_heading = 1.57; // Glance upward toward status bar
        self.anim.play(Act::BothPaws, true);
        self.pending_cue = SoundCue::Tap;
    }

    pub fn set_auto_roaming(&mut self, enabled: bool) {
        let was_enabled = self.auto_roaming;
        self.auto_roaming = enabled;
        if enabled && !was_enabled && !self.keyboard_visible && !self.dragging {
            self.idle_time = 0.0;
            self.no_tap_secs = 0.0;
            self.roam_cooldown = 0.35;
            if !self.moving {
                self.pick_next_2d_target(false);
            }
        }
    }

    /// Called when the screen turns back ON: in both modes, the pet wakes up
    /// curled in a peaceful sleeping pose until the user taps the screen.
    pub fn on_screen_on(&mut self) {
        if !self.dragging {
            self.moving = false;
            self.excited_run = false;
            self.tossing = false;
            self.idle_time = SLEEP_AFTER_SECS + 1.0;
            self.no_tap_secs = SLEEP_AFTER_SECS + 1.0;
            self.anim.play(Act::Sleep, false);
        }
    }

    /// Pinpoint laser-pointer chase target (exact screen coordinates in dp).
    pub fn on_laser_target(&mut self, x_dp: f32, y_dp: f32) {
        if self.dragging || self.should_hide() || self.keyboard_visible {
            return;
        }
        self.idle_time = 0.0;
        self.no_tap_secs = 0.0;
        self.tossing = false;
        let mx = self.margin_x_dp();
        let min_x = mx;
        let max_x = (self.screen_w_dp - mx).max(min_x);
        let min_y = self.safe_top_y();
        let max_y = self.active_floor_y().max(min_y);
        let tx = x_dp.clamp(min_x, max_x);
        let ty = y_dp.clamp(min_y, max_y);
        let was_laser = self.laser_chase;
        self.target_x_dp = tx;
        self.target_y_dp = ty;
        self.moving = true;
        self.excited_run = true;
        self.laser_chase = true;
        self.laser_active_timer = 1.8;

        // First leap when laser suddenly appears far away!
        let dist = ((tx - self.pos_x_dp).powi(2) + (ty - self.pos_y_dp).powi(2)).sqrt();
        if !was_laser && dist > 60.0 && self.pounce_timer <= 0.0 {
            self.pounce_timer = 0.36;
            self.laser_trick_cooldown = 1.0;
            self.pending_cue = SoundCue::Tap;
        }
    }

    pub fn set_pet_size(&mut self, size: f32) {
        self.pet_size = if self.preview_mode {
            size.clamp(0.65, 2.8)
        } else {
            size.clamp(0.55, 1.8)
        };
        self.clamp_position();
    }

    pub fn set_style_by_id(&mut self, id: &str) -> bool {
        if let Some(found) = Style::builtins().into_iter().find(|s| s.id == id) {
            self.style = found;
            true
        } else {
            false
        }
    }

    pub fn set_style_json(&mut self, json: &str) -> bool {
        match serde_json::from_str::<Style>(json) {
            Ok(style) => {
                self.style = style;
                true
            }
            Err(_) => false,
        }
    }

    pub fn set_battery(&mut self, percent: i32, charging: bool) {
        let was_charging = self.is_charging;
        let prev_pct = self.battery_pct;
        self.battery_pct = percent.clamp(0, 100);
        self.is_charging = charging;

        if charging && !was_charging {
            self.idle_time = 0.0;
            self.anim.play(Act::Meow, true);
            self.pending_cue = SoundCue::Meow;
        } else if charging && prev_pct < 100 && self.battery_pct == 100 {
            self.idle_time = 0.0;
            self.anim.play(Act::Purr, true);
            self.pending_cue = SoundCue::Purr;
        }
    }

    /// Handles taps outside the pet hitbox (ignored while keyboard is open).
    /// - Tap Mode (`auto_roaming == false`): pet actively chases the tap target.
    /// - Free Roam (`auto_roaming == true`): pet NEVER chases tap coordinates; tap only
    ///   resets the no-tap inactivity timer (waking it up to wander freely if it was asleep).
    pub fn on_outside_touch_at(&mut self, x_dp: f32, y_dp: f32) {
        if self.dragging || self.tossing || self.should_hide() || self.keyboard_visible {
            return;
        }
        self.no_tap_secs = 0.0;

        if self.auto_roaming {
            // Free Roam: do NOT chase or redirect to tap position!
            // If sleeping, wake up and start wandering/playing freely on its own whim.
            if self.anim.act == Act::Sleep {
                self.idle_time = 0.0;
                self.roam_cooldown = 0.25;
                self.pick_next_2d_target(false);
            }
            return;
        }

        let has_coords = x_dp > 2.0 || y_dp > 2.0;
        if !has_coords && self.outside_touch_cooldown > 0.0 {
            return;
        }
        self.outside_touch_cooldown = if has_coords { 0.12 } else { 0.6 };
        self.idle_time = 0.0;

        if has_coords {
            let mx = self.margin_x_dp();
            let min_x = mx;
            let max_x = (self.screen_w_dp - mx).max(min_x);
            let min_y = self.safe_top_y();
            let max_y = self.active_floor_y().max(min_y);
            self.target_x_dp = x_dp.clamp(min_x, max_x);
            self.target_y_dp = y_dp.clamp(min_y, max_y);
            self.moving = true;
            self.excited_run = true;
            return;
        }

        // When Android 12+ strips outside coordinates to (0, 0), react eagerly to the tap
        self.pick_next_2d_target(true);
    }

    pub fn on_outside_touch(&mut self) {
        self.on_outside_touch_at(0.0, 0.0);
    }

    pub fn on_tap(&mut self) {
        self.idle_time = 0.0;
        self.no_tap_secs = 0.0;
        self.moving = false;
        self.tossing = false;
        if self.anim.act == Act::Sleep {
            self.anim.play(Act::Wake, true);
            self.pending_cue = SoundCue::Tap;
        } else if self.anim.act == Act::Purr || self.anim.act == Act::Pet {
            self.anim.play(Act::Meow, true);
            self.pending_cue = SoundCue::Meow;
        } else {
            self.anim.play(Act::Purr, true);
            self.pending_cue = SoundCue::Purr;
        }
    }

    /// Triggered when the owner gently strokes/pets (mengelus) the pet:
    /// blissful happy-eye nuzzle + paw kneading + alternating purr & affectionate meow.
    pub fn on_pet_stroke(&mut self) {
        self.idle_time = 0.0;
        self.no_tap_secs = 0.0;
        self.moving = false;
        self.excited_run = false;
        self.tossing = false;
        self.laser_chase = false;
        self.shake_timer = 0.0;

        if self.anim.act != Act::Pet {
            self.anim.play(Act::Pet, true);
        } else if self.anim.t > 0.35 {
            // Keep blissfully nuzzling smoothly as long as strokes keep coming
            self.anim.t = 0.2;
        }

        if self.pet_sound_cooldown <= 0.0 {
            self.pet_stroke_count = self.pet_stroke_count.wrapping_add(1);
            // Affectionate kitten meow on first stroke, then warm purr/meow alternation
            self.pending_cue = if self.pet_stroke_count % 2 == 1 {
                SoundCue::Meow
            } else {
                SoundCue::Purr
            };
            self.pet_sound_cooldown = 1.35;
        }
    }

    /// Triggered on double-tap directly on the pet:
    /// comical dizzy wobble with spinning spiral eyes, forehead stars, and funny sound.
    pub fn on_double_tap(&mut self) {
        self.idle_time = 0.0;
        self.no_tap_secs = 0.0;
        self.moving = false;
        self.excited_run = false;
        self.tossing = false;
        self.laser_chase = false;
        self.shake_timer = 0.0;
        self.anim.play(Act::Dizzy, true);
        self.pending_cue = SoundCue::Dizzy;
        if self.active_power != Power::None {
            self.power_burst_pending = true;
        }
    }

    pub fn on_drag_start(&mut self, x_dp: f32, y_dp: f32) {
        self.dragging = true;
        self.tossing = false;
        self.toss_hit_edge = false;
        self.angry_after_dizzy = false;
        self.moving = false;
        self.excited_run = false;
        self.laser_chase = false;
        self.shake_timer = 0.0;
        self.idle_time = 0.0;
        self.no_tap_secs = 0.0;
        self.vx_dp = 0.0;
        self.vy_dp = 0.0;
        self.pos_x_dp = x_dp;
        self.pos_y_dp = y_dp;
        self.anim.play(Act::Drag, false);
        self.clamp_position();
    }

    pub fn on_drag_move(&mut self, x_dp: f32, y_dp: f32, dt: f32) {
        if !self.dragging {
            return;
        }
        let dt = dt.clamp(0.004, 0.1);
        let dx = x_dp - self.pos_x_dp;
        let dy = y_dp - self.pos_y_dp;
        self.vx_dp = (dx / dt).clamp(-900.0, 900.0);
        self.vy_dp = (dy / dt).clamp(-900.0, 900.0);
        self.pos_x_dp = x_dp;
        self.pos_y_dp = y_dp;
        if dx.abs() > 1.5 || dy.abs() > 1.5 {
            self.wanted_heading = (-dy / 0.62).atan2(dx);
        }
        self.clamp_position();
    }

    pub fn on_drag_end(&mut self) {
        if !self.dragging {
            return;
        }
        self.dragging = false;
        self.idle_time = 0.0;
        let speed = (self.vx_dp * self.vx_dp + self.vy_dp * self.vy_dp).sqrt();
        if speed > 180.0 {
            self.tossing = true;
            self.toss_hit_edge = false;
            self.toss_timer = 0.0;
        } else {
            self.anim.play(Act::Sit, true);
        }
    }

    fn pick_next_2d_target(&mut self, excited: bool) {
        let mx = self.margin_x_dp();
        let min_x = mx;
        let max_x = (self.screen_w_dp - mx).max(min_x + 1.0);

        let min_y = self.safe_top_y();
        let max_y = self.active_floor_y().max(min_y + 1.0);

        let x = random_range(min_x as f64, max_x as f64) as f32;
        let y = random_range(min_y as f64, max_y as f64) as f32;

        self.target_x_dp = x;
        self.target_y_dp = y;
        self.moving = true;
        self.excited_run = excited;
    }

    /// Logical canvas size in physical pixels for the compact floating pet TextureView.
    pub fn canvas_size_px(&self) -> (u32, u32) {
        let z = self.render_scale();
        let w = (Rig::CANVAS_W * z).ceil().max(64.0) as u32;
        let h = (Rig::CANVAS_H * z).ceil().max(64.0) as u32;
        (w, h)
    }

    fn render_scale(&self) -> f32 {
        self.density * self.pet_size * 0.72
    }

    fn safe_top_y(&self) -> f32 {
        self.top_inset_dp + 48.0
    }

    /// Clearance (dp) from `pos_y_dp` down to the bottom of the pet's sitting paws/shadow
    /// plus extra room so the Samsung Keyboard paste/settings toolbar is NEVER covered.
    fn keyboard_clearance_dp(&self) -> f32 {
        (28.0 * self.pet_size) + 22.0
    }

    /// Bottom safe boundary (dp from top of screen). Stays cleanly above keyboard + toolbar.
    pub fn active_floor_y(&self) -> f32 {
        let base_floor =
            (self.screen_h_dp - self.bottom_inset_dp - 8.0).max(self.safe_top_y() + 40.0);
        if self.keyboard_visible && self.keyboard_mode == KeyboardMode::SitOnKeyboard {
            (self.keyboard_top_dp - self.keyboard_clearance_dp())
                .min(base_floor)
                .max(self.safe_top_y() + 12.0)
        } else {
            base_floor
        }
    }

    fn should_hide(&self) -> bool {
        if self.user_hidden || self.fullscreen_hidden {
            return true;
        }
        if self.keyboard_visible {
            if self.keyboard_mode == KeyboardMode::HideOnKeyboard {
                return true;
            }
            let remaining_space = self.keyboard_top_dp - self.top_inset_dp;
            if self.is_landscape && remaining_space < 150.0 {
                return true;
            }
        }
        false
    }

    fn margin_x_dp(&self) -> f32 {
        (Rig::ORIGIN_X * self.pet_size * 0.45).clamp(28.0, 96.0)
    }

    fn clamp_position(&mut self) {
        let mx = self.margin_x_dp();
        let min_x = mx;
        let max_x = (self.screen_w_dp - mx).max(min_x);
        self.pos_x_dp = self.pos_x_dp.clamp(min_x, max_x);

        let min_y = self.safe_top_y();
        let max_y = self.active_floor_y().max(min_y);
        self.pos_y_dp = self.pos_y_dp.clamp(min_y, max_y);
    }

    pub fn step(&mut self, dt_raw: f32) -> FrameOutput {
        let dt = dt_raw.clamp(0.001, 0.05);
        let mut sound = std::mem::replace(&mut self.pending_cue, SoundCue::None);
        if self.outside_touch_cooldown > 0.0 {
            self.outside_touch_cooldown = (self.outside_touch_cooldown - dt).max(0.0);
        }
        if self.pet_sound_cooldown > 0.0 {
            self.pet_sound_cooldown = (self.pet_sound_cooldown - dt).max(0.0);
        }
        if !self.dragging {
            self.no_tap_secs += dt;
        }
        if self.laser_active_timer > 0.0 {
            self.laser_active_timer = (self.laser_active_timer - dt).max(0.0);
            if self.laser_active_timer <= 0.0 {
                self.laser_chase = false;
            }
        }
        if self.laser_trick_cooldown > 0.0 {
            self.laser_trick_cooldown = (self.laser_trick_cooldown - dt).max(0.0);
        }
        if self.pounce_timer > 0.0 {
            self.pounce_timer = (self.pounce_timer - dt).max(0.0);
        }
        if self.laser_roll_timer > 0.0 {
            self.laser_roll_timer = (self.laser_roll_timer - dt).max(0.0);
        }

        if self.preview_mode {
            if self.anim.finished() {
                if let Some(locked) = self.preview_act_lock {
                    self.anim.play(locked, false);
                } else if self.toy_choice != Plaything::None {
                    self.anim.play(Act::Play, false);
                } else {
                    self.anim.play(Act::Sit, false);
                }
            } else if self.preview_act_lock.is_none()
                && self.toy_choice != Plaything::None
                && self.anim.act == Act::Idle
            {
                self.anim.play(Act::Play, true);
            }
            self.anim.heading = self.preview_yaw;
            self.anim.step(dt);
            let z = self.render_scale();
            let (win_w_px, win_h_px) = self.canvas_size_px();
            let rig = self.build_rig_frame();

            // Trigger an immediate burst when selecting a Power & periodic sparkles in Studio preview
            self.preview_burst_timer += dt;
            let preview_cue = if std::mem::take(&mut self.power_burst_pending) {
                Some(Act::BothPaws)
            } else if self.active_power != Power::None && self.preview_burst_timer >= 1.8 {
                self.preview_burst_timer = 0.0;
                Some(Act::LeftPaw)
            } else {
                None
            };
            let (sparks, spark_view) = self.step_sparks(dt, &rig, preview_cue, false);
            return FrameOutput {
                win_x_px: 0.0,
                win_y_px: 0.0,
                win_w_px,
                win_h_px,
                alpha: 1.0,
                sound_cue: sound,
                recommended_fps: 60.0,
                render_scale: z,
                roll_deg: 0.0,
                is_sleeping: false,
                rig,
                sparks,
                spark_view,
            };
        }

        // Smooth visibility fade (keyboard hide / user hide)
        let target_alpha = if self.should_hide() { 0.0 } else { 1.0 };
        self.alpha += (target_alpha - self.alpha) * (1.0 - (-12.0 * dt).exp());
        if (self.alpha - target_alpha).abs() < 0.01 {
            self.alpha = target_alpha;
        }

        let safe_top = self.safe_top_y();
        let safe_bottom = self.active_floor_y();
        let low_battery = self.battery_pct <= 20 && !self.is_charging;
        let is_perched_on_keyboard =
            self.keyboard_visible && self.keyboard_mode == KeyboardMode::SitOnKeyboard;

        // Perch cleanly above the keyboard + paste/settings toolbar while typing
        if is_perched_on_keyboard && !self.dragging {
            self.pos_y_dp += (safe_bottom - self.pos_y_dp) * (1.0 - (-16.0 * dt).exp());
            self.moving = false;
            self.excited_run = false;
            self.tossing = false;
        } else if self.pos_y_dp > safe_bottom && !self.dragging {
            self.pos_y_dp += (safe_bottom - self.pos_y_dp) * (1.0 - (-16.0 * dt).exp());
        }

        if self.dragging {
            self.shake_timer = 0.0;
            self.anim.play(Act::Drag, false);
        } else if self.shake_timer > 0.0 {
            self.shake_timer = (self.shake_timer - dt).max(0.0);
            self.anim.play(Act::Roll, false);
            if self.shake_timer <= 0.0 {
                self.idle_time = 0.0;
                self.anim.play(Act::Sit, true);
            }
        } else if is_perched_on_keyboard {
            // Stay calmly above keyboard toolbar: 0-2s sit -> 2-5s play -> >=5s sleep
            let busy_one_shot = matches!(
                self.anim.act,
                Act::Purr | Act::Pet | Act::Dizzy | Act::Angry | Act::Meow | Act::Stretch | Act::Wake | Act::BothPaws
            ) && !self.anim.finished();
            if !busy_one_shot {
                self.wanted_heading = -1.25;
                self.idle_time += dt;
                if self.allow_naps && self.idle_time >= SLEEP_AFTER_SECS {
                    self.anim.play(Act::Sleep, false);
                } else if self.idle_time >= IDLE_PAUSE_SECS && self.toy_choice != Plaything::None {
                    self.anim.play(Act::Play, false);
                } else {
                    self.anim.play(Act::Sit, false);
                }
            }
        } else if self.tossing {
            self.toss_timer += dt;
            self.pos_x_dp += self.vx_dp * dt;
            self.pos_y_dp += self.vy_dp * dt;
            let drag_decay = (-4.5 * dt).exp();
            self.vx_dp *= drag_decay;
            self.vy_dp *= drag_decay;

            let mx = self.margin_x_dp();
            if self.pos_x_dp < mx {
                self.pos_x_dp = mx;
                self.vx_dp = self.vx_dp.abs() * 0.45;
                self.toss_hit_edge = true;
            } else if self.pos_x_dp > self.screen_w_dp - mx {
                self.pos_x_dp = self.screen_w_dp - mx;
                self.vx_dp = -self.vx_dp.abs() * 0.45;
                self.toss_hit_edge = true;
            }
            if self.pos_y_dp < safe_top {
                self.pos_y_dp = safe_top;
                self.vy_dp = self.vy_dp.abs() * 0.45;
                self.toss_hit_edge = true;
            } else if self.pos_y_dp > safe_bottom {
                self.pos_y_dp = safe_bottom;
                self.vy_dp = -self.vy_dp.abs() * 0.45;
                self.toss_hit_edge = true;
            }

            let speed = (self.vx_dp * self.vx_dp + self.vy_dp * self.vy_dp).sqrt();
            if speed < 35.0 || self.toss_timer > 1.1 || (self.toss_hit_edge && self.toss_timer > 0.22) {
                let hit_wall = self.toss_hit_edge;
                self.tossing = false;
                self.toss_hit_edge = false;
                self.idle_time = 0.0;
                self.no_tap_secs = 0.0;
                if hit_wall {
                    // Bonked into the screen edge! Go dizzy first, then puff up angry!
                    self.angry_after_dizzy = true;
                    self.anim.play(Act::Dizzy, true);
                    self.anim.t = 0.9; // ~1.9s dizzy before snapping into cute angry pout
                    sound = SoundCue::Dizzy;
                    if self.active_power != Power::None {
                        self.power_burst_pending = true;
                    }
                } else if self.toss_timer > 0.25 {
                    self.anim.play(Act::Fall, true);
                    sound = SoundCue::Fall;
                } else {
                    self.anim.play(Act::Play, true);
                }
            }
        } else {
            // Transition smoothly from wall-bonk Dizzy -> cute Angry scolding!
            if self.anim.act == Act::Dizzy && self.anim.finished() && self.angry_after_dizzy {
                self.angry_after_dizzy = false;
                self.idle_time = 0.0;
                self.no_tap_secs = 0.0;
                self.anim.play(Act::Angry, true);
                sound = SoundCue::Meow;
                if self.active_power != Power::None {
                    self.power_burst_pending = true;
                }
            }

            let busy_one_shot = !self.laser_chase
                && matches!(
                    self.anim.act,
                    Act::Purr | Act::Pet | Act::Dizzy | Act::Angry | Act::Meow | Act::Fall | Act::Stretch | Act::Wake | Act::BothPaws
                )
                && !self.anim.finished();

            if !busy_one_shot {
                if self.moving {
                    self.target_y_dp = self.target_y_dp.clamp(safe_top, safe_bottom);
                    let dx = self.target_x_dp - self.pos_x_dp;
                    let dy = self.target_y_dp - self.pos_y_dp;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let arrive_dist = if self.laser_chase { 14.0 } else { 8.0 };

                    if dist < arrive_dist {
                        // Arrived -> stop moving
                        self.moving = false;
                        self.excited_run = false;
                        self.idle_time = 0.0;
                        if self.laser_chase {
                            // Caught the laser dot! Pounce / bat with both paws or tumble roll!
                            if self.laser_roll_timer <= 0.0 && random_range(0.0, 1.0) < 0.35 {
                                self.laser_roll_timer = 0.65;
                                self.pounce_timer = 0.28;
                                self.anim.play(Act::Roll, true);
                                sound = SoundCue::Roll;
                            } else {
                                self.pounce_timer = 0.28;
                                self.anim.play(Act::BothPaws, true);
                                sound = SoundCue::Tap;
                            }
                            if self.active_power != Power::None {
                                self.power_burst_pending = true;
                            }
                        } else {
                            self.wanted_heading = -1.1;
                            if self.auto_roaming && self.no_tap_secs < IDLE_PAUSE_SECS {
                                let play_with_toy = self.toy_choice != Plaything::None
                                    && random_range(0.0, 1.0) < 0.55;
                                self.roam_cooldown = if low_battery {
                                    random_range(3.0, 5.0) as f32
                                } else if play_with_toy {
                                    random_range(1.6, 2.8) as f32
                                } else {
                                    random_range(1.0, 2.2) as f32
                                };
                                self.anim
                                    .play(if play_with_toy { Act::Play } else { Act::Sit }, true);
                            } else {
                                self.anim.play(Act::Sit, false);
                            }
                        }
                    } else {
                        let laser = self.laser_chase;
                        let running = laser
                            || (!low_battery
                                && !self.auto_roaming
                                && (self.excited_run || dist > 190.0 || self.is_charging));
                        let speed = if laser {
                            // Energetic turbo chase: sprints fast, leaps, and tumbles after laser!
                            360.0 + (dist * 0.9).min(240.0)
                        } else if low_battery {
                            52.0
                        } else if running {
                            255.0
                        } else {
                            105.0
                        };
                        let step = (speed * dt).min(dist);
                        self.pos_x_dp += (dx / dist) * step;
                        self.pos_y_dp += (dy / dist) * step;

                        self.wanted_heading = (-dy / 0.62).atan2(dx);

                        // Dynamic playful leaps & tumble rolls while chasing the laser dot!
                        if laser && self.laser_trick_cooldown <= 0.0 && dist > 35.0 && dist < 240.0 {
                            let trick = random_range(0.0, 1.0);
                            if trick < 0.42 {
                                // Tumble-roll lunge toward the laser dot!
                                self.laser_roll_timer = 0.55;
                                self.pounce_timer = 0.34;
                                self.laser_trick_cooldown = random_range(1.1, 2.0) as f32;
                                sound = SoundCue::Roll;
                            } else {
                                // Springy pounce jump!
                                self.pounce_timer = 0.36;
                                self.laser_trick_cooldown = random_range(0.85, 1.55) as f32;
                            }
                        }

                        if laser && self.laser_roll_timer > 0.0 {
                            self.anim.gait = 3.2;
                            self.anim.play(Act::Roll, false);
                        } else if laser && self.pounce_timer > 0.0 && dist < 95.0 {
                            self.anim.gait = 3.4;
                            self.anim.play(Act::BothPaws, false);
                        } else {
                            self.anim.gait = if laser {
                                3.6
                            } else if running {
                                2.6
                            } else {
                                1.45
                            };
                            self.anim
                                .play(if running { Act::Run } else { Act::Walk }, false);
                        }
                    }
                } else if self.laser_chase && self.laser_roll_timer > 0.0 {
                    // Finish playful tumble roll after catching the laser dot
                    self.anim.play(Act::Roll, false);
                } else if self.laser_chase && !self.anim.finished() {
                    // Finish pounce/bat animation cleanly
                } else if self.auto_roaming && self.no_tap_secs < IDLE_PAUSE_SECS {
                    // Free Roam while user is actively using/tapping the screen:
                    // strolls, plays, or stretches on its own whim (ignoring tap positions).
                    self.idle_time = 0.0;
                    self.roam_cooldown -= dt;
                    if self.anim.finished() {
                        self.anim.play(Act::Sit, false);
                    }
                    if self.roam_cooldown <= 0.0 && !self.should_hide() {
                        let roll = random_range(0.0, 1.0);
                        if roll < 0.16 {
                            self.anim.play(Act::Stretch, true);
                            self.roam_cooldown = random_range(1.4, 2.4) as f32;
                        } else if roll < 0.34 && self.toy_choice != Plaything::None {
                            self.anim.play(Act::Play, true);
                            self.roam_cooldown = random_range(1.8, 3.0) as f32;
                        } else {
                            self.pick_next_2d_target(false);
                        }
                    }
                } else {
                    // Shared rest timeline for BOTH Tap Mode and Free Roam when there is no tap:
                    // 0..2s -> Sit calmly | 2..5s -> Play briefly | >=5s -> Sleep until tapped
                    self.idle_time += dt;
                    if self.allow_naps && self.idle_time >= SLEEP_AFTER_SECS {
                        self.anim.play(Act::Sleep, false);
                    } else if self.idle_time >= IDLE_PAUSE_SECS && self.toy_choice != Plaything::None {
                        self.anim.play(Act::Play, false);
                    } else {
                        self.anim.play(Act::Sit, false);
                    }
                }
            }
        }

        // Smooth heading turn
        let turn_diff = wrap_angle(self.wanted_heading - self.anim.heading);
        let turn_step = turn_diff * (1.0 - (-9.0 * dt).exp());
        self.anim.heading = wrap_angle(self.anim.heading + turn_step);
        self.anim.turn_rate = (turn_diff * 2.5).clamp(-1.0, 1.0);

        self.anim.step(dt);

        // Compute compact floating TextureView top-left in physical pixels
        // Include springy parabolic jump-arc lift during laser pounces!
        let jump_lift_dp = if self.pounce_timer > 0.0 {
            let phase = (self.pounce_timer / 0.36).clamp(0.0, 1.0);
            (phase * std::f32::consts::PI).sin() * (36.0 * self.pet_size)
        } else {
            0.0
        };
        let z = self.render_scale();
        let (win_w_px, win_h_px) = self.canvas_size_px();
        let origin_x_px = Rig::ORIGIN_X * z;
        let origin_y_from_top_px = (Rig::CANVAS_H - Rig::ORIGIN_Y) * z;
        let win_x_px = self.pos_x_dp * self.density - origin_x_px;
        let win_y_px = (self.pos_y_dp - jump_lift_dp) * self.density - origin_y_from_top_px;

        // Smooth 60 FPS when active/playing/moving; gentle 15 FPS when sleeping to save battery
        let recommended_fps = if self.alpha <= 0.01 {
            10.0
        } else if self.anim.act == Act::Sleep && !self.moving {
            15.0
        } else {
            60.0
        };

        let rig = self.build_rig_frame();
        let cue_act = if std::mem::take(&mut self.power_burst_pending) {
            Some(Act::BothPaws)
        } else {
            match sound {
                SoundCue::Fall => Some(Act::Fall),
                SoundCue::Purr => Some(Act::Purr),
                SoundCue::Meow => Some(Act::Meow),
                SoundCue::Roll => Some(Act::Roll),
                SoundCue::Tap | SoundCue::Dizzy => Some(Act::BothPaws),
                SoundCue::None => None,
            }
        };
        let quiet = self.anim.act == Act::Sleep || self.alpha < 0.05;
        let (sparks, spark_view) = self.step_sparks(dt, &rig, cue_act, quiet);

        let roll_deg = if self.anim.act == Act::Roll {
            self.anim.roll_angle.to_degrees()
        } else if self.anim.act == Act::Dizzy {
            (self.anim.time * 6.5).sin() * 8.5
        } else if self.moving {
            (self.anim.time * 12.0).sin() * 6.5
        } else {
            0.0
        };
        let is_sleeping = self.anim.act == Act::Sleep;

        FrameOutput {
            win_x_px,
            win_y_px,
            win_w_px,
            win_h_px,
            alpha: self.alpha,
            sound_cue: sound,
            recommended_fps,
            render_scale: z,
            roll_deg,
            is_sleeping,
            rig,
            sparks,
            spark_view,
        }
    }

    fn step_sparks(
        &mut self,
        dt: f32,
        rig: &RigFrame,
        cue: Option<Act>,
        quiet: bool,
    ) -> (Vec<Spark>, Vec4) {
        if self.active_power == Power::None {
            return (Vec::new(), Vec4::new(0.0, 0.0, Rig::CANVAS_W, Rig::CANVAS_H));
        }
        // Keep sparks inside the pet's compact canvas coordinates (0..CANVAS_W, 0..CANVAS_H)
        // `Powers::step` expects `drift` as velocity in rig-units/second (it multiplies by `dt`).
        let dx = self.pos_x_dp - self.prev_pos_x_dp;
        let dy = -(self.pos_y_dp - self.prev_pos_y_dp);
        self.prev_pos_x_dp = self.pos_x_dp;
        self.prev_pos_y_dp = self.pos_y_dp;

        let feet = Vec2::new(Rig::ORIGIN_X, Rig::ORIGIN_Y);
        let paw = rig.paw;
        let drift = if self.preview_mode {
            Vec2::new((self.anim.time * 2.4).cos() * 140.0, 30.0)
        } else {
            let rig_per_dp = 1.0 / (self.pet_size * 0.72).max(0.3);
            let inv_dt = 1.0 / dt.max(0.004);
            Vec2::new(
                (-dx * inv_dt * rig_per_dp).clamp(-600.0, 600.0),
                (-dy * inv_dt * rig_per_dp).clamp(-600.0, 600.0),
            )
        };
        let eff_act = if self.preview_mode && self.active_power != Power::None {
            Act::Run
        } else {
            self.anim.act
        };
        self.powers.step(
            dt as f64,
            self.active_power,
            &self.style,
            feet,
            1.0,
            eff_act,
            cue,
            paw,
            drift,
            quiet,
        );
        let mut sparks = self.powers.sparks(&self.style, 1.0);
        if let Some(tint) = self.power_color_tint {
            let tint_rgb = tint.truncate();
            for sp in &mut sparks {
                let lum = (sp.color.x * 0.299 + sp.color.y * 0.587 + sp.color.z * 0.114).clamp(0.0, 1.0);
                let kind = sp.shape.z.round() as i32;
                let rgb = if kind == 7 {
                    // Glow::Core stays bright glowing white-tinted center
                    tint_rgb.lerp(glam::Vec3::ONE, 0.72)
                } else {
                    let bright = 0.42 + lum * 0.78;
                    let hi = (lum - 0.82).max(0.0) * 1.1;
                    (tint_rgb * bright + glam::Vec3::splat(hi)).clamp(glam::Vec3::ZERO, glam::Vec3::ONE)
                };
                sp.color.x = rgb.x;
                sp.color.y = rgb.y;
                sp.color.z = rgb.z;
            }
        }
        let view = Vec4::new(0.0, 0.0, Rig::CANVAS_W, Rig::CANVAS_H);
        (sparks, view)
    }

    fn build_rig_frame(&self) -> RigFrame {
        let shadow = if self.shading { 1.0 } else { 0.0 };
        let toy = if self.anim.toy_show > 0.01 {
            Some((self.anim.toy, self.anim.toy_time, self.anim.toy_show))
        } else {
            None
        };
        let spinner = if self.anim.act == Act::Dizzy {
            (self.anim.time * 1.45).fract()
        } else {
            -1.0
        };
        let cam_pitch = if self.preview_mode {
            self.preview_pitch
        } else {
            Rig::CAM_PITCH_DEFAULT
        };
        Rig::build_with_toy_and_pitch(
            self.anim.pose,
            &self.style,
            self.anim.heading,
            self.anim.eyes(),
            spinner,
            self.anim.time,
            shadow,
            toy,
            cam_pitch,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_sit_mode_clears_toolbar_above_keyboard_top() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_keyboard_mode(KeyboardMode::SitOnKeyboard);
        engine.set_keyboard(true, 560.0, false);
        // Must sit cleanly ABOVE 560.0 (by paw + toolbar clearance) so keyboard toolbar is never covered
        assert!(engine.active_floor_y() <= 560.0 - 45.0);
        assert!(!engine.should_hide());
    }

    #[test]
    fn keyboard_hide_mode_fades_pet_out() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_keyboard_mode(KeyboardMode::HideOnKeyboard);
        engine.set_keyboard(true, 560.0, false);
        assert!(engine.should_hide());
        let mut last = engine.step(0.05);
        for _ in 0..30 {
            last = engine.step(0.05);
        }
        assert!(last.alpha < 0.05);
    }

    #[test]
    fn landscape_tight_keyboard_auto_hides_even_in_sit_mode() {
        let mut engine = MobilePetEngine::new(915.0, 412.0, 2.625);
        engine.set_keyboard_mode(KeyboardMode::SitOnKeyboard);
        engine.set_keyboard(true, 130.0, true);
        assert!(engine.should_hide());
    }

    #[test]
    fn tap_triggers_purr_cue() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.on_tap();
        let out = engine.step(0.016);
        assert_eq!(out.sound_cue, SoundCue::Purr);
    }

    #[test]
    fn without_tap_pet_sits_2s_plays_at_3s_then_sleeps_at_5s() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        let start_x = engine.pos_x_dp;
        let start_y = engine.pos_y_dp;

        // 1.5s without tap -> sitting calmly
        for _ in 0..30 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Sit);
        assert!((engine.pos_x_dp - start_x).abs() < 0.5);
        assert!((engine.pos_y_dp - start_y).abs() < 0.5);

        // At ~3.0s without tap -> playing briefly
        for _ in 0..30 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Play);

        // Past 5.0s without tap -> sleeping
        for _ in 0..50 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Sleep);
        assert!(!engine.moving);
    }

    #[test]
    fn screen_on_keeps_pet_asleep_until_tapped_or_laser() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.on_screen_on();
        engine.step(0.05);
        assert_eq!(engine.anim.act, Act::Sleep);

        engine.on_laser_target(320.0, 420.0);
        assert!(engine.moving);
        assert!((engine.target_x_dp - 320.0).abs() < 1.0);
        assert!((engine.target_y_dp - 420.0).abs() < 1.0);
    }

    #[test]
    fn shake_triggers_roll_and_fullscreen_hides_pet() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.on_shake();
        let out = engine.step(0.03);
        assert_eq!(engine.anim.act, Act::Roll);
        assert_eq!(out.sound_cue, SoundCue::Roll);

        engine.set_fullscreen_hidden(true);
        for _ in 0..30 {
            engine.step(0.05);
        }
        assert!(engine.alpha < 0.05);
    }

    #[test]
    fn powers_and_notification_work_cleanly() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_power("stars");
        engine.set_toy("fish");
        let out = engine.step(0.05);
        assert!(!out.sparks.is_empty(), "stars power should immediately emit sparks");

        engine.on_notification();
        let out2 = engine.step(0.05);
        assert_eq!(engine.anim.act, Act::BothPaws);
        assert_eq!(out2.sound_cue, SoundCue::Tap);
    }

    #[test]
    fn preview_mode_shows_toy_and_power_sparks_immediately() {
        let mut engine = MobilePetEngine::new(200.0, 200.0, 2.0);
        engine.preview_mode = true;
        engine.set_toy("mouse");
        engine.set_power("fire");
        let out = engine.step(0.05);
        assert_eq!(engine.anim.act, Act::Play);
        assert!(engine.anim.toy_show > 0.0);
        assert!(!out.sparks.is_empty());
    }

    #[test]
    fn outside_touch_wakes_and_walks_pet() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        for _ in 0..110 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Sleep);
        engine.on_outside_touch();
        assert!(engine.moving);
    }

    #[test]
    fn auto_roaming_ignores_tap_coords_and_sleeps_when_idle() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_auto_roaming(true);
        assert!(engine.moving);
        let original_tx = engine.target_x_dp;
        let original_ty = engine.target_y_dp;

        // Tapping specific coordinates in Free Roam must NOT hijack the pet's target!
        engine.on_outside_touch_at(380.0, 120.0);
        assert!((engine.target_x_dp - original_tx).abs() < 0.01);
        assert!((engine.target_y_dp - original_ty).abs() < 0.01);

        // Let it finish its walk, then without taps it must Sit (0..2s) -> Play (2..5s) -> Sleep (>=5s)
        for _ in 0..200 {
            engine.step(0.05);
            if !engine.moving {
                break;
            }
        }
        assert!(!engine.moving);
        // After 2.5s without tap -> Play, after 5.5s -> Sleep
        for _ in 0..160 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Sleep);

        // Next tap wakes it up to roam freely again (still NOT chasing 380, 120!)
        engine.on_outside_touch_at(380.0, 120.0);
        assert!(engine.moving);
    }

    #[test]
    fn laser_mode_sprints_fast_and_pounces_even_in_auto_roaming() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_auto_roaming(true);
        engine.pos_x_dp = 80.0;
        engine.pos_y_dp = 700.0;
        engine.on_laser_target(360.0, 240.0);
        assert!(engine.laser_chase);
        assert!(engine.pounce_timer > 0.0);

        // Within 1.0s it should cover > 350dp (fast sprint, NOT slow walk!)
        let start_x = engine.pos_x_dp;
        let start_y = engine.pos_y_dp;
        for _ in 0..20 {
            engine.step(0.05);
        }
        let dist_covered =
            ((engine.pos_x_dp - start_x).powi(2) + (engine.pos_y_dp - start_y).powi(2)).sqrt();
        assert!(dist_covered > 320.0, "expected fast laser sprint, covered only {dist_covered}dp");
    }

    #[test]
    fn keyboard_sit_mode_stays_calm_above_toolbar_and_ignores_typing_taps() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_keyboard_mode(KeyboardMode::SitOnKeyboard);
        engine.set_keyboard(true, 560.0, false);
        let start_x = engine.pos_x_dp;
        let expected_y = engine.active_floor_y();
        engine.on_outside_touch_at(100.0, 200.0);
        for _ in 0..30 {
            engine.step(0.03);
        }
        assert!(!engine.moving);
        assert!((engine.pos_x_dp - start_x).abs() < 1.0);
        assert!((engine.pos_y_dp - expected_y).abs() < 2.0);
    }

    #[test]
    fn petting_strokes_trigger_happy_pet_act_and_alternating_sounds() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.on_pet_stroke();
        let out1 = engine.step(0.05);
        assert_eq!(engine.anim.act, Act::Pet);
        assert_eq!(engine.anim.eyes(), cat_core::EyeMode::Happy);
        assert_eq!(out1.sound_cue, SoundCue::Meow);

        // Advance past sound cooldown and stroke again -> warm purr
        for _ in 0..30 {
            engine.step(0.05);
        }
        engine.on_pet_stroke();
        let out2 = engine.step(0.05);
        assert_eq!(engine.anim.act, Act::Pet);
        assert_eq!(out2.sound_cue, SoundCue::Purr);
    }

    #[test]
    fn double_tap_triggers_dizzy_act_spiral_eyes_and_funny_sound() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.on_double_tap();
        let out = engine.step(0.05);
        assert_eq!(engine.anim.act, Act::Dizzy);
        assert_eq!(engine.anim.eyes(), cat_core::EyeMode::Dizzy);
        assert_eq!(out.sound_cue, SoundCue::Dizzy);
        assert!(out.rig.u.p2.y >= 0.0, "dizzy forehead spinner should be active");
    }

    #[test]
    fn toss_into_screen_edge_triggers_dizzy_then_angry() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.on_drag_start(120.0, 400.0);
        engine.on_drag_move(60.0, 400.0, 0.05); // strong leftward flick (-1200 dp/s)
        engine.on_drag_end();
        assert!(engine.tossing);

        // Step until pet slams into the left screen edge and becomes Dizzy
        let mut saw_dizzy = false;
        for _ in 0..30 {
            let out = engine.step(0.03);
            if engine.anim.act == Act::Dizzy {
                saw_dizzy = true;
                assert_eq!(out.sound_cue, SoundCue::Dizzy);
                break;
            }
        }
        assert!(saw_dizzy, "tossing pet into screen edge should trigger Dizzy");

        // Advance through Dizzy duration -> must transition to cute Angry!
        let mut saw_angry = false;
        for _ in 0..60 {
            engine.step(0.05);
            if engine.anim.act == Act::Angry {
                saw_angry = true;
                assert_eq!(engine.anim.eyes(), cat_core::EyeMode::Angry);
                break;
            }
        }
        assert!(saw_angry, "pet should become Angry right after wall-bonk Dizzy");
    }

    #[test]
    fn custom_power_color_tints_emitted_sparks() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.set_power("stars");
        engine.set_power_color("4CC9F0"); // Electric cyan
        let out = engine.step(0.05);
        assert!(!out.sparks.is_empty());
        // Cyan has strong blue > red
        assert!(out.sparks.iter().any(|s| s.color.z > s.color.x + 0.25));
    }

    #[test]
    fn multi_slot_accessories_combine_with_independent_colors_and_dedupe_same_slot() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        let mut style = Style::default();
        style.accessories = vec![
            cat_core::AccessoryItem { kind: cat_core::Accessory::Collar, color: "FF0000".into() },
            cat_core::AccessoryItem { kind: cat_core::Accessory::Tie, color: "00FF00".into() }, // replaces Collar on neck slot
            cat_core::AccessoryItem { kind: cat_core::Accessory::Kopiah, color: "1E2229".into() },
            cat_core::AccessoryItem { kind: cat_core::Accessory::Cowboy, color: "8A5E3B".into() }, // replaces Kopiah on head slot
            cat_core::AccessoryItem { kind: cat_core::Accessory::GlassesHeart, color: "FFD166".into() },
            cat_core::AccessoryItem { kind: cat_core::Accessory::Cape, color: "3B82F6".into() },
        ];
        let eff = style.effective_accessories();
        assert_eq!(eff.len(), 4);
        assert_eq!(eff[0].kind, cat_core::Accessory::Tie);
        assert_eq!(eff[1].kind, cat_core::Accessory::Cowboy);
        assert_eq!(eff[2].kind, cat_core::Accessory::GlassesHeart);
        assert_eq!(eff[3].kind, cat_core::Accessory::Cape);

        let json = serde_json::to_string(&style).unwrap();
        assert!(engine.set_style_json(&json));
        let out = engine.step(0.05);
        // Each slot carries its own independent uniform color & stays within 160-prim budget!
        assert!(out.rig.prims.len() <= 160, "prims={}", out.rig.prims.len());
        assert!(out.rig.u.acc.y > 0.9);      // Green Tie (neck)
        assert!(out.rig.u.acc_head.x > 0.4); // Brown Cowboy (head)
        assert!(out.rig.u.acc_face.x > 0.9); // Gold Heart Glasses (face)
        assert!(out.rig.u.acc_back.z > 0.9); // Blue Thin Cape (back)
    }

    #[test]
    fn preview_orbit_rotates_360_yaw_and_clamps_vertical_pitch() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.preview_mode = true;
        let base_out = engine.step(0.02);
        let base_head_fx = base_out.rig.u.head_f.x;
        let base_head_uy = base_out.rig.u.head_u.y;

        // Spin 180° horizontally and tilt overhead (+pitch)
        engine.orbit_preview(std::f32::consts::PI, 0.95);
        let top_out = engine.step(0.02);
        assert!(engine.preview_pitch > 1.3 && engine.preview_pitch <= 1.42);
        // 180° yaw flips forward X direction, and top-down pitch foreshortens vertical up Y
        assert!(top_out.rig.u.head_f.x * base_head_fx < 0.0);
        assert!(top_out.rig.u.head_u.y.abs() < base_head_uy.abs());

        // Tilt underneath (-pitch) and clamp safely
        engine.orbit_preview(0.0, -5.0);
        assert!((engine.preview_pitch - (-1.42)).abs() < 1e-4);

        // Reset restores default 3/4 view cleanly
        engine.reset_preview_orbit();
        assert!((engine.preview_yaw - (-0.85)).abs() < 1e-4);
        assert!((engine.preview_pitch - Rig::CAM_PITCH_DEFAULT).abs() < 1e-4);
    }

    #[test]
    fn preview_actions_play_sleep_jump_roll_startle_and_sneeze() {
        let mut engine = MobilePetEngine::new(412.0, 915.0, 2.625);
        engine.preview_mode = true;

        // Continuous Sleep stays asleep across frames
        engine.trigger_preview_action("sleep");
        for _ in 0..30 {
            let out = engine.step(0.05);
            assert!(out.rig.prims.len() <= 160);
        }
        assert_eq!(engine.anim.act, Act::Sleep);
        assert_eq!(engine.anim.eyes(), cat_core::EyeMode::Closed);

        // Continuous Roll (Salto) spins smoothly
        engine.trigger_preview_action("roll");
        for _ in 0..10 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Roll);
        assert!(engine.anim.pose.roll_y.abs() > 0.5);

        // Jump lifts off ground mid-arc
        engine.trigger_preview_action("jump");
        for _ in 0..10 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Jump);
        assert!(engine.anim.pose.lift > 15.0);

        // Startle jumps & arches with pinned ears
        engine.trigger_preview_action("startle");
        for _ in 0..5 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Startle);
        assert!(engine.anim.pose.lift > 10.0);

        // Sneeze closes eyes during wind-up & whips forward at peak
        engine.trigger_preview_action("sneeze");
        for _ in 0..16 {
            engine.step(0.05);
        }
        assert_eq!(engine.anim.act, Act::Sneeze);
        assert_eq!(engine.anim.eyes(), cat_core::EyeMode::Closed);
    }
}
