use crate::style::BackgroundMode;
use gpui::{Image, ImageFormat, RenderImage, SvgRenderer};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
#[cfg(windows)]
use std::ffi::c_void;
use std::sync::Arc;

#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::{
        Dwm::{
            DWM_SYSTEMBACKDROP_TYPE, DWMNCRP_DISABLED, DWMNCRP_ENABLED, DWMSBT_NONE,
            DWMSBT_TRANSIENTWINDOW, DWMWA_BORDER_COLOR, DWMWA_CLOAK, DWMWA_COLOR_NONE,
            DWMWA_NCRENDERING_POLICY, DWMWA_SYSTEMBACKDROP_TYPE,
            DWMWA_TRANSITIONS_FORCEDISABLED, DWMWA_USE_IMMERSIVE_DARK_MODE,
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
            DwmExtendFrameIntoClientArea, DwmFlush, DwmSetWindowAttribute,
        },
        Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleBitmap, CreateCompatibleDC,
            DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, GetMonitorInfoW, HALFTONE,
            HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY,
            MONITORINFO, MonitorFromPoint, MonitorFromWindow, ReleaseDC, SRCCOPY, SelectObject,
            SetStretchBltMode, StretchBlt,
        },
    },
    System::{
        LibraryLoader::{GetModuleHandleA, GetProcAddress},
        Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
        Threading::{
            AttachThreadInput, GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId,
            SetProcessWorkingSetSize,
        },
    },
    UI::{
        Controls::{
            MARGINS, SetWindowThemeAttribute, WTA_NONCLIENT, WTA_OPTIONS, WTNCA_NODRAWCAPTION,
            WTNCA_NODRAWICON, WTNCA_NOMIRRORHELP, WTNCA_NOSYSMENU,
        },
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
            KEYEVENTF_KEYUP, ReleaseCapture, SendInput, SetActiveWindow, SetFocus, VK_LWIN,
            VK_MENU, VK_RWIN,
        },
        WindowsAndMessaging::{
            BeginDeferWindowPos, BringWindowToTop, CallWindowProcW, DefWindowProcW,
            DeferWindowPos, EndDeferWindowPos, FindWindowExW, GWL_EXSTYLE, GWL_STYLE,
            GWLP_HWNDPARENT, GWLP_WNDPROC, GetClientRect, GetCursorPos, GetForegroundWindow,
            GetPropW, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect,
            GetWindowThreadProcessId, HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, HTCAPTION,
            IsWindowVisible, MA_NOACTIVATE, PostMessageW, RemovePropW, SM_CXSCREEN, SM_CYSCREEN,
            SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
            SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetForegroundWindow, SetPropW,
            SetWindowLongPtrW, SetWindowPos, ShowWindow, ShowWindowAsync, WM_MOUSEACTIVATE,
            WM_NCACTIVATE, WM_NCDESTROY, WM_NCLBUTTONDOWN, WNDPROC, WS_EX_APPWINDOW,
            WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU,
        },
    },
};

// DWMWA_COLOR_DEFAULT = 0xFFFFFFFF restores the default Windows 11 1px system border
#[cfg(windows)]
const DWMWA_COLOR_DEFAULT: u32 = 0xFFFFFFFF;

#[cfg(windows)]
const PROP_ORIG_WNDPROC: &[u16] = &[
    b'G' as u16, b'p' as u16, b'u' as u16, b'i' as u16, b'G' as u16, b'l' as u16, b'a' as u16,
    b's' as u16, b's' as u16, b'O' as u16, b'r' as u16, b'i' as u16, b'g' as u16, b'W' as u16,
    b'n' as u16, b'd' as u16, b'P' as u16, b'r' as u16, b'o' as u16, b'c' as u16, 0,
];

#[cfg(windows)]
const PROP_KEEP_ACTIVE: &[u16] = &[
    b'G' as u16, b'p' as u16, b'u' as u16, b'i' as u16, b'G' as u16, b'l' as u16, b'a' as u16,
    b's' as u16, b's' as u16, b'K' as u16, b'e' as u16, b'e' as u16, b'p' as u16, b'A' as u16,
    b'c' as u16, b't' as u16, b'i' as u16, b'v' as u16, b'e' as u16, 0,
];

#[cfg(windows)]
const PROP_NO_ACTIVATE: &[u16] = &[
    b'G' as u16, b'p' as u16, b'u' as u16, b'i' as u16, b'G' as u16, b'l' as u16, b'a' as u16,
    b's' as u16, b's' as u16, b'N' as u16, b'o' as u16, b'A' as u16, b'c' as u16, b't' as u16,
    b'i' as u16, b'v' as u16, b'a' as u16, b't' as u16, b'e' as u16, 0,
];

#[cfg(windows)]
#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[cfg(windows)]
#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

#[cfg(windows)]
unsafe fn clear_legacy_composition_attribute(hwnd: HWND) {
    unsafe {
        type SetWindowCompositionAttributeFn =
            unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32;
        let user32 = GetModuleHandleA(c"user32.dll".as_ptr() as *const u8);
        if user32.is_null() {
            return;
        }
        let Some(proc_ptr) = GetProcAddress(user32, c"SetWindowCompositionAttribute".as_ptr() as *const u8)
        else {
            return;
        };
        let set_attr: SetWindowCompositionAttributeFn = std::mem::transmute(proc_ptr);
        let mut accent = AccentPolicy {
            accent_state: 0, // ACCENT_DISABLED
            accent_flags: 0,
            gradient_color: 0,
            animation_id: 0,
        };
        let mut data = WindowCompositionAttribData {
            attrib: 0x13, // WCA_ACCENT_POLICY
            pv_data: &mut accent as *mut AccentPolicy as *mut c_void,
            cb_data: std::mem::size_of::<AccentPolicy>(),
        };
        let _ = set_attr(hwnd, &mut data);
    }
}

#[cfg(windows)]
unsafe extern "system" fn glass_ncactivate_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let orig = GetPropW(hwnd, PROP_ORIG_WNDPROC.as_ptr()) as isize;
        if orig == 0 {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let prev: WNDPROC = Some(std::mem::transmute::<
            isize,
            unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
        >(orig));

        if msg == WM_NCDESTROY {
            let _ = RemovePropW(hwnd, PROP_KEEP_ACTIVE.as_ptr());
            let _ = RemovePropW(hwnd, PROP_NO_ACTIVATE.as_ptr());
            let _ = RemovePropW(hwnd, PROP_ORIG_WNDPROC.as_ptr());
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, orig);
            return CallWindowProcW(prev, hwnd, msg, wparam, lparam);
        }

        if msg == WM_MOUSEACTIVATE && !GetPropW(hwnd, PROP_NO_ACTIVATE.as_ptr()).is_null() {
            return MA_NOACTIVATE as LRESULT;
        }

        if msg == WM_NCACTIVATE && !GetPropW(hwnd, PROP_KEEP_ACTIVE.as_ptr()).is_null() {
            if wparam == 0 {
                return CallWindowProcW(prev, hwnd, msg, 1, -1);
            }
            return CallWindowProcW(prev, hwnd, msg, 1, lparam);
        }

        CallWindowProcW(prev, hwnd, msg, wparam, lparam)
    }
}

