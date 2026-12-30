use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    CLEARTYPE_QUALITY, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreatePen,
    CreateSolidBrush, DIB_RGB_COLORS, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteDC,
    DeleteObject, DrawTextW, GdiFlush, HBITMAP, HDC, HGDIOBJ, MONITOR_DEFAULTTONEAREST,
    MonitorFromPoint, PS_SOLID, RoundRect, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    ValidateRect,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DisableProcessWindowsGhosting, GWL_EXSTYLE, GetWindowLongW, HWND_TOPMOST, RegisterClassW,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOREDRAW, SWP_NOSENDCHANGING,
    SWP_NOSIZE, SetWindowDisplayAffinity, SetWindowLongW, SetWindowPos, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WM_ERASEBKGND, WM_PAINT, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_POPUP,
};
use windows::core::w;

pub fn dpi_scale_at(x: i32, y: i32) -> f64 {
    unsafe {
        let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok() && dpi_x > 0 {
            dpi_x as f64 / 96.0
        } else {
            1.0
        }
    }
}

pub struct DibSurface {
    pub width: u32,
    pub height: u32,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
}

impl DibSurface {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err("CreateCompatibleDC failed".into());
            }
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: -(height as i32), // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let dib = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, None, 0)
                .map_err(|e| format!("CreateDIBSection failed: {e}"))?;
            std::ptr::write_bytes(bits, 0, (width * height * 4) as usize);
            let old = SelectObject(dc, dib);
            Ok(Self {
                width,
                height,
                dc,
                dib,
                old,
                bits: bits.cast::<u8>(),
            })
        }
    }

    pub fn pixels_mut(&mut self) -> &mut [u8] {
        let len = (self.width * self.height * 4) as usize;
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }

    pub fn draw_speech_bubble(&mut self, text: &str, cx: i32, bottom_y: i32, scale: f64) {
        if text.is_empty() || self.width < 40 || self.height < 40 {
            return;
        }
        let s = scale.clamp(1.0, 2.5);
        let bw = ((text.chars().count() as f64 * 9.5 + 22.0) * s).round() as i32;
        let bh = (24.0 * s).round() as i32;
        let x0 = (cx - bw / 2).clamp(2, self.width as i32 - bw - 2);
        let y1 = bottom_y.clamp(bh + 2, self.height as i32 - 2);
        let y0 = y1 - bh;
        let x1 = x0 + bw;
        if x1 <= x0 || y1 <= y0 {
            return;
        }

        unsafe {
            let brush = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x00F6F9FA));
            let pen = CreatePen(PS_SOLID, (1.5 * s).round().max(1.0) as i32, windows::Win32::Foundation::COLORREF(0x00222020));
            let old_b = SelectObject(self.dc, brush);
            let old_p = SelectObject(self.dc, pen);
            let _ = RoundRect(self.dc, x0, y0, x1, y1, (14.0 * s) as i32, (14.0 * s) as i32);

            let font = CreateFontW(
                -(13.0 * s).round() as i32,
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                0,
                0,
                0,
                CLEARTYPE_QUALITY.0 as u32,
                0,
                w!("Segoe UI"),
            );
            let old_f = SelectObject(self.dc, font);
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, windows::Win32::Foundation::COLORREF(0x0018181A));
            let mut rect = RECT {
                left: x0,
                top: y0,
                right: x1,
                bottom: y1,
            };
            let mut wide: Vec<u16> = text.encode_utf16().collect();
            let _ = DrawTextW(
                self.dc,
                &mut wide,
                &mut rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            let _ = GdiFlush();

            SelectObject(self.dc, old_f);
            SelectObject(self.dc, old_p);
            SelectObject(self.dc, old_b);
            let _ = DeleteObject(font);
            let _ = DeleteObject(pen);
            let _ = DeleteObject(brush);
        }

        let w = self.width as i32;
        let h = self.height as i32;
        let pixels = self.pixels_mut();
        for y in y0.max(0)..y1.min(h) {
            for x in x0.max(0)..x1.min(w) {
                let idx = ((y * w + x) * 4) as usize;
                if pixels[idx + 3] == 0 && (pixels[idx] | pixels[idx + 1] | pixels[idx + 2]) != 0 {
                    pixels[idx + 3] = 255;
                }
            }
        }
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.dib);
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct LayeredWindow {
    hwnd: HWND,
    surface: Option<DibSurface>,
}

impl LayeredWindow {
    pub fn new(clickable: bool) -> Result<Self, String> {
        unsafe {
            DisableProcessWindowsGhosting();
            let hinst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
            let class_name = w!("CatCursorRsLayer");
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wc);

            let mut ex_style =
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            if !clickable {
                ex_style |= WS_EX_TRANSPARENT;
            }

            let hwnd = CreateWindowExW(
                ex_style,
                class_name,
                w!("Cat Cursor Layer"),
                WS_POPUP,
                0,
                0,
                8,
                8,
                None,
                None,
                hinst,
                None,
            )
            .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

            Ok(Self {
                hwnd,
                surface: None,
            })
        }
    }

    pub fn surface_mut(&mut self, width: u32, height: u32) -> Result<&mut DibSurface, String> {
        let recreate = self
            .surface
            .as_ref()
            .is_none_or(|s| s.width != width || s.height != height);
        if recreate {
            self.surface = Some(DibSurface::new(width, height)?);
        }
        Ok(self.surface.as_mut().unwrap())
    }

    pub fn present(&self, x: i32, y: i32, alpha: f64) {
        let Some(s) = &self.surface else { return };
        unsafe {
            let pt_dst = POINT { x, y };
            let pt_src = POINT { x: 0, y: 0 };
            let size = SIZE {
                cx: s.width as i32,
                cy: s.height as i32,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = GdiFlush();
            if let Err(err) = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&pt_dst),
                Some(&size),
                s.dc,
                Some(&pt_src),
                None,
                Some(&blend),
                ULW_ALPHA,
            ) {
                let path = std::env::temp_dir().join("catcursor-error.txt");
                let _ = std::fs::write(path, format!("UpdateLayeredWindow failed: {err:?}\n"));
                let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
                if (ex & WS_EX_LAYERED.0) == 0 {
                    let _ = SetWindowLongW(
                        self.hwnd,
                        GWL_EXSTYLE,
                        (ex | WS_EX_LAYERED.0) as i32,
                    );
                }
                let _ = UpdateLayeredWindow(
                    self.hwnd,
                    None,
                    Some(&pt_dst),
                    Some(&size),
                    s.dc,
                    Some(&pt_src),
                    None,
                    Some(&blend),
                    ULW_ALPHA,
                );
            }
        }
    }

    pub fn show(&self, on: bool) {
        unsafe {
            let _ = ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }

    pub fn raise(&self) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOREDRAW | SWP_NOSENDCHANGING,
            );
        }
    }

    pub fn set_show_in_screenshots(&self, show: bool) {
        unsafe {
            let affinity = if show {
                WDA_NONE
            } else {
                WDA_EXCLUDEFROMCAPTURE
            };
            let _ = SetWindowDisplayAffinity(self.hwnd, affinity);
        }
    }
}

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let _ = ValidateRect(hwnd, None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
