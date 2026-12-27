//! Small Windows integration helpers: per-user autostart, opening Windows
//! settings/log folders and a single-instance guard.

use std::path::Path;
use std::process::Command;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
use winreg::RegKey;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "AudioKeepAlive";

pub fn autostart_command() -> String {
    let exe = std::env::current_exe().unwrap_or_else(|_| "AudioKeepAlive.exe".into());
    format!("\"{}\" --autostart", exe.display())
}

/// True when our HKCU Run entry exists.
pub fn autostart_enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(RUN_KEY, KEY_READ)
        .ok()
        .and_then(|key| key.get_value::<String, _>(RUN_VALUE).ok())
        .is_some()
}

/// Configure the per-user Windows Run entry. No admin required; no scheduled
/// task and no machine-wide change.
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(RUN_KEY)
        .map_err(|e| format!("open HKCU\\{RUN_KEY}: {e}"))?;
    if enabled {
        let command = autostart_command();
        key.set_value(RUN_VALUE, &command)
            .map_err(|e| format!("set HKCU\\{RUN_KEY}\\{RUN_VALUE}: {e}"))?;
    } else {
        match key.delete_value(RUN_VALUE) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("delete HKCU\\{RUN_KEY}\\{RUN_VALUE}: {error}")),
        }
    }
    Ok(())
}

pub fn open_sound_settings() -> Result<(), String> {
    Command::new("explorer.exe")
        .arg("ms-settings:sound")
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("open ms-settings:sound: {e}"))
}

pub fn open_folder(path: &Path) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("open folder {}: {e}", path.display()))
}

/// Per-session single-instance guard using a named Win32 mutex.
pub struct InstanceGuard {
    handle: windows::Win32::Foundation::HANDLE,
    already_running: bool,
}

impl InstanceGuard {
    pub fn acquire() -> Self {
        use windows::core::HSTRING;
        use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows::Win32::System::Threading::CreateMutexW;
        unsafe {
            let handle = CreateMutexW(None, false, &HSTRING::from("Local\\AudioKeepAlive.GPUI"))
                .unwrap_or(windows::Win32::Foundation::HANDLE::default());
            let already_running = !handle.is_invalid() && GetLastError() == ERROR_ALREADY_EXISTS;
            Self {
                handle,
                already_running,
            }
        }
    }

    pub fn already_running(&self) -> bool {
        self.already_running
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        use windows::Win32::Foundation::CloseHandle;
        if !self.handle.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}

pub fn show_already_running_message() {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_OK};
    unsafe {
        let _ = MessageBoxW(
            None,
            &HSTRING::from("Audio Keep-Alive đang chạy sẵn. Hãy dùng cửa sổ hiện có."),
            &HSTRING::from("Audio Keep-Alive"),
            MB_OK,
        );
    }
}

/// Ask DWM to round the corners of our window (the reference design is a
/// rounded card). Uses the public Windows 11 window-corner attribute; on older
/// Windows versions this simply fails and leaves the window square.
pub fn apply_round_corners() {
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe {
        let Ok(hwnd) = FindWindowW(
            &HSTRING::from("Zed::Window"),
            &HSTRING::from("Audio Keep-Alive 1.0"),
        ) else {
            return;
        };
        if hwnd.is_invalid() {
            return;
        }
        let preference = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&preference) as u32,
        );
        crate::logging::info("window_corners_applied", serde_json::json!({ "rounded": true }));
    }
}

/// Match the native window frame/border to the effective app theme, including
/// when the user previews the other theme from the titlebar switch while
/// Windows itself is still in the opposite mode.
pub fn apply_dwm_dark_mode(dark: bool) {
    use windows::core::{BOOL, HSTRING};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe {
        let Ok(hwnd) = FindWindowW(
            &HSTRING::from("Zed::Window"),
            &HSTRING::from("Audio Keep-Alive 1.0"),
        ) else {
            return;
        };
        if hwnd.is_invalid() {
            return;
        }
        let value = BOOL::from(dark);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &value as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&value) as u32,
        );
    }
}

fn main_window() -> Option<windows::Win32::Foundation::HWND> {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe {
        let hwnd = FindWindowW(
            &HSTRING::from("Zed::Window"),
            &HSTRING::from("Audio Keep-Alive 1.0"),
        )
        .ok()?;
        (!hwnd.is_invalid()).then_some(hwnd)
    }
}

/// Hide the main window while keeping the process, audio engine and tray icon
/// running. Used for tray starts and for closing the window while autostart is
/// enabled.
pub fn hide_main_window() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    match main_window() {
        Some(hwnd) => {
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            trim_working_set();
            true
        }
        None => false,
    }
}

/// True only while the main window is visible and not minimized. Background
/// auto-scan and UI repaint scheduling use this to stay quiet in the tray.
pub fn main_window_active() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};
    match main_window() {
        Some(hwnd) => unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() },
        None => false,
    }
}

/// Ask Windows to trim this process's working set. This is called while the
/// window is hidden or minimized: the pages become reclaimable immediately
/// (typically ~80 MB → ~5 MB working set) and are faulted back on demand when
/// the window is shown again. Private commit stays the same; no data is lost.
pub fn trim_working_set() {
    use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

/// Restore and foreground the existing window (tray click, second launch).
pub fn show_main_window() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    let Some(hwnd) = main_window() else {
        return false;
    };
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
    true
}