#[cfg(windows)]
unsafe fn set_always_active_backdrop(hwnd: HWND, enabled: bool) {
    unsafe {
        if enabled {
            if GetPropW(hwnd, PROP_ORIG_WNDPROC.as_ptr()).is_null() {
                let cur = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
                let hook_ptr = glass_ncactivate_wndproc as *const () as isize;
                if cur != 0 && cur != hook_ptr {
                    let _ = SetPropW(hwnd, PROP_ORIG_WNDPROC.as_ptr(), cur as HANDLE);
                    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, hook_ptr);
                }
            }
            let _ = SetPropW(hwnd, PROP_KEEP_ACTIVE.as_ptr(), 1usize as HANDLE);
        } else {
            let _ = RemovePropW(hwnd, PROP_KEEP_ACTIVE.as_ptr());
        }
    }
}

pub fn extract_hwnd(window: &(impl HasWindowHandle + ?Sized)) -> Option<isize> {
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        _ => None,
    }
}

/// Queries the Windows Registry (`HKCU\...\Personalize\AppsUseLightTheme`) to detect Windows Light vs Dark mode.
pub fn is_windows_light_theme() -> bool {
    #[cfg(windows)]
    unsafe {
        let subkey: Vec<u16> =
            "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
                .encode_utf16()
                .collect();
        let value_name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
        let mut data: u32 = 0;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut data as *mut u32 as *mut c_void,
            &mut size,
        );
        if status == 0 {
            return data != 0;
        }
    }
    false
}

#[cfg(windows)]
const CAPTION_CONTROLS_STRIP_MASK: isize = (WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as isize;

/// Returns `true` if Windows caption control style bits (`WS_SYSMENU`, `WS_MINIMIZEBOX`, `WS_MAXIMIZEBOX`)
/// are currently present on the HWND and need to be stripped again.
pub fn needs_caption_suppression(hwnd_raw: Option<isize>) -> bool {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            return (style & CAPTION_CONTROLS_STRIP_MASK) != 0;
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    false
}

/// Suppresses the Windows caption bar, icon, and Minimize/Maximize/Close buttons on the HWND.
/// Returns `true` if `GWL_STYLE` was modified.
#[cfg(windows)]
unsafe fn suppress_window_caption_controls(hwnd: HWND) -> bool {
    unsafe {
        let flags = WTNCA_NODRAWCAPTION | WTNCA_NODRAWICON | WTNCA_NOSYSMENU | WTNCA_NOMIRRORHELP;
        let opts = WTA_OPTIONS {
            dwFlags: flags,
            dwMask: flags,
        };
        let _ = SetWindowThemeAttribute(
            hwnd,
            WTA_NONCLIENT,
            &opts as *const WTA_OPTIONS as *const c_void,
            std::mem::size_of::<WTA_OPTIONS>() as u32,
        );

        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let new_style = style & !CAPTION_CONTROLS_STRIP_MASK;
        if new_style != style {
            SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
            return true;
        }
        false
    }
}

/// Applies/removes Windows 11 Frosted Glass Acrylic blur on a DirectComposition GPUI window.
pub fn sync_window_blur(hwnd_raw: Option<isize>, mode: BackgroundMode, is_light: bool) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let stripped_style = suppress_window_caption_controls(hwnd);

            let dark_mode: u32 = if is_light { 0 } else { 1 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &dark_mode as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );

            // Clear legacy SetWindowCompositionAttribute set by GPUI's WindowBackgroundAppearance::Transparent
            // so Windows 11 DWMWA_SYSTEMBACKDROP_TYPE (TransientWindow Acrylic) takes precedence cleanly.
            clear_legacy_composition_attribute(hwnd);

            let border_color: u32 = match mode {
                BackgroundMode::FrostedGlass => {
                    set_always_active_backdrop(hwnd, true);

                    let nc_policy: u32 = DWMNCRP_ENABLED as u32;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_NCRENDERING_POLICY as u32,
                        &nc_policy as *const u32 as *const _,
                        std::mem::size_of::<u32>() as u32,
                    );

                    let margins = MARGINS {
                        cxLeftWidth: -1,
                        cxRightWidth: -1,
                        cyTopHeight: -1,
                        cyBottomHeight: -1,
                    };
                    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

                    let corner_pref: u32 = DWMWCP_ROUND as u32;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                        &corner_pref as *const u32 as *const _,
                        std::mem::size_of::<u32>() as u32,
                    );

                    let backdrop_acrylic: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_SYSTEMBACKDROP_TYPE as u32,
                        &backdrop_acrylic as *const _ as *const _,
                        std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
                    );
                    DWMWA_COLOR_DEFAULT
                }
                BackgroundMode::Transparent => {
                    set_always_active_backdrop(hwnd, false);

                    let nc_policy: u32 = DWMNCRP_DISABLED as u32;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_NCRENDERING_POLICY as u32,
                        &nc_policy as *const u32 as *const _,
                        std::mem::size_of::<u32>() as u32,
                    );

                    let backdrop_none: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_NONE;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_SYSTEMBACKDROP_TYPE as u32,
                        &backdrop_none as *const _ as *const _,
                        std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
                    );

                    let zero_margins = MARGINS {
                        cxLeftWidth: 0,
                        cxRightWidth: 0,
                        cyTopHeight: 0,
                        cyBottomHeight: 0,
                    };
                    let _ = DwmExtendFrameIntoClientArea(hwnd, &zero_margins);

                    let corner_pref: u32 = DWMWCP_DONOTROUND as u32;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                        &corner_pref as *const u32 as *const _,
                        std::mem::size_of::<u32>() as u32,
                    );
                    DWMWA_COLOR_NONE
                }
            };

            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR as u32,
                &border_color as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );

            if stripped_style {
                let _ = SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }

            if mode == BackgroundMode::FrostedGlass {
                let _ = DefWindowProcW(hwnd, WM_NCACTIVATE, 1, 0);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, mode, is_light);
}

/// Sets the native Windows 11 DWM 1px border color (`Some([r, g, b])`) or restores the OS default (`None`).
pub fn set_window_border_color(hwnd_raw: Option<isize>, rgb: Option<[u8; 3]>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let color: u32 = match rgb {
            Some([r, g, b]) => u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16),
            None => DWMWA_COLOR_DEFAULT,
        };
        unsafe {
            let _ = DwmSetWindowAttribute(
                raw as HWND,
                DWMWA_BORDER_COLOR as u32,
                &color as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, rgb);
}

/// Resizes the window to the exact physical dimensions `(width_px, height_px)` without moving its top-left corner.
pub fn resize_window_px(hwnd_raw: Option<isize>, width_px: i32, height_px: i32) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                width_px,
                height_px,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, width_px, height_px);
}

/// Reads the current physical screen position `(left, top)` of the window directly via Win32 `GetWindowRect`.
pub fn get_window_pos_px(hwnd_raw: Option<isize>) -> Option<[i32; 2]> {
    get_window_rect_px(hwnd_raw).map(|r| [r[0], r[1]])
}

