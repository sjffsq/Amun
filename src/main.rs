#![windows_subsystem = "windows"]
#![allow(non_snake_case, non_camel_case_types)]

use std::ffi::c_void;
use std::io;
use std::mem::{size_of, size_of_val, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HICON = *mut c_void;
type HMENU = *mut c_void;
type HANDLE = *mut c_void;
type HKEY = *mut c_void;
type LPARAM = isize;
type WPARAM = usize;
type LRESULT = isize;
type BOOL = i32;
type DWORD = u32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct POINT { x: i32, y: i32 }
#[repr(C)]
struct MONITORINFO { cbSize: DWORD, rcMonitor: RECT, rcWork: RECT, dwFlags: DWORD }
#[repr(C)]
struct APPBARDATA { cbSize: DWORD, hWnd: HWND, uCallbackMessage: u32, uEdge: u32, rc: RECT, lParam: LPARAM }
#[repr(C)]
struct GUID { d1: u32, d2: u16, d3: u16, d4: [u8; 8] }
#[repr(C)]
struct NOTIFYICONDATAW {
    cbSize: DWORD, hWnd: HWND, uID: u32, uFlags: u32, uCallbackMessage: u32,
    hIcon: HICON, szTip: [u16; 128], dwState: DWORD, dwStateMask: DWORD,
    szInfo: [u16; 256], uTimeoutOrVersion: u32, szInfoTitle: [u16; 64],
    dwInfoFlags: DWORD, guidItem: GUID, hBalloonIcon: HICON,
}
#[repr(C)]
struct WNDCLASSW {
    style: u32, lpfnWndProc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cbClsExtra: i32, cbWndExtra: i32, hInstance: HINSTANCE, hIcon: HICON,
    hCursor: HANDLE, hbrBackground: HANDLE, lpszMenuName: *const u16, lpszClassName: *const u16,
}
#[repr(C)]
struct MSG { hwnd: HWND, message: u32, wParam: WPARAM, lParam: LPARAM, time: DWORD, pt: POINT, lPrivate: DWORD }

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> BOOL;
    fn SetProcessDpiAwarenessContext(value: isize) -> BOOL;
    fn RegisterClassW(class: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(ex: DWORD, class: *const u16, name: *const u16, style: DWORD, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, instance: HINSTANCE, param: *mut c_void) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> BOOL;
    fn TranslateMessage(msg: *const MSG) -> BOOL;
    fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(exit: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> BOOL;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn SetTimer(hwnd: HWND, id: usize, milliseconds: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    fn EnumWindows(callback: Option<unsafe extern "system" fn(HWND, LPARAM) -> BOOL>, param: LPARAM) -> BOOL;
    fn GetShellWindow() -> HWND;
    fn FindWindowW(class: *const u16, name: *const u16) -> HWND;
    fn IsWindowVisible(hwnd: HWND) -> BOOL;
    fn IsIconic(hwnd: HWND) -> BOOL;
    fn IsZoomed(hwnd: HWND) -> BOOL;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    fn GetDpiForWindow(hwnd: HWND) -> u32;
    fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
    fn GetClassNameW(hwnd: HWND, name: *mut u16, max: i32) -> i32;
    fn MonitorFromWindow(hwnd: HWND, flags: DWORD) -> HANDLE;
    fn GetMonitorInfoW(monitor: HANDLE, info: *mut MONITORINFO) -> BOOL;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: u32) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> BOOL;
    fn DestroyMenu(menu: HMENU) -> BOOL;
    fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const RECT) -> u32;
    fn GetCursorPos(point: *mut POINT) -> BOOL;
    fn GetForegroundWindow() -> HWND;
    fn SetWinEventHook(event_min: DWORD, event_max: DWORD, module: HINSTANCE,
        callback: Option<unsafe extern "system" fn(HANDLE, DWORD, HWND, i32, i32, DWORD, DWORD)>,
        process_id: DWORD, thread_id: DWORD, flags: DWORD) -> HANDLE;
    fn UnhookWinEvent(hook: HANDLE) -> BOOL;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn CreateMutexW(attributes: *const c_void, initial: BOOL, name: *const u16) -> HANDLE;
    fn GetLastError() -> DWORD;
    fn CloseHandle(handle: HANDLE) -> BOOL;
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: DWORD, data: *mut NOTIFYICONDATAW) -> BOOL;
    fn SHAppBarMessage(message: DWORD, data: *mut APPBARDATA) -> usize;
}
#[link(name = "dwmapi")]
extern "system" { fn DwmGetWindowAttribute(hwnd: HWND, attribute: DWORD, value: *mut c_void, size: DWORD) -> i32; }
#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(key: HKEY, subkey: *const u16, value: *const u16, flags: u32,
        kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
    fn RegCreateKeyExW(key: HKEY, subkey: *const u16, reserved: u32, class: *mut u16,
        options: u32, access: u32, security: *const c_void, result: *mut HKEY, disposition: *mut u32) -> i32;
    fn RegOpenKeyExW(key: HKEY, subkey: *const u16, options: u32, access: u32, result: *mut HKEY) -> i32;
    fn RegSetValueExW(key: HKEY, value: *const u16, reserved: u32, kind: u32, data: *const u8, size: u32) -> i32;
    fn RegDeleteValueW(key: HKEY, value: *const u16) -> i32;
    fn RegCloseKey(key: HKEY) -> i32;
}

