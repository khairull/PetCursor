#![windows_subsystem = "windows"]

use eframe::egui::{self, Color32, CornerRadius, Stroke};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_DWORD, REG_SZ, RegCloseKey, RegCreateKeyW,
    RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::core::w;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const PAYLOAD_EXE: &[u8] = include_bytes!("../../../target-out/release/cat-app.exe");

const BG_WARM: Color32 = Color32::from_rgb(15, 20, 30);        // Deep midnight blue
const CARD_WHITE: Color32 = Color32::from_rgb(23, 31, 46);    // Dark slate blue card
const GOLD: Color32 = Color32::from_rgb(249, 115, 22);        // Warm vibrant orange
const ACCENT_GREEN: Color32 = Color32::from_rgb(16, 185, 129); // Emerald green
const ACCENT_BLUE: Color32 = Color32::from_rgb(56, 189, 248);  // Sky blue
const TEXT_DARK: Color32 = Color32::from_rgb(241, 245, 249);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

fn default_install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Program Files"));
    base.join("Programs").join("Cat Cursor")
}

fn desktop_shortcut_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|p| p.join("Desktop").join("Cat Cursor.lnk"))
}

fn start_menu_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("Microsoft\\Windows\\Start Menu\\Programs\\Cat Cursor"))
}

fn create_shortcut(lnk_path: &Path, target_exe: &Path, args: &str) {
    if let Some(parent) = lnk_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let ps = format!(
        "$s=(New-Object -COM WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.Arguments='{}';$s.WorkingDirectory='{}';$s.Save()",
        lnk_path.display().to_string().replace('\'', "''"),
        target_exe.display().to_string().replace('\'', "''"),
        args.replace('\'', "''"),
        target_exe
            .parent()
            .unwrap_or(Path::new("."))
            .display()
            .to_string()
            .replace('\'', "''"),
    );
    let _ = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .status();
}

fn reg_set_sz(hkey: windows::Win32::System::Registry::HKEY, name: &str, val: &str) {
    unsafe {
        let mut n: Vec<u16> = name.encode_utf16().collect();
        n.push(0);
        let mut v: Vec<u16> = val.encode_utf16().collect();
        v.push(0);
        let bytes = std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), v.len() * 2);
        let _ = RegSetValueExW(
            hkey,
            windows::core::PCWSTR(n.as_ptr()),
            0,
            REG_SZ,
            Some(bytes),
        );
    }
}

fn reg_set_dword(hkey: windows::Win32::System::Registry::HKEY, name: &str, val: u32) {
    unsafe {
        let mut n: Vec<u16> = name.encode_utf16().collect();
        n.push(0);
        let bytes = val.to_le_bytes();
        let _ = RegSetValueExW(
            hkey,
            windows::core::PCWSTR(n.as_ptr()),
            0,
            REG_DWORD,
            Some(&bytes),
        );
    }
}

fn register_uninstall(install_dir: &Path, uninstaller: &Path) {
    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegCreateKeyW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\CatCursorRs"),
            &mut hkey,
        )
        .is_ok()
        {
            reg_set_sz(hkey, "DisplayName", "Cat Cursor (x64)");
            reg_set_sz(hkey, "DisplayVersion", "0.1.0");
            reg_set_sz(hkey, "Publisher", "Cat Cursor");
            reg_set_sz(hkey, "InstallLocation", &install_dir.display().to_string());
            reg_set_sz(
                hkey,
                "UninstallString",
                &format!("\"{}\" --uninstall", uninstaller.display()),
            );
            reg_set_sz(
                hkey,
                "DisplayIcon",
                &install_dir.join("Cat Cursor.exe").display().to_string(),
            );
            reg_set_dword(hkey, "NoModify", 1);
            reg_set_dword(hkey, "NoRepair", 1);
            reg_set_dword(hkey, "EstimatedSize", (PAYLOAD_EXE.len() / 1024) as u32);
            let _ = RegCloseKey(hkey);
        }
    }
}