/// Reads the physical screen bounds `[left, top, right, bottom]` of the window via Win32 `GetWindowRect`.
pub fn get_window_rect_px(hwnd_raw: Option<isize>) -> Option<[i32; 4]> {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(hwnd, &mut rect) != 0 && rect.left > -15000 && rect.top > -15000 {
                return Some([rect.left, rect.top, rect.right, rect.bottom]);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    None
}

/// Returns `[extra_w, extra_h]` physical pixels added by the Win32 non-client window frame
/// (`GetWindowRect` minus `GetClientRect`), so callers can size outer bounds to obtain an exact client area.
pub fn get_window_frame_overhead_px(hwnd_raw: Option<isize>) -> [i32; 2] {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let mut wr = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let mut cr = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(hwnd, &mut wr) != 0 && GetClientRect(hwnd, &mut cr) != 0 {
                return [
                    ((wr.right - wr.left) - (cr.right - cr.left)).max(0),
                    ((wr.bottom - wr.top) - (cr.bottom - cr.top)).max(0),
                ];
            }
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    [0, 0]
}

/// Checks if a given physical screen position `(x, y)` is visible on any connected monitor.
pub fn is_pos_on_any_monitor(x: i32, y: i32, width_px: i32, height_px: i32) -> bool {
    #[cfg(windows)]
    unsafe {
        let check_pt = POINT {
            x: x + (width_px / 2).max(40),
            y: y + (height_px / 2).max(40),
        };
        let hmon = MonitorFromPoint(check_pt, MONITOR_DEFAULTTONULL);
        !hmon.is_null()
    }
    #[cfg(not(windows))]
    {
        let _ = (x, y, width_px, height_px);
        true
    }
}

/// Returns the centered physical `(x, y)` coordinates on the primary monitor.
pub fn primary_monitor_center_pos_px(width_px: i32, height_px: i32) -> [i32; 2] {
    #[cfg(windows)]
    unsafe {
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        if screen_w > width_px && screen_h > height_px {
            return [
                (screen_w - width_px) / 2,
                ((screen_h - height_px) as f32 * 0.35) as i32,
            ];
        }
    }
    #[cfg(not(windows))]
    let _ = (width_px, height_px);
    [240, 180]
}

/// Moves the window to the exact physical screen coordinates `(x, y)`, or centers it on the primary monitor if off-screen.
pub fn set_window_pos_px_checked(
    hwnd_raw: Option<isize>,
    saved_pos: Option<[i32; 2]>,
    width_px: i32,
    height_px: i32,
) -> [i32; 2] {
    let target = match saved_pos {
        Some([x, y]) if is_pos_on_any_monitor(x, y, width_px, height_px) => [x, y],
        _ => primary_monitor_center_pos_px(width_px, height_px),
    };

    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                target[0],
                target[1],
                width_px,
                height_px,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;

    target
}

/// Brings the HWND to the foreground.
pub fn bring_hwnd_to_front(hwnd_raw: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
}

/// Returns the current physical screen cursor position `(x, y)`.
pub fn get_cursor_pos_px() -> Option<[i32; 2]> {
    #[cfg(windows)]
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            return Some([pt.x, pt.y]);
        }
    }
    None
}

/// Places a popup rectangle of `size` near `anchor` inside `[work_min, work_max]` with `margin`,
/// flipping across the anchor when it would overflow the right or bottom work-area edge.
pub fn clamp_rect_to_work_area(
    anchor: [i32; 2],
    size: [i32; 2],
    work_min: [i32; 2],
    work_max: [i32; 2],
    margin: i32,
) -> [i32; 2] {
    let place_axis = |pos: i32, len: i32, min_edge: i32, max_edge: i32| -> i32 {
        if pos + len + margin <= max_edge {
            pos.max(min_edge + margin)
        } else if pos - len >= min_edge + margin {
            pos - len
        } else {
            let lo = min_edge + margin;
            let hi = (max_edge - len - margin).max(lo);
            pos.clamp(lo, hi)
        }
    };

    [
        place_axis(anchor[0], size[0], work_min[0], work_max[0]),
        place_axis(anchor[1], size[1], work_min[1], work_max[1]),
    ]
}

/// Clamps a popup window position to the nearest monitor's work area in physical pixels.
pub fn clamp_popup_pos_to_monitor_px(
    anchor_px: [i32; 2],
    width_px: i32,
    height_px: i32,
) -> [i32; 2] {
    #[cfg(windows)]
    unsafe {
        let pt = POINT {
            x: anchor_px[0],
            y: anchor_px[1],
        };
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        if !hmon.is_null() {
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                rcWork: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut info) != 0 {
                return clamp_rect_to_work_area(
                    anchor_px,
                    [width_px, height_px],
                    [info.rcWork.left, info.rcWork.top],
                    [info.rcWork.right, info.rcWork.bottom],
                    6,
                );
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (width_px, height_px);
    anchor_px
}

/// Finds a top-level window belonging to the current process by its exact title.
pub fn find_own_window_by_title(title: &str) -> Option<isize> {
    #[cfg(windows)]
    unsafe {
        let wide_title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let current_pid = GetCurrentProcessId();
        let mut prev: HWND = std::ptr::null_mut();
        loop {
            let hwnd = FindWindowExW(
                std::ptr::null_mut(),
                prev,
                std::ptr::null(),
                wide_title.as_ptr(),
            );
            if hwnd.is_null() {
                break;
            }
            let mut pid: u32 = 0;
            let _ = GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == current_pid {
                return Some(hwnd as isize);
            }
            prev = hwnd;
        }
    }
    #[cfg(not(windows))]
    let _ = title;
    None
}

#[cfg(windows)]
unsafe fn monitor_rect_from_hmon_or_fallback(hmon: HMONITOR, full_monitor: bool) -> [i32; 4] {
    unsafe {
        if !hmon.is_null() {
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                rcWork: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut info) != 0 {
                let rect = if full_monitor {
                    info.rcMonitor
                } else {
                    info.rcWork
                };
                return [rect.left, rect.top, rect.right, rect.bottom];
            }
        }

        let screen_w = GetSystemMetrics(SM_CXSCREEN).max(800);
        let screen_h = GetSystemMetrics(SM_CYSCREEN).max(600);
        [0, 0, screen_w, screen_h]
    }
}

#[cfg(windows)]
unsafe fn work_area_from_hmon_or_fallback(hmon: HMONITOR) -> [i32; 4] {
    unsafe { monitor_rect_from_hmon_or_fallback(hmon, false) }
}

/// Returns `[left, top, right, bottom]` of the target monitor's work area in physical pixels.
pub fn get_monitor_work_area_for_hwnd(
    hwnd_raw: Option<isize>,
    fallback_pos_px: Option<[i32; 2]>,
) -> [i32; 4] {
    #[cfg(windows)]
    unsafe {
        let hmon = if let Some(raw) = hwnd_raw {
            MonitorFromWindow(raw as HWND, MONITOR_DEFAULTTONEAREST)
        } else if let Some([x, y]) = fallback_pos_px {
            MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
        };
        work_area_from_hmon_or_fallback(hmon)
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd_raw, fallback_pos_px);
        [0, 0, 1920, 1080]
    }
}

/// Returns `[left, top, right, bottom]` of the target monitor's full screen bounds in physical pixels.
pub fn get_monitor_full_rect_for_hwnd(
    hwnd_raw: Option<isize>,
    fallback_pos_px: Option<[i32; 2]>,
) -> [i32; 4] {
    #[cfg(windows)]
    unsafe {
        let hmon = if let Some(raw) = hwnd_raw {
            MonitorFromWindow(raw as HWND, MONITOR_DEFAULTTONEAREST)
        } else if let Some([x, y]) = fallback_pos_px {
            MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
        };
        monitor_rect_from_hmon_or_fallback(hmon, true)
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd_raw, fallback_pos_px);
        [0, 0, 1920, 1080]
    }
}

