//! Thin wrappers over the Windows API.
use std::{mem::{size_of, zeroed}, path::PathBuf, ptr::{null, null_mut}};
use windows_sys::core::GUID;
use windows_sys::Win32::{
    Foundation::*,
    System::{Power::*, SystemInformation::*, Threading::*},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn tick() -> u32 {
    unsafe { GetTickCount() }
}

pub fn last_input() -> Option<u32> {
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { GetLastInputInfo(&mut i) != 0 }.then_some(i.dwTime)
}

/// Weekday (Monday = 0) and minute of the day, local time.
pub fn local_time() -> (u32, u32) {
    let mut t: SYSTEMTIME = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut t) };
    ((t.wDayOfWeek as u32 + 6) % 7, t.wHour as u32 * 60 + t.wMinute as u32)
}

/// Must always be called from the same thread: Windows ties the request to it.
pub fn keep_awake(on: bool, display: bool) {
    let mut f = ES_CONTINUOUS;
    if on {
        f |= ES_SYSTEM_REQUIRED;
        if display {
            f |= ES_DISPLAY_REQUIRED;
        }
    }
    unsafe { SetThreadExecutionState(f) };
}

/// Moves the mouse one pixel and back. Skipped while a button or modifier is held.
pub fn nudge() {
    unsafe {
        let keys = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_SHIFT, VK_CONTROL, VK_MENU];
        if keys.iter().any(|k| GetAsyncKeyState(*k as i32) < 0) {
            return;
        }
        let mut p: POINT = zeroed();
        GetCursorPos(&mut p);
        let right = GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN) - 1;
        let dx = if p.x >= right { -1 } else { 1 };
        let mv = |dx| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx, dy: 0, mouseData: 0, dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_MOVE_NOCOALESCE, time: 0, dwExtraInfo: 0 },
            },
        };
        let m = [mv(dx), mv(-dx)];
        SendInput(2, m.as_ptr(), size_of::<INPUT>() as i32);
    }
}

/// Seconds until Windows turns the display off, for the current power source. 0 = never.
pub fn display_timeout() -> u32 {
    let sub = GUID::from_u128(0x7516b95f_f776_4464_8c53_06167f40cc99);
    let idle = GUID::from_u128(0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e);
    unsafe {
        let mut scheme: *mut GUID = null_mut();
        if PowerGetActiveScheme(null_mut(), &mut scheme) != 0 {
            return 0;
        }
        let mut st: SYSTEM_POWER_STATUS = zeroed();
        GetSystemPowerStatus(&mut st);
        let mut v = 0u32;
        if st.ACLineStatus == 0 {
            PowerReadDCValueIndex(null_mut(), scheme, &sub, &idle, &mut v);
        } else {
            PowerReadACValueIndex(null_mut(), scheme, &sub, &idle, &mut v);
        }
        LocalFree(scheme as _);
        v
    }
}

pub const TITLE: &str = "Focus Awake";

pub fn bring_to_front() {
    unsafe {
        let h = FindWindowW(null(), wide(TITLE).as_ptr());
        if !h.is_null() {
            SetForegroundWindow(h);
        }
    }
}

/// First instance: calls `on_show` whenever another launch asks for the window, returns true.
/// Later instance: asks the first one to show itself (if `show`), returns false.
pub fn single_instance(show: bool, on_show: impl Fn() + Send + 'static) -> bool {
    unsafe {
        let ev = CreateEventW(null(), 0, 0, wide("Local\\FocusAwake3.Show").as_ptr());
        if ev.is_null() {
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if show {
                AllowSetForegroundWindow(ASFW_ANY);
                SetEvent(ev);
            }
            return false;
        }
        let ev = ev as usize;
        std::thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                while WaitForSingleObject(ev as HANDLE, INFINITE) == WAIT_OBJECT_0 {
                    on_show();
                }
            })
            .is_ok()
    }
}

// Start with Windows: the installer leaves a ready-made shortcut next to the exe,
// and the switch copies it into the Startup folder or removes it.
fn startup_link() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
        .join(r"Microsoft\Windows\Start Menu\Programs\Startup\FocusAwake.lnk")
}
pub fn autostart() -> bool {
    startup_link().exists()
}
pub fn set_autostart(on: bool) -> std::io::Result<()> {
    if on {
        std::fs::copy(crate::settings::dir().join("startup.lnk"), startup_link()).map(|_| ())
    } else {
        std::fs::remove_file(startup_link())
    }
}