fn set_autostart(exe_path: &Path, enable: bool) {
    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_ok()
        {
            if enable {
                reg_set_sz(
                    hkey,
                    "CatCursorRs",
                    &format!("\"{}\" --background", exe_path.display()),
                );
            } else {
                let _ = RegDeleteValueW(hkey, w!("CatCursorRs"));
            }
            let _ = RegCloseKey(hkey);
        }
    }
}

fn stop_running_instances() {
    let _ = std::process::Command::new("taskkill")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["/F", "/IM", "Cat Cursor.exe"])
        .status();
    let _ = std::process::Command::new("taskkill")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["/F", "/IM", "cat-app.exe"])
        .status();
    std::thread::sleep(std::time::Duration::from_millis(200));
}

fn perform_install(
    install_dir: &Path,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
    autostart: bool,
    launch_after: bool,
) -> Result<(), String> {
    stop_running_instances();
    std::fs::create_dir_all(install_dir).map_err(|e| format!("Failed to create folder: {e}"))?;

    let target_exe = install_dir.join("Cat Cursor.exe");
    std::fs::write(&target_exe, PAYLOAD_EXE).map_err(|e| format!("Failed to write exe: {e}"))?;

    let uninstaller = install_dir.join("Uninstall.exe");
    if let Ok(self_exe) = std::env::current_exe() {
        let _ = std::fs::copy(self_exe, &uninstaller);
    }

    if desktop_shortcut {
        if let Some(lnk) = desktop_shortcut_path() {
            create_shortcut(&lnk, &target_exe, "");
        }
    }
    if start_menu_shortcut {
        if let Some(dir) = start_menu_dir() {
            create_shortcut(&dir.join("Cat Cursor.lnk"), &target_exe, "");
            create_shortcut(&dir.join("Uninstall Cat Cursor.lnk"), &uninstaller, "--uninstall");
        }
    }

    set_autostart(&target_exe, autostart);
    register_uninstall(install_dir, &uninstaller);

    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }

    if launch_after {
        let _ = std::process::Command::new(&target_exe).spawn();
    }
    Ok(())
}

fn perform_uninstall() {
    stop_running_instances();
    if let Some(lnk) = desktop_shortcut_path() {
        let _ = std::fs::remove_file(lnk);
    }
    if let Some(dir) = start_menu_dir() {
        let _ = std::fs::remove_dir_all(dir);
    }
    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_ok()
        {
            let _ = RegDeleteValueW(hkey, w!("CatCursorRs"));
            let _ = RegCloseKey(hkey);
        }
        let _ = RegDeleteTreeW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\CatCursorRs"),
        );
    }
    let dir = default_install_dir();
    let _ = std::process::Command::new("cmd")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "/C",
            &format!("ping 127.0.0.1 -n 2 > nul & rmdir /S /Q \"{}\"", dir.display()),
        ])
        .spawn();
}

enum InstallState {
    Idle,
    Installing(Receiver<Result<(), String>>),
    Done(Result<(), String>),
}

struct InstallerApp {
    is_id: bool,
    install_dir: PathBuf,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
    autostart: bool,
    launch_after: bool,
    state: InstallState,
}

impl InstallerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_WARM;
        visuals.window_fill = CARD_WHITE;
        visuals.selection.bg_fill = ACCENT_BLUE;
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(31, 42, 61);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(39, 53, 77);
        visuals.widgets.active.bg_fill = ACCENT_GREEN;
        cc.egui_ctx.set_visuals(visuals);

        Self {
            is_id: true,
            install_dir: default_install_dir(),
            desktop_shortcut: true,
            start_menu_shortcut: true,
            autostart: false,
            launch_after: true,
            state: InstallState::Idle,
        }
    }

    fn t<'a>(&self, en: &'a str, id: &'a str) -> &'a str {
        if self.is_id { id } else { en }
    }
}