/// Returns `[left, top, right, bottom]` of the primary monitor's work area in physical pixels.
pub fn get_primary_monitor_work_area_px() -> [i32; 4] {
    #[cfg(windows)]
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        work_area_from_hmon_or_fallback(hmon)
    }
    #[cfg(not(windows))]
    [0, 0, 1920, 1080]
}

/// Returns `[left, top, right, bottom]` of the monitor containing the mouse cursor (falling back to
/// the foreground window's monitor, then the primary monitor) in physical pixels.
pub fn get_cursor_monitor_work_area_px() -> [i32; 4] {
    #[cfg(windows)]
    unsafe {
        let hmon = if let Some([cx, cy]) = get_cursor_pos_px() {
            MonitorFromPoint(POINT { x: cx, y: cy }, MONITOR_DEFAULTTONEAREST)
        } else {
            let fg = GetForegroundWindow();
            if !fg.is_null() {
                MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST)
            } else {
                MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
            }
        };
        work_area_from_hmon_or_fallback(hmon)
    }
    #[cfg(not(windows))]
    [0, 0, 1920, 1080]
}

/// Computes a centered `(pos_px, size_px)` overlay rectangle inside `work_rect` (`[left, top, right, bottom]`),
/// scaled by `width_ratio` and `height_ratio` and clamped between `min_size_px` and the available work area.
pub fn compute_overlay_rect_in_work_area(
    work_rect: [i32; 4],
    width_ratio: f32,
    height_ratio: f32,
    min_size_px: [i32; 2],
    margin_px: i32,
) -> ([i32; 2], [i32; 2]) {
    let [left, top, right, bottom] = work_rect;
    let work_w = (right - left).max(1);
    let work_h = (bottom - top).max(1);
    let max_w = (work_w - margin_px.max(0) * 2).max(200).min(work_w);
    let max_h = (work_h - margin_px.max(0) * 2).max(200).min(work_h);

    let desired_w = ((work_w as f32) * width_ratio).round() as i32;
    let desired_h = ((work_h as f32) * height_ratio).round() as i32;
    let size_w = desired_w.clamp(min_size_px[0].min(max_w), max_w);
    let size_h = desired_h.clamp(min_size_px[1].min(max_h), max_h);
    let size_px = [size_w, size_h];
    let pos_px = resolve_window_pos_in_work_area(None, size_px, work_rect);
    (pos_px, size_px)
}

/// Resolves a window position inside `work_rect` (`[left, top, right, bottom]`), restoring `saved_pos`
/// if its center lies within `work_rect` (clamped to stay inside), or centering inside `work_rect`.
pub fn resolve_window_pos_in_work_area(
    saved_pos: Option<[i32; 2]>,
    size: [i32; 2],
    work_rect: [i32; 4],
) -> [i32; 2] {
    let [left, top, right, bottom] = work_rect;
    let max_x = (right - size[0]).max(left);
    let max_y = (bottom - size[1]).max(top);

    if let Some([x, y]) = saved_pos {
        let cx = x + size[0] / 2;
        let cy = y + size[1] / 2;
        if cx >= left && cx < right && cy >= top && cy < bottom {
            return [x.clamp(left, max_x), y.clamp(top, max_y)];
        }
    }

    let x = (left + (right - left - size[0]) / 2).clamp(left, max_x);
    let y = (top + (bottom - top - size[1]) / 2).clamp(top, max_y);
    [x, y]
}

/// Disables Windows DWM open/close/restore transitions for a frameless window
/// while keeping normal taskbar and Alt-Tab visibility.
pub fn configure_frameless_window(hwnd_raw: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let disable_transitions: u32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TRANSITIONS_FORCEDISABLED as u32,
                &disable_transitions as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
}

/// Disables Windows DWM open/close/restore transitions for the frameless Settings window.
pub fn configure_settings_window(hwnd_raw: Option<isize>) {
    configure_frameless_window(hwnd_raw);
}

/// Disables Windows DWM open/close/restore transitions and configures tool-window extended style
/// so a tray-only or popup window never shows on the taskbar or Alt-Tab switcher.
pub fn configure_tray_only_window(hwnd_raw: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let disable_transitions: u32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TRANSITIONS_FORCEDISABLED as u32,
                &disable_transitions as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );

            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex_style = (ex_style | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize);
            if new_ex_style != ex_style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
                let _ = SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
}

/// Disables Windows DWM open/close/restore transitions and configures tool-window extended style for popups.
pub fn configure_popup_window(hwnd_raw: Option<isize>) {
    configure_tray_only_window(hwnd_raw);
}

/// Configures a non-activating floating overlay window (owned by `owner_hwnd`) that handles
/// clicks without stealing focus from the owner window.
pub fn configure_no_activate_overlay_window(hwnd_raw: Option<isize>, owner_hwnd: Option<isize>) {
    configure_tray_only_window(hwnd_raw);
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            if GetPropW(hwnd, PROP_ORIG_WNDPROC.as_ptr()).is_null() {
                let cur = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
                let hook_ptr = glass_ncactivate_wndproc as *const () as isize;
                if cur != 0 && cur != hook_ptr {
                    let _ = SetPropW(hwnd, PROP_ORIG_WNDPROC.as_ptr(), cur as HANDLE);
                    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, hook_ptr);
                }
            }
            let _ = SetPropW(hwnd, PROP_NO_ACTIVATE.as_ptr(), 1usize as HANDLE);

            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex_style = (ex_style | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize)
                & !(WS_EX_APPWINDOW as isize);
            if new_ex_style != ex_style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
            }
            if let Some(owner) = owner_hwnd {
                SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner);
            }
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, owner_hwnd);
}

/// Shows and positions a non-activating floating overlay window in physical screen pixels.
pub fn show_overlay_window_px_no_activate(
    hwnd_raw: Option<isize>,
    pos_px: [i32; 2],
    size_px: [i32; 2],
    always_on_top: bool,
) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        let insert_after = if always_on_top { HWND_TOPMOST } else { HWND_TOP };
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                insert_after,
                pos_px[0],
                pos_px[1],
                size_px[0].max(1),
                size_px[1].max(1),
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, pos_px, size_px, always_on_top);
}

/// Starts a native Win32 caption-bar drag move on `hwnd_raw` from the current cursor position.
pub fn begin_window_move_drag(hwnd_raw: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let _ = ReleaseCapture();
            let mut pt = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut pt) != 0 {
                let lparam = (((pt.y as u16) as usize) << 16) | ((pt.x as u16) as usize);
                let _ = PostMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as WPARAM, lparam as LPARAM);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
}

/// Positions a native topmost popup window at exact physical screen coordinates.
pub fn position_popup_window_px(
    hwnd_raw: Option<isize>,
    x_px: i32,
    y_px: i32,
    width_px: i32,
    height_px: i32,
    show: bool,
) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let flags = if show { SWP_SHOWWINDOW } else { SWP_NOACTIVATE };
            let _ = SetWindowPos(hwnd, HWND_TOPMOST, x_px, y_px, width_px, height_px, flags);
            if show {
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, x_px, y_px, width_px, height_px, show);
}

/// Hides a native popup window cleanly.
pub fn hide_popup_window(hwnd_raw: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
}

/// Hides a native window to the background / system tray (`SW_HIDE`).
pub fn hide_window(hwnd_raw: Option<isize>) {
    hide_popup_window(hwnd_raw);
}

