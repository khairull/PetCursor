#![windows_subsystem = "windows"]

mod audio;
mod settings;
mod studio;

use audio::SoundPlayer;
use cat_core::{Act, Follower, MouseSample, Plaything, Power, Powers, Rig, Style};
use cat_platform::{
    AudioMeter, CpuMonitor, CursorShape, LayeredWindow, RawInputEars, SystemCursor, SystemState,
    dpi_scale_at, foreground_perch_y, poll_system_state, pump_thread_messages, run_guard_process,
};
use cat_render::CatRenderer;
use glam::{DVec2, Vec2, Vec4};
use settings::{PointerStyle, SavedSettings, load_settings, quit_signal_path, save_settings, settings_path};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DestroyWindow, DisableProcessWindowsGhosting, DispatchMessageW,
    GetCursorPos, GetMessageW, HICON, ICONINFO, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    PostQuitMessage, RegisterClassW, SetForegroundWindow, SetTimer, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
    TrackPopupMenu, TranslateMessage, MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_COMMAND,
    WM_DESTROY, WM_HOTKEY, WM_LBUTTONUP, WM_RBUTTONUP, WM_TIMER, WNDCLASSW,
};
use windows::core::w;

const WM_TRAY: u32 = WM_APP + 1;
const CMD_TOGGLE: usize = 1001;
const CMD_HIDE_PTR: usize = 1002;
const CMD_SOUNDS: usize = 1003;
const CMD_CUSTOMIZE: usize = 1004;
const CMD_QUIT: usize = 1099;
const CMD_STYLE_BASE: usize = 2000;

struct TrayState {
    settings: Arc<Mutex<SavedSettings>>,
    styles: Vec<Style>,
    hicon: HICON,
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        DisableProcessWindowsGhosting();
    }
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--guard") {
        if let Some(pid_str) = args.get(pos + 1) {
            if let Ok(pid) = pid_str.parse::<u32>() {
                run_guard_process(pid);
            }
        }
        return;
    }

    if args.iter().any(|a| a == "--studio") {
        studio::run_studio();
        return;
    }

    if args.iter().any(|a| a == "--check") {
        let _ = CatRenderer::new_offscreen_bgra().expect("renderer init");
        let _ = SoundPlayer::new();
        return;
    }

    unsafe {
        let _mutex = CreateMutexW(None, true, w!("Local\\CatCursorRs.App"));
        if windows::Win32::Foundation::GetLastError()
            == windows::Win32::Foundation::ERROR_ALREADY_EXISTS
        {
            return;
        }
    }

    let _ = std::fs::remove_file(quit_signal_path());

    if let Ok(exe) = std::env::current_exe() {
        let pid = unsafe { GetCurrentProcessId() };
        let _ = std::process::Command::new(exe)
            .arg("--guard")
            .arg(pid.to_string())
            .spawn();
    }

    let styles = Style::builtins();
    let settings = Arc::new(Mutex::new(load_settings()));
    let stop_flag = Arc::new(AtomicBool::new(false));

    let bg_settings = Arc::clone(&settings);
    let bg_stop = Arc::clone(&stop_flag);
    let bg_styles = styles.clone();
    let overlay_thread = std::thread::Builder::new()
        .name("cat-overlay".into())
        .spawn(move || {
            if let Err(e) = run_overlay(bg_settings, bg_stop, bg_styles) {
                eprintln!("Overlay error: {e}");
                SystemCursor::restore_now();
            }
        })
        .expect("spawn overlay thread");

    if !args.iter().any(|a| a == "--background") {
        open_studio_process();
    }

    run_tray_loop(settings, styles);

    stop_flag.store(true, Ordering::Relaxed);
    let _ = overlay_thread.join();
    SystemCursor::restore_now();
}

fn open_studio_process() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--studio").spawn();
    }
}

