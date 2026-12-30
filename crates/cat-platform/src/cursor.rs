use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_QUERY_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW,
    RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::Win32::System::Threading::{
    INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, HCURSOR, ICONINFO, SPI_SETCURSORS, SYSTEM_CURSOR_ID, SetSystemCursor,
    SystemParametersInfoW,
};
use windows::core::w;

// Only replace standard pointer/link cursors; preserve text I-beam (32513) and window resize arrows (32642..32646).
const CURSOR_IDS: [u32; 3] = [
    32512, // IDC_ARROW
    32516, // IDC_UPARROW
    32649, // IDC_HAND
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorShape {
    Arrow,
    Dot,
    PawPrint,
    Hidden,
}

pub struct SystemCursor {
    replaced: bool,
}

impl Default for SystemCursor {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemCursor {
    pub fn new() -> Self {
        Self::restore_now();
        Self { replaced: false }
    }

    pub fn apply(&mut self, shape: CursorShape, scale: f64, color: Option<[u8; 3]>) {
        if shape == CursorShape::Arrow && color.is_none() {
            self.restore();
            return;
        }
        let [cr, cg, cb] = color.unwrap_or([20, 20, 20]);
        let lum = cr as f32 * 0.3 + cg as f32 * 0.59 + cb as f32 * 0.11;
        let [or, og, ob] = if lum < 160.0 { [252u8, 252, 252] } else { [24u8, 24, 28] };
        unsafe {
            let size = match shape {
                CursorShape::PawPrint | CursorShape::Arrow => (24.0 * scale).round().max(24.0) as i32,
                _ => (16.0 * scale).round().max(16.0) as i32,
            };
            let stride = (size * 4) as usize;
            let mut color_bits = vec![0u8; stride * size as usize];
            let mut hot = ((size / 2) as u32, (size / 2) as u32);

            match shape {
                CursorShape::Dot => {
                    let cx = size as f32 / 2.0;
                    let cy = size as f32 / 2.0;
                    let r_outer = 3.2 * scale as f32;
                    let r_inner = 2.0 * scale as f32;
                    for y in 0..size {
                        for x in 0..size {
                            let dx = x as f32 + 0.5 - cx;
                            let dy = y as f32 + 0.5 - cy;
                            let d = (dx * dx + dy * dy).sqrt();
                            let idx = (y as usize * size as usize + x as usize) * 4;
                            if d <= r_inner {
                                color_bits[idx] = cb;
                                color_bits[idx + 1] = cg;
                                color_bits[idx + 2] = cr;
                                color_bits[idx + 3] = 245;
                            } else if d <= r_outer {
                                color_bits[idx] = ob;
                                color_bits[idx + 1] = og;
                                color_bits[idx + 2] = or;
                                color_bits[idx + 3] = 230;
                            }
                        }
                    }
                }
                CursorShape::PawPrint => {
                    let s = scale as f32;
                    let cx = size as f32 * 0.5;
                    let cy = size as f32 * 0.55;
                    let toes = [
                        (-5.2 * s, -4.6 * s, 1.9 * s),
                        (-1.9 * s, -6.5 * s, 2.0 * s),
                        (1.9 * s, -6.5 * s, 2.0 * s),
                        (5.2 * s, -4.6 * s, 1.9 * s),
                    ];
                    for y in 0..size {
                        for x in 0..size {
                            let px = x as f32 + 0.5 - cx;
                            let py = y as f32 + 0.5 - cy;
                            let mut d = ((px / 1.25).hypot(py - 1.0 * s)) - 3.6 * s;
                            for (tx, ty, tr) in toes {
                                d = d.min((px - tx).hypot(py - ty) - tr);
                            }
                            let idx = (y as usize * size as usize + x as usize) * 4;
                            if d <= 0.3 * s {
                                color_bits[idx] = cb;
                                color_bits[idx + 1] = cg;
                                color_bits[idx + 2] = cr;
                                color_bits[idx + 3] = 245;
                            } else if d <= 1.6 * s {
                                color_bits[idx] = ob;
                                color_bits[idx + 1] = og;
                                color_bits[idx + 2] = or;
                                color_bits[idx + 3] = 235;
                            }
                        }
                    }
                }
                CursorShape::Arrow => {
                    let s = scale as f32;
                    hot = ((1.5 * s).round() as u32, (1.5 * s).round() as u32);
                    let pts = [
                        (1.5 * s, 1.5 * s),
                        (1.5 * s, 17.5 * s),
                        (5.3 * s, 13.8 * s),
                        (8.3 * s, 20.2 * s),
                        (10.6 * s, 19.1 * s),
                        (7.6 * s, 12.8 * s),
                        (12.8 * s, 12.8 * s),
                    ];
                    for y in 0..size {
                        for x in 0..size {
                            let px = x as f32 + 0.5;
                            let py = y as f32 + 0.5;
                            let mut inside = false;
                            let mut min_d2 = f32::MAX;
                            for i in 0..pts.len() {
                                let (ax, ay) = pts[i];
                                let (bx, by) = pts[(i + 1) % pts.len()];
                                if ((ay > py) != (by > py))
                                    && (px < (bx - ax) * (py - ay) / (by - ay) + ax)
                                {
                                    inside = !inside;
                                }
                                let vx = bx - ax;
                                let vy = by - ay;
                                let len2 = vx * vx + vy * vy;
                                let t = if len2 > 0.0 {
                                    (((px - ax) * vx + (py - ay) * vy) / len2).clamp(0.0, 1.0)
                                } else {
                                    0.0
                                };
                                let dx = px - (ax + t * vx);
                                let dy = py - (ay + t * vy);
                                min_d2 = min_d2.min(dx * dx + dy * dy);
                            }
                            let idx = (y as usize * size as usize + x as usize) * 4;
                            if inside {
                                color_bits[idx] = cb;
                                color_bits[idx + 1] = cg;
                                color_bits[idx + 2] = cr;
                                color_bits[idx + 3] = 250;
                            } else if min_d2 <= (1.35 * s) * (1.35 * s) {
                                color_bits[idx] = ob;
                                color_bits[idx + 1] = og;
                                color_bits[idx + 2] = or;
                                color_bits[idx + 3] = 240;
                            }
                        }
                    }
                }
                CursorShape::Hidden => {}
            }

            let mask_len = ((size + 15) / 16 * 2 * size) as usize;
            let mask_bits = vec![0xFFu8; mask_len];

            let hbm_mask = CreateBitmap(size, size, 1, 1, Some(mask_bits.as_ptr().cast()));
            let hbm_color = CreateBitmap(size, size, 1, 32, Some(color_bits.as_ptr().cast()));

            let ii = ICONINFO {
                fIcon: false.into(),
                xHotspot: hot.0,
                yHotspot: hot.1,
                hbmMask: hbm_mask,
                hbmColor: hbm_color,
            };

            for id in CURSOR_IDS {
                if let Ok(hicon) = CreateIconIndirect(&ii) {
                    let _ = SetSystemCursor(HCURSOR(hicon.0), SYSTEM_CURSOR_ID(id));
                }
            }

            let _ = DeleteObject(hbm_mask);
            let _ = DeleteObject(hbm_color);
            self.replaced = true;
        }
    }

    pub fn restore(&mut self) {
        if self.replaced {
            Self::restore_now();
            self.replaced = false;
        }
    }

    pub fn restore_now() {
        unsafe {
            let _ = SystemParametersInfoW(
                SPI_SETCURSORS,
                0,
                None,
                windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
        }
    }
}

impl Drop for SystemCursor {
    fn drop(&mut self) {
        self.restore();
    }
}

pub fn run_guard_process(pid: u32) {
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(handle, INFINITE);
            let _ = CloseHandle(handle);
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(150));
    SystemCursor::restore_now();
}

pub fn get_start_with_windows() -> bool {
    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let ok = RegQueryValueExW(hkey, w!("CatCursorRs"), None, None, None, None).is_ok();
        let _ = RegCloseKey(hkey);
        ok
    }
}

pub fn set_start_with_windows(enable: bool) {
    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return;
        }
        if enable {
            if let Ok(exe) = std::env::current_exe() {
                let mut cmd: Vec<u16> = format!("\"{}\" --background", exe.display())
                    .encode_utf16()
                    .collect();
                cmd.push(0);
                let bytes = std::slice::from_raw_parts(cmd.as_ptr().cast::<u8>(), cmd.len() * 2);
                let _ = RegSetValueExW(hkey, w!("CatCursorRs"), 0, REG_SZ, Some(bytes));
            }
        } else {
            let _ = RegDeleteValueW(hkey, w!("CatCursorRs"));
        }
        let _ = RegCloseKey(hkey);
    }
}