const WM_DESTROY: u32 = 0x0002;
const WM_QUERYENDSESSION: u32 = 0x0011;
const WM_ENDSESSION: u32 = 0x0016;
const WM_TIMER: u32 = 0x0113;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_CONTEXTMENU: u32 = 0x007b;
const WM_TRAY: u32 = 0x8001;
const EVENT_SYSTEM_FOREGROUND: DWORD = 0x0003;
const WINEVENT_SKIPOWNPROCESS: DWORD = 0x0002;
const ABM_GETSTATE: DWORD = 4;
const ABM_SETSTATE: DWORD = 10;
const ABS_AUTOHIDE: usize = 1;
const NIM_ADD: DWORD = 0;
const NIM_DELETE: DWORD = 2;
const HKEY_CURRENT_USER: HKEY = 0x80000001u32 as i32 as isize as HKEY;
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "Aume";
const ERROR_SUCCESS: i32 = 0;
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_MORE_DATA: i32 = 234;
const ERROR_UNSUPPORTED_TYPE: i32 = 1630;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;
const RRF_RT_REG_SZ: u32 = 0x0002;
const SETTLE_SCANS: u8 = 3;
const MAX_RESET_ATTEMPTS: u8 = 2;
// Remember the taskbar setting from before Aume began controlling it. Keeping
// this snapshot lets the periodic scan re-apply auto-hide after a missed window
// transition while still restoring the user's original setting afterwards.
static mut AUTOHIDE_ORIGINAL: Option<bool> = None;
static mut TASKBAR_CREATED: u32 = 0;
static mut APP_ICON: HICON = null_mut();
static mut RECOVERY: AutoHideRecovery = AutoHideRecovery::new();
static mut FOREGROUND_EVENT_ON_TASKBAR: bool = false;
static mut LAST_FOREGROUND: HWND = null_mut();
static mut LAST_CURSOR_ON_TASKBAR: bool = false;
static mut NON_FULLSCREEN_SCANS: u8 = 0;
static mut FOREGROUND_HOOK: HANDLE = null_mut();
const RESTORE_AFTER_FALSE_SCANS: u8 = 2;

fn wide(value: &str) -> Vec<u16> { value.encode_utf16().chain(std::iter::once(0)).collect() }

fn startup_error_message(error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(code) => format!("Failed to save the startup setting (Windows error {code})."),
        None => "Failed to save the startup setting.".to_string(),
    }
}

