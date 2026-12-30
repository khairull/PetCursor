use crate::audio::SoundPlayer;
use crate::settings::{
    PointerStyle, SavedSettings, load_settings, quit_signal_path, save_settings,
};
use cat_core::{
    Accessory, Act, Animal, Animator, Lang, Pattern, Plaything, Power, Powers, Rig, Style,
};
use cat_platform::{get_start_with_windows, set_start_with_windows};
use cat_render::CatRenderer;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::collections::HashMap;
use std::time::Instant;

use std::sync::atomic::{AtomicBool, Ordering};
static DARK_MODE: AtomicBool = AtomicBool::new(true);
#[inline] fn is_dark() -> bool { DARK_MODE.load(Ordering::Relaxed) }
#[inline] fn bg_warm() -> Color32 { if is_dark() { Color32::from_rgb(15, 20, 30) } else { Color32::from_rgb(241, 245, 249) } }
#[inline] fn card_white() -> Color32 { if is_dark() { Color32::from_rgb(23, 31, 46) } else { Color32::from_rgb(255, 255, 255) } }
#[inline] fn card_inner() -> Color32 { if is_dark() { Color32::from_rgb(31, 42, 61) } else { Color32::from_rgb(244, 247, 252) } }
#[inline] fn gold() -> Color32 { if is_dark() { Color32::from_rgb(249, 115, 22) } else { Color32::from_rgb(234, 88, 12) } }
#[inline] fn accent_green() -> Color32 { if is_dark() { Color32::from_rgb(16, 185, 129) } else { Color32::from_rgb(5, 150, 105) } }
#[inline] fn accent_blue() -> Color32 { if is_dark() { Color32::from_rgb(56, 189, 248) } else { Color32::from_rgb(2, 132, 199) } }
#[inline] fn text_dark() -> Color32 { if is_dark() { Color32::from_rgb(241, 245, 249) } else { Color32::from_rgb(15, 23, 42) } }
#[inline] fn text_muted() -> Color32 { if is_dark() { Color32::from_rgb(148, 163, 184) } else { Color32::from_rgb(100, 116, 139) } }
#[inline] fn border_subtle() -> Color32 { if is_dark() { Color32::from_rgb(48, 66, 94) } else { Color32::from_rgb(203, 213, 225) } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drawer {
    None,
    Animals,
    Cursor,
    Actions,
    General,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavIcon {
    CatFace,
    SparkPaw,
    PawPrint,
    YarnBall,
    Bell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AnimalCategory {
    All,
    Cats,
    Dogs,
    Wild,
    Heroes,
}

const REACTIONS: [(&str, &str, Act, f32); 9] = [
    ("Move", "Gerak", Act::Walk, 0.35),
    ("Click", "Klik", Act::LeftPaw, 0.14),
    ("Scroll", "Gulir", Act::Roll, 0.3),
    ("Shake", "Goyang", Act::Fall, 1.2),
    ("Rest", "Istirahat", Act::Sleep, 1.2),
    ("Talk", "Bicara", Act::Meow, 0.35),
    ("Dance", "Joget", Act::Dance, 0.4),
    ("Knead", "Pijat", Act::Knead, 0.45),
    ("Backflip", "Salto", Act::Backflip, 0.45),
];

struct StudioApp {
    settings: SavedSettings,
    styles: Vec<Style>,
    lang: Lang,
    drawer: Drawer,
    animal_cat: AnimalCategory,
    show_all_states: bool,
    start_with_win: bool,

    renderer: Option<CatRenderer>,
    sound_player: SoundPlayer,
    stage_anim: Animator,
    stage_powers: Powers,
    logo_tex: Option<egui::TextureHandle>,
    stage_tex: Option<egui::TextureHandle>,
    avatar_tex: Option<egui::TextureHandle>,
    avatar_key: String,
    reaction_texs: HashMap<usize, egui::TextureHandle>,
    reaction_key: String,
    animal_texs: HashMap<String, egui::TextureHandle>,
    last_frame: Instant,
    preview_act: Option<(Act, Instant)>,
}

fn apply_egui_theme(ctx: &egui::Context, dark: bool) {
    DARK_MODE.store(dark, Ordering::Relaxed);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = bg_warm();
    visuals.window_fill = card_white();
    visuals.widgets.noninteractive.bg_fill = card_inner();
    visuals.widgets.inactive.bg_fill = card_inner();
    visuals.widgets.hovered.bg_fill = if dark {
        Color32::from_rgb(39, 53, 77)
    } else {
        Color32::from_rgb(226, 232, 240)
    };
    visuals.widgets.active.bg_fill = gold();
    visuals.selection.bg_fill = accent_blue();
    visuals.selection.stroke = Stroke::new(1.5_f32, accent_blue());
    ctx.set_visuals(visuals);
}

impl StudioApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = load_settings();
        apply_egui_theme(&cc.egui_ctx, settings.dark_mode);
        let mut lang = Lang::new();
        if !settings.language.is_empty() {
            lang.use_lang(&settings.language);
        }

        let mut stage_anim = Animator::default();
        stage_anim.play(Act::Sit, true);
        stage_anim.heading = -2.15;

        Self {
            settings,
            styles: Style::builtins(),
            lang,
            drawer: Drawer::None,
            animal_cat: AnimalCategory::All,
            show_all_states: true,
            start_with_win: get_start_with_windows(),
            renderer: CatRenderer::new_offscreen().ok(),
            sound_player: SoundPlayer::new(),
            stage_anim,
            stage_powers: Powers::new(),
            logo_tex: None,
            stage_tex: None,
            avatar_tex: None,
            avatar_key: String::new(),
            reaction_texs: HashMap::new(),
            reaction_key: String::new(),
            animal_texs: HashMap::new(),
            last_frame: Instant::now(),
            preview_act: None,
        }
    }

    fn is_id(&self) -> bool {
        self.lang.current().id == "id"
    }

    fn t<'a>(&self, en: &'a str, id: &'a str) -> &'a str {
        if self.is_id() { id } else { en }
    }

    fn current_style(&self) -> Style {
        let base = self
            .styles
            .iter()
            .find(|s| s.id == self.settings.selected)
            .unwrap_or(&self.styles[0]);
        self.settings.resolve_style(base)
    }

    fn render_cat_texture(
        &self,
        ctx: &egui::Context,
        name: &str,
        anim: &Animator,
        style: &Style,
        w: u32,
        h: u32,
        scale: f32,
        ox: f32,
        oy: f32,
        shadow: f32,
    ) -> Option<egui::TextureHandle> {
        let renderer = self.renderer.as_ref()?;
        let frame = Rig::build(
            anim.pose,
            style,
            anim.heading,
            anim.eyes(),
            if anim.act == Act::Loading {
                (anim.time * 1.4) % 1.0
            } else {
                -1.0
            },
            anim.time,
            shadow,
        );
        let rgba = renderer.render_rgba(&frame, w, h, scale, ox, oy);
        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        Some(ctx.load_texture(name, img, egui::TextureOptions::LINEAR))
    }

    fn ensure_thumbnails(&mut self, ctx: &egui::Context, style: &Style) {
        let style_key = format!(
            "{}|{}|{}|{}|{}|{}|{}|{:?}|{:?}|{}",
            style.id,
            style.fur,
            style.fur2,
            style.inner,
            style.eye,
            style.outline,
            style.accessory_color,
            style.pattern,
            style.accessory,
            self.settings.shading
        );

        if self.avatar_key != style_key {
            let mut anim = Animator::default();
            anim.heading = -2.25;
            anim.seek(0.2);
            self.avatar_tex =
                self.render_cat_texture(ctx, "avatar", &anim, style, 96, 96, 1.05, 72.0, 44.0, 0.0);
            self.avatar_key = style_key.clone();
        }

        if self.reaction_key != style_key {
            self.reaction_texs.clear();
            let shadow = if self.settings.shading { 1.0 } else { 0.0 };
            for (idx, (_, _, act, seek_t)) in REACTIONS.iter().enumerate() {
                let mut anim = Animator::default();
                anim.heading = -2.15;
                anim.play(*act, true);
                anim.seek(*seek_t);
                if let Some(tex) = self.render_cat_texture(
                    ctx,
                    &format!("react_{idx}"),
                    &anim,
                    style,
                    120,
                    110,
                    0.5,
                    0.0,
                    0.0,
                    shadow,
                ) {
                    self.reaction_texs.insert(idx, tex);
                }
            }
            self.reaction_key = style_key;
        }

        if self.drawer == Drawer::Animals && self.animal_texs.len() < self.styles.len() {
            let mut anim = Animator::default();
            anim.heading = -2.15;
            anim.play(Act::Sit, true);
            anim.seek(0.2);
            for s in &self.styles {
                if !self.animal_texs.contains_key(&s.id) {
                    if let Some(tex) = self.render_cat_texture(
                        ctx,
                        &format!("animal_{}", s.id),
                        &anim,
                        s,
                        120,
                        110,
                        0.5,
                        0.0,
                        0.0,
                        1.0,
                    ) {
                        self.animal_texs.insert(s.id.clone(), tex);
                    }
                }
            }
        }
    }

    fn update_stage_animation(&mut self, ctx: &egui::Context, style: &Style) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = now;

        let mut cue = None;
        if let Some((act, started)) = self.preview_act {
            if started.elapsed().as_secs_f32() > 2.2 {
                self.preview_act = None;
                self.stage_anim.play(Act::Sit, false);
            } else {
                if self.stage_anim.act != act {
                    cue = Some(act);
                }
                self.stage_anim.play(act, false);
            }
        } else {
            self.stage_anim.play(Act::Sit, false);
        }

        if self.stage_anim.act == Act::ChaseTail {
            self.stage_anim.gait = 2.8;
        }
        self.stage_anim.step(dt);
        let shadow = if self.settings.shading { 1.0 } else { 0.0 };
        let frame = Rig::build_with_toy(
            self.stage_anim.pose,
            style,
            self.stage_anim.heading + self.stage_anim.spin(),
            self.stage_anim.eyes(),
            -1.0,
            self.stage_anim.time,
            shadow,
            Some((
                self.stage_anim.toy,
                self.stage_anim.toy_time,
                self.stage_anim.toy_show,
            )),
        );

        let active_power = self
            .settings
            .power_override
            .unwrap_or_else(|| style.power.unwrap_or(Power::None));
        let drift = if self.stage_anim.act == Act::Walk || self.stage_anim.act == Act::Run {
            eframe::egui::Vec2::new(-160.0, 0.0)
        } else {
            eframe::egui::Vec2::ZERO
        };
        self.stage_powers.step(
            dt as f64,
            active_power,
            style,
            glam::Vec2::new(Rig::ORIGIN_X, Rig::ORIGIN_Y),
            1.0,
            self.stage_anim.act,
            cue,
            frame.paw,
            glam::Vec2::new(drift.x, drift.y),
            false,
        );
        let sparks = self.stage_powers.sparks(style, 1.0);

        if let Some(renderer) = &self.renderer {
            let w = 420u32;
            let h = 380u32;
            let scale = 1.4_f32;
            let ox = -30.0_f32;
            let oy = -25.0_f32;
            let spark_view = glam::Vec4::new(ox, oy, w as f32 / scale, h as f32 / scale);
            let mut rgba = vec![0u8; (w * h * 4) as usize];
            renderer.render_pixels_with_sparks(
                &frame,
                &sparks,
                spark_view,
                w,
                h,
                scale,
                ox,
                oy,
                &mut rgba,
            );
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            match &mut self.stage_tex {
                Some(tex) => tex.set(img, egui::TextureOptions::LINEAR),
                None => {
                    self.stage_tex =
                        Some(ctx.load_texture("stage_cat", img, egui::TextureOptions::LINEAR));
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut changed = false;
        if is_dark() != self.settings.dark_mode {
            apply_egui_theme(ctx, self.settings.dark_mode);
        }
        let style = self.current_style();
        self.ensure_thumbnails(ctx, &style);
        self.update_stage_animation(ctx, &style);

        // Top Bar (5 cute paw-icon menu tabs + avatar)
        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(bg_warm()).inner_margin(egui::Margin::symmetric(22, 14)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Left brand
                    if self.logo_tex.is_none() {
                        let rgba = include_bytes!("../../../assets/window_logo_64.rgba");
                        let img = egui::ColorImage::from_rgba_unmultiplied([64, 64], rgba);
                        self.logo_tex = Some(ctx.load_texture(
                            "brand_paw",
                            img,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), Sense::hover());
                    if let Some(tex) = &self.logo_tex {
                        ui.painter().image(
                            tex.id(),
                            icon_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Cat cursor")
                            .size(20.0)
                            .strong()
                            .color(text_dark()),
                    );

                    // Right controls: Avatar + 5 menu tabs (Umum, Aksi, Kursor, Semua pose, Pilih hewan)
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Avatar button (Choose your animal)
                        let av_size = Vec2::splat(42.0);
                        let (av_rect, av_resp) = ui.allocate_exact_size(av_size, Sense::click());
                        let av_active = self.drawer == Drawer::Animals;
                        ui.painter().circle(
                            av_rect.center(),
                            21.0,
                            card_white(),
                            Stroke::new(
                                if av_active { 2.5_f32 } else { 1.5_f32 },
                                if av_active { gold() } else { border_subtle() },
                            ),
                        );
                        if let Some(tex) = &self.avatar_tex {
                            let inner = av_rect.shrink(3.0);
                            ui.painter().image(
                                tex.id(),
                                inner,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        if av_resp.clicked() {
                            self.drawer = if av_active { Drawer::None } else { Drawer::Animals };
                        }

                        ui.add_space(6.0);
                        let theme_tip = if self.settings.dark_mode {
                            self.t("Switch to Light mode", "Ganti ke Mode Terang")
                        } else {
                            self.t("Switch to Dark mode", "Ganti ke Mode Gelap")
                        };
                        if theme_icon_button(ui, self.settings.dark_mode)
                            .on_hover_text(theme_tip)
                            .clicked()
                        {
                            self.settings.dark_mode = !self.settings.dark_mode;
                            apply_egui_theme(ctx, self.settings.dark_mode);
                            changed = true;
                        }

                        ui.add_space(8.0);

                        if nav_pill_button(
                            ui,
                            self.t("General", "Umum"),
                            NavIcon::Bell,
                            self.drawer == Drawer::General,
                        )
                        .clicked()
                        {
                            self.drawer = if self.drawer == Drawer::General {
                                Drawer::None
                            } else {
                                Drawer::General
                            };
                        }

                        ui.add_space(6.0);

                        if nav_pill_button(
                            ui,
                            self.t("Actions", "Aksi"),
                            NavIcon::YarnBall,
                            self.drawer == Drawer::Actions,
                        )
                        .clicked()
                        {
                            self.drawer = if self.drawer == Drawer::Actions {
                                Drawer::None
                            } else {
                                Drawer::Actions
                            };
                        }

                        ui.add_space(6.0);

                        if nav_pill_button(
                            ui,
                            self.t("Cursor", "Kursor"),
                            NavIcon::PawPrint,
                            self.drawer == Drawer::Cursor,
                        )
                        .clicked()
                        {
                            self.drawer = if self.drawer == Drawer::Cursor {
                                Drawer::None
                            } else {
                                Drawer::Cursor
                            };
                        }

                        ui.add_space(6.0);

                        if nav_pill_button(
                            ui,
                            self.t("All poses", "Semua pose"),
                            NavIcon::SparkPaw,
                            self.show_all_states,
                        )
                        .clicked()
                        {
                            self.show_all_states = !self.show_all_states;
                        }

                        ui.add_space(6.0);

                        if nav_pill_button(
                            ui,
                            self.t("Choose pet", "Pilih hewan"),
                            NavIcon::CatFace,
                            self.drawer == Drawer::Animals,
                        )
                        .clicked()
                        {
                            self.drawer = if self.drawer == Drawer::Animals {
                                Drawer::None
                            } else {
                                Drawer::Animals
                            };
                        }
                    });
                });
            });

        // Right Drawer (Animals, Cursor, Actions, General)
        if self.drawer != Drawer::None {
            egui::SidePanel::right("right_drawer")
                .resizable(false)
                .exact_width(390.0)
                .frame(
                    egui::Frame::new()
                        .fill(bg_warm())
                        .inner_margin(egui::Margin {
                            left: 6,
                            right: 16,
                            top: 4,
                            bottom: 16,
                        }),
                )
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(card_white())
                        .corner_radius(CornerRadius::same(22))
                        .stroke(Stroke::new(1.0_f32, border_subtle()))
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_min_height(ui.available_height());
                            match self.drawer {
                                Drawer::Animals => {
                                    changed |= self.draw_animals_drawer(ui, &style);
                                }
                                Drawer::Cursor => {
                                    changed |= self.draw_cursor_drawer(ui);
                                }
                                Drawer::Actions => {
                                    changed |= self.draw_actions_drawer(ui);
                                }
                                Drawer::General => {
                                    changed |= self.draw_general_drawer(ui);
                                }
                                Drawer::None => {}
                            }
                        });
                });
        }

        // Main Center Area
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg_warm()).inner_margin(egui::Margin::symmetric(28, 8)))
            .show(ctx, |ui| {
                let drawer_open = self.drawer != Drawer::None;

                if !drawer_open {
                    // Two-column layout like screenshot 4
                    ui.columns(2, |cols| {
                        // Left info & main toggle
                        cols[0].vertical(|ui| {
                            ui.add_space(18.0);
                            let animal_word = if self.is_id() {
                                match style.animal {
                                    Animal::Cat => "kucing",
                                    Animal::Fox => "rubah",
                                    Animal::Bunny => "kelinci",
                                    Animal::Bear => "beruang",
                                    Animal::Dog => "anjing",
                                    Animal::Picture => "hewan",
                                }
                            } else {
                                match style.animal {
                                    Animal::Cat => "cat",
                                    Animal::Fox => "fox",
                                    Animal::Bunny => "bunny",
                                    Animal::Bear => "bear",
                                    Animal::Dog => "dog",
                                    Animal::Picture => "pet",
                                }
                            };
                            let title = if self.is_id() {
                                format!("Kursor Anda adalah {animal_word}")
                            } else {
                                format!("Your pointer is a {animal_word}")
                            };
                            ui.label(
                                egui::RichText::new(title)
                                    .size(26.0)
                                    .strong()
                                    .color(text_dark()),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new(self.t(
                                    "The dot marks the exact spot you click. To change the animal, its colour or its size, click the picture at the top right.",
                                    "Titik menandai posisi klik yang tepat. Untuk mengganti hewan, warna, atau ukuran, klik gambar di pojok kanan atas.",
                                ))
                                .size(14.5)
                                .color(text_muted()),
                            );
                            ui.add_space(18.0);

                            // Main on/off card
                            egui::Frame::new()
                                .fill(card_white())
                                .corner_radius(CornerRadius::same(16))
                                .stroke(Stroke::new(1.0_f32, border_subtle()))
                                .inner_margin(egui::Margin::symmetric(16, 14))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{} cursor", style.name))
                                                    .size(16.0)
                                                    .strong()
                                                    .color(text_dark()),
                                            );
                                            ui.label(
                                                egui::RichText::new(if self.settings.enabled {
                                                    self.t("On, in place of your pointer", "Aktif, menggantikan kursor Anda")
                                                } else {
                                                    self.t("Off, using your normal pointer", "Nonaktif, memakai kursor biasa")
                                                })
                                                .size(13.0)
                                                .color(text_muted()),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if toggle_switch(ui, &mut self.settings.enabled) {
                                                    changed = true;
                                                }
                                            },
                                        );
                                    });
                                });

                            ui.add_space(80.0);
                            ui.label(
                                egui::RichText::new(self.t(
                                    "Close this window and the cat keeps going. The icon near the clock brings this window back.",
                                    "Tutup jendela ini dan kucing tetap berjalan. Ikon di dekat jam membuka jendela ini kembali.",
                                ))
                                .size(12.0)
                                .color(text_muted()),
                            );
                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(self.t("Quit Cat cursor", "Keluar Cat cursor"))
                                            .size(13.0)
                                            .strong()
                                            .color(text_dark()),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                let _ = std::fs::write(quit_signal_path(), "quit");
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });

                        // Right stage oval + pet
                        cols[1].vertical_centered(|ui| {
                            self.draw_stage_oval(ui);
                        });
                    });
                } else {
                    // Centered stage when drawer is open
                    ui.vertical_centered(|ui| {
                        self.draw_stage_oval(ui);
                    });
                }

                // Bottom 9 reaction preview cards (symmetric 3x3 grid)
                if self.show_all_states {
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        ui.allocate_ui(Vec2::new(380.0, 260.0), |ui| {
                            for row in 0..3 {
                                ui.columns(3, |cols| {
                                    for col in 0..3 {
                                        let idx = row * 3 + col;
                                        let (label_en, label_id, act, _) = REACTIONS[idx];
                                        cols[col].vertical_centered(|ui| {
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(66.0, 56.0),
                                                Sense::click(),
                                            );
                                            if resp.hovered() {
                                                ui.painter().rect_filled(
                                                    rect.expand(4.0),
                                                    CornerRadius::same(12),
                                                    Color32::from_rgba_unmultiplied(
                                                        235, 185, 53, 35,
                                                    ),
                                                );
                                            }
                                            if let Some(tex) = self.reaction_texs.get(&idx) {
                                                ui.painter().image(
                                                    tex.id(),
                                                    rect,
                                                    Rect::from_min_max(
                                                        Pos2::ZERO,
                                                        Pos2::new(1.0, 1.0),
                                                    ),
                                                    Color32::WHITE,
                                                );
                                            }
                                            if resp.clicked() {
                                                self.preview_act = Some((act, Instant::now()));
                                                self.stage_anim.play(act, true);
                                                if self.settings.sounds {
                                                    let st = self.current_style();
                                                    let vol = self.settings.sound_volume as f32;
                                                    match act {
                                                        Act::Meow => {
                                                            self.sound_player
                                                                .play_ambient(st.animal, vol);
                                                        }
                                                        Act::Knead | Act::Sleep => {
                                                            self.sound_player.play(
                                                                Act::Purr,
                                                                st.animal,
                                                                vol,
                                                            );
                                                        }
                                                        _ => {
                                                            self.sound_player.play(
                                                                act,
                                                                st.animal,
                                                                vol,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                            let label = if self.is_id() {
                                                label_id
                                            } else {
                                                label_en
                                            };
                                            ui.label(
                                                egui::RichText::new(label)
                                                    .size(13.0)
                                                    .strong()
                                                    .color(text_dark()),
                                            );
                                        });
                                    }
                                });
                                if row < 2 {
                                    ui.add_space(6.0);
                                }
                            }
                        });
                    });
                }
            });

        if changed {
            save_settings(&self.settings);
        }
    }
}