impl eframe::App for InstallerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let InstallState::Installing(rx) = &self.state {
            if let Ok(res) = rx.try_recv() {
                self.state = InstallState::Done(res);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_WARM).inner_margin(egui::Margin::same(22)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Cat Cursor Setup (x64)")
                            .size(20.0)
                            .strong()
                            .color(ACCENT_BLUE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.selectable_label(self.is_id, "Indonesia").clicked() {
                            self.is_id = true;
                        }
                        if ui.selectable_label(!self.is_id, "English").clicked() {
                            self.is_id = false;
                        }
                    });
                });

                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(self.t(
                        "Install Cat Cursor on your Windows x64 PC.",
                        "Pasang Cat Cursor di PC Windows x64 Anda.",
                    ))
                    .size(13.0)
                    .color(TEXT_MUTED),
                );
                ui.add_space(14.0);

                egui::Frame::new()
                    .fill(CARD_WHITE)
                    .corner_radius(CornerRadius::same(16))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 94)))
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(self.t("Install location:", "Lokasi instalasi:"))
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new(self.install_dir.display().to_string())
                                .size(12.0)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(10.0);

                        let is_id = self.is_id;
                        let busy = matches!(self.state, InstallState::Installing(_));
                        ui.add_enabled_ui(!busy, |ui| {
                            ui.checkbox(
                                &mut self.desktop_shortcut,
                                if is_id { "Buat pintasan di Desktop" } else { "Create Desktop shortcut" },
                            );
                            ui.checkbox(
                                &mut self.start_menu_shortcut,
                                if is_id { "Buat pintasan di Start Menu" } else { "Create Start Menu shortcut" },
                            );
                            ui.checkbox(
                                &mut self.autostart,
                                if is_id { "Jalankan saat masuk Windows" } else { "Start with Windows" },
                            );
                            ui.checkbox(
                                &mut self.launch_after,
                                if is_id { "Buka Cat Cursor setelah selesai" } else { "Launch Cat Cursor after install" },
                            );
                        });
                    });

                ui.add_space(16.0);

                match &self.state {
                    InstallState::Installing(_) => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                egui::RichText::new(self.t("Installing...", "Sedang memasang..."))
                                    .strong()
                                    .color(GOLD),
                            );
                        });
                    }
                    InstallState::Done(Ok(())) => {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(self.t(
                                    "Installation complete!",
                                    "Instalasi selesai!",
                                ))
                                .strong()
                                .color(ACCENT_GREEN),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_sized(
                                        [120.0, 34.0],
                                        egui::Button::new(
                                            egui::RichText::new(self.t("Close", "Tutup"))
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(GOLD)
                                        .corner_radius(CornerRadius::same(14)),
                                    )
                                    .clicked()
                                {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            });
                        });
                    }
                    InstallState::Done(Err(e)) => {
                        ui.label(egui::RichText::new(e).color(Color32::RED));
                    }
                    InstallState::Idle => {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_sized(
                                    [130.0, 36.0],
                                    egui::Button::new(
                                        egui::RichText::new(self.t("Install", "Pasang"))
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(GOLD)
                                    .corner_radius(CornerRadius::same(16)),
                                )
                                .clicked()
                            {
                                let dir = self.install_dir.clone();
                                let d_lnk = self.desktop_shortcut;
                                let s_lnk = self.start_menu_shortcut;
                                let auto = self.autostart;
                                let launch = self.launch_after;
                                let (tx, rx) = mpsc::channel();
                                std::thread::spawn(move || {
                                    let _ = tx.send(perform_install(&dir, d_lnk, s_lnk, auto, launch));
                                });
                                self.state = InstallState::Installing(rx);
                            }
                        });
                    }
                }
            });
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        perform_uninstall();
        return;
    }

    let icon = std::sync::Arc::new(egui::IconData {
        rgba: include_bytes!("../../../assets/window_logo_64.rgba").to_vec(),
        width: 64,
        height: 64,
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 340.0])
            .with_resizable(false)
            .with_title("Cat Cursor Setup (x64)")
            .with_icon(icon),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Cat Cursor Setup (x64)",
        options,
        Box::new(|cc| Ok(Box::new(InstallerApp::new(cc)))),
    );
}