struct RegistryKey(HKEY);
impl Drop for RegistryKey {
    fn drop(&mut self) { unsafe { RegCloseKey(self.0); } }
}
fn check_status(status: i32) -> io::Result<()> {
    if status == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(status)) }
}
fn startup_command(executable: &Path) -> Vec<u16> {
    std::iter::once('"' as u16)
        .chain(executable.as_os_str().encode_wide())
        .chain(['"' as u16, 0])
        .collect()
}
fn is_startup_enabled() -> io::Result<bool> {
    let command = startup_command(&std::env::current_exe()?);
    let mut stored = vec![0u16; command.len()];
    let mut size = size_of_val(stored.as_slice()) as u32;
    let status = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide(VALUE_NAME).as_ptr(),
            RRF_RT_REG_SZ, null_mut(), stored.as_mut_ptr().cast(), &mut size)
    };
    match status {
        ERROR_SUCCESS => Ok(stored == command),
        ERROR_FILE_NOT_FOUND | ERROR_MORE_DATA | ERROR_UNSUPPORTED_TYPE => Ok(false),
        _ => Err(io::Error::from_raw_os_error(status)),
    }
}
fn set_startup_enabled(enabled: bool) -> io::Result<()> {
    let mut handle = null_mut();
    if enabled {
        let command = startup_command(&std::env::current_exe()?);
        let status = unsafe {
            RegCreateKeyExW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), 0, null_mut(),
                0, KEY_SET_VALUE, null(), &mut handle, null_mut())
        };
        check_status(status)?;
        let key = RegistryKey(handle);
        let status = unsafe {
            RegSetValueExW(key.0, wide(VALUE_NAME).as_ptr(), 0, REG_SZ,
                command.as_ptr().cast(), size_of_val(command.as_slice()) as u32)
        };
        check_status(status)
    } else {
        let status = unsafe {
            RegOpenKeyExW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), 0, KEY_SET_VALUE, &mut handle)
        };
        if status == ERROR_FILE_NOT_FOUND { return Ok(()); }
        check_status(status)?;
        let key = RegistryKey(handle);
        let status = unsafe { RegDeleteValueW(key.0, wide(VALUE_NAME).as_ptr()) };
        if status == ERROR_FILE_NOT_FOUND { Ok(()) } else { check_status(status) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecoveryAction { Keep, Enable, Reset }
#[derive(Clone, Copy)]
struct AutoHideRecovery { pending: bool, settled_scans: u8, reset_attempts: u8 }
impl AutoHideRecovery {
    const fn new() -> Self { Self { pending: false, settled_scans: 0, reset_attempts: 0 } }
    fn update(&mut self, triggered: bool, enabled: bool, cursor_on_taskbar: bool,
        taskbar_expanded: bool) -> RecoveryAction {
        if triggered { *self = Self { pending: true, ..Self::new() }; }
        if !enabled { self.pending = true; }
        if !self.pending { return RecoveryAction::Keep; }
        if cursor_on_taskbar {
            self.settled_scans = 0;
            return RecoveryAction::Keep;
        }
        if !enabled {
            self.settled_scans = 0;
            return RecoveryAction::Enable;
        }
        if !taskbar_expanded {
            *self = Self::new();
            return RecoveryAction::Keep;
        }
        self.settled_scans = self.settled_scans.saturating_add(1);
        if self.settled_scans >= SETTLE_SCANS && self.reset_attempts < MAX_RESET_ATTEMPTS {
            self.settled_scans = 0;
            self.reset_attempts += 1;
            return RecoveryAction::Reset;
        }
        RecoveryAction::Keep
    }
}

unsafe fn current_state() -> usize {
    let mut bar: APPBARDATA = zeroed();
    bar.cbSize = size_of::<APPBARDATA>() as u32;
    SHAppBarMessage(ABM_GETSTATE, &mut bar)
}
unsafe fn set_autohide(enabled: bool) -> bool {
    let state = current_state();
    let next = if enabled { state | ABS_AUTOHIDE } else { state & !ABS_AUTOHIDE };
    let mut bar: APPBARDATA = zeroed();
    bar.cbSize = size_of::<APPBARDATA>() as u32;
    bar.hWnd = FindWindowW(wide("Shell_TrayWnd").as_ptr(), null());
    if bar.hWnd.is_null() { return false; }
    bar.lParam = next as isize;
    SHAppBarMessage(ABM_SETSTATE, &mut bar);
    (current_state() & ABS_AUTOHIDE != 0) == enabled
}
unsafe fn request_autohide_recheck() {
    set_autohide(false);
    set_autohide(true);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AutoHideAction { Keep, Enable, Restore(bool) }
fn auto_hide_action(fullscreen: bool, enabled: bool, original: Option<bool>) -> AutoHideAction {
    if fullscreen {
        if enabled { AutoHideAction::Keep } else { AutoHideAction::Enable }
    } else {
        match original {
            Some(original) if enabled != original => AutoHideAction::Restore(original),
            _ => AutoHideAction::Keep,
        }
    }
}
fn next_nonfullscreen_scans(fullscreen: bool, previous: u8) -> u8 {
    if fullscreen { 0 } else { previous.saturating_add(1) }
}
fn should_restore_after_scan(has_original: bool, misses: u8) -> bool {
    has_original && misses >= RESTORE_AFTER_FALSE_SCANS
}
struct TaskbarCheck { point: POINT, cursor_on_taskbar: bool, expanded: bool }
fn taskbar_is_expanded(bounds: RECT, screen: RECT, dpi: u32) -> bool {
    let edge_tolerance = (dpi.max(96) as i32 * 2 + 95) / 96;
    match intersection(bounds, screen) {
        Some(visible) => visible.right - visible.left > edge_tolerance
            && visible.bottom - visible.top > edge_tolerance,
        None => false,
    }
}
unsafe extern "system" fn inspect_taskbar(hwnd: HWND, param: LPARAM) -> BOOL {
    let check = &mut *(param as *mut TaskbarCheck);
    let mut class = [0u16; 128];
    let count = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
    let class_name = String::from_utf16_lossy(&class[..count.max(0) as usize]);
    if !matches!(class_name.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") { return 1; }
    if IsWindowVisible(hwnd) == 0 { return 1; }
    let mut bounds: RECT = zeroed();
    if GetWindowRect(hwnd, &mut bounds) == 0 { return 1; }
    if check.point.x >= bounds.left && check.point.x < bounds.right
        && check.point.y >= bounds.top && check.point.y < bounds.bottom {
        check.cursor_on_taskbar = true;
    }
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(MonitorFromWindow(hwnd, 2), &mut info) != 0 {
        check.expanded |= taskbar_is_expanded(bounds, info.rcMonitor, GetDpiForWindow(hwnd));
    }
    1
}
unsafe fn taskbar_state() -> TaskbarCheck {
    let mut check = TaskbarCheck { point: POINT::default(), cursor_on_taskbar: false, expanded: false };
    if GetCursorPos(&mut check.point) == 0 {
        check.cursor_on_taskbar = true;
        return check;
    }
    EnumWindows(Some(inspect_taskbar), &mut check as *mut _ as LPARAM);
    check
}
unsafe extern "system" fn on_foreground_event(_hook: HANDLE, event: DWORD, _hwnd: HWND,
    _object: i32, _child: i32, _thread: DWORD, _time: DWORD) {
    if event == EVENT_SYSTEM_FOREGROUND {
        FOREGROUND_EVENT_ON_TASKBAR |= taskbar_state().cursor_on_taskbar;
    }
}
unsafe fn restore() {
    if let Some(original) = AUTOHIDE_ORIGINAL {
        let currently_enabled = current_state() & ABS_AUTOHIDE != 0;
        // Preserve other taskbar state flags, and keep retrying if Windows
        // temporarily refuses the request.
        match auto_hide_action(false, currently_enabled, Some(original)) {
            AutoHideAction::Restore(enabled) => {
                if set_autohide(enabled) { AUTOHIDE_ORIGINAL = None; }
            }
            AutoHideAction::Keep => AUTOHIDE_ORIGINAL = None,
            AutoHideAction::Enable => unreachable!(),
        }
    }
}
// EnumWindows supplies top-level windows in Z order. Keep the rectangles of
// windows already encountered on each screen and use them as occluders.
#[derive(Default)]
struct ScreenCoverage { monitor: isize, rectangles: Vec<RECT> }
#[derive(Default)]
struct Scan { screens: Vec<ScreenCoverage>, found: bool }
fn intersection(a: RECT, b: RECT) -> Option<RECT> {
    let r = RECT { left: a.left.max(b.left), top: a.top.max(b.top),
        right: a.right.min(b.right), bottom: a.bottom.min(b.bottom) };
    if r.left < r.right && r.top < r.bottom { Some(r) } else { None }
}
fn is_covered(screen: RECT, covers: &[RECT]) -> bool {
    let mut remaining = vec![screen];
    for &cover in covers {
        let mut next = Vec::new();
        for part in remaining {
            if let Some(i) = intersection(part, cover) {
                if part.top < i.top { next.push(RECT { bottom: i.top, ..part }); }
                if i.bottom < part.bottom { next.push(RECT { top: i.bottom, ..part }); }
                if part.left < i.left { next.push(RECT { right: i.left, top: i.top, bottom: i.bottom, ..part }); }
                if i.right < part.right { next.push(RECT { left: i.right, top: i.top, bottom: i.bottom, ..part }); }
            } else { next.push(part); }
        }
        remaining = next;
        if remaining.is_empty() { return true; }
    }
    false
}
// Maximized windows are recognized using the window state, which remains
// stable as Windows changes the work area when the taskbar hides or shows.
fn qualifies_as_visible_large_window(maximized: bool, screen: RECT, bounds: RECT, covers: &[RECT]) -> bool {
    let fills_screen = bounds.left <= screen.left + 2 && bounds.top <= screen.top + 2
        && bounds.right >= screen.right - 2 && bounds.bottom >= screen.bottom - 2;
    if !maximized && !fills_screen { return false; }
    match intersection(screen, bounds) {
        Some(visible_bounds) => !is_covered(visible_bounds, covers),
        None => false,
    }
}
unsafe extern "system" fn scan_window(hwnd: HWND, param: LPARAM) -> BOOL {
    let scan = &mut *(param as *mut Scan);
    if hwnd == GetShellWindow() || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 { return 1; }
    let mut class = [0u16; 128];
    let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
    let class_name = String::from_utf16_lossy(&class[..n.max(0) as usize]);
    if matches!(class_name.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Progman" | "WorkerW" | "AumeTaskbarControllerWindow") { return 1; }
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: i32 = 0x00000080;
    const WS_EX_TRANSPARENT: i32 = 0x00000020;
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
    if ex_style & (WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT) != 0 { return 1; }
    let mut cloaked: DWORD = 0;
    if DwmGetWindowAttribute(hwnd, 14, &mut cloaked as *mut _ as *mut c_void, size_of::<DWORD>() as u32) == 0 && cloaked != 0 { return 1; }
    let monitor = MonitorFromWindow(hwnd, 2);
    if monitor.is_null() { return 1; }
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut info) == 0 { return 1; }
    let mut bounds: RECT = zeroed();
    if DwmGetWindowAttribute(hwnd, 9, &mut bounds as *mut _ as *mut c_void, size_of::<RECT>() as u32) != 0 && GetWindowRect(hwnd, &mut bounds) == 0 { return 1; }
    let screen = info.rcMonitor;
    let maximized = IsZoomed(hwnd) != 0;
    let index = match scan.screens.iter().position(|s| s.monitor == monitor as isize) {
        Some(index) => index,
        None => { scan.screens.push(ScreenCoverage { monitor: monitor as isize, rectangles: Vec::new() }); scan.screens.len() - 1 }
    };
    let covers = &mut scan.screens[index].rectangles;
    if qualifies_as_visible_large_window(maximized, screen, bounds, covers) {
        scan.found = true;
        return 0;
    }
    if let Some(rect) = intersection(screen, bounds) { covers.push(rect); }
    1
}
unsafe fn is_any_fullscreen() -> bool {
    let mut scan = Scan::default();
    EnumWindows(Some(scan_window), &mut scan as *mut _ as LPARAM);
    scan.found
}
unsafe fn update_state() {
    let fullscreen = is_any_fullscreen();
    let foreground = GetForegroundWindow();
    let taskbar = taskbar_state();
    let cursor_over_taskbar = taskbar.cursor_on_taskbar;
    let cursor_left_taskbar = LAST_CURSOR_ON_TASKBAR && !cursor_over_taskbar;
    LAST_CURSOR_ON_TASKBAR = cursor_over_taskbar;
    let fallback_taskbar_activation = !LAST_FOREGROUND.is_null()
        && foreground != LAST_FOREGROUND
        && cursor_over_taskbar;
    if fallback_taskbar_activation { FOREGROUND_EVENT_ON_TASKBAR = true; }
    let taskbar_activation = FOREGROUND_EVENT_ON_TASKBAR || fallback_taskbar_activation;
    LAST_FOREGROUND = foreground;
    let state = current_state();
    let enabled = state & ABS_AUTOHIDE != 0;
    let original = AUTOHIDE_ORIGINAL;
    NON_FULLSCREEN_SCANS = next_nonfullscreen_scans(fullscreen, NON_FULLSCREEN_SCANS);
    if fullscreen {
        NON_FULLSCREEN_SCANS = 0;
        if original.is_none() {
            AUTOHIDE_ORIGINAL = Some(enabled);
        }
        let mut recovery = RECOVERY;
        let action = recovery.update(original.is_none() || taskbar_activation || cursor_left_taskbar,
            enabled, cursor_over_taskbar, taskbar.expanded);
        RECOVERY = recovery;
        match action {
            RecoveryAction::Keep => {}
            RecoveryAction::Enable => { set_autohide(true); }
            RecoveryAction::Reset => request_autohide_recheck(),
        }
        FOREGROUND_EVENT_ON_TASKBAR = false;
    } else if should_restore_after_scan(original.is_some(), NON_FULLSCREEN_SCANS) {
        restore();
        RECOVERY = AutoHideRecovery::new();
        FOREGROUND_EVENT_ON_TASKBAR = false;
        NON_FULLSCREEN_SCANS = 0;
    } else if original.is_none() {
        RECOVERY = AutoHideRecovery::new();
        FOREGROUND_EVENT_ON_TASKBAR = false;
    }
}
unsafe fn notify_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = 0x1 | 0x2 | 0x4; // callback, icon, tooltip
    data.uCallbackMessage = WM_TRAY;
    data.hIcon = APP_ICON;
    let tip = wide("Aume");
    data.szTip[..tip.len()].copy_from_slice(&tip);
    data
}
unsafe fn add_icon(hwnd: HWND) { let mut data = notify_data(hwnd); Shell_NotifyIconW(NIM_ADD, &mut data); }
unsafe fn popup_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() { return; }
    AppendMenuW(menu, 0x0001 | 0x0002, 0, wide("Aume is running").as_ptr());
    AppendMenuW(menu, 0x0800, 0, null());
    let startup_enabled = is_startup_enabled();
    let startup_flags = match &startup_enabled { Ok(true) => 0x0008, Ok(false) => 0, Err(_) => 0x0001 };
    let startup_label = if startup_enabled.is_err() { "Start with Windows (read error)" } else { "Start with Windows" };
    AppendMenuW(menu, startup_flags, 2, wide(startup_label).as_ptr());
    AppendMenuW(menu, 0x0800, 0, null());
    AppendMenuW(menu, 0, 1, wide("Exit").as_ptr());
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let choice = TrackPopupMenu(menu, 0x0100 | 0x0002, pt.x, pt.y, 0, hwnd, null());
    DestroyMenu(menu);
    PostMessageW(hwnd, 0, 0, 0);
    if choice == 1 { DestroyWindow(hwnd); }
    if choice == 2 {
        if let Ok(enabled) = startup_enabled {
            if let Err(error) = set_startup_enabled(!enabled) {
                let message = startup_error_message(&error);
                MessageBoxW(hwnd, wide(&message).as_ptr(), wide("Aume").as_ptr(), 0x10);
            }
        }
    }
}
unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == TASKBAR_CREATED && TASKBAR_CREATED != 0 { add_icon(hwnd); return 0; }
    match msg {
        WM_TIMER => { update_state(); 0 }
        WM_TRAY => { if lp as u32 == WM_RBUTTONUP || lp as u32 == WM_CONTEXTMENU || lp as u32 == WM_LBUTTONDBLCLK { popup_menu(hwnd); } 0 }
        WM_QUERYENDSESSION => 1,
        WM_ENDSESSION => { if wp != 0 { restore(); } 0 }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            if !FOREGROUND_HOOK.is_null() {
                UnhookWinEvent(FOREGROUND_HOOK);
                FOREGROUND_HOOK = null_mut();
            }
            restore();
            let mut data = notify_data(hwnd);
            Shell_NotifyIconW(NIM_DELETE, &mut data);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
fn main() {
    unsafe {
        let mutex = CreateMutexW(null(), 0, wide("Local\\Aume.TaskbarAutoHide.Singleton").as_ptr());
        if mutex.is_null() { return; }
        if GetLastError() == 183 {
            MessageBoxW(null_mut(), wide("Aume is already running. Right-click its system tray icon to exit.").as_ptr(), wide("Aume").as_ptr(), 0x40);
            CloseHandle(mutex);
            return;
        }
        if SetProcessDpiAwarenessContext(-4) == 0 { SetProcessDPIAware(); }
        let instance = GetModuleHandleW(null());
        APP_ICON = LoadIconW(instance, 1usize as *const u16);
        if APP_ICON.is_null() { APP_ICON = LoadIconW(null_mut(), 32512usize as *const u16); }
        let class_name = wide("AumeTaskbarControllerWindow");
        let class = WNDCLASSW { style: 0, lpfnWndProc: Some(window_proc), cbClsExtra: 0, cbWndExtra: 0,
            hInstance: instance, hIcon: APP_ICON, hCursor: null_mut(), hbrBackground: null_mut(), lpszMenuName: null(), lpszClassName: class_name.as_ptr() };
        if RegisterClassW(&class) == 0 { CloseHandle(mutex); return; }
        let hwnd = CreateWindowExW(0, class_name.as_ptr(), wide("Aume").as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), instance, null_mut());
        if hwnd.is_null() { CloseHandle(mutex); return; }
        TASKBAR_CREATED = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        add_icon(hwnd);
        FOREGROUND_HOOK = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND,
            null_mut(), Some(on_foreground_event), 0, 0, WINEVENT_SKIPOWNPROCESS);
        SetTimer(hwnd, 1, 500, null());
        update_state();
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
        if !FOREGROUND_HOOK.is_null() { UnhookWinEvent(FOREGROUND_HOOK); }
        restore();
        CloseHandle(mutex);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOverridePredefKey(key: HKEY, replacement: HKEY) -> i32;
        fn RegDeleteTreeW(key: HKEY, subkey: *const u16) -> i32;
    }

    struct TestRegistryRoot { key: RegistryKey, path: Vec<u16> }
    impl TestRegistryRoot {
        fn create() -> Self {
            let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let path = wide(&format!("Software\\AumeTests-{}-{timestamp}", std::process::id()));
            let mut handle = null_mut();
            let status = unsafe {
                RegCreateKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, null_mut(),
                    0, 0xf003f, null(), &mut handle, null_mut())
            };
            check_status(status).unwrap();
            let root = Self { key: RegistryKey(handle), path };
            check_status(unsafe { RegOverridePredefKey(HKEY_CURRENT_USER, root.key.0) }).unwrap();
            root
        }
    }
    impl Drop for TestRegistryRoot {
        fn drop(&mut self) {
            unsafe {
                RegOverridePredefKey(HKEY_CURRENT_USER, null_mut());
                RegDeleteTreeW(HKEY_CURRENT_USER, self.path.as_ptr());
            }
        }
    }

    #[test]
    fn startup_setting_round_trips_in_an_isolated_registry_root() {
        let _root = TestRegistryRoot::create();
        assert!(!is_startup_enabled().unwrap());
        set_startup_enabled(false).unwrap();
        set_startup_enabled(true).unwrap();
        assert!(is_startup_enabled().unwrap());
        set_startup_enabled(true).unwrap();
        assert!(is_startup_enabled().unwrap());
        set_startup_enabled(false).unwrap();
        assert!(!is_startup_enabled().unwrap());
        set_startup_enabled(false).unwrap();
    }

    #[test]
    fn startup_command_is_quoted_and_null_terminated() {
        assert_eq!(startup_command(Path::new(r"C:\Apps\Aume.exe")), wide(r#""C:\Apps\Aume.exe""#));
    }

    #[test]
    fn startup_command_preserves_spaces_and_unicode() {
        assert_eq!(startup_command(Path::new(r"C:\应用 程序\Aume.exe")), wide(r#""C:\应用 程序\Aume.exe""#));
    }

    #[test]
    fn startup_command_preserves_unpaired_surrogates() {
        let mut path = r"C:\Apps\".encode_utf16().collect::<Vec<_>>();
        path.push(0xd800);
        path.extend(r"\Aume.exe".encode_utf16());
        let executable = OsString::from_wide(&path);
        let command = startup_command(Path::new(&executable));
        assert_eq!(&command[1..command.len() - 2], path.as_slice());
        assert_eq!(command[0], '"' as u16);
        assert_eq!(&command[command.len() - 2..], &['"' as u16, 0]);
    }

    #[test]
    fn enabling_waits_until_the_pointer_leaves_the_taskbar() {
        let mut recovery = AutoHideRecovery::new();
        assert_eq!(recovery.update(true, false, true, true), RecoveryAction::Keep);
        for _ in 0..10 {
            assert_eq!(recovery.update(false, false, true, true), RecoveryAction::Keep);
        }
        assert_eq!(recovery.update(false, false, false, true), RecoveryAction::Enable);
        assert_eq!(recovery.update(false, true, false, false), RecoveryAction::Keep);
        assert!(!recovery.pending);
    }

    #[test]
    fn failed_enable_requests_are_retried_without_losing_the_pending_state() {
        let mut recovery = AutoHideRecovery::new();
        assert_eq!(recovery.update(true, false, false, true), RecoveryAction::Enable);
        assert_eq!(recovery.update(false, false, false, true), RecoveryAction::Enable);
        assert_eq!(recovery.update(false, false, true, true), RecoveryAction::Keep);
        assert_eq!(recovery.update(false, false, false, true), RecoveryAction::Enable);
    }

    #[test]
    fn an_enabled_flag_does_not_complete_recovery_while_the_taskbar_is_expanded() {
        let mut recovery = AutoHideRecovery::new();
        assert_eq!(recovery.update(true, true, true, true), RecoveryAction::Keep);
        for _ in 1..SETTLE_SCANS {
            assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Keep);
            assert!(recovery.pending);
        }
        assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Reset);
        assert!(recovery.pending);
        assert_eq!(recovery.update(false, true, false, false), RecoveryAction::Keep);
        assert!(!recovery.pending);
    }

    #[test]
    fn returning_to_the_taskbar_restarts_the_settling_delay() {
        let mut recovery = AutoHideRecovery::new();
        assert_eq!(recovery.update(true, true, false, true), RecoveryAction::Keep);
        assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Keep);
        assert_eq!(recovery.update(false, true, true, true), RecoveryAction::Keep);
        for _ in 1..SETTLE_SCANS {
            assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Keep);
        }
        assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Reset);
    }

    #[test]
    fn normal_hide_animation_finishes_without_resetting_the_setting() {
        let mut recovery = AutoHideRecovery::new();
        assert_eq!(recovery.update(true, true, false, true), RecoveryAction::Keep);
        assert_eq!(recovery.update(false, true, false, false), RecoveryAction::Keep);
        for _ in 0..10 {
            assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Keep);
        }
    }

    #[test]
    fn recovery_attempts_are_bounded_and_a_new_interaction_can_retry() {
        let mut recovery = AutoHideRecovery::new();
        recovery.update(true, true, true, true);
        let resets = (0..30).filter(|_| {
            recovery.update(false, true, false, true) == RecoveryAction::Reset
        }).count();
        assert_eq!(resets, MAX_RESET_ATTEMPTS as usize);
        recovery.update(true, true, true, true);
        for _ in 1..SETTLE_SCANS {
            assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Keep);
        }
        assert_eq!(recovery.update(false, true, false, true), RecoveryAction::Reset);
    }

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT { RECT { left, top, right, bottom } }
    #[test]
    fn startup_error_messages_remain_in_english() {
        let error = std::io::Error::from_raw_os_error(5);
        assert_eq!(startup_error_message(&error), "Failed to save the startup setting (Windows error 5).");
        let error = std::io::Error::new(std::io::ErrorKind::Other, "localized system message");
        assert_eq!(startup_error_message(&error), "Failed to save the startup setting.");
    }

    #[test]
    fn covered_by_multiple_rectangles() {
        let screen = rect(0, 0, 1920, 1080);
        assert!(is_covered(screen, &[rect(0, 0, 960, 1080), rect(960, 0, 1920, 1080)]));
        assert!(!is_covered(screen, &[rect(0, 0, 959, 1080), rect(960, 0, 1920, 1080)]));
        assert!(!is_covered(screen, &[]));
    }
    #[test]
    fn coverage_handles_negative_monitor_coordinates() {
        let screen = rect(-1920, 0, 0, 1080);
        assert!(is_covered(screen, &[rect(-1920, 0, 0, 1080)]));
        assert!(!is_covered(screen, &[rect(-1920, 0, -1, 1080)]));
    }
    #[test]
    fn maximized_window_qualifies_with_or_without_taskbar_space() {
        let screen = rect(0, 0, 1260, 840);
        assert!(qualifies_as_visible_large_window(true, screen, rect(0, 0, 1260, 792), &[]));
        assert!(qualifies_as_visible_large_window(true, screen, rect(0, 0, 1260, 840), &[]));
        assert!(!qualifies_as_visible_large_window(false, screen, rect(0, 0, 1260, 792), &[]));
        assert!(qualifies_as_visible_large_window(false, screen, screen, &[]));
    }
    #[test]
    fn covered_maximized_or_fullscreen_window_is_ignored() {
        let screen = rect(0, 0, 1260, 840);
        let maximized = rect(0, 0, 1260, 792);
        assert!(!qualifies_as_visible_large_window(true, screen, maximized, &[maximized]));
        assert!(qualifies_as_visible_large_window(true, screen, maximized, &[rect(0, 0, 600, 792)]));
        assert!(!qualifies_as_visible_large_window(false, screen, screen, &[screen]));
    }

    #[test]
    fn auto_hide_is_enabled_only_when_the_current_setting_is_off() {
        assert_eq!(auto_hide_action(true, false, Some(false)), AutoHideAction::Enable);
        assert_eq!(auto_hide_action(true, true, Some(false)), AutoHideAction::Keep);
    }

    #[test]
    fn expanded_taskbars_are_distinguished_from_hidden_edge_strips() {
        let screen = rect(0, 0, 1920, 1080);
        assert!(taskbar_is_expanded(rect(0, 1032, 1920, 1080), screen, 96));
        assert!(!taskbar_is_expanded(rect(0, 1078, 1920, 1126), screen, 96));
        assert!(!taskbar_is_expanded(rect(0, 1080, 1920, 1128), screen, 96));
        assert!(taskbar_is_expanded(rect(0, 0, 48, 1080), screen, 96));
        assert!(!taskbar_is_expanded(rect(-46, 0, 2, 1080), screen, 96));
    }

    #[test]
    fn taskbar_visibility_handles_secondary_monitors_and_all_edges() {
        let screen = rect(-1920, -1080, 0, 0);
        assert!(taskbar_is_expanded(rect(-1920, -1080, 0, -1032), screen, 96));
        assert!(!taskbar_is_expanded(rect(-1920, -1126, 0, -1078), screen, 96));
        assert!(taskbar_is_expanded(rect(-48, -1080, 0, 0), screen, 96));
        assert!(!taskbar_is_expanded(rect(-2, -1080, 46, 0), screen, 96));
        assert!(!taskbar_is_expanded(rect(0, 0, 1920, 48), screen, 96));
    }

    #[test]
    fn hidden_taskbar_edge_tolerance_scales_with_display_dpi() {
        let screen = rect(0, 0, 3840, 2160);
        assert!(!taskbar_is_expanded(rect(0, 2157, 3840, 2229), screen, 144));
        assert!(!taskbar_is_expanded(rect(0, 2156, 3840, 2252), screen, 192));
        assert!(taskbar_is_expanded(rect(0, 2064, 3840, 2160), screen, 192));
        assert!(!taskbar_is_expanded(rect(0, 2158, 3840, 2206), screen, 0));
    }

    #[test]
    fn one_false_scan_does_not_restore_the_saved_taskbar_setting() {
        assert_eq!(next_nonfullscreen_scans(false, 0), 1);
        assert!(!should_restore_after_scan(true, 1));
        assert!(should_restore_after_scan(true, 2));
        assert_eq!(next_nonfullscreen_scans(true, 1), 0);
    }

    #[test]
    fn original_auto_hide_setting_is_restored_after_fullscreen() {
        assert_eq!(auto_hide_action(false, true, Some(false)), AutoHideAction::Restore(false));
        assert_eq!(auto_hide_action(false, true, Some(true)), AutoHideAction::Keep);
        assert_eq!(auto_hide_action(false, false, Some(false)), AutoHideAction::Keep);
    }

}