impl StudioApp {
    fn draw_stage_oval(&mut self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(320.0, 230.0), Sense::hover());
        let oval_center = Pos2::new(rect.center().x, rect.bottom() - 50.0);
        let painter = ui.painter();

        // 3D extruded grassy island platform
        // 1) Soft ambient ground shadow beneath the floating island
        draw_ellipse(
            painter,
            Pos2::new(oval_center.x, oval_center.y + 20.0),
            152.0,
            48.0,
            Color32::from_rgba_unmultiplied(0, 0, 0, if is_dark() { 95 } else { 42 }),
        );
        // 2) 3D soil/earth cylinder wall (extruded downward 14px)
        for step in (1..=14).rev() {
            let t = step as f32 / 14.0;
            let wall_col = Color32::from_rgb(
                (96.0 - 34.0 * t) as u8,
                (64.0 - 24.0 * t) as u8,
                (44.0 - 16.0 * t) as u8,
            );
            draw_ellipse(
                painter,
                Pos2::new(oval_center.x, oval_center.y + step as f32),
                144.0 - t * 3.0,
                44.0 - t * 1.5,
                wall_col,
            );
        }
        // Subtle 3D rim highlight on soil edge
        draw_ellipse(
            painter,
            Pos2::new(oval_center.x, oval_center.y + 3.0),
            145.0,
            44.5,
            Color32::from_rgb(26, 108, 52),
        );
        // 3) Top 3D grass surface with sunlit gradient
        draw_ellipse(
            painter,
            oval_center,
            144.0,
            44.0,
            Color32::from_rgb(34, 139, 68),
        );
        draw_ellipse(
            painter,
            Pos2::new(oval_center.x - 4.0, oval_center.y - 2.5),
            134.0,
            39.0,
            Color32::from_rgb(52, 174, 84),
        );
        draw_ellipse(
            painter,
            Pos2::new(oval_center.x - 14.0, oval_center.y - 6.0),
            98.0,
            26.0,
            Color32::from_rgb(82, 202, 104),
        );

