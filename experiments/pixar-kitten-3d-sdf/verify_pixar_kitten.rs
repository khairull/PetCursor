use cat_core::{Accessory, AccessoryItem, Act, Animator, Pattern, Rig, Style};
use cat_render::CatRenderer;

fn with_accs(base: &Style, items: &[(Accessory, &str)]) -> Style {
    let mut s = base.clone();
    s.accessories = items
        .iter()
        .map(|(k, c)| AccessoryItem {
            kind: *k,
            color: c.to_string(),
        })
        .collect();
    if let Some((k, c)) = items.first() {
        s.accessory = *k;
        s.accent = c.to_string();
    } else {
        s.accessory = Accessory::None;
    }
    s
}

fn find_style(styles: &[Style], id: &str) -> Style {
    styles
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .unwrap_or_else(|| styles[0].clone())
}

fn blit_cell(
    sheet: &mut [u8],
    sheet_w: u32,
    cell_x: u32,
    cell_y: u32,
    cell_w: u32,
    cell_h: u32,
    rgba: &[u8],
    bg: [u8; 3],
) {
    for y in 0..cell_h {
        for x in 0..cell_w {
            let src = ((y * cell_w + x) * 4) as usize;
            let dst = (((cell_y + y) * sheet_w + (cell_x + x)) * 4) as usize;
            let a = rgba[src + 3] as f32 / 255.0;
            let border = x == 0 || y == 0 || x == cell_w - 1 || y == cell_h - 1;
            let bgr = if border { [198, 195, 212] } else { bg };
            sheet[dst] = (rgba[src] as f32 * a + bgr[0] as f32 * (1.0 - a)).round() as u8;
            sheet[dst + 1] = (rgba[src + 1] as f32 * a + bgr[1] as f32 * (1.0 - a)).round() as u8;
            sheet[dst + 2] = (rgba[src + 2] as f32 * a + bgr[2] as f32 * (1.0 - a)).round() as u8;
            sheet[dst + 3] = 255;
        }
    }
}

