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

const BG_WARM: Color32 = Color32::from_rgb(15, 20, 30);        // Deep midnight blue
const CARD_WHITE: Color32 = Color32::from_rgb(23, 31, 46);    // Dark slate blue card
const CARD_INNER: Color32 = Color32::from_rgb(31, 42, 61);    // Elevated blue-slate inner card
const GOLD: Color32 = Color32::from_rgb(249, 115, 22);        // Vibrant warm orange (primary accent)
const ACCENT_GREEN: Color32 = Color32::from_rgb(16, 185, 129); // Emerald green (toggles & active states)
const ACCENT_BLUE: Color32 = Color32::from_rgb(56, 189, 248);  // Sky blue (sliders, borders, highlights)
const TEXT_DARK: Color32 = Color32::from_rgb(241, 245, 249);  // Crisp cool white
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184); // Soft slate gray
const BORDER_SUBTLE: Color32 = Color32::from_rgb(48, 66, 94); // Steel blue border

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

impl StudioApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_WARM;
        visuals.window_fill = CARD_WHITE;
        visuals.widgets.noninteractive.bg_fill = CARD_INNER;
        visuals.widgets.inactive.bg_fill = CARD_INNER;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(39, 53, 77);
        visuals.widgets.active.bg_fill = GOLD;
        visuals.selection.bg_fill = ACCENT_BLUE;
        visuals.selection.stroke = Stroke::new(1.5_f32, ACCENT_BLUE);
        cc.egui_ctx.set_visuals(visuals);

        let settings = load_settings();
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

        self.stage_anim.step(dt);
        let shadow = if self.settings.shading { 1.0 } else { 0.0 };
        let frame = Rig::build_with_toy(
            self.stage_anim.pose,
            style,
            self.stage_anim.heading,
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
        let style = self.current_style();
        self.ensure_thumbnails(ctx, &style);
        self.update_stage_animation(ctx, &style);

        // Top Bar (5 cute paw-icon menu tabs + avatar)
        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(BG_WARM).inner_margin(egui::Margin::symmetric(22, 14)))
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
                            .color(TEXT_DARK),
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
                            CARD_WHITE,
                            Stroke::new(
                                if av_active { 2.5_f32 } else { 1.5_f32 },
                                if av_active { GOLD } else { BORDER_SUBTLE },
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
                        .fill(BG_WARM)
                        .inner_margin(egui::Margin {
                            left: 6,
                            right: 16,
                            top: 4,
                            bottom: 16,
                        }),
                )
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(CARD_WHITE)
                        .corner_radius(CornerRadius::same(22))
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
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
            .frame(egui::Frame::new().fill(BG_WARM).inner_margin(egui::Margin::symmetric(28, 8)))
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
                                    .color(TEXT_DARK),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new(self.t(
                                    "The dot marks the exact spot you click. To change the animal, its colour or its size, click the picture at the top right.",
                                    "Titik menandai posisi klik yang tepat. Untuk mengganti hewan, warna, atau ukuran, klik gambar di pojok kanan atas.",
                                ))
                                .size(14.5)
                                .color(TEXT_MUTED),
                            );
                            ui.add_space(18.0);

                            // Main on/off card
                            egui::Frame::new()
                                .fill(CARD_WHITE)
                                .corner_radius(CornerRadius::same(16))
                                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .inner_margin(egui::Margin::symmetric(16, 14))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{} cursor", style.name))
                                                    .size(16.0)
                                                    .strong()
                                                    .color(TEXT_DARK),
                                            );
                                            ui.label(
                                                egui::RichText::new(if self.settings.enabled {
                                                    self.t("On, in place of your pointer", "Aktif, menggantikan kursor Anda")
                                                } else {
                                                    self.t("Off, using your normal pointer", "Nonaktif, memakai kursor biasa")
                                                })
                                                .size(13.0)
                                                .color(TEXT_MUTED),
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
                                .color(TEXT_MUTED),
                            );
                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(self.t("Quit Cat cursor", "Keluar Cat cursor"))
                                            .size(13.0)
                                            .strong()
                                            .color(TEXT_DARK),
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
                                                    .color(TEXT_DARK),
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
    fn draw_stage_oval(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(280.0, 220.0), Sense::hover());
        let oval_center = Pos2::new(rect.center().x, rect.bottom() - 48.0);
        let painter = ui.painter();

        // Golden-orange oval stage with subtle sky-blue outer rim
        draw_ellipse(
            painter,
            oval_center,
            128.0,
            42.5,
            Color32::from_rgba_unmultiplied(56, 189, 248, 55),
        );
        draw_ellipse(painter, oval_center, 124.0, 39.0, GOLD);

        // Live pet texture
        if let Some(tex) = &self.stage_tex {
            let cat_rect = Rect::from_center_size(
                Pos2::new(rect.center().x + 4.0, rect.bottom() - 102.0),
                Vec2::new(230.0, 208.0),
            );
            painter.image(
                tex.id(),
                cat_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // Pointer indicator on the oval
        let ptr_pos = Pos2::new(oval_center.x - 42.0, oval_center.y + 8.0);
        match self.settings.pointer_style {
            PointerStyle::Dot => {
                painter.circle_filled(ptr_pos, 7.5, CARD_WHITE);
                painter.circle_filled(ptr_pos, 5.2, Color32::from_rgb(160, 75, 35));
            }
            PointerStyle::PawPrint => {
                draw_paw_icon(painter, ptr_pos, 11.0, TEXT_DARK, Some(CARD_WHITE));
            }
            PointerStyle::Arrow => {
                painter.text(
                    ptr_pos,
                    egui::Align2::CENTER_CENTER,
                    "↖",
                    egui::FontId::proportional(20.0),
                    TEXT_DARK,
                );
            }
        }
    }

    fn draw_drawer_header(&mut self, ui: &mut egui::Ui, title: &str, icon: NavIcon) {
        ui.horizontal(|ui| {
            let (irec, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
            draw_nav_icon(ui.painter(), irec.center(), icon, GOLD);
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(title)
                    .size(20.0)
                    .strong()
                    .color(TEXT_DARK),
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
                .color(TEXT_MUTED),
            );
            ui.add_space(8.0);

                egui::Frame::new()
                    .fill(CARD_INNER)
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
                    .fill(CARD_INNER)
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
                                    if active { CARD_WHITE } else { Color32::TRANSPARENT },
                                    if active {
                                        Stroke::new(2.0_f32, GOLD)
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
                                    p.rect_filled(band, CornerRadius::same(8), GOLD);
                                }
                                let icon_c = Pos2::new(rect.center().x, rect.top() + 28.0);
                                match ps {
                                    PointerStyle::PawPrint => {
                                        draw_paw_icon(p, icon_c, 13.0, TEXT_DARK, None);
                                    }
                                    PointerStyle::Dot => {
                                        p.circle_filled(icon_c, 6.0, TEXT_DARK);
                                    }
                                    PointerStyle::Arrow => {
                                        p.text(
                                            icon_c,
                                            egui::Align2::CENTER_CENTER,
                                            "↖",
                                            egui::FontId::proportional(22.0),
                                            TEXT_DARK,
                                        );
                                    }
                                }
                                p.text(
                                    Pos2::new(rect.center().x, rect.bottom() - 12.0),
                                    egui::Align2::CENTER_CENTER,
                                    label,
                                    egui::FontId::proportional(11.5),
                                    TEXT_DARK,
                                );
                                if resp.clicked() {
                                    self.settings.pointer_style = ps;
                                    changed = true;
                                }
                            }
                        });
                    });

                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(CARD_INNER)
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
                    .fill(CARD_INNER)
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
                    .fill(CARD_INNER)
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
                        ];
                        ui.horizontal_wrapped(|ui| {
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
                    .fill(CARD_INNER)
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
                    .fill(CARD_INNER)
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
                            for (p, label) in powers {
                                if pill_button(ui, label, self.settings.power_override == p)
                                    .clicked()
                                {
                                    self.settings.power_override = p;
                                    changed = true;
                                }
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
                    .fill(CARD_INNER)
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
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
                            let test_lbl = self.t("Test animal sound", "Coba suara hewan");
                            if pill_button(ui, test_lbl, false).clicked() {
                                let st = self.current_style();
                                self.sound_player
                                    .play_ambient(st.animal, self.settings.sound_volume as f32);
                                self.preview_act = Some((Act::Meow, Instant::now()));
                                self.stage_anim.play(Act::Meow, true);
                            }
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
                                    .color(TEXT_MUTED),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                egui::Frame::new()
                                    .fill(CARD_WHITE)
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
                                if active { GOLD } else { CARD_INNER },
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
                                    .color(if active { TEXT_DARK } else { TEXT_MUTED }),
                            );
                        });
                    }
                });
                ui.add_space(6.0);
            }

            ui.add_space(10.0);

            // Shading toggle card
            egui::Frame::new()
                .fill(CARD_INNER)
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
                .fill(CARD_INNER)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(self.t("Fur presets:", "Pilihan warna bulu:"))
                            .size(12.0)
                            .color(TEXT_MUTED),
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
                    ui.label(egui::RichText::new(self.t("Pattern:", "Pola:")).size(12.0).color(TEXT_MUTED));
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
                        (Accessory::Glasses, self.t("Glasses", "Kacamata")),
                        (Accessory::Crown, self.t("Crown", "Mahkota")),
                        (Accessory::Scarf, self.t("Scarf", "Syal")),
                    ];
                    ui.label(egui::RichText::new(self.t("Wear:", "Aksesori:")).size(12.0).color(TEXT_MUTED));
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
                            .color(TEXT_MUTED),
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