        // 3D Grass tufts & 3D flowers around the lawn
        let sh_col = Color32::from_rgba_unmultiplied(8, 42, 18, 85);
        let deep_blade = Color32::from_rgb(20, 96, 44);
        let mid_blade = Color32::from_rgb(42, 160, 74);
        let bright_blade = Color32::from_rgb(134, 239, 138);
        for (gx, gy, sc) in [
            (-118.0, -8.0, 1.0_f32),
            (-96.0, 22.0, 1.05),
            (-58.0, 32.0, 1.1),
            (-18.0, 34.0, 1.0),
            (32.0, 33.0, 1.05),
            (76.0, 26.0, 1.0),
            (114.0, 8.0, 0.95),
            (108.0, -18.0, 0.9),
            (-104.0, -22.0, 0.9),
            (46.0, -28.0, 0.85),
            (-44.0, -28.0, 0.85),
        ] {
            let b = Pos2::new(oval_center.x + gx, oval_center.y + gy);
            // Ground contact shadow
            draw_ellipse(painter, Pos2::new(b.x + 2.0 * sc, b.y + 1.5 * sc), 7.5 * sc, 2.6 * sc, sh_col);
            // Back shadow blades (tapered 3D polygons)
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(b.x - 2.6 * sc, b.y),
                    Pos2::new(b.x - 0.6 * sc, b.y),
                    Pos2::new(b.x - 5.5 * sc, b.y - 10.5 * sc),
                ],
                deep_blade,
                Stroke::NONE,
            ));
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(b.x + 0.6 * sc, b.y),
                    Pos2::new(b.x + 2.8 * sc, b.y),
                    Pos2::new(b.x + 6.2 * sc, b.y - 9.5 * sc),
                ],
                deep_blade,
                Stroke::NONE,
            ));
            // Mid 3D blade
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(b.x - 1.6 * sc, b.y + 0.5),
                    Pos2::new(b.x + 1.6 * sc, b.y + 0.5),
                    Pos2::new(b.x + 0.8 * sc, b.y - 13.5 * sc),
                ],
                mid_blade,
                Stroke::NONE,
            ));
            // Sunlit front highlight blade
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(b.x - 1.0 * sc, b.y + 0.5),
                    Pos2::new(b.x + 0.4 * sc, b.y + 0.5),
                    Pos2::new(b.x + 0.6 * sc, b.y - 13.0 * sc),
                ],
                bright_blade,
                Stroke::NONE,
            ));
        }
        // 3D Flowers with stems, ground shadows, perspective petals, and domed centers
        for (fx, fy, petal_dark, petal_lit) in [
            (-112.0, 6.0, Color32::from_rgb(226, 232, 240), Color32::from_rgb(255, 255, 255)),
            (98.0, -6.0, Color32::from_rgb(226, 232, 240), Color32::from_rgb(255, 255, 255)),
            (12.0, 29.0, Color32::from_rgb(234, 179, 8), Color32::from_rgb(254, 240, 138)),
            (-64.0, -22.0, Color32::from_rgb(234, 88, 12), Color32::from_rgb(253, 186, 116)),
        ] {
            let base = Pos2::new(oval_center.x + fx, oval_center.y + fy);
            let head = Pos2::new(base.x, base.y - 4.8);
            draw_ellipse(painter, Pos2::new(base.x + 1.8, base.y + 1.2), 4.5, 1.8, sh_col);
            painter.line_segment([base, head], Stroke::new(1.6_f32, deep_blade));
            for i in 0..5 {
                let ang = (i as f32) * std::f32::consts::TAU / 5.0 - 0.3;
                let px = head.x + ang.cos() * 3.1;
                let py = head.y + ang.sin() * 2.1;
                let col = if ang.sin() < 0.1 { petal_lit } else { petal_dark };
                draw_ellipse(painter, Pos2::new(px, py), 2.2, 1.5, col);
            }
            draw_ellipse(painter, Pos2::new(head.x, head.y + 0.3), 1.9, 1.4, Color32::from_rgb(194, 65, 12));
            draw_ellipse(painter, Pos2::new(head.x - 0.3, head.y - 0.3), 1.4, 1.0, Color32::from_rgb(251, 146, 60));
            painter.circle_filled(Pos2::new(head.x - 0.5, head.y - 0.6), 0.5, Color32::from_rgb(254, 249, 195));
        }

        // Back 3D toys (behind the pet): Feather wand (left) & Plush fish (right)
        let feather_pos = Pos2::new(oval_center.x - 96.0, oval_center.y - 16.0);
        // Wand ground shadow
        painter.line_segment(
            [Pos2::new(feather_pos.x - 10.0, feather_pos.y + 11.5), Pos2::new(feather_pos.x + 11.0, feather_pos.y - 3.5)],
            Stroke::new(3.2_f32, sh_col),
        );
        // 3D wooden rod (shadow underside + sunlit highlight)
        painter.line_segment(
            [Pos2::new(feather_pos.x - 12.0, feather_pos.y + 8.5), Pos2::new(feather_pos.x + 6.0, feather_pos.y - 7.5)],
            Stroke::new(3.0_f32, Color32::from_rgb(120, 68, 12)),
        );
        painter.line_segment(
            [Pos2::new(feather_pos.x - 12.0, feather_pos.y + 7.7), Pos2::new(feather_pos.x + 6.0, feather_pos.y - 8.3)],
            Stroke::new(1.3_f32, Color32::from_rgb(217, 155, 67)),
        );
        // 3D layered plumes
        draw_ellipse(painter, Pos2::new(feather_pos.x + 9.0, feather_pos.y - 5.0), 6.5, 3.2, sh_col);
        for (ox, oy, rx, ry, dark_c, lit_c) in [
            (11.5_f32, -6.5_f32, 5.2_f32, 3.2_f32, Color32::from_rgb(194, 65, 12), Color32::from_rgb(251, 146, 60)),
            (5.5, -13.5, 4.4, 3.0, Color32::from_rgb(190, 18, 60), Color32::from_rgb(251, 113, 133)),
            (8.5, -10.5, 5.4, 3.4, Color32::from_rgb(2, 132, 199), Color32::from_rgb(125, 211, 252)),
        ] {
            let fc = Pos2::new(feather_pos.x + ox, feather_pos.y + oy);
            draw_ellipse(painter, Pos2::new(fc.x + 0.5, fc.y + 0.9), rx, ry, dark_c);
            draw_ellipse(painter, Pos2::new(fc.x - 0.5, fc.y - 0.6), rx * 0.78, ry * 0.72, lit_c);
        }

        let fish_pos = Pos2::new(oval_center.x + 92.0, oval_center.y - 14.0);
        // Fish ground shadow
        draw_ellipse(painter, Pos2::new(fish_pos.x + 2.5, fish_pos.y + 4.5), 12.5, 5.0, sh_col);
        // 3D tail fin
        painter.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(fish_pos.x + 7.5, fish_pos.y + 0.5),
                Pos2::new(fish_pos.x + 16.0, fish_pos.y - 5.5),
                Pos2::new(fish_pos.x + 16.0, fish_pos.y + 6.5),
            ],
            Color32::from_rgb(3, 105, 161),
            Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(fish_pos.x + 7.5, fish_pos.y),
                Pos2::new(fish_pos.x + 15.5, fish_pos.y - 5.5),
                Pos2::new(fish_pos.x + 14.0, fish_pos.y + 1.0),
            ],
            Color32::from_rgb(56, 189, 248),
            Stroke::NONE,
        ));
        // 3D plush fish body (dark belly -> mid cyan -> sunlit top)
        draw_ellipse(painter, Pos2::new(fish_pos.x, fish_pos.y + 0.8), 10.6, 6.0, Color32::from_rgb(14, 116, 184));
        draw_ellipse(painter, fish_pos, 10.2, 5.4, Color32::from_rgb(56, 189, 248));
        draw_ellipse(painter, Pos2::new(fish_pos.x - 1.2, fish_pos.y - 2.0), 7.4, 2.7, Color32::from_rgb(186, 230, 253));
        painter.circle_filled(Pos2::new(fish_pos.x - 5.2, fish_pos.y - 1.2), 1.6, Color32::from_rgb(15, 23, 42));
        painter.circle_filled(Pos2::new(fish_pos.x - 5.7, fish_pos.y - 1.7), 0.6, Color32::WHITE);

        // Live pet texture
        if let Some(tex) = &self.stage_tex {
            let cat_rect = Rect::from_center_size(
                Pos2::new(rect.center().x + 4.0, rect.bottom() - 104.0),
                Vec2::new(230.0, 208.0),
            );
            painter.image(
                tex.id(),
                cat_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // Front 3D toys (clickable on the grass!): Yarn ball (left) & Plush mouse (right)
        let yarn_pos = Pos2::new(oval_center.x - 84.0, oval_center.y + 12.0);
        // 3D ground shadow + trailing yarn shadow
        draw_ellipse(painter, Pos2::new(yarn_pos.x + 2.5, yarn_pos.y + 6.5), 11.5, 5.2, sh_col);
        painter.line_segment(
            [Pos2::new(yarn_pos.x + 8.0, yarn_pos.y + 6.8), Pos2::new(yarn_pos.x + 21.0, yarn_pos.y + 11.8)],
            Stroke::new(2.2_f32, sh_col),
        );
        // 3D spherical shading (shadow base -> mid sphere -> sunlit crescent -> specular)
        painter.circle_filled(yarn_pos, 10.4, Color32::from_rgb(154, 52, 18));
        painter.circle_filled(Pos2::new(yarn_pos.x - 0.8, yarn_pos.y - 0.9), 9.4, Color32::from_rgb(249, 115, 22));
        draw_ellipse(painter, Pos2::new(yarn_pos.x - 2.6, yarn_pos.y - 3.2), 6.0, 4.4, Color32::from_rgb(251, 146, 60));
        draw_ellipse(painter, Pos2::new(yarn_pos.x - 3.8, yarn_pos.y - 4.6), 2.8, 1.8, Color32::from_rgb(254, 215, 170));
        // 3D curved wrap strands
        painter.line_segment(
            [Pos2::new(yarn_pos.x - 8.2, yarn_pos.y - 2.2), Pos2::new(yarn_pos.x + 7.5, yarn_pos.y + 4.0)],
            Stroke::new(1.5_f32, Color32::from_rgb(254, 215, 170)),
        );
        painter.line_segment(
            [Pos2::new(yarn_pos.x - 6.0, yarn_pos.y + 5.5), Pos2::new(yarn_pos.x + 5.5, yarn_pos.y - 5.8)],
            Stroke::new(1.5_f32, Color32::from_rgb(253, 186, 116)),
        );
        painter.line_segment(
            [Pos2::new(yarn_pos.x + 8.0, yarn_pos.y + 5.2), Pos2::new(yarn_pos.x + 20.5, yarn_pos.y + 10.2)],
            Stroke::new(1.8_f32, Color32::from_rgb(249, 115, 22)),
        );

        let mouse_pos = Pos2::new(oval_center.x + 78.0, oval_center.y + 14.0);
        // Mouse ground shadow + tail shadow
        draw_ellipse(painter, Pos2::new(mouse_pos.x + 2.5, mouse_pos.y + 5.0), 12.2, 5.2, sh_col);
        painter.line_segment(
            [Pos2::new(mouse_pos.x + 10.5, mouse_pos.y + 2.8), Pos2::new(mouse_pos.x + 21.0, mouse_pos.y - 2.2)],
            Stroke::new(2.0_f32, sh_col),
        );
        // 3D mouse body (dark belly -> mid plush -> sunlit back)
        draw_ellipse(painter, Pos2::new(mouse_pos.x, mouse_pos.y + 0.8), 10.8, 6.4, Color32::from_rgb(100, 116, 139));
        draw_ellipse(painter, mouse_pos, 10.4, 5.8, Color32::from_rgb(203, 213, 225));
        draw_ellipse(painter, Pos2::new(mouse_pos.x - 1.0, mouse_pos.y - 2.2), 7.4, 2.8, Color32::from_rgb(241, 245, 249));
        // 3D ears (outer grey rim + pink inner)
        for (ex, ey) in [(-4.0_f32, -5.2_f32), (1.0, -5.4)] {
            let ec = Pos2::new(mouse_pos.x + ex, mouse_pos.y + ey);
            painter.circle_filled(ec, 3.6, Color32::from_rgb(148, 163, 184));
            painter.circle_filled(Pos2::new(ec.x - 0.3, ec.y - 0.3), 2.5, Color32::from_rgb(244, 114, 182));
        }
        // Glossy 3D eye + nose + tail
        painter.circle_filled(Pos2::new(mouse_pos.x - 7.0, mouse_pos.y - 1.0), 1.5, Color32::from_rgb(15, 23, 42));
        painter.circle_filled(Pos2::new(mouse_pos.x - 7.4, mouse_pos.y - 1.4), 0.5, Color32::WHITE);
        painter.circle_filled(Pos2::new(mouse_pos.x - 10.3, mouse_pos.y + 0.5), 2.0, Color32::from_rgb(236, 72, 153));
        painter.circle_filled(Pos2::new(mouse_pos.x - 10.7, mouse_pos.y + 0.1), 0.6, Color32::from_rgb(251, 207, 232));
        painter.line_segment(
            [Pos2::new(mouse_pos.x + 10.0, mouse_pos.y + 1.0), Pos2::new(mouse_pos.x + 20.5, mouse_pos.y - 4.0)],
            Stroke::new(1.6_f32, Color32::from_rgb(244, 114, 182)),
        );

        // Allow clicking any toy on the grass to play with it
        for (toy_id, center) in [
            ("yarn", yarn_pos),
            ("mouse", mouse_pos),
            ("feather", feather_pos),
            ("fish", fish_pos),
        ] {
            let hit = Rect::from_center_size(center, Vec2::splat(28.0));
            let resp = ui.interact(hit, ui.id().with(("grass_toy", toy_id)), Sense::click());
            if resp.hovered() {
                painter.circle_stroke(center, 13.5, Stroke::new(1.5_f32, gold()));
            }
            if resp.clicked() {
                self.settings.toy = toy_id.to_string();
                save_settings(&self.settings);
                self.preview_act = Some((Act::Play, Instant::now()));
                self.stage_anim.play(Act::Play, true);
            }
        }

        // Pointer indicator on the grass
        let ptr_pos = Pos2::new(oval_center.x - 36.0, oval_center.y + 10.0);
        let ptr_col = self
            .settings
            .pointer_color
            .as_deref()
            .and_then(|h| {
                let h = h.trim().trim_start_matches('#');
                if h.len() == 6 {
                    Some(Color32::from_rgb(
                        u8::from_str_radix(&h[0..2], 16).ok()?,
                        u8::from_str_radix(&h[2..4], 16).ok()?,
                        u8::from_str_radix(&h[4..6], 16).ok()?,
                    ))
                } else {
                    None
                }
            })
            .unwrap_or_else(text_dark);
        match self.settings.pointer_style {
            PointerStyle::Dot => {
                painter.circle_filled(ptr_pos, 7.5, card_white());
                painter.circle_filled(ptr_pos, 5.2, ptr_col);
            }
            PointerStyle::PawPrint => {
                draw_paw_icon(painter, ptr_pos, 11.0, ptr_col, Some(card_white()));
            }
            PointerStyle::Arrow => {
                painter.text(
                    ptr_pos,
                    egui::Align2::CENTER_CENTER,
                    "↖",
                    egui::FontId::proportional(20.0),
                    ptr_col,
                );
            }
        }
    }

    fn draw_drawer_header(&mut self, ui: &mut egui::Ui, title: &str, icon: NavIcon) {
        ui.horizontal(|ui| {
            let (irec, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
            draw_nav_icon(ui.painter(), irec.center(), icon, gold());
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(title)
                    .size(20.0)
                    .strong()
                    .color(text_dark()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if close_x_button(ui).clicked() {
                    self.drawer = Drawer::None;
                }
            });
        });
        ui.add_space(12.0);
    }

    fn draw_cursor_drawer(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let title = self.t("Cursor", "Kursor");
        self.draw_drawer_header(ui, title, NavIcon::PawPrint);

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(
                egui::RichText::new(self.t(
                    "Marks the exact spot you click",
                    "Menandai titik klik yang tepat",
                ))
                .size(13.5)
                .color(text_muted()),
            );
            ui.add_space(8.0);

                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let t1 = self.t("Always in front", "Selalu di depan");
                        let s1 = self.t("Your animal never covers it", "Hewan tidak pernah menutupinya");
                        changed |= setting_toggle_row(
                            ui,
                            t1,
                            s1,
                            &mut self.settings.always_in_front,
                        );
                        ui.add_space(8.0);
                        let t2 = self.t("Show everywhere", "Tampil di mana saja");
                        let s2 = self.t(
                            "Stay by the text cursor while typing (off: step aside to a corner & play until you click outside)",
                            "Tetap di sebelah kursor ketik saat mengetik (mati: menyingkir ke sudut & bermain sendiri sampai klik di luar editor)",
                        );
                        changed |= setting_toggle_row(
                            ui,
                            t2,
                            s2,
                            &mut self.settings.show_everywhere,
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(self.t("Typing corner", "Sudut saat mengetik"))
                                .size(13.0)
                                .color(text_muted()),
                        );
                        ui.add_space(4.0);
                        let corners = [
                            ("bottom-right", self.t("Bottom right", "Kanan bawah")),
                            ("bottom-left", self.t("Bottom left", "Kiri bawah")),
                            ("top-right", self.t("Top right", "Kanan atas")),
                            ("top-left", self.t("Top left", "Kiri atas")),
                            ("auto", self.t("Auto", "Otomatis")),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for (id, label) in corners {
                                let active = self.settings.typing_corner == id;
                                let btn = egui::Button::new(
                                    egui::RichText::new(label)
                                        .size(12.5)
                                        .color(if active { bg_warm() } else { text_dark() }),
                                )
                                .fill(if active { gold() } else { card_white() })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if active { gold() } else { border_subtle() },
                                ))
                                .corner_radius(CornerRadius::same(12));
                                if ui.add(btn).clicked() {
                                    self.settings.typing_corner = id.to_string();
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(8.0);
                        let t3 = self.t("Show in screenshots", "Tampil di tangkapan layar");
                        let s3 = self.t(
                            "Also in recordings and shared screens",
                            "Juga saat rekam layar dan berbagi layar",
                        );
                        changed |= setting_toggle_row(
                            ui,
                            t3,
                            s3,
                            &mut self.settings.show_in_screenshots,
                        );
                    });

                ui.add_space(12.0);

                // 3-card pointer selector: Paw print | Dot | Your own
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let labels = [
                            (PointerStyle::PawPrint, self.t("Paw print", "Jejak kaki")),
                            (PointerStyle::Dot, self.t("Dot", "Titik")),
                            (PointerStyle::Arrow, self.t("Your own", "Bawaan")),
                        ];
                        ui.columns(3, |cols| {
                            for (idx, (ps, label)) in labels.into_iter().enumerate() {
                                let active = self.settings.pointer_style == ps;
                                let (rect, resp) = cols[idx].allocate_exact_size(
                                    Vec2::new(cols[idx].available_width(), 78.0),
                                    Sense::click(),
                                );
                                let p = cols[idx].painter();
                                p.rect(
                                    rect,
                                    CornerRadius::same(12),
                                    if active { card_white() } else { Color32::TRANSPARENT },
                                    if active {
                                        Stroke::new(2.0_f32, gold())
                                    } else {
                                        Stroke::NONE
                                    },
                                    StrokeKind::Inside,
                                );
                                if active {
                                    let band = Rect::from_min_max(
                                        Pos2::new(rect.left(), rect.bottom() - 24.0),
                                        rect.max,
                                    );
                                    p.rect_filled(band, CornerRadius::same(8), gold());
                                }
                                let icon_c = Pos2::new(rect.center().x, rect.top() + 28.0);
                                let ptr_col = self
                                    .settings
                                    .pointer_color
                                    .as_deref()
                                    .and_then(|h| {
                                        let h = h.trim().trim_start_matches('#');
                                        if h.len() == 6 {
                                            Some(Color32::from_rgb(
                                                u8::from_str_radix(&h[0..2], 16).ok()?,
                                                u8::from_str_radix(&h[2..4], 16).ok()?,
                                                u8::from_str_radix(&h[4..6], 16).ok()?,
                                            ))
                                        } else {
                                            None
                                        }
                                    })
                                    .unwrap_or(text_dark());
                                match ps {
                                    PointerStyle::PawPrint => {
                                        draw_paw_icon(p, icon_c, 13.0, ptr_col, None);
                                    }
                                    PointerStyle::Dot => {
                                        p.circle_filled(icon_c, 6.0, ptr_col);
                                    }
                                    PointerStyle::Arrow => {
                                        p.text(
                                            icon_c,
                                            egui::Align2::CENTER_CENTER,
                                            "↖",
                                            egui::FontId::proportional(22.0),
                                            ptr_col,
                                        );
                                    }
                                }
                                p.text(
                                    Pos2::new(rect.center().x, rect.bottom() - 12.0),
                                    egui::Align2::CENTER_CENTER,
                                    label,
                                    egui::FontId::proportional(11.5),
                                    text_dark(),
                                );
                                if resp.clicked() {
                                    self.settings.pointer_style = ps;
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            ui.label(
                                egui::RichText::new(self.t("Cursor colour", "Warna kursor"))
                                    .size(12.5)
                                    .color(text_muted()),
                            );
                            let def_active = self.settings.pointer_color.is_none();
                            let def_btn = egui::Button::new(
                                egui::RichText::new(self.t("Default", "Bawaan"))
                                    .size(11.5)
                                    .color(if def_active { bg_warm() } else { text_dark() }),
                            )
                            .fill(if def_active { gold() } else { card_white() })
                            .stroke(Stroke::new(1.0_f32, if def_active { gold() } else { border_subtle() }))
                            .corner_radius(CornerRadius::same(10));
                            if ui.add(def_btn).clicked() {
                                self.settings.pointer_color = None;
                                changed = true;
                            }
                            for (hex, r, g, b) in [
                                ("#141417", 20u8, 20u8, 23u8),
                                ("#F97316", 249, 115, 22),
                                ("#10B981", 16, 185, 129),
                                ("#38BDF8", 56, 189, 248),
                                ("#EBB935", 235, 185, 53),
                                ("#F43F5E", 244, 63, 94),
                                ("#A855F7", 168, 85, 247),
                                ("#F8FAFC", 248, 250, 252),
                            ] {
                                let selected = self
                                    .settings
                                    .pointer_color
                                    .as_deref()
                                    .is_some_and(|c| c.eq_ignore_ascii_case(hex));
                                let (sw_rect, sw_resp) =
                                    ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::click());
                                ui.painter().circle_filled(
                                    sw_rect.center(),
                                    8.0,
                                    Color32::from_rgb(r, g, b),
                                );
                                ui.painter().circle_stroke(
                                    sw_rect.center(),
                                    9.0,
                                    Stroke::new(
                                        if selected { 2.0_f32 } else { 1.0_f32 },
                                        if selected { gold() } else { border_subtle() },
                                    ),
                                );
                                if sw_resp.clicked() {
                                    self.settings.pointer_color = Some(hex.to_string());
                                    changed = true;
                                }
                            }
                        });
                    });

                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(120.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(self.t("Size", "Ukuran")).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{:.0}%", self.settings.size));
                            });
                        });
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.size, 36.0..=150.0).show_value(false))
                            .changed();
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(self.t("Pet distance", "Jarak pet dari kursor")).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{:.0} px", self.settings.cursor_distance));
                            });
                        });
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.cursor_distance, 10.0..=120.0).show_value(false))
                            .changed();
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(self.t("Opacity", "Transparansi")).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{:.0}%", self.settings.opacity * 100.0));
                            });
                        });
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.opacity, 0.3..=1.0).show_value(false))
                            .changed();
                    });
        });
        changed
    }

    fn draw_actions_drawer(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let title = self.t("Actions", "Aksi");
        self.draw_drawer_header(ui, title, NavIcon::YarnBall);

        egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let t1 = self.t("Allow napping", "Izinkan tidur");
                        let s1 = self.t(
                            "Curls up and sleeps when idle",
                            "Meringkuk dan tidur saat diam",
                        );
                        changed |= setting_toggle_row(ui, t1, s1, &mut self.settings.naps);
                        ui.add_space(8.0);
                        let t2 = self.t("Window perching", "Duduk di tepi jendela");
                        let s2 = self.t(
                            "Hops onto the active window edge when idle",
                            "Melompat ke tepi atas jendela aktif saat diam",
                        );
                        changed |= setting_toggle_row(ui, t2, s2, &mut self.settings.window_perching);
                        ui.add_space(8.0);
                        let t3 = self.t("Music vibe", "Joget ikut musik");
                        let s3 = self.t(
                            "Dances when audio is playing",
                            "Berjoget mengikuti suara musik sistem",
                        );
                        changed |= setting_toggle_row(ui, t3, s3, &mut self.settings.music_vibe);
                        ui.add_space(8.0);
                        let t4 = self.t("Speech bubbles", "Balon ucapan");
                        let s4 = self.t(
                            "Shows cute comic words above your pet",
                            "Menampilkan balon kata lucu di atas hewan",
                        );
                        changed |= setting_toggle_row(ui, t4, s4, &mut self.settings.speech_bubbles);
                    });

                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(self.t("Fun moves", "Gerakan lucu")).strong());
                        ui.add_space(4.0);
                        let tricks = [
                            (Act::Dance, self.t("Dance", "Joget")),
                            (Act::Knead, self.t("Knead", "Pijat")),
                            (Act::Sneeze, self.t("Sneeze", "Bersin")),
                            (Act::ChaseTail, self.t("Chase tail", "Kejar ekor")),
                            (Act::Backflip, self.t("Backflip", "Salto")),
                            (Act::Wave, self.t("Wave", "Melambai")),
                            (Act::Yawn, self.t("Yawn", "Menguap")),
                            (Act::Startle, self.t("Startle", "Kaget")),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 7.0);
                            for (act, lbl) in tricks {
                                if pill_button(ui, lbl, self.stage_anim.act == act).clicked() {
                                    self.preview_act = Some((act, Instant::now()));
                                    self.stage_anim.play(act, true);
                                }
                            }
                        });
                    });

                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(self.t(
                                    "Random actions (Idle & Typing)",
                                    "Aksi acak (Diam & Mengetik)",
                                ))
                                .strong(),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if pill_button(ui, self.t("None", "Kosong"), false).clicked() {
                                    self.settings.random_actions.clear();
                                    changed = true;
                                }
                                if pill_button(ui, self.t("All", "Semua"), false).clicked() {
                                    self.settings.random_actions = vec![
                                        "play".into(),
                                        "knead".into(),
                                        "sneeze".into(),
                                        "chase_tail".into(),
                                        "backflip".into(),
                                        "jump".into(),
                                        "yawn".into(),
                                        "wave".into(),
                                        "dance".into(),
                                        "stretch".into(),
                                        "startle".into(),
                                    ];
                                    changed = true;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        let pool = [
                            ("play", self.t("Play toy", "Main mainan")),
                            ("knead", self.t("Knead", "Pijat")),
                            ("sneeze", self.t("Sneeze", "Bersin")),
                            ("chase_tail", self.t("Chase tail", "Kejar ekor")),
                            ("backflip", self.t("Backflip", "Salto")),
                            ("jump", self.t("Jump", "Lompat")),
                            ("yawn", self.t("Yawn", "Menguap")),
                            ("wave", self.t("Wave", "Melambai")),
                            ("dance", self.t("Dance", "Joget")),
                            ("stretch", self.t("Stretch", "Regangkan")),
                            ("startle", self.t("Startle", "Kaget")),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 7.0);
                            for (id, lbl) in pool {
                                let enabled =
                                    self.settings.random_actions.iter().any(|x| x == id);
                                if pill_button(ui, lbl, enabled).clicked() {
                                    if enabled {
                                        self.settings.random_actions.retain(|x| x != id);
                                    } else {
                                        self.settings.random_actions.push(id.to_string());
                                    }
                                    changed = true;
                                }
                            }
                        });
                    });

                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(self.t("Toy", "Mainan")).strong());
                        ui.add_space(4.0);
                        let toys = [
                            ("yarn", self.t("Yarn", "Benang")),
                            ("mouse", self.t("Mouse", "Tikus")),
                            ("feather", self.t("Feather", "Bulu")),
                            ("fish", self.t("Fish", "Ikan")),
                            ("any", self.t("Surprise", "Acak")),
                            ("none", self.t("None", "Tidak ada")),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            for (id, label) in toys {
                                if pill_button(ui, label, self.settings.toy == id).clicked() {
                                    self.settings.toy = id.into();
                                    self.stage_anim.toys = Plaything::from_str_lossy(id);
                                    if id != "none" {
                                        self.preview_act = Some((Act::Play, Instant::now()));
                                        self.stage_anim.play(Act::Play, true);
                                    }
                                    changed = true;
                                }
                            }
                        });
                    });

                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(self.t("Superhero Power", "Kekuatan Super"))
                                .strong(),
                        );
                        ui.add_space(4.0);
                        let powers = [
                            (None, self.t("Default", "Bawaan")),
                            (Some(Power::None), self.t("None", "Tidak ada")),
                            (Some(Power::Lightning), self.t("Lightning", "Petir")),
                            (Some(Power::Fire), self.t("Fire", "Api")),
                            (Some(Power::Ice), self.t("Ice", "Es")),
                            (Some(Power::Quake), self.t("Quake", "Gempa")),
                            (Some(Power::Shadow), self.t("Shadow", "Bayangan")),
                            (Some(Power::Stars), self.t("Stars", "Bintang")),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 7.0);
                            for (p, label) in powers {
                                if pill_button(ui, label, self.settings.power_override == p)
                                    .clicked()
                                {
                                    self.settings.power_override = p;
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(10.0);
                        let cur_accent = self.current_style().accent;
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(self.t("Power colour", "Warna kekuatan"))
                                    .size(12.5)
                                    .strong()
                                    .color(text_muted()),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if pill_button(
                                    ui,
                                    self.t("Default", "Bawaan"),
                                    self.settings.custom_accent.is_none(),
                                )
                                .clicked()
                                {
                                    self.settings.custom_accent = None;
                                    changed = true;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(7.0, 6.0);
                            for hex in [
                                "FDE047", "F97316", "38BDF8", "10B981", "A855F7", "F43F5E",
                                "3B82F6", "F8FAFC",
                            ] {
                                let active = self
                                    .settings
                                    .custom_accent
                                    .as_deref()
                                    .is_some_and(|c| c.eq_ignore_ascii_case(hex));
                                if color_swatch_btn(ui, hex, active).clicked() {
                                    self.settings.custom_accent = Some(hex.to_string());
                                    changed = true;
                                }
                            }
                            let v = cat_core::Style::hex_vec(&cur_accent);
                            let mut srgba = [
                                (v.x * 255.0).round() as u8,
                                (v.y * 255.0).round() as u8,
                                (v.z * 255.0).round() as u8,
                                255u8,
                            ];
                            if ui.color_edit_button_srgba_unmultiplied(&mut srgba).changed() {
                                self.settings.custom_accent = Some(format!(
                                    "{:02X}{:02X}{:02X}",
                                    srgba[0], srgba[1], srgba[2]
                                ));
                                changed = true;
                            }
                        });
                    });
        });
        changed
    }

    fn draw_general_drawer(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let title = self.t("General", "Umum");
        self.draw_drawer_header(ui, title, NavIcon::Bell);

        egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Frame::new()
                    .fill(card_inner())
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let td = self.t("Dark mode", "Mode gelap");
                        let sd = self.t(
                            "Switch between dark and light panel theme",
                            "Ganti tampilan panel antara mode gelap dan terang",
                        );
                        if setting_toggle_row(ui, td, sd, &mut self.settings.dark_mode) {
                            apply_egui_theme(ui.ctx(), self.settings.dark_mode);
                            changed = true;
                        }
                        ui.add_space(8.0);
                        let ts = self.t("Sounds", "Suara");
                        let ss = self.t("The noises your animal makes", "Suara yang dibuat hewan");
                        changed |= setting_toggle_row(ui, ts, ss, &mut self.settings.sounds);
                        ui.add_space(10.0);
                        ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(120.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Volume").strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{:.0}%", self.settings.sound_volume * 100.0));
                            });
                        });
                        changed |= ui
                            .add(
                                egui::Slider::new(&mut self.settings.sound_volume, 0.05..=1.0)
                                    .show_value(false),
                            )
                            .changed();

                        ui.add_space(10.0);
                        let ta = self.t("Periodic animal voice", "Suara hewan berkala");
                        let sa = self.t(
                            "Plays a cute sound matching your pet",
                            "Memutar suara lucu sesuai hewan pilihan",
                        );
                        changed |= setting_toggle_row(ui, ta, sa, &mut self.settings.ambient_sounds);
                        if self.settings.ambient_sounds {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(self.t("Interval", "Jeda waktu")).strong());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(format!("{:.0}s", self.settings.ambient_interval_secs));
                                });
                            });
                            changed |= ui
                                .add(
                                    egui::Slider::new(
                                        &mut self.settings.ambient_interval_secs,
                                        10.0..=120.0,
                                    )
                                    .show_value(false),
                                )
                                .changed();
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                let test_lbl = self.t("Test animal sound", "Coba suara hewan");
                                if pill_button(ui, test_lbl, false).clicked() {
                                    let st = self.current_style();
                                    self.sound_player
                                        .play_ambient(st.animal, self.settings.sound_volume as f32);
                                    self.preview_act = Some((Act::Meow, Instant::now()));
                                    self.stage_anim.play(Act::Meow, true);
                                }
                                let purr_lbl = self.t("Test purr / growl", "Coba dengkuran");
                                if pill_button(ui, purr_lbl, false).clicked() {
                                    let st = self.current_style();
                                    self.sound_player.play(
                                        Act::Purr,
                                        st.animal,
                                        self.settings.sound_volume as f32,
                                    );
                                    self.preview_act = Some((Act::Knead, Instant::now()));
                                    self.stage_anim.play(Act::Knead, true);
                                }
                            });
                        }

                        ui.add_space(10.0);
                        let tcpu = self.t("Save CPU on high load", "Hemat CPU saat beban tinggi");
                        let scpu = self.t(
                            "Hide pet and show only cursor when CPU exceeds limit",
                            "Sembunyikan hewan dan tampilkan kursor saja saat CPU melewati batas",
                        );
                        changed |= setting_toggle_row(ui, tcpu, scpu, &mut self.settings.cpu_saver);
                        if self.settings.cpu_saver {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(self.t("CPU limit", "Batas CPU")).strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(format!("{:.0}%", self.settings.cpu_threshold));
                                    },
                                );
                            });
                            changed |= ui
                                .add(
                                    egui::Slider::new(&mut self.settings.cpu_threshold, 70.0..=98.0)
                                        .step_by(1.0)
                                        .show_value(false),
                                )
                                .changed();
                        }

                        ui.add_space(10.0);
                        let tw = self.t("Start with Windows", "Buka saat masuk Windows");
                        let sw = self.t("Opens when you sign in", "Otomatis terbuka saat login");
                        if setting_toggle_row(ui, tw, sw, &mut self.start_with_win) {
                            set_start_with_windows(self.start_with_win);
                        }

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(self.t("Hotkey", "Pintasan")).strong());
                                ui.label(
                                    egui::RichText::new(self.t(
                                        "Turns it on and off",
                                        "Mengaktifkan dan mematikan",
                                    ))
                                    .size(11.5)
                                    .color(text_muted()),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                egui::Frame::new()
                                    .fill(card_white())
                                    .corner_radius(CornerRadius::same(12))
                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new("Ctrl + Alt + Shift + C")
                                                .size(11.5)
                                                .strong(),
                                        );
                                    });
                            });
                        });

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(self.t("Language", "Bahasa")).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let cur = self.lang.current().name.clone();
                                egui::ComboBox::from_id_salt("lang_combo")
                                    .selected_text(cur)
                                    .show_ui(ui, |ui| {
                                        let langs: Vec<(String, String)> = self
                                            .lang
                                            .all()
                                            .iter()
                                            .map(|l| (l.id.clone(), l.name.clone()))
                                            .collect();
                                        for (id, name) in langs {
                                            if ui
                                                .selectable_label(
                                                    self.settings.language == id,
                                                    name,
                                                )
                                                .clicked()
                                            {
                                                self.settings.language = id.clone();
                                                self.lang.use_lang(&id);
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                        });
                    });
        });
        changed
    }

    fn draw_animals_drawer(&mut self, ui: &mut egui::Ui, current_style: &Style) -> bool {
        let mut changed = false;
        let title = self.t("Choose your animal", "Pilih hewan");
        self.draw_drawer_header(ui, title, NavIcon::CatFace);

        // Category pills
        let cats = [
            (AnimalCategory::All, self.t("All", "Semua")),
            (AnimalCategory::Cats, self.t("Cats", "Kucing")),
            (AnimalCategory::Dogs, self.t("Dogs", "Anjing")),
            (AnimalCategory::Wild, self.t("Wild", "Liar")),
            (AnimalCategory::Heroes, self.t("Heroes", "Pahlawan")),
        ];
        ui.horizontal_wrapped(|ui| {
            for (cat, label) in cats {
                if pill_button(ui, label, self.animal_cat == cat).clicked() {
                    self.animal_cat = cat;
                }
            }
        });

        ui.add_space(8.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            let filtered: Vec<&Style> = self
                .styles
                .iter()
                .filter(|s| match self.animal_cat {
                    AnimalCategory::All => true,
                    AnimalCategory::Cats => s.animal == Animal::Cat && s.power.is_none(),
                    AnimalCategory::Dogs => s.animal == Animal::Dog && s.power.is_none(),
                    AnimalCategory::Wild => {
                        matches!(s.animal, Animal::Fox | Animal::Bunny | Animal::Bear)
                            && s.power.is_none()
                    }
                    AnimalCategory::Heroes => s.power.is_some(),
                })
                .collect();

            for chunk in filtered.chunks(3) {
                ui.columns(3, |cols| {
                    for (col_idx, s) in chunk.iter().enumerate() {
                        let active = self.settings.selected == s.id;
                        cols[col_idx].vertical_centered(|ui| {
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(78.0, 68.0), Sense::click());
                            let oval_c = Pos2::new(rect.center().x, rect.bottom() - 15.0);
                            draw_ellipse(
                                ui.painter(),
                                oval_c,
                                32.0,
                                11.0,
                                if active { gold() } else { card_inner() },
                            );
                            if let Some(tex) = self.animal_texs.get(&s.id) {
                                ui.painter().image(
                                    tex.id(),
                                    rect,
                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                            }
                            if resp.clicked() {
                                self.settings.selected = s.id.clone();
                                self.settings.clear_custom_style();
                                changed = true;
                            }
                            ui.label(
                                egui::RichText::new(&s.name)
                                    .size(11.5)
                                    .strong()
                                    .color(if active { text_dark() } else { text_muted() }),
                            );
                        });
                    }
                });
                ui.add_space(6.0);
            }

            ui.add_space(10.0);

            // Shading toggle card
            egui::Frame::new()
                .fill(card_inner())
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let ts = self.t("Shading", "Bayangan");
                    let ss = self.t("Soft light and shadow", "Cahaya dan bayangan halus");
                    changed |= setting_toggle_row(ui, ts, ss, &mut self.settings.shading);
                });

            ui.add_space(10.0);

            // Colours & Customizer
            let col_hdr = if self.is_id() {
                format!("Warna {}", current_style.name)
            } else {
                format!("{} colours", current_style.name)
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(col_hdr).size(13.5).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(self.t("Reset", "Atur ulang")).clicked() {
                        self.settings.clear_custom_style();
                        changed = true;
                    }
                });
            });
            ui.add_space(4.0);

            egui::Frame::new()
                .fill(card_inner())
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(self.t("Fur presets:", "Pilihan warna bulu:"))
                            .size(12.0)
                            .color(text_muted()),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let fur_presets = [
                            ("050505", "2A2A2A", "161616"), // Black
                            ("F08C2E", "B9531A", "F6B07A"), // Orange
                            ("FAF6EE", "E5D8C6", "F2B6AC"), // Cream/White
                            ("8E97A3", "59626F", "C8A3A6"), // Grey
                            ("9E7450", "694832", "D9B48C"), // Brown
                            ("F6B8C8", "D87E98", "FCE0E8"), // Pastel Pink
                            ("88C4F2", "4B89C4", "D2ECFC"), // Sky Blue
                            ("92D8B8", "54A382", "D4F5E5"), // Mint
                            ("B89CE8", "7A5AB5", "E3D6FA"), // Lavender
                        ];
                        for (f1, f2, inn) in fur_presets {
                            let active = current_style.fur.eq_ignore_ascii_case(f1);
                            if color_swatch_btn(ui, f1, active).clicked() {
                                self.settings.custom_fur = Some(f1.into());
                                self.settings.custom_fur2 = Some(f2.into());
                                self.settings.custom_inner = Some(inn.into());
                                changed = true;
                            }
                        }
                    });

                    ui.add_space(8.0);
                    let lf = self.t("Fur", "Bulu");
                    let lf2 = self.t("Fur 2", "Bulu 2");
                    let li = self.t("Ears", "Telinga");
                    let le = self.t("Eye", "Mata");
                    let lo = self.t("Edge", "Garis");
                    let la = self.t("Acc", "Aksesori");
                    ui.columns(3, |cols| {
                        changed |= color_dot_picker(
                            &mut cols[0],
                            lf,
                            &current_style.fur,
                            &mut self.settings.custom_fur,
                        );
                        changed |= color_dot_picker(
                            &mut cols[1],
                            lf2,
                            &current_style.fur2,
                            &mut self.settings.custom_fur2,
                        );
                        changed |= color_dot_picker(
                            &mut cols[2],
                            li,
                            &current_style.inner,
                            &mut self.settings.custom_inner,
                        );
                    });
                    ui.add_space(4.0);
                    ui.columns(3, |cols| {
                        changed |= color_dot_picker(
                            &mut cols[0],
                            le,
                            &current_style.eye,
                            &mut self.settings.custom_eye,
                        );
                        changed |= color_dot_picker(
                            &mut cols[1],
                            lo,
                            &current_style.outline,
                            &mut self.settings.custom_outline,
                        );
                        changed |= color_dot_picker(
                            &mut cols[2],
                            la,
                            &current_style.accessory_color,
                            &mut self.settings.custom_accessory_color,
                        );
                    });

                    ui.add_space(8.0);
                    let pats = [
                        (Pattern::Solid, self.t("Solid", "Polos")),
                        (Pattern::Tabby, self.t("Tabby", "Belang")),
                        (Pattern::Tuxedo, self.t("Tux", "Tuksedo")),
                        (Pattern::Patches, self.t("Patch", "Tambal")),
                        (Pattern::Points, self.t("Point", "Titik")),
                        (Pattern::Spots, self.t("Spots", "Totol")),
                        (Pattern::Suit, self.t("Suit", "Kostum")),
                        (Pattern::Hood, self.t("Hood", "Kerudung")),
                    ];
                    ui.label(egui::RichText::new(self.t("Pattern:", "Pola:")).size(12.0).color(text_muted()));
                    ui.add_space(3.0);
                    ui.horizontal_wrapped(|ui| {
                        for (p, name) in pats {
                            if pill_button(ui, name, current_style.pattern == p).clicked() {
                                self.settings.custom_pattern = Some(p);
                                changed = true;
                            }
                        }
                    });

                    ui.add_space(8.0);
                    let wears = [
                        (Accessory::None, self.t("None", "Tidak ada")),
                        (Accessory::Collar, self.t("Collar", "Kalung")),
                        (Accessory::Bow, self.t("Bow", "Pita")),
                        (Accessory::Kopiah, self.t("Kopiah", "Kopiah")),
                        (Accessory::Cape, self.t("Cape", "Jubah")),
                        (Accessory::Orange, self.t("Orange", "Jeruk")),
                        (Accessory::GlassesRound, self.t("Glasses", "Kacamata")),
                        (Accessory::Crown, self.t("Crown", "Mahkota")),
                        (Accessory::Scarf, self.t("Scarf", "Syal")),
                    ];
                    ui.label(egui::RichText::new(self.t("Wear:", "Aksesori:")).size(12.0).color(text_muted()));
                    ui.add_space(3.0);
                    ui.horizontal_wrapped(|ui| {
                        for (a, name) in wears {
                            if pill_button(ui, name, current_style.accessory == a).clicked() {
                                self.settings.custom_accessory = Some(a);
                                changed = true;
                            }
                        }
                    });

                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(self.t("Accessory colour:", "Warna aksesori:"))
                            .size(12.0)
                            .color(text_muted()),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for hex in [
                            "D8392F", "F2B830", "3E8EDE", "F06CA0", "3CB371", "8B5CF6", "151519",
                            "F5F5F2",
                        ] {
                            let active = current_style.accessory_color.eq_ignore_ascii_case(hex);
                            if color_swatch_btn(ui, hex, active).clicked() {
                                self.settings.custom_accessory_color = Some(hex.into());
                                changed = true;
                            }
                        }
                    });
                });
        });

        changed
    }
}