fn run_overlay(
    settings: Arc<Mutex<SavedSettings>>,
    stop: Arc<AtomicBool>,
    styles: Vec<Style>,
) -> Result<(), String> {
    let renderer = CatRenderer::new_offscreen_bgra()?;
    let mut win = LayeredWindow::new(false)?;
    let ears = RawInputEars::new()?;
    let mut cursor = SystemCursor::new();
    let mut follower = Follower::new();
    let mut powers = Powers::new();
    let mut sound_player = SoundPlayer::new();
    let audio_meter = AudioMeter::new();
    let mut music_acc = 0.0_f64;
    let mut music_beat = false;
    let mut perch_y: Option<f64> = None;
    let mut bubble_text: Option<(String, Instant)> = None;
    let mut prev_act = follower.anim.act;
    let mut cpu_monitor = CpuMonitor::new();
    let mut cpu_saver_active = false;

    let mut sys = poll_system_state(SystemState::default(), true);
    let mut scale = dpi_scale_at(sys.cursor_pos.0, sys.cursor_pos.1);
    follower.jump(DVec2::new(
        sys.cursor_pos.0 as f64 / scale + 60.0,
        -(sys.cursor_pos.1 as f64) / scale + 30.0,
    ));
    win.surface_mut(8, 8)?.pixels_mut().fill(0);
    win.present(sys.cursor_pos.0, sys.cursor_pos.1, 0.0);
    win.show(true);

    let mut last_tick = Instant::now();
    let mut slow_acc = 1.0_f64;
    let mut raise_acc = 0.0_f64;
    let mut prev_input_tick = sys.last_input_tick;
    let mut pointer_mode = String::new();
    let mut was_enabled = true;
    let mut away_spot: Option<DVec2> = None;
    let mut away_cursor_anchor: Option<(i32, i32)> = None;
    let mut away_last_typed = Instant::now();
    let mut fade = 1.0_f64;
    let mut last_screenshots = true;
    let mut ambient_timer = Instant::now();
    let mut last_mtime: Option<SystemTime> = std::fs::metadata(settings_path())
        .and_then(|m| m.modified())
        .ok();

    while !stop.load(Ordering::Relaxed) {
        pump_thread_messages();

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f64().clamp(0.001, 0.05);
        last_tick = now;
        slow_acc += dt;
        raise_acc += dt;

        let check_slow = slow_acc > 0.2;
        if check_slow {
            slow_acc = 0.0;
            if let Ok(meta) = std::fs::metadata(settings_path()) {
                if let Ok(mtime) = meta.modified() {
                    if last_mtime != Some(mtime) {
                        last_mtime = Some(mtime);
                        let fresh = load_settings();
                        *settings.lock().unwrap() = fresh;
                    }
                }
            }
        }

        let cfg = settings.lock().unwrap().clone();
        let base_style = styles
            .iter()
            .find(|s| s.id == cfg.selected)
            .unwrap_or(&styles[0]);
        let style = cfg.resolve_style(base_style);

        if cfg.show_in_screenshots != last_screenshots {
            win.set_show_in_screenshots(cfg.show_in_screenshots);
            last_screenshots = cfg.show_in_screenshots;
        }

        if !cfg.enabled {
            if was_enabled {
                win.show(false);
                cursor.restore();
                pointer_mode.clear();
                powers.clear();
                was_enabled = false;
            }
            cpu_saver_active = false;
            std::thread::sleep(Duration::from_millis(60));
            continue;
        }
        if !was_enabled {
            win.show(true);
            was_enabled = true;
        }

        sys = poll_system_state(sys, check_slow);

        // High-CPU saver: when system CPU exceeds threshold, hide pet and show only cursor
        let high_cpu = cfg.cpu_saver && cpu_monitor.usage_percent() > cfg.cpu_threshold;
        if high_cpu {
            if !cpu_saver_active {
                win.show(false);
                powers.clear();
                bubble_text = None;
                cpu_saver_active = true;
            }
            let shape = if sys.fullscreen_away {
                CursorShape::Arrow
            } else {
                match cfg.pointer_style {
                    PointerStyle::PawPrint => CursorShape::PawPrint,
                    PointerStyle::Dot => CursorShape::Dot,
                    PointerStyle::Arrow => CursorShape::Arrow,
                }
            };
            let ptr_color = if sys.fullscreen_away {
                None
            } else {
                cfg.pointer_color.as_deref().and_then(parse_hex_rgb)
            };
            let want_ptr = format!("{shape:?}{scale:.2}{ptr_color:?}");
            if want_ptr != pointer_mode {
                cursor.apply(shape, scale, ptr_color);
                pointer_mode = want_ptr;
            }
            let _ = ears.take();
            std::thread::sleep(Duration::from_millis(180));
            continue;
        }
        if cpu_saver_active {
            win.show(true);
            cpu_saver_active = false;
        }
        if check_slow {
            let s2 = dpi_scale_at(sys.cursor_pos.0, sys.cursor_pos.1);
            if (s2 - scale).abs() > 0.001 {
                follower.jump(follower.pos * (scale / s2));
                scale = s2;
            }
            if !sys.fullscreen_away && cfg.always_in_front && raise_acc > 10.0 {
                win.raise();
                raise_acc = 0.0;
            }
            if cfg.music_vibe {
                let peak = audio_meter.peak();
                if peak > 0.08 {
                    music_acc = 0.8;
                } else {
                    music_acc = (music_acc - 0.2).max(0.0);
                }
                music_beat = music_acc > 0.0;
            } else {
                music_beat = false;
            }
            perch_y = if cfg.window_perching {
                foreground_perch_y(sys.cursor_pos.0, sys.cursor_pos.1, scale)
            } else {
                None
            };
        }

        let (left_c, right_c, other_c, events, scroll) = ears.take();
        let cursor_still = away_spot.is_some()
            || (sys.cursor_pos.0 as f64 / scale - follower.pos.x).abs() < 80.0;
        let typed = sys.last_input_tick != prev_input_tick && events == 0 && cursor_still && follower.idle > 0.25;
        prev_input_tick = sys.last_input_tick;

        if cfg.show_everywhere {
            away_spot = None;
            away_cursor_anchor = None;
        } else if typed {
            away_last_typed = Instant::now();
            if away_spot.is_none() {
                let (cx, cy) = cat_platform::safe_corner_spot(
                    sys.cursor_pos.0,
                    sys.cursor_pos.1,
                    scale,
                    &cfg.typing_corner,
                );
                away_spot = Some(DVec2::new(cx, cy));
                away_cursor_anchor = Some(sys.cursor_pos);
            }
        } else if away_spot.is_some() {
            let clicked_outside = (left_c + right_c + other_c > 0) && !sys.is_ibeam;
            let moved_far = away_cursor_anchor.map_or(false, |(ax, ay)| {
                let dx = (sys.cursor_pos.0 - ax) as f64;
                let dy = (sys.cursor_pos.1 - ay) as f64;
                (dx * dx + dy * dy).sqrt() > 260.0
            }) && !sys.is_ibeam
                && away_last_typed.elapsed().as_secs_f64() > 1.5;
            if clicked_outside || moved_far {
                away_spot = None;
                away_cursor_anchor = None;
            }
        }

        let sample = MouseSample {
            p: DVec2::new(
                sys.cursor_pos.0 as f64 / scale,
                -(sys.cursor_pos.1 as f64) / scale,
            ),
            left: sys.left_down,
            right: sys.right_down,
            other: sys.other_down,
            left_clicks: if sys.swapped { right_c } else { left_c },
            right_clicks: if sys.swapped { left_c } else { right_c },
            other_clicks: other_c,
            scroll,
            volume: None,
            busy: sys.busy,
            small: false,
            typed,
            music_beat,
            perch_y,
            away_spot,
        };

        let k = cfg.size / 100.0;
        follower.size = k;
        follower.cursor_distance = cfg.cursor_distance;
        follower.allow_sleep = cfg.naps;
        follower.toy = Plaything::from_str_lossy(&cfg.toy);
        follower.random_acts = cfg.resolved_random_acts();
        let prev_pos = follower.pos;
        follower.step(dt, sample);
        let cur_act = follower.anim.act;
        let entered_knead = cur_act == Act::Knead && prev_act != Act::Knead;
        prev_act = cur_act;

        if cfg.sounds {
            if let Some(cue) = follower.cue {
                sound_player.play(cue, style.animal, cfg.sound_volume as f32);
                if cfg.speech_bubbles && cue == Act::Meow {
                    bubble_text = Some((style.word.clone(), Instant::now()));
                }
            } else if entered_knead {
                sound_player.play(Act::Purr, style.animal, cfg.sound_volume as f32);
            }
            if cfg.ambient_sounds
                && !sys.fullscreen_away
                && ambient_timer.elapsed().as_secs_f64() >= cfg.ambient_interval_secs.max(5.0)
            {
                ambient_timer = Instant::now();
                sound_player.play_ambient(style.animal, cfg.sound_volume as f32);
                follower.anim.play(Act::Meow, true);
                if cfg.speech_bubbles {
                    bubble_text = Some((style.word.clone(), Instant::now()));
                }
            }
        }
        if cfg.speech_bubbles {
            if let Some(cue) = follower.cue {
                if cue == Act::Fall {
                    bubble_text = Some(("DIZZY!".into(), Instant::now()));
                } else if cue == Act::Purr {
                    bubble_text = Some(("PURR~".into(), Instant::now()));
                }
            }
        }
        if let Some((_, started)) = &bubble_text {
            if started.elapsed().as_secs_f32() > 1.8 {
                bubble_text = None;
            }
        }

        let shape = if sys.fullscreen_away || away_spot.is_some() {
            CursorShape::Arrow
        } else {
            match cfg.pointer_style {
                PointerStyle::PawPrint => CursorShape::PawPrint,
                PointerStyle::Dot => CursorShape::Dot,
                PointerStyle::Arrow => CursorShape::Arrow,
            }
        };
        let ptr_color = if sys.fullscreen_away || away_spot.is_some() {
            None
        } else {
            cfg.pointer_color.as_deref().and_then(parse_hex_rgb)
        };
        let want_ptr = format!("{shape:?}{scale:.2}{ptr_color:?}");
        if want_ptr != pointer_mode {
            cursor.apply(shape, scale, ptr_color);
            pointer_mode = want_ptr;
        }

        let target_fade = if sys.fullscreen_away {
            0.0
        } else {
            1.0
        };
        fade += (target_fade - fade) * (1.0 - (-10.0 * dt).exp());

        let z = scale * k * follower.shrink;
        let x0 = follower.pos.x * scale - Rig::ORIGIN_X as f64 * z;
        let y0 = -follower.pos.y * scale + Rig::ORIGIN_Y as f64 * z;
        let left = x0.floor() as i32;
        let bottom = y0.ceil() as i32;
        let w = (Rig::CANVAS_W as f64 * z).ceil() as u32 + 1;
        let h = (Rig::CANVAS_H as f64 * z).ceil() as u32 + 1;

        let shadow = if cfg.shading { 1.0 } else { 0.0 };
        let frame = Rig::build_with_toy(
            follower.anim.pose,
            &style,
            follower.anim.heading + follower.anim.spin(),
            follower.anim.eyes(),
            -1.0,
            follower.anim.time,
            shadow,
            Some((
                follower.anim.toy,
                follower.anim.toy_time,
                follower.anim.toy_show,
            )),
        );

        let active_power = cfg
            .power_override
            .unwrap_or_else(|| style.power.unwrap_or(Power::None));
        let paw_world = Vec2::new(
            follower.pos.x as f32 + (frame.paw.x - Rig::ORIGIN_X) * (k * follower.shrink) as f32,
            follower.pos.y as f32 + (frame.paw.y - Rig::ORIGIN_Y) * (k * follower.shrink) as f32,
        );
        powers.step(
            dt,
            active_power,
            &style,
            Vec2::new(follower.pos.x as f32, follower.pos.y as f32),
            (k * follower.shrink) as f32,
            follower.anim.act,
            follower.cue,
            paw_world,
            Vec2::ZERO,
            sys.fullscreen_away || away_spot.is_some(),
        );
        let sparks = powers.sparks(&style, (k * follower.shrink) as f32);

        if fade > 0.01 {
            let show_bubble = cfg.speech_bubbles && bubble_text.is_some();
            let pad_px = if sparks.is_empty() && !show_bubble {
                0
            } else {
                (140.0 * scale).round() as i32
            };
            let win_left = left - pad_px;
            let win_bottom = bottom + pad_px;
            let win_w = w + (pad_px as u32) * 2;
            let win_h = h + (pad_px as u32) * 2;
            let spark_view = Vec4::new(
                (win_left as f64 / scale) as f32,
                -(win_bottom as f64 / scale) as f32,
                (win_w as f64 / scale) as f32,
                (win_h as f64 / scale) as f32,
            );
            let ox = ((win_left as f64 - x0) / z) as f32;
            let oy = ((y0 - win_bottom as f64) / z) as f32;
            let surface = win.surface_mut(win_w, win_h)?;
            renderer.render_pixels_with_sparks(
                &frame,
                &sparks,
                spark_view,
                win_w,
                win_h,
                z as f32,
                ox,
                oy,
                surface.pixels_mut(),
            );
            pump_thread_messages();
            if let Some((ref txt, _)) = bubble_text {
                if cfg.speech_bubbles {
                    let head_px = ((frame.ear_top.x - ox) * z as f32).round() as i32;
                    let head_py = (win_h as f32 - (frame.ear_top.y - oy) * z as f32).round() as i32 - 8;
                    surface.draw_speech_bubble(txt, head_px, head_py, scale);
                }
            }
            win.present(win_left, win_bottom - win_h as i32, fade * cfg.opacity);
        } else {
            win.present(left, bottom - h as i32, 0.0);
        }

        let quiet = follower.idle > 1.0 && follower.pos.distance(prev_pos) < 0.05 && sparks.is_empty();
        let budget = if fade <= 0.01 {
            Duration::from_millis(100)
        } else if follower.anim.act == Act::Sleep && follower.anim.t > 1.0 && sparks.is_empty() {
            Duration::from_millis(120)
        } else if quiet && follower.anim.act.duration().is_none() {
            Duration::from_millis(45)
        } else {
            Duration::from_millis(22)
        };
        let elapsed = now.elapsed();
        if elapsed < budget {
            std::thread::sleep(budget - elapsed);
        }
    }

    cursor.restore();
    Ok(())
}

