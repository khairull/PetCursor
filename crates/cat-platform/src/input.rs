use std::cell::RefCell;
use std::rc::Rc;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RegisterRawInputDevices,
};
use windows::Win32::UI::Shell::{QUNS_BUSY, SHQueryUserNotificationState};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, GetMonitorInfoW};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSORINFO, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorInfo,
    GetCursorPos, GetForegroundWindow, GetMessageTime, GetSystemMetrics, GetWindowRect, HCURSOR,
    HWND_MESSAGE, IDC_IBEAM, IsIconic, IsZoomed, LoadCursorW, MSG, PM_REMOVE, PeekMessageW,
    RegisterClassW, SM_SWAPBUTTON, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT,
    WNDCLASSW,
};
use windows::core::w;

#[derive(Debug, Default, Clone, Copy)]
struct RawCounters {
    left: i32,
    right: i32,
    other: i32,
    events: i32,
    scroll: f64,
}

pub struct RawInputEars {
    hwnd: HWND,
    counters: Rc<RefCell<RawCounters>>,
}

impl RawInputEars {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let hinst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
            let class_name = w!("CatCursorRsEars");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(ears_wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                w!("Cat Cursor Ears"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                None,
                hinst,
                None,
            )
            .map_err(|e| format!("CreateWindowExW ears failed: {e}"))?;

            let counters = Rc::new(RefCell::new(RawCounters::default()));
            let raw = Box::into_raw(Box::new(Rc::clone(&counters)));
            windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                raw as isize,
            );

            let rid = [RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: 2, // Mouse only (never keyboard)
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            }];
            RegisterRawInputDevices(&rid, std::mem::size_of::<RAWINPUTDEVICE>() as u32)
                .map_err(|e| format!("RegisterRawInputDevices failed: {e}"))?;

            Ok(Self { hwnd, counters })
        }
    }

    pub fn take(&self) -> (i32, i32, i32, i32, f64) {
        let mut c = self.counters.borrow_mut();
        let out = (c.left, c.right, c.other, c.events, c.scroll);
        *c = RawCounters::default();
        out
    }
}