fn theme_icon_button(ui: &mut egui::Ui, dark: bool) -> egui::Response {
    let (alloc, resp) = ui.allocate_exact_size(Vec2::new(36.0, 38.0), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    let dy = if pressed { 2.0 } else { 0.0 };
    let c_base = Pos2::new(alloc.center().x, alloc.center().y - 1.0);
    let c = Pos2::new(c_base.x, c_base.y + dy);
    let r = 16.5;

    // 3D bottom lip
    let lip_col = if resp.hovered() {
        accent_blue()
    } else {
        border_subtle()
    };
    ui.painter().circle_filled(Pos2::new(c_base.x, c_base.y + 2.5), r, lip_col);
    ui.painter().circle(
        c,
        r,
        card_white(),
        Stroke::new(
            1.4_f32,
            if resp.hovered() {
                accent_blue()
            } else {
                border_subtle()
            },
        ),
    );

    if dark {
        // Crescent moon + tiny star
        let moon_col = Color32::from_rgb(250, 204, 21);
        ui.painter().circle_filled(Pos2::new(c.x - 1.0, c.y), 6.5, moon_col);
        ui.painter().circle_filled(Pos2::new(c.x + 2.6, c.y - 1.8), 5.3, card_white());
        ui.painter().circle_filled(Pos2::new(c.x + 5.0, c.y - 4.8), 1.4, accent_blue());
    } else {
        // Bright sun with 8 rays
        let sun_col = gold();
        ui.painter().circle_filled(c, 4.6, sun_col);
        for i in 0..8 {
            let a = i as f32 * (std::f32::consts::TAU / 8.0);
            let p1 = Pos2::new(c.x + a.cos() * 6.8, c.y + a.sin() * 6.8);
            let p2 = Pos2::new(c.x + a.cos() * 9.2, c.y + a.sin() * 9.2);
            ui.painter().line_segment([p1, p2], Stroke::new(1.6_f32, sun_col));
        }
    }
    resp
}

fn nav_pill_button(ui: &mut egui::Ui, label: &str, icon: NavIcon, active: bool) -> egui::Response {
    let font_id = egui::FontId::proportional(14.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font_id, text_dark());
    let w = 24.0 + 8.0 + galley.size().x + 20.0;
    let h = 36.0;
    let (alloc, resp) = ui.allocate_exact_size(Vec2::new(w, h + 2.5), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    let base_rect = Rect::from_min_size(alloc.min, Vec2::new(w, h));
    let face_rect = base_rect.translate(Vec2::new(0.0, if pressed { 2.0 } else { 0.0 }));

    let g = gold();
    let lip_col = if active {
        Color32::from_rgb(
            (g.r() as u16 * 2 / 3) as u8,
            (g.g() as u16 * 2 / 3) as u8,
            (g.b() as u16 * 2 / 3) as u8,
        )
    } else if resp.hovered() {
        accent_blue()
    } else {
        border_subtle()
    };
    ui.painter().rect_filled(
        base_rect.translate(Vec2::new(0.0, 2.5)),
        CornerRadius::same(18),
        lip_col,
    );

    let bg = if active {
        card_white().blend(Color32::from_rgba_unmultiplied(
            g.r(),
            g.g(),
            g.b(),
            if is_dark() { 38 } else { 24 },
        ))
    } else if resp.hovered() {
        if is_dark() {
            Color32::from_rgb(35, 48, 70)
        } else {
            Color32::from_rgb(238, 244, 252)
        }
    } else {
        card_white()
    };
    let stroke = if active {
        Stroke::new(1.8_f32, g)
    } else if resp.hovered() {
        Stroke::new(1.4_f32, accent_blue())
    } else {
        Stroke::new(1.1_f32, border_subtle())
    };
    ui.painter().rect(face_rect, CornerRadius::same(18), bg, stroke, StrokeKind::Inside);
    let icon_center = Pos2::new(face_rect.left() + 19.0, face_rect.center().y);
    draw_nav_icon(
        ui.painter(),
        icon_center,
        icon,
        if active {
            g
        } else if resp.hovered() {
            accent_blue()
        } else {
            accent_green()
        },
    );
    ui.painter().galley(
        Pos2::new(face_rect.left() + 33.0, face_rect.center().y - galley.size().y / 2.0),
        galley,
        text_dark(),
    );
    resp
}

fn draw_nav_icon(p: &egui::Painter, c: Pos2, icon: NavIcon, color: Color32) {
    match icon {
        NavIcon::PawPrint => {
            draw_paw_icon(p, Pos2::new(c.x, c.y + 1.5), 7.2, color, None);
        }
        NavIcon::CatFace => {
            let ear_l = vec![
                Pos2::new(c.x - 6.0, c.y + 1.0),
                Pos2::new(c.x - 5.5, c.y - 6.5),
                Pos2::new(c.x - 0.5, c.y - 2.0),
            ];
            let ear_r = vec![
                Pos2::new(c.x + 6.0, c.y + 1.0),
                Pos2::new(c.x + 5.5, c.y - 6.5),
                Pos2::new(c.x + 0.5, c.y - 2.0),
            ];
            p.circle_filled(Pos2::new(c.x, c.y + 1.5), 6.0, color);
            p.add(egui::Shape::convex_polygon(ear_l, color, Stroke::NONE));
            p.add(egui::Shape::convex_polygon(ear_r, color, Stroke::NONE));
            p.circle_filled(Pos2::new(c.x - 2.2, c.y + 1.0), 1.2, card_white());
            p.circle_filled(Pos2::new(c.x + 2.2, c.y + 1.0), 1.2, card_white());
        }
        NavIcon::SparkPaw => {
            draw_paw_icon(p, Pos2::new(c.x - 1.0, c.y + 2.0), 5.6, color, None);
            // Tiny 4-point sparkle top-right
            let sp = Pos2::new(c.x + 5.5, c.y - 4.5);
            p.line_segment([Pos2::new(sp.x - 2.5, sp.y), Pos2::new(sp.x + 2.5, sp.y)], Stroke::new(1.5_f32, color));
            p.line_segment([Pos2::new(sp.x, sp.y - 2.5), Pos2::new(sp.x, sp.y + 2.5)], Stroke::new(1.5_f32, color));
        }
        NavIcon::YarnBall => {
            p.circle_stroke(c, 6.2, Stroke::new(1.6_f32, color));
            p.line_segment([Pos2::new(c.x - 4.5, c.y - 2.5), Pos2::new(c.x + 4.5, c.y + 2.5)], Stroke::new(1.3_f32, color));
            p.line_segment([Pos2::new(c.x - 2.5, c.y + 4.5), Pos2::new(c.x + 3.5, c.y - 3.5)], Stroke::new(1.3_f32, color));
            p.line_segment([Pos2::new(c.x + 5.0, c.y + 4.0), Pos2::new(c.x + 8.5, c.y + 6.0)], Stroke::new(1.4_f32, color));
        }
        NavIcon::Bell => {
            p.circle_filled(Pos2::new(c.x, c.y - 0.5), 5.2, color);
            p.rect_filled(
                Rect::from_center_size(Pos2::new(c.x, c.y + 3.5), Vec2::new(13.0, 2.5)),
                CornerRadius::same(1),
                color,
            );
            p.circle_filled(Pos2::new(c.x, c.y + 5.8), 2.0, color);
        }
    }
}

fn pill_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let g = gold();
    let txt_col = if active { g } else { text_dark() };
    let font_id = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font_id, txt_col);
    let pad_x = 14.0;
    let w = galley.size().x + pad_x * 2.0;
    let h = 30.0;
    let (alloc, resp) = ui.allocate_exact_size(Vec2::new(w, h + 2.5), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    let base_rect = Rect::from_min_size(alloc.min, Vec2::new(w, h));
    let face_rect = base_rect.translate(Vec2::new(0.0, if pressed { 2.0 } else { 0.0 }));

    let lip_col = if active {
        Color32::from_rgb(
            (g.r() as u16 * 2 / 3) as u8,
            (g.g() as u16 * 2 / 3) as u8,
            (g.b() as u16 * 2 / 3) as u8,
        )
    } else if resp.hovered() {
        accent_blue()
    } else {
        border_subtle()
    };
    ui.painter().rect_filled(
        base_rect.translate(Vec2::new(0.0, 2.5)),
        CornerRadius::same(15),
        lip_col,
    );

    let fill = if active {
        card_white().blend(Color32::from_rgba_unmultiplied(
            g.r(),
            g.g(),
            g.b(),
            if is_dark() { 42 } else { 26 },
        ))
    } else if resp.hovered() {
        if is_dark() {
            Color32::from_rgb(35, 48, 70)
        } else {
            Color32::from_rgb(238, 244, 252)
        }
    } else {
        card_white()
    };
    let stroke = if active {
        Stroke::new(1.5_f32, g)
    } else if resp.hovered() {
        Stroke::new(1.3_f32, accent_blue())
    } else {
        Stroke::new(1.0_f32, border_subtle())
    };
    ui.painter().rect(face_rect, CornerRadius::same(15), fill, stroke, StrokeKind::Inside);
    ui.painter().galley(
        Pos2::new(
            face_rect.center().x - galley.size().x / 2.0,
            face_rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        txt_col,
    );
    resp
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let size = Vec2::new(46.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let bg = if *on {
        accent_green()
    } else {
        Color32::from_rgb(56, 72, 98)
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(13), bg);
    let knob_x = if *on {
        rect.right() - 13.0
    } else {
        rect.left() + 13.0
    };
    p.circle_filled(Pos2::new(knob_x, rect.center().y), 9.5, Color32::WHITE);
    p.circle_filled(
        Pos2::new(knob_x, rect.center().y),
        4.5,
        if *on { accent_green() } else { bg_warm() },
    );
    resp.clicked()
}

fn setting_toggle_row(ui: &mut egui::Ui, title: &str, sub: &str, val: &mut bool) -> bool {
    let mut changed = false;
    let avail = ui.available_width();
    ui.horizontal(|ui| {
        ui.allocate_ui(Vec2::new((avail - 58.0).max(80.0), 0.0), |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(title).size(14.5).strong().color(text_dark()));
                ui.add(
                    egui::Label::new(egui::RichText::new(sub).size(12.5).color(text_muted())).wrap(),
                );
            });
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if toggle_switch(ui, val) {
                changed = true;
            }
        });
    });
    changed
}