fn main() {
    let renderer = CatRenderer::new_offscreen().expect("wgpu offscreen renderer");
    let styles = Style::builtins();
    let midnight = with_accs(&find_style(&styles, "midnight"), &[]);
    let marmalade = with_accs(&find_style(&styles, "marmalade"), &[]);
    let tuxedo = with_accs(&find_style(&styles, "tuxedo"), &[]);
    let calico = with_accs(&find_style(&styles, "calico"), &[]);

    // White fluffy kitten matching User Reference Image 3!
    let mut white_kitten = midnight.clone();
    white_kitten.pattern = Pattern::Solid;
    white_kitten.fur = "FAF7F4".into();
    white_kitten.fur2 = "FAF7F4".into();
    white_kitten.eye = "7C5846".into();
    white_kitten.pupil = "140D0B".into();
    white_kitten.pupil_size = 0.72;
    white_kitten.inner = "F9B4C4".into();
    white_kitten.outline = "E6D8DA".into();

    let mut sit = Animator::default();
    sit.play(Act::Sit, true);
    sit.seek(0.4);

    let mut stand = Animator::default();
    stand.play(Act::Idle, true);
    stand.seek(0.3);

    let mut sleep = Animator::default();
    sleep.play(Act::Sleep, true);
    sleep.seek(1.2);

    let mut jump = Animator::default();
    jump.play(Act::Jump, true);
    jump.seek(0.46);

    let mut meow = Animator::default();
    meow.play(Act::Meow, true);
    meow.seek(0.35);

    let mut angry = Animator::default();
    angry.play(Act::Angry, true);
    angry.seek(0.45);

    let cases: Vec<(Style, &Animator, f32, f32, [u8; 3])> = vec![
        // Row 1: Black Midnight (matching Image 1 & Image 2!) — Front Sit, 3/4 Stand, Side, Back
        (midnight.clone(), &sit, -1.57, 0.25, [86, 82, 92]),
        (midnight.clone(), &stand, -1.18, 0.25, [92, 88, 96]),
        (midnight.clone(), &sit, -0.05, 0.35, [238, 241, 248]),
        (midnight.clone(), &sit, 1.50, 0.35, [238, 241, 248]),
        // Row 2: White Kitten + Pink Collar (Image 3!), Marmalade, Tuxedo, Calico
        (
            with_accs(&white_kitten, &[(Accessory::Collar, "F497B0")]),
            &sit,
            -1.57,
            0.25,
            [236, 206, 210],
        ),
        (marmalade.clone(), &sit, -1.25, 0.30, [244, 241, 250]),
        (tuxedo.clone(), &sit, -1.25, 0.30, [236, 245, 249]),
        (calico.clone(), &sit, -1.25, 0.30, [244, 241, 250]),
        // Row 3: Expressions & Actions (Meow, Sleep, Jump, Angry)
        (midnight.clone(), &meow, -1.35, 0.28, [88, 84, 94]),
        (marmalade.clone(), &sleep, -1.05, 0.43, [236, 245, 249]),
        (marmalade.clone(), &jump, -0.70, 0.38, [244, 241, 250]),
        (midnight.clone(), &angry, -1.35, 0.32, [236, 245, 249]),
        // Row 4: Accessories Fit Check on New Wide Pixar Kitten Head
        (
            with_accs(
                &midnight,
                &[
                    (Accessory::Kopiah, "1E2229"),
                    (Accessory::GlassesRound, "D97706"),
                    (Accessory::Collar, "10B981"),
                ],
            ),
            &sit,
            -1.20,
            0.35,
            [244, 241, 250],
        ),
        (
            with_accs(
                &marmalade,
                &[
                    (Accessory::Cowboy, "8A5E3B"),
                    (Accessory::GlassesShades, "1E2229"),
                    (Accessory::Tie, "DC2626"),
                    (Accessory::Cape, "2563EB"),
                ],
            ),
            &sit,
            -1.05,
            0.38,
            [236, 245, 249],
        ),
        (
            with_accs(
                &midnight,
                &[
                    (Accessory::Headphone, "FAF8F5"),
                    (Accessory::Wings, "FAF8F5"),
                ],
            ),
            &sit,
            -1.05,
            0.35,
            [244, 241, 250],
        ),
        (
            with_accs(
                &white_kitten,
                &[
                    (Accessory::Crown, "F4B942"),
                    (Accessory::GlassesHeart, "F472B6"),
                    (Accessory::Bow, "EC4899"),
                    (Accessory::Backpack, "60A5FA"),
                ],
            ),
            &sit,
            -1.15,
            0.35,
            [236, 245, 249],
        ),
    ];

    let cell_w = 420u32;
    let cell_h = 400u32;
    let cols = 4u32;
    let rows = 4u32;
    let sheet_w = cell_w * cols;
    let sheet_h = cell_h * rows;
    let mut sheet = vec![255u8; (sheet_w * sheet_h * 4) as usize];

    for (idx, (style, anim, heading, pitch, bg)) in cases.iter().enumerate() {
        let frame = Rig::build_with_toy_and_pitch(
            anim.pose,
            style,
            *heading,
            anim.eyes(),
            -1.0,
            0.35,
            1.0,
            None,
            *pitch,
        );
        let rgba = renderer.render_rgba(&frame, cell_w, cell_h, 2.25, 27.0, 12.0);
        let col = (idx as u32) % cols;
        let row = (idx as u32) / cols;
        blit_cell(&mut sheet, sheet_w, col * cell_w, row * cell_h, cell_w, cell_h, &rgba, *bg);
    }

    let out_path = std::path::Path::new(
        r"C:\Users\csirt-lenovo\.gemini\antigravity\brain\2cca26ec-2993-4f2e-99e1-3cd755e1441a\pixar_kitten_preview.png",
    );
    let file = std::fs::File::create(out_path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), sheet_w, sheet_h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    writer.write_image_data(&sheet).unwrap();
    println!("Saved {}", out_path.display());

    // Also render a HUGE 3-panel Studio Hero Comparison matching the 3 user reference images!
    let hw = 600u32;
    let hh = 600u32;
    let hero_w = hw * 3;
    let mut hero = vec![255u8; (hero_w * hh * 4) as usize];
    let mut happy_stand = Animator::default();
    happy_stand.play(Act::Meow, true);
    happy_stand.seek(0.26);

    let hero_cases: Vec<(Style, &Animator, cat_core::EyeMode, f32, f32, [u8; 3])> = vec![
        // Match Ref Image 1: Black Kitten 3/4 playful open-eye smile on warm slate studio backdrop
        (midnight.clone(), &happy_stand, cat_core::EyeMode::Open, -1.24, 0.16, [96, 91, 98]),
        // Match Ref Image 2: Black Kitten Front Sitting on deep charcoal studio backdrop
        (midnight.clone(), &sit, cat_core::EyeMode::Open, -1.57, 0.16, [64, 59, 68]),
        // Match Ref Image 3: White Kitten Front Sitting + Pink Collar on pastel rose backdrop
        (
            with_accs(&white_kitten, &[(Accessory::Collar, "F497B0")]),
            &sit,
            cat_core::EyeMode::Open,
            -1.57,
            0.16,
            [232, 198, 202],
        ),
    ];
    for (idx, (style, anim, eye_mode, heading, pitch, bg)) in hero_cases.iter().enumerate() {
        let frame = Rig::build_with_toy_and_pitch(
            anim.pose,
            style,
            *heading,
            *eye_mode,
            -1.0,
            0.35,
            1.0,
            None,
            *pitch,
        );
        let rgba = renderer.render_rgba(&frame, hw, hh, 3.65, 38.0, 12.0);
        blit_cell(&mut hero, hero_w, (idx as u32) * hw, 0, hw, hh, &rgba, *bg);
    }
    let hero_path = std::path::Path::new(
        r"C:\Users\csirt-lenovo\.gemini\antigravity\brain\2cca26ec-2993-4f2e-99e1-3cd755e1441a\pixar_kitten_hero.png",
    );
    let hfile = std::fs::File::create(hero_path).unwrap();
    let mut henc = png::Encoder::new(std::io::BufWriter::new(hfile), hero_w, hh);
    henc.set_color(png::ColorType::Rgba);
    henc.set_depth(png::BitDepth::Eight);
    let mut hwriter = henc.write_header().unwrap();
    hwriter.write_image_data(&hero).unwrap();
    println!("Saved {}", hero_path.display());
}