impl Drop for RawInputEars {
    fn drop(&mut self) {
        unsafe {
            let ptr = windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
                self.hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                0,
            ) as *mut Rc<RefCell<RawCounters>>;
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn ears_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        unsafe {
            let ptr = windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
            ) as *const Rc<RefCell<RawCounters>>;
            if !ptr.is_null() {
                let mut size = 0u32;
                let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
                let _ = GetRawInputData(
                    HRAWINPUT(lparam.0 as _),
                    RID_INPUT,
                    None,
                    &mut size,
                    header_size,
                );
                if size > 0 && size <= 256 {
                    let mut buf = [0u8; 256];
                    if GetRawInputData(
                        HRAWINPUT(lparam.0 as _),
                        RID_INPUT,
                        Some(buf.as_mut_ptr().cast()),
                        &mut size,
                        header_size,
                    ) > 0
                    {
                        let raw = &*(buf.as_ptr().cast::<RAWINPUT>());
                        if raw.header.dwType == 0 {
                            let mouse = raw.data.mouse;
                            let flags = mouse.Anonymous.Anonymous.usButtonFlags;
                            let wheel = mouse.Anonymous.Anonymous.usButtonData as i16;
                            let mut c = (*ptr).borrow_mut();
                            c.events += 1;
                            if (flags & 0x0001) != 0 {
                                c.left += 1;
                            }
                            if (flags & 0x0004) != 0 {
                                c.right += 1;
                            }
                            if (flags & 0x0010) != 0 {
                                c.other += 1;
                            }
                            if (flags & 0x0C00) != 0 {
                                c.scroll += (wheel as f64) / 120.0 * 6.0;
                            }
                        }
                    }
                }
            }
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

pub fn pump_thread_messages() {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SystemState {
    pub cursor_pos: (i32, i32),
    pub left_down: bool,
    pub right_down: bool,
    pub other_down: bool,
    pub swapped: bool,
    pub busy: bool,
    pub is_ibeam: bool,
    pub fullscreen_away: bool,
    pub last_input_tick: u32,
}

impl Default for SystemState {
    fn default() -> Self {
        Self {
            cursor_pos: (0, 0),
            left_down: false,
            right_down: false,
            other_down: false,
            swapped: false,
            busy: false,
            is_ibeam: false,
            fullscreen_away: false,
            last_input_tick: unsafe { GetTickCount() },
        }
    }
}

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub fn poll_system_state(prev: SystemState, check_slow: bool) -> SystemState {
    unsafe {
        let mut pt = POINT {
            x: prev.cursor_pos.0,
            y: prev.cursor_pos.1,
        };
        let _ = GetCursorPos(&mut pt);

        let swapped = if check_slow {
            GetSystemMetrics(SM_SWAPBUTTON) != 0
        } else {
            prev.swapped
        };

        let left_down = key_down(if swapped { 2 } else { 1 });
        let right_down = key_down(if swapped { 1 } else { 2 });
        let other_down = key_down(4);

        let mut busy = prev.busy;
        let mut is_ibeam = prev.is_ibeam;
        let mut fullscreen_away = prev.fullscreen_away;
        if check_slow {
            let mut ci = CURSORINFO {
                cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                ..Default::default()
            };
            if GetCursorInfo(&mut ci).is_ok() {
                let wait = LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_WAIT)
                    .unwrap_or(HCURSOR::default());
                let app_start =
                    LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_APPSTARTING)
                        .unwrap_or(HCURSOR::default());
                let ibeam = LoadCursorW(None, IDC_IBEAM).unwrap_or(HCURSOR::default());
                busy = ci.hCursor == wait || ci.hCursor == app_start;
                is_ibeam = ci.hCursor == ibeam;
            }
            if let Ok(state) = SHQueryUserNotificationState() {
                fullscreen_away = state == QUNS_BUSY;
            }
        }

        let mut li = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let _ = GetLastInputInfo(&mut li);
        let _ = GetMessageTime();

        SystemState {
            cursor_pos: (pt.x, pt.y),
            left_down,
            right_down,
            other_down,
            swapped,
            busy,
            is_ibeam,
            fullscreen_away,
            last_input_tick: li.dwTime,
        }
    }
}

/// Returns a safe corner spot (y-UP logical points) on the current monitor's work area
/// away from the typing cursor, so the pet can play without blocking text.
pub fn safe_corner_spot(cursor_x: i32, cursor_y: i32, scale: f64) -> (f64, f64) {
    unsafe {
        let mon = MonitorFromPoint(POINT { x: cursor_x, y: cursor_y }, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut mi).as_bool() {
            let w = mi.rcWork;
            let margin_x = (110.0 * scale) as i32;
            let margin_y = (16.0 * scale) as i32;
            let right_x = w.right - margin_x;
            let left_x = w.left + margin_x;
            let x = if (cursor_x - right_x).abs() < (260.0 * scale) as i32
                && cursor_y > w.bottom - (260.0 * scale) as i32
            {
                left_x
            } else {
                right_x
            };
            let y = w.bottom - margin_y;
            return (x as f64 / scale, -(y as f64) / scale);
        }
    }
    (400.0, -400.0)
}

/// Returns a y-UP logical coordinate if the cursor is near the top edge of the active window
/// so the pet can perch on top of it.
pub fn foreground_perch_y(cursor_x: i32, cursor_y: i32, scale: f64) -> Option<f64> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() || IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
            return None;
        }
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r).is_err() {
            return None;
        }
        if cursor_x >= r.left - 40
            && cursor_x <= r.right + 40
            && (cursor_y - r.top).abs() < (180.0 * scale) as i32
            && r.top > (60.0 * scale) as i32
        {
            Some(-(r.top as f64) / scale)
        } else {
            None
        }
    }
}