fn color_swatch_btn(ui: &mut egui::Ui, hex: &str, active: bool) -> egui::Response {
    let v = cat_core::Style::hex_vec(hex);
    let col = Color32::from_rgb(
        (v.x * 255.0).round() as u8,
        (v.y * 255.0).round() as u8,
        (v.z * 255.0).round() as u8,
    );
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    ui.painter().circle(
        rect.center(),
        9.0,
        col,
        if active {
            Stroke::new(2.2_f32, gold())
        } else {
            Stroke::new(1.0_f32, border_subtle())
        },
    );
    resp
}

fn color_dot_picker(
    ui: &mut egui::Ui,
    label: &str,
    current_hex: &str,
    target: &mut Option<String>,
) -> bool {
    let v = cat_core::Style::hex_vec(current_hex);
    let mut srgb = [
        (v.x * 255.0).round() as u8,
        (v.y * 255.0).round() as u8,
        (v.z * 255.0).round() as u8,
    ];
    let mut changed = false;
    ui.vertical_centered(|ui| {
        if ui.color_edit_button_srgb(&mut srgb).changed() {
            *target = Some(format!("{:02X}{:02X}{:02X}", srgb[0], srgb[1], srgb[2]));
            changed = true;
        }
        ui.label(egui::RichText::new(label).size(10.5).color(text_muted()));
    });
    changed
}