fn nav_pill_button(ui: &mut egui::Ui, label: &str, icon: NavIcon, active: bool) -> egui::Response {
    let font_id = egui::FontId::proportional(14.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font_id, TEXT_DARK);
    let w = 22.0 + 6.0 + galley.size().x + 22.0;
    let h = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let bg = if active {
        Color32::from_rgb(46, 36, 34)
    } else if resp.hovered() {
        Color32::from_rgb(35, 48, 70)
    } else {
        CARD_WHITE
    };
    let stroke = if active {
        Stroke::new(2.0_f32, GOLD)
    } else if resp.hovered() {
        Stroke::new(1.2_f32, ACCENT_BLUE)
    } else {
        Stroke::new(1.0_f32, BORDER_SUBTLE)
    };
    ui.painter().rect(rect, CornerRadius::same(17), bg, stroke, StrokeKind::Inside);
    let icon_center = Pos2::new(rect.left() + 18.0, rect.center().y);
    draw_nav_icon(
        ui.painter(),
        icon_center,
        icon,
        if active {
            GOLD
        } else if resp.hovered() {
            ACCENT_BLUE
        } else {
            ACCENT_GREEN
        },
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 31.0, rect.center().y - galley.size().y / 2.0),
        galley,
        TEXT_DARK,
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
            p.circle_filled(Pos2::new(c.x - 2.2, c.y + 1.0), 1.2, CARD_WHITE);
            p.circle_filled(Pos2::new(c.x + 2.2, c.y + 1.0), 1.2, CARD_WHITE);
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
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(13.5)
                .strong()
                .color(TEXT_DARK),
        )
        .fill(CARD_WHITE)
        .stroke(if active {
            Stroke::new(2.0_f32, GOLD)
        } else {
            Stroke::new(1.0_f32, BORDER_SUBTLE)
        })
        .corner_radius(CornerRadius::same(16)),
    )
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let size = Vec2::new(46.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let bg = if *on {
        ACCENT_GREEN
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
        if *on { ACCENT_GREEN } else { BG_WARM },
    );
    resp.clicked()
}

fn setting_toggle_row(ui: &mut egui::Ui, title: &str, sub: &str, val: &mut bool) -> bool {
    let mut changed = false;
    let avail = ui.available_width();
    ui.horizontal(|ui| {
        ui.allocate_ui(Vec2::new((avail - 58.0).max(80.0), 0.0), |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(title).size(14.5).strong().color(TEXT_DARK));
                ui.add(
                    egui::Label::new(egui::RichText::new(sub).size(12.5).color(TEXT_MUTED)).wrap(),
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
            Stroke::new(2.2_f32, GOLD)
        } else {
            Stroke::new(1.0_f32, BORDER_SUBTLE)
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
        ui.label(egui::RichText::new(label).size(10.5).color(TEXT_MUTED));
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
    let col = if resp.hovered() { TEXT_DARK } else { TEXT_MUTED };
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