/// Cloaks or uncloaks a window via `DWMWA_CLOAK` so position/size transitions can settle while hidden from view.
pub fn set_window_cloaked(hwnd_raw: Option<isize>, cloaked: bool) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let cloak: u32 = u32::from(cloaked);
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CLOAK as u32,
                &cloak as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, cloaked);
}

/// Reveals a hidden window without DWM visual flash (cloaked) so its event loop can flush pending commands.
pub fn wake_cloaked_window(hwnd_raw: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        set_window_cloaked(Some(raw), true);
        unsafe {
            let _ = ShowWindowAsync(raw as HWND, SW_SHOWNOACTIVATE);
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
}

/// Repositions and resizes a window at physical screen coordinates without changing Z-order or activating.
pub fn position_window_px_no_activate(hwnd_raw: Option<isize>, pos_px: [i32; 2], size_px: [i32; 2]) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        unsafe {
            let _ = SetWindowPos(
                raw as HWND,
                std::ptr::null_mut(),
                pos_px[0],
                pos_px[1],
                size_px[0],
                size_px[1],
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, pos_px, size_px);
}

/// Atomically moves multiple native windows to physical `(x, y)` positions in a single DWM frame
/// using `BeginDeferWindowPos` / `DeferWindowPos` / `EndDeferWindowPos`.
pub fn batch_move_windows_px(moves: &[(isize, [i32; 2])]) {
    #[cfg(windows)]
    unsafe {
        if moves.is_empty() {
            return;
        }
        let mut hdwp = BeginDeferWindowPos(moves.len() as i32);
        if !hdwp.is_null() {
            for &(raw, [x, y]) in moves {
                hdwp = DeferWindowPos(
                    hdwp,
                    raw as HWND,
                    std::ptr::null_mut(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if hdwp.is_null() {
                    break;
                }
            }
            if !hdwp.is_null() && EndDeferWindowPos(hdwp) != 0 {
                return;
            }
        }
        for &(raw, [x, y]) in moves {
            let _ = SetWindowPos(
                raw as HWND,
                std::ptr::null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = moves;
}

/// Stacks native windows in exact top-to-bottom Z-order without moving, resizing, or activating them.
pub fn stack_windows_z_order(ordered_top_to_bottom: &[isize], always_on_top: bool) {
    #[cfg(windows)]
    unsafe {
        if ordered_top_to_bottom.is_empty() {
            return;
        }
        let top_anchor = if always_on_top {
            HWND_TOPMOST
        } else {
            HWND_TOP
        };
        let mut hdwp = BeginDeferWindowPos(ordered_top_to_bottom.len() as i32);
        if !hdwp.is_null() {
            for (idx, &raw) in ordered_top_to_bottom.iter().enumerate() {
                let insert_after = if idx == 0 {
                    top_anchor
                } else {
                    ordered_top_to_bottom[idx - 1] as HWND
                };
                hdwp = DeferWindowPos(
                    hdwp,
                    raw as HWND,
                    insert_after,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                if hdwp.is_null() {
                    break;
                }
            }
            if !hdwp.is_null() && EndDeferWindowPos(hdwp) != 0 {
                return;
            }
        }
        for (idx, &raw) in ordered_top_to_bottom.iter().enumerate() {
            let insert_after = if idx == 0 {
                top_anchor
            } else {
                ordered_top_to_bottom[idx - 1] as HWND
            };
            let _ = SetWindowPos(
                raw as HWND,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (ordered_top_to_bottom, always_on_top);
}

#[cfg(windows)]
unsafe fn activate_hwnd_direct(hwnd: HWND) -> bool {
    unsafe {
        let _ = BringWindowToTop(hwnd);
        let ok = SetForegroundWindow(hwnd) != 0 && GetForegroundWindow() == hwnd;
        if ok {
            let _ = SetActiveWindow(hwnd);
            let _ = SetFocus(hwnd);
        }
        ok
    }
}

#[cfg(windows)]
unsafe fn send_alt_key_event(flags: u32) {
    unsafe {
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_MENU,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let _ = SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(windows)]
unsafe fn force_foreground_hwnd(hwnd: HWND) -> bool {
    unsafe {
        if activate_hwnd_direct(hwnd) {
            return true;
        }

        let fg = GetForegroundWindow();
        let cur_tid = GetCurrentThreadId();
        let fg_tid = if !fg.is_null() && fg != hwnd {
            GetWindowThreadProcessId(fg, std::ptr::null_mut())
        } else {
            0
        };
        let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, 1) != 0;
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetActiveWindow(hwnd);
        let _ = SetFocus(hwnd);
        if attached {
            let _ = AttachThreadInput(cur_tid, fg_tid, 0);
        }
        if GetForegroundWindow() == hwnd {
            return true;
        }

        let alt_physically_down = GetAsyncKeyState(VK_MENU as i32) < 0;
        if !alt_physically_down {
            send_alt_key_event(KEYEVENTF_EXTENDEDKEY);
        }
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetActiveWindow(hwnd);
        let _ = SetFocus(hwnd);
        if !alt_physically_down {
            send_alt_key_event(KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP);
        }

        GetForegroundWindow() == hwnd
    }
}

#[cfg(windows)]
unsafe fn show_and_order_hwnd(hwnd: HWND, always_on_top: bool) -> bool {
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
        if !always_on_top {
            let _ = SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        force_foreground_hwnd(hwnd)
    }
}

#[cfg(windows)]
unsafe fn reveal_and_focus_hwnd(hwnd: HWND, always_on_top: bool) {
    unsafe {
        let _ = show_and_order_hwnd(hwnd, always_on_top);
        let _ = DwmFlush();
        let cloak: u32 = 0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CLOAK as u32,
            &cloak as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

/// Flushes DWM composition so pending backdrop/surface updates complete before uncloaking.
pub fn flush_dwm() {
    #[cfg(windows)]
    unsafe {
        let _ = DwmFlush();
    }
}

/// Attempts to bring `hwnd_raw` to the foreground and focus it.
pub fn focus_window(hwnd_raw: Option<isize>) -> bool {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        return unsafe { force_foreground_hwnd(raw as HWND) };
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    false
}

/// Positions, shows, sets Z-order, and focuses a window while keeping `DWMWA_CLOAK` enabled
/// so the caller can render/sync DWM Acrylic before uncloaking cleanly.
pub fn prepare_window_cloaked_at_px(
    hwnd_raw: Option<isize>,
    pos_px: [i32; 2],
    size_px: [i32; 2],
    always_on_top: bool,
) -> bool {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        set_window_cloaked(Some(raw), true);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                pos_px[0],
                pos_px[1],
                size_px[0],
                size_px[1],
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            return show_and_order_hwnd(hwnd, always_on_top);
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, pos_px, size_px, always_on_top);
    false
}

/// Shows a hidden or background window and focuses it without `SW_RESTORE` transition animations.
pub fn show_window_to_front(hwnd_raw: Option<isize>, always_on_top: bool) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        unsafe {
            reveal_and_focus_hwnd(raw as HWND, always_on_top);
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, always_on_top);
}

/// Positions, shows, and focuses a window at exact physical screen coordinates without `SW_RESTORE` transitions.
pub fn show_window_at_px(
    hwnd_raw: Option<isize>,
    pos_px: [i32; 2],
    size_px: [i32; 2],
    always_on_top: bool,
) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                pos_px[0],
                pos_px[1],
                size_px[0],
                size_px[1],
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            reveal_and_focus_hwnd(hwnd, always_on_top);
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, pos_px, size_px, always_on_top);
}

/// Synchronously sets or clears the native Win32 topmost (`WS_EX_TOPMOST`) Z-order on the HWND.
pub fn set_window_always_on_top(hwnd_raw: Option<isize>, always_on_top: bool) {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        let hwnd = raw as HWND;
        let insert_after = if always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (hwnd_raw, always_on_top);
}

/// Returns `true` when the native window currently has `WS_VISIBLE` set.
pub fn is_window_visible(hwnd_raw: Option<isize>) -> bool {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        unsafe {
            return IsWindowVisible(raw as HWND) != 0;
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    false
}

/// Returns the current OS foreground window handle (`HWND` as `isize`), if any.
pub fn get_foreground_hwnd() -> Option<isize> {
    #[cfg(windows)]
    unsafe {
        let fg = GetForegroundWindow();
        return (!fg.is_null()).then_some(fg as isize);
    }
    #[cfg(not(windows))]
    None
}

/// Returns `true` when the native window is currently the OS foreground window.
pub fn is_window_foreground(hwnd_raw: Option<isize>) -> bool {
    #[cfg(windows)]
    if let Some(raw) = hwnd_raw {
        unsafe {
            return GetForegroundWindow() == (raw as HWND);
        }
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    false
}

/// Returns the true centered physical `(x, y)` coordinates inside the primary monitor's work area.
pub fn center_on_primary_work_area_px(size_px: [i32; 2]) -> [i32; 2] {
    let work_rect = get_monitor_work_area_for_hwnd(None, None);
    resolve_window_pos_in_work_area(None, size_px, work_rect)
}

/// Returns `true` if either left or right Windows key is currently held down.
pub fn is_win_key_pressed() -> bool {
    #[cfg(windows)]
    unsafe {
        return GetAsyncKeyState(VK_LWIN as i32) < 0 || GetAsyncKeyState(VK_RWIN as i32) < 0;
    }
    #[cfg(not(windows))]
    false
}

/// Instructs Windows to reclaim unused startup and transient pages from the working set.
pub fn trim_process_working_set() {
    #[cfg(windows)]
    unsafe {
        let proc = GetCurrentProcess();
        let _ = SetProcessWorkingSetSize(proc, usize::MAX, usize::MAX);
    }
}

/// Applies 3 passes of an O(1)-per-pixel separable sliding-window box blur with edge clamping
/// to approximate a smooth Gaussian blur on packed 24-bit RGB data.
pub(crate) fn box_blur_rgb_3pass(rgb: &mut [u8], width: usize, height: usize, radius: usize) {
    if width == 0 || height == 0 || radius == 0 || rgb.len() != width * height * 3 {
        return;
    }

    let window = radius * 2 + 1;
    let mut temp = vec![0u8; rgb.len()];

    for _ in 0..3 {
        // Horizontal pass: rgb -> temp
        for y in 0..height {
            let row_off = y * width * 3;
            let mut sum_r = rgb[row_off] as u32 * (radius as u32 + 1);
            let mut sum_g = rgb[row_off + 1] as u32 * (radius as u32 + 1);
            let mut sum_b = rgb[row_off + 2] as u32 * (radius as u32 + 1);
            for dx in 1..=radius {
                let sx = dx.min(width - 1);
                let off = row_off + sx * 3;
                sum_r += rgb[off] as u32;
                sum_g += rgb[off + 1] as u32;
                sum_b += rgb[off + 2] as u32;
            }

            for x in 0..width {
                let dst = row_off + x * 3;
                temp[dst] = (sum_r / window as u32) as u8;
                temp[dst + 1] = (sum_g / window as u32) as u8;
                temp[dst + 2] = (sum_b / window as u32) as u8;

                let add_x = (x + radius + 1).min(width - 1);
                let sub_x = x.saturating_sub(radius);
                let add_off = row_off + add_x * 3;
                let sub_off = row_off + sub_x * 3;
                sum_r = sum_r + rgb[add_off] as u32 - rgb[sub_off] as u32;
                sum_g = sum_g + rgb[add_off + 1] as u32 - rgb[sub_off + 1] as u32;
                sum_b = sum_b + rgb[add_off + 2] as u32 - rgb[sub_off + 2] as u32;
            }
        }

        // Vertical pass: temp -> rgb
        for x in 0..width {
            let col_off = x * 3;
            let mut sum_r = temp[col_off] as u32 * (radius as u32 + 1);
            let mut sum_g = temp[col_off + 1] as u32 * (radius as u32 + 1);
            let mut sum_b = temp[col_off + 2] as u32 * (radius as u32 + 1);
            for dy in 1..=radius {
                let sy = dy.min(height - 1);
                let off = (sy * width + x) * 3;
                sum_r += temp[off] as u32;
                sum_g += temp[off + 1] as u32;
                sum_b += temp[off + 2] as u32;
            }

            for y in 0..height {
                let dst = (y * width + x) * 3;
                rgb[dst] = (sum_r / window as u32) as u8;
                rgb[dst + 1] = (sum_g / window as u32) as u8;
                rgb[dst + 2] = (sum_b / window as u32) as u8;

                let add_y = (y + radius + 1).min(height - 1);
                let sub_y = y.saturating_sub(radius);
                let add_off = (add_y * width + x) * 3;
                let sub_off = (sub_y * width + x) * 3;
                sum_r = sum_r + temp[add_off] as u32 - temp[sub_off] as u32;
                sum_g = sum_g + temp[add_off + 1] as u32 - temp[sub_off + 1] as u32;
                sum_b = sum_b + temp[add_off + 2] as u32 - temp[sub_off + 2] as u32;
            }
        }
    }
}

/// Applies subtle Rec.709 saturation lift to match Windows 11 Acrylic without introducing blocky noise.
pub(crate) fn apply_acrylic_backdrop_finish(rgb: &mut [u8], width: usize, height: usize) {
    if width == 0 || height == 0 || rgb.len() != width * height * 3 {
        return;
    }

    const SAT: f32 = 1.10;
    for px in rgb.chunks_exact_mut(3) {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        px[0] = (luma + (r - luma) * SAT).round().clamp(0.0, 255.0) as u8;
        px[1] = (luma + (g - luma) * SAT).round().clamp(0.0, 255.0) as u8;
        px[2] = (luma + (b - luma) * SAT).round().clamp(0.0, 255.0) as u8;
    }
}

/// Encodes packed top-down RGB pixels into a 24-bit uncompressed bottom-up BMP byte buffer.
pub(crate) fn encode_rgb_bmp_24(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let row_bytes = w * 3;
    let row_stride = (row_bytes + 3) & !3;
    let pixel_bytes = row_stride * h;
    let file_size = 54 + pixel_bytes;

    let mut out = Vec::with_capacity(file_size);
    // BITMAPFILEHEADER (14 bytes)
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    let pad_len = row_stride - row_bytes;
    for y in (0..h).rev() {
        let row_start = y * row_bytes;
        for x in 0..w {
            let p = row_start + x * 3;
            out.push(rgb[p + 2]);
            out.push(rgb[p + 1]);
            out.push(rgb[p]);
        }
        out.resize(out.len() + pad_len, 0);
    }
    out
}

/// Extracts a packed 24-bit RGB subrectangle `[x0..x0+crop_w, y0..y0+crop_h]` from `rgb`.
pub(crate) fn crop_rgb_buffer(
    rgb: &[u8],
    width: usize,
    height: usize,
    x0: usize,
    y0: usize,
    crop_w: usize,
    crop_h: usize,
) -> Vec<u8> {
    if width == 0 || height == 0 || crop_w == 0 || crop_h == 0 || rgb.len() != width * height * 3 {
        return Vec::new();
    }
    let x0 = x0.min(width.saturating_sub(1));
    let y0 = y0.min(height.saturating_sub(1));
    let cw = crop_w.min(width - x0);
    let ch = crop_h.min(height - y0);
    let mut out = Vec::with_capacity(cw * ch * 3);
    for y in y0..(y0 + ch) {
        let row_start = (y * width + x0) * 3;
        out.extend_from_slice(&rgb[row_start..row_start + cw * 3]);
    }
    out
}

#[cfg(windows)]
fn capture_screen_rect_rgb(rect: [i32; 4], dst_w: u32, dst_h: u32) -> Option<Vec<u8>> {
    let src_w = rect[2] - rect[0];
    let src_h = rect[3] - rect[1];
    if src_w <= 0 || src_h <= 0 || dst_w == 0 || dst_h == 0 {
        return None;
    }

    unsafe {
        let screen_dc = GetDC(std::ptr::null_mut());
        if screen_dc.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_null() {
            let _ = ReleaseDC(std::ptr::null_mut(), screen_dc);
            return None;
        }
        let hbm = CreateCompatibleBitmap(screen_dc, dst_w as i32, dst_h as i32);
        if hbm.is_null() {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(std::ptr::null_mut(), screen_dc);
            return None;
        }

        let old_obj = SelectObject(mem_dc, hbm as _);
        let _ = SetStretchBltMode(mem_dc, HALFTONE);
        let blt_ok = StretchBlt(
            mem_dc,
            0,
            0,
            dst_w as i32,
            dst_h as i32,
            screen_dc,
            rect[0],
            rect[1],
            src_w,
            src_h,
            SRCCOPY,
        ) != 0;

        let mut bgra = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dst_w as i32,
                biHeight: -(dst_h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [std::mem::zeroed()],
        };

        let dib_ok = blt_ok
            && GetDIBits(
                mem_dc,
                hbm,
                0,
                dst_h,
                bgra.as_mut_ptr() as *mut c_void,
                &mut bmi,
                DIB_RGB_COLORS,
            ) != 0;

        let _ = SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(hbm as _);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(std::ptr::null_mut(), screen_dc);

        if !dib_ok {
            return None;
        }

        let px_count = (dst_w as usize) * (dst_h as usize);
        let mut rgb = Vec::with_capacity(px_count * 3);
        for chunk in bgra.chunks_exact(4) {
            rgb.push(chunk[2]);
            rgb.push(chunk[1]);
            rgb.push(chunk[0]);
        }
        Some(rgb)
    }
}

/// Captures `capture_rect` `[left, top, right, bottom]` in physical screen pixels, applies a
/// 3-pass Acrylic blur + finish, crops to `crop_rect` to avoid edge seams, and decodes to a `RenderImage`.
pub fn capture_blurred_region_image(
    capture_rect: [i32; 4],
    crop_rect: [i32; 4],
    scale_factor: f32,
    blur_radius: usize,
    svg_renderer: SvgRenderer,
) -> Option<Arc<RenderImage>> {
    #[cfg(windows)]
    {
        let cap_w = capture_rect[2] - capture_rect[0];
        let cap_h = capture_rect[3] - capture_rect[1];
        if cap_w < 4 || cap_h < 4 {
            return None;
        }

        let cl = crop_rect[0].clamp(capture_rect[0], capture_rect[2] - 1);
        let ct = crop_rect[1].clamp(capture_rect[1], capture_rect[3] - 1);
        let cr = crop_rect[2].clamp(cl + 1, capture_rect[2]);
        let cb = crop_rect[3].clamp(ct + 1, capture_rect[3]);

        let downscale = (scale_factor.max(1.0) * 1.5).max(cap_w as f32 / 360.0);
        let dst_w = ((cap_w as f32 / downscale).round() as u32).max(8);
        let dst_h = ((cap_h as f32 / downscale).round() as u32).max(8);

        let mut rgb = capture_screen_rect_rgb(capture_rect, dst_w, dst_h)?;
        box_blur_rgb_3pass(&mut rgb, dst_w as usize, dst_h as usize, blur_radius.max(1));
        apply_acrylic_backdrop_finish(&mut rgb, dst_w as usize, dst_h as usize);

        let dw = dst_w as usize;
        let dh = dst_h as usize;
        let x0 = ((((cl - capture_rect[0]) as f32 / cap_w as f32) * dst_w as f32).round() as usize)
            .min(dw - 1);
        let y0 = ((((ct - capture_rect[1]) as f32 / cap_h as f32) * dst_h as f32).round() as usize)
            .min(dh - 1);
        let x1 = (((cr - capture_rect[0]) as f32 / cap_w as f32) * dst_w as f32).round() as usize;
        let y1 = (((cb - capture_rect[1]) as f32 / cap_h as f32) * dst_h as f32).round() as usize;
        let crop_w = x1.saturating_sub(x0).max(1).min(dw - x0);
        let crop_h = y1.saturating_sub(y0).max(1).min(dh - y0);

        let cropped = crop_rgb_buffer(&rgb, dw, dh, x0, y0, crop_w, crop_h);
        let bmp = encode_rgb_bmp_24(crop_w as u32, crop_h as u32, &cropped);
        Image::from_bytes(ImageFormat::Bmp, bmp)
            .to_image_data(svg_renderer)
            .ok()
    }
    #[cfg(not(windows))]
    {
        let _ = (capture_rect, crop_rect, scale_factor, blur_radius, svg_renderer);
        None
    }
}

/// Captures the monitor work area `[left, top, right, bottom]` in physical pixels, downscales and
/// applies a 3-pass Gaussian-approximated Acrylic blur, and decodes it synchronously into a GPUI `RenderImage`.
pub fn capture_blurred_work_area_image(
    work_rect: [i32; 4],
    svg_renderer: SvgRenderer,
) -> Option<Arc<RenderImage>> {
    #[cfg(windows)]
    {
        let work_w = (work_rect[2] - work_rect[0]).max(1);
        let work_h = (work_rect[3] - work_rect[1]).max(1);
        let scale = (work_w.max(work_h) as f32 / 480.0).max(1.0);
        let dst_w = ((work_w as f32 / scale).round() as u32).max(16);
        let dst_h = ((work_h as f32 / scale).round() as u32).max(16);

        let mut rgb = capture_screen_rect_rgb(work_rect, dst_w, dst_h)?;
        box_blur_rgb_3pass(&mut rgb, dst_w as usize, dst_h as usize, 10);
        apply_acrylic_backdrop_finish(&mut rgb, dst_w as usize, dst_h as usize);
        let bmp = encode_rgb_bmp_24(dst_w, dst_h, &rgb);
        Image::from_bytes(ImageFormat::Bmp, bmp)
            .to_image_data(svg_renderer)
            .ok()
    }
    #[cfg(not(windows))]
    {
        let _ = (work_rect, svg_renderer);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{
        apply_acrylic_backdrop_finish, box_blur_rgb_3pass, clamp_rect_to_work_area,
        compute_overlay_rect_in_work_area, crop_rgb_buffer, encode_rgb_bmp_24,
        resolve_window_pos_in_work_area,
    };

    #[test]
    fn test_box_blur_rgb_3pass_smooths_impulse_and_preserves_constant() {
        let mut constant = vec![120u8; 9 * 9 * 3];
        box_blur_rgb_3pass(&mut constant, 9, 9, 2);
        assert!(constant.iter().all(|&c| c == 120));

        let mut impulse = vec![0u8; 11 * 11 * 3];
        let center = (5 * 11 + 5) * 3;
        impulse[center] = 255;
        impulse[center + 1] = 255;
        impulse[center + 2] = 255;
        box_blur_rgb_3pass(&mut impulse, 11, 11, 2);
        assert!(impulse[center] < 255);
        assert!(impulse[(5 * 11 + 6) * 3] > 0);
        assert!(impulse[(5 * 11 + 5) * 3] >= impulse[(5 * 11 + 7) * 3]);
    }

    #[test]
    fn test_acrylic_backdrop_finish_preserves_uniform_gray_without_grain() {
        let mut gray = vec![120u8; 9 * 9 * 3];
        apply_acrylic_backdrop_finish(&mut gray, 9, 9);
        assert!(gray.iter().all(|&c| c == 120));
    }

    #[test]
    fn test_encode_rgb_bmp_24_valid_header_and_dimensions() {
        let w = 5u32;
        let h = 3u32;
        let mut rgb = vec![0u8; (w * h * 3) as usize];
        // Top-left pixel (y=0, x=0) -> RGB(10, 20, 30)
        rgb[0] = 10;
        rgb[1] = 20;
        rgb[2] = 30;
        // Bottom-right pixel (y=2, x=4) -> RGB(40, 50, 60)
        let br = ((2 * w + 4) * 3) as usize;
        rgb[br] = 40;
        rgb[br + 1] = 50;
        rgb[br + 2] = 60;

        let bmp = encode_rgb_bmp_24(w, h, &rgb);
        assert_eq!(&bmp[0..2], b"BM");
        // Stride for 5*3 = 15 bytes padded to 4-byte boundary = 16 bytes/row => 54 + 16*3 = 102
        assert_eq!(u32::from_le_bytes(bmp[2..6].try_into().unwrap()), 102);
        assert_eq!(u32::from_le_bytes(bmp[10..14].try_into().unwrap()), 54);
        assert_eq!(i32::from_le_bytes(bmp[18..22].try_into().unwrap()), 5);
        assert_eq!(i32::from_le_bytes(bmp[22..26].try_into().unwrap()), 3);
        assert_eq!(bmp.len(), 102);

        // Bottom-up row 0 in BMP is y=2; pixel x=4 starts at 54 + 4*3 = 66 in BGR order
        assert_eq!(&bmp[66..69], &[60, 50, 40]);
        // Top row y=0 is BMP row 2 starting at 54 + 2*16 = 86 in BGR order
        assert_eq!(&bmp[86..89], &[30, 20, 10]);
    }

    #[test]
    fn test_resolve_window_pos_in_work_area() {
        let primary = [0, 0, 1920, 1040];
        let right_monitor = [1920, 0, 3840, 1040];
        let left_monitor = [-1920, 0, 0, 1040];
        let size = [468, 564];

        assert_eq!(
            resolve_window_pos_in_work_area(None, size, primary),
            [(1920 - 468) / 2, (1040 - 564) / 2]
        );
        assert_eq!(
            resolve_window_pos_in_work_area(None, size, right_monitor),
            [1920 + (1920 - 468) / 2, (1040 - 564) / 2]
        );
        assert_eq!(
            resolve_window_pos_in_work_area(None, size, left_monitor),
            [-1920 + (1920 - 468) / 2, (1040 - 564) / 2]
        );

        assert_eq!(
            resolve_window_pos_in_work_area(Some([1920, 0]), size, right_monitor),
            [1920, 0]
        );
        assert_eq!(
            resolve_window_pos_in_work_area(Some([2100, 180]), size, right_monitor),
            [2100, 180]
        );

        assert_eq!(
            resolve_window_pos_in_work_area(Some([3600, 750]), size, right_monitor),
            [3840 - 468, 1040 - 564]
        );

        assert_eq!(
            resolve_window_pos_in_work_area(Some([200, 180]), size, right_monitor),
            [1920 + (1920 - 468) / 2, (1040 - 564) / 2]
        );
        assert_eq!(
            resolve_window_pos_in_work_area(Some([2400, 180]), size, left_monitor),
            [-1920 + (1920 - 468) / 2, (1040 - 564) / 2]
        );

        assert_eq!(
            resolve_window_pos_in_work_area(None, [468, 564], [100, 50, 500, 450]),
            [100, 50]
        );
    }

    #[test]
    fn test_clamp_rect_to_work_area() {
        assert_eq!(
            clamp_rect_to_work_area([100, 120], [236, 160], [0, 0], [1920, 1040], 6),
            [100, 120]
        );
        assert_eq!(
            clamp_rect_to_work_area([1850, 120], [236, 160], [0, 0], [1920, 1040], 6),
            [1614, 120]
        );
        assert_eq!(
            clamp_rect_to_work_area([100, 980], [236, 160], [0, 0], [1920, 1040], 6),
            [100, 820]
        );
        assert_eq!(
            clamp_rect_to_work_area([5700, 1000], [236, 160], [3840, 0], [5760, 1040], 6),
            [5464, 840]
        );
        assert_eq!(
            clamp_rect_to_work_area([120, 80], [236, 160], [0, 0], [300, 200], 6),
            [58, 34]
        );
    }

    #[test]
    fn test_compute_overlay_rect_in_work_area() {
        let (pos, size) =
            compute_overlay_rect_in_work_area([0, 0, 1920, 1040], 0.72, 0.70, [680, 440], 24);
        assert_eq!(size, [1382, 728]);
        assert_eq!(pos, [(1920 - 1382) / 2, (1040 - 728) / 2]);

        let (pos_left, size_left) =
            compute_overlay_rect_in_work_area([-1920, 0, 0, 1040], 0.72, 0.70, [680, 440], 24);
        assert_eq!(size_left, [1382, 728]);
        assert_eq!(pos_left, [-1920 + (1920 - 1382) / 2, (1040 - 728) / 2]);

        let (pos_small, size_small) =
            compute_overlay_rect_in_work_area([100, 50, 900, 650], 0.72, 0.70, [680, 440], 24);
        assert_eq!(size_small, [680, 440]);
        assert_eq!(pos_small, [100 + (800 - 680) / 2, 50 + (600 - 440) / 2]);
    }

    #[test]
    fn test_crop_rgb_buffer_extracts_exact_subrect() {
        let mut src = Vec::with_capacity(4 * 3 * 3);
        for y in 0u8..3 {
            for x in 0u8..4 {
                src.extend_from_slice(&[x * 10 + y, y * 20, x + y]);
            }
        }
        let cropped = crop_rgb_buffer(&src, 4, 3, 1, 1, 2, 2);
        assert_eq!(cropped.len(), 2 * 2 * 3);
        // Row 1, col 1..3 => (1,1), (2,1)
        assert_eq!(&cropped[0..3], &[11, 20, 2]);
        assert_eq!(&cropped[3..6], &[21, 20, 3]);
        // Row 2, col 1..3 => (1,2), (2,2)
        assert_eq!(&cropped[6..9], &[12, 40, 3]);
        assert_eq!(&cropped[9..12], &[22, 40, 4]);

        assert!(crop_rgb_buffer(&src, 4, 3, 0, 0, 0, 2).is_empty());
    }
}