fn draw_ellipse(p: &egui::Painter, center: Pos2, rx: f32, ry: f32, color: Color32) {
    let pts: Vec<Pos2> = (0..40)
        .map(|i| {
            let a = i as f32 / 40.0 * std::f32::consts::TAU;
            Pos2::new(center.x + a.cos() * rx, center.y + a.sin() * ry)
        })
        .collect();
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn draw_paw_icon(
    p: &egui::Painter,
    c: Pos2,
    r: f32,
    fill: Color32,
    outline: Option<Color32>,
) {
    let toes = [
        Pos2::new(c.x - r * 0.58, c.y - r * 0.45),
        Pos2::new(c.x - r * 0.22, c.y - r * 0.68),
        Pos2::new(c.x + r * 0.22, c.y - r * 0.68),
        Pos2::new(c.x + r * 0.58, c.y - r * 0.45),
    ];
    if let Some(out) = outline {
        draw_ellipse(p, Pos2::new(c.x, c.y + r * 0.14), r * 0.55, r * 0.44, out);
        for t in toes {
            p.circle_filled(t, r * 0.27, out);
        }
    }
    draw_ellipse(p, Pos2::new(c.x, c.y + r * 0.14), r * 0.43, r * 0.33, fill);
    for t in toes {
        p.circle_filled(t, r * 0.19, fill);
    }
}

fn close_x_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    let col = if resp.hovered() { text_dark() } else { text_muted() };
    let c = rect.center();
    let r = 5.5_f32;
    ui.painter().line_segment(
        [Pos2::new(c.x - r, c.y - r), Pos2::new(c.x + r, c.y + r)],
        Stroke::new(1.8_f32, col),
    );
    ui.painter().line_segment(
        [Pos2::new(c.x - r, c.y + r), Pos2::new(c.x + r, c.y - r)],
        Stroke::new(1.8_f32, col),
    );
    resp
}

fn app_window_icon() -> std::sync::Arc<egui::IconData> {
    let rgba = include_bytes!("../../../assets/window_logo_64.rgba").to_vec();
    std::sync::Arc::new(egui::IconData {
        rgba,
        width: 64,
        height: 64,
    })
}

pub fn run_studio() {
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([980.0, 660.0])
        .with_min_inner_size([820.0, 560.0])
        .with_title("Cat cursor")
        .with_icon(app_window_icon());
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Cat cursor",
        options,
        Box::new(|cc| Ok(Box::new(StudioApp::new(cc)))),
    );
}