fn parse_hex_rgb(hex: &str) -> Option<[u8; 3]> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some([r, g, b])
}

fn create_tray_icon(_style: &Style) -> HICON {
    let size = 32u32;
    let rgba = include_bytes!("../../../assets/tray_logo_32.rgba");
    let mut bgra = Vec::with_capacity(rgba.len());
    for px in rgba.chunks_exact(4) {
        bgra.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
    }

    unsafe {
        let mask_len = ((size + 15) / 16 * 2 * size) as usize;
        let mask_bits = vec![0xFFu8; mask_len];
        let hbm_mask = CreateBitmap(size as i32, size as i32, 1, 1, Some(mask_bits.as_ptr().cast()));
        let hbm_color = CreateBitmap(size as i32, size as i32, 1, 32, Some(bgra.as_ptr().cast()));
        let ii = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let hicon = CreateIconIndirect(&ii).unwrap_or_default();
        let _ = DeleteObject(hbm_mask);
        let _ = DeleteObject(hbm_color);
        hicon
    }
}

fn run_tray_loop(settings: Arc<Mutex<SavedSettings>>, styles: Vec<Style>) {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap();
        let class_name = w!("CatCursorRsTray");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("Cat Cursor Tray"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            hinst,
            None,
        )
        .unwrap();

        let hicon = create_tray_icon(&styles[0]);
        let state = Box::new(TrayState {
            settings,
            styles,
            hicon,
        });
        windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
            Box::into_raw(state) as isize,
        );

        let _ = RegisterHotKey(
            hwnd,
            1,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            b'C' as u32,
        );
        let _ = SetTimer(hwnd, 1, 300, None);

        let mut tip = [0u16; 128];
        let title: Vec<u16> = "Cat Cursor (Rust)".encode_utf16().collect();
        tip[..title.len()].copy_from_slice(&title);

        let nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: hicon,
            szTip: tip,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        let _ = UnregisterHotKey(hwnd, 1);
        let _ = DestroyWindow(hwnd);
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let ptr = windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
        ) as *mut TrayState;

        match msg {
            WM_TIMER => {
                if quit_signal_path().exists() {
                    let _ = std::fs::remove_file(quit_signal_path());
                    PostQuitMessage(0);
                }
                LRESULT(0)
            }
            WM_HOTKEY => {
                if !ptr.is_null() {
                    let mut c = (*ptr).settings.lock().unwrap();
                    c.enabled = !c.enabled;
                    save_settings(&c);
                }
                LRESULT(0)
            }
            WM_TRAY => {
                if !ptr.is_null() {
                    let ev = lparam.0 as u32;
                    if ev == WM_RBUTTONUP {
                        show_tray_menu(hwnd, &*ptr);
                    } else if ev == WM_LBUTTONUP {
                        open_studio_process();
                    }
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                if !ptr.is_null() {
                    let state = &*ptr;
                    let cmd = wparam.0 & 0xFFFF;
                    if cmd == CMD_TOGGLE {
                        let mut c = state.settings.lock().unwrap();
                        c.enabled = !c.enabled;
                        save_settings(&c);
                    } else if cmd == CMD_HIDE_PTR {
                        let mut c = state.settings.lock().unwrap();
                        c.pointer_style = if c.pointer_style == PointerStyle::Arrow {
                            PointerStyle::Dot
                        } else {
                            PointerStyle::Arrow
                        };
                        save_settings(&c);
                    } else if cmd == CMD_SOUNDS {
                        let mut c = state.settings.lock().unwrap();
                        c.sounds = !c.sounds;
                        save_settings(&c);
                    } else if cmd == CMD_CUSTOMIZE {
                        open_studio_process();
                    } else if cmd == CMD_QUIT {
                        PostQuitMessage(0);
                    } else if cmd >= CMD_STYLE_BASE && cmd < CMD_STYLE_BASE + state.styles.len() {
                        let mut c = state.settings.lock().unwrap();
                        c.selected = state.styles[cmd - CMD_STYLE_BASE].id.clone();
                        c.clear_custom_style();
                        save_settings(&c);
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                if !ptr.is_null() {
                    let state = Box::from_raw(ptr);
                    let _ = DestroyIcon(state.hicon);
                    windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
                        hwnd,
                        windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                        0,
                    );
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn show_tray_menu(hwnd: HWND, state: &TrayState) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let cfg = state.settings.lock().unwrap().clone();
        let is_id = cfg.language == "id";

        let toggle_label: Vec<u16> = if cfg.enabled {
            if is_id {
                "Matikan (Ctrl+Alt+Shift+C)\0"
            } else {
                "Turn Off (Ctrl+Alt+Shift+C)\0"
            }
        } else if is_id {
            "Aktifkan (Ctrl+Alt+Shift+C)\0"
        } else {
            "Turn On (Ctrl+Alt+Shift+C)\0"
        }
        .encode_utf16()
        .collect();
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_TOGGLE,
            windows::core::PCWSTR(toggle_label.as_ptr()),
        );

        let hide_label: Vec<u16> = if is_id {
            "Sembunyikan Kursor Asli\0"
        } else {
            "Hide System Pointer\0"
        }
        .encode_utf16()
        .collect();
        let _ = AppendMenuW(
            menu,
            MF_STRING
                | if cfg.pointer_style != PointerStyle::Arrow {
                    MF_CHECKED
                } else {
                    MF_UNCHECKED
                },
            CMD_HIDE_PTR,
            windows::core::PCWSTR(hide_label.as_ptr()),
        );

        let sound_label: Vec<u16> = if is_id { "Efek Suara\0" } else { "Sounds\0" }
            .encode_utf16()
            .collect();
        let _ = AppendMenuW(
            menu,
            MF_STRING | if cfg.sounds { MF_CHECKED } else { MF_UNCHECKED },
            CMD_SOUNDS,
            windows::core::PCWSTR(sound_label.as_ptr()),
        );

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

        for (i, s) in state.styles.iter().enumerate() {
            let mut label: Vec<u16> = if s.power.is_some() {
                format!("* {}", s.name)
            } else {
                s.name.clone()
            }
            .encode_utf16()
            .collect();
            label.push(0);
            let _ = AppendMenuW(
                menu,
                MF_STRING
                    | if s.id == cfg.selected {
                        MF_CHECKED
                    } else {
                        MF_UNCHECKED
                    },
                CMD_STYLE_BASE + i,
                windows::core::PCWSTR(label.as_ptr()),
            );
        }

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let cust_label: Vec<u16> = if is_id {
            "Buka Cat Cursor...\0"
        } else {
            "Open Cat Cursor...\0"
        }
        .encode_utf16()
        .collect();
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_CUSTOMIZE,
            windows::core::PCWSTR(cust_label.as_ptr()),
        );

        let quit_label: Vec<u16> = if is_id { "Keluar\0" } else { "Quit\0" }
            .encode_utf16()
            .collect();
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_QUIT,
            windows::core::PCWSTR(quit_label.as_ptr()),
        );

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
    }
}
