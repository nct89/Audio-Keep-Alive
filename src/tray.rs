//! Windows notification-area (system tray) integration.
//!
//! A dedicated hidden window runs its own Win32 message loop on a background
//! thread. It owns the tray icon (`Shell_NotifyIconW`, using icon resource ID 1
//! embedded in the exe) and sends `AppEvent::Tray(..)` to the GPUI thread for
//! actions. The icon is shown while "Khởi động cùng Windows" is enabled.
//!
//! The right-click menu is a small custom layered popup rendered with GDI+
//! instead of the stock Win32 menu. It mirrors the in-window "Menu" popup
//! (same palette, icons, check mark, hover row, rounded corners and border)
//! and picks the light/dark palette from Windows' current app theme
//! (`AppsUseLightTheme`). If anything in the custom renderer fails we fall back
//! to the native popup menu so the tray remains usable.

use crate::events::{AppEvent, TrayAction};
use crate::logging;
use crate::theme::{Palette, DARK, LIGHT};
use serde_json::json;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW,
    MonitorFromPoint, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO,
    BITMAPINFOHEADER, BLENDFUNCTION, DIB_RGB_COLORS, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Graphics::GdiPlus::{
    GdipAddPathArc, GdipAddPathLine, GdipClosePathFigure, GdipCreateBitmapFromScan0,
    GdipCreateFont, GdipCreateFontFamilyFromName, GdipCreatePath, GdipCreatePen1,
    GdipCreateSolidFill, GdipCreateStringFormat, GdipDeleteBrush, GdipDeleteFont,
    GdipDeleteFontFamily, GdipDeleteGraphics, GdipDeletePath, GdipDeletePen,
    GdipDeleteStringFormat, GdipDisposeImage, GdipDrawArc, GdipDrawLine, GdipDrawLines,
    GdipDrawPath, GdipDrawString, GdipFillPath, GdipFillRectangle, GdipGetImageGraphicsContext,
    GdipGraphicsClear, GdipSetCompositingQuality, GdipSetPageUnit, GdipSetPenEndCap,
    GdipSetPenLineJoin, GdipSetPenStartCap, GdipSetPixelOffsetMode, GdipSetSmoothingMode,
    GdipSetStringFormatAlign, GdipSetStringFormatFlags, GdipSetStringFormatLineAlign,
    GdipSetStringFormatTrimming, GdipSetTextRenderingHint, GdipStartPathFigure, GdiplusStartup,
    GdiplusStartupInput, GpBitmap, GpBrush, GpFont, GpFontFamily, GpGraphics, GpImage, GpPath,
    GpPen, GpSolidFill, GpStringFormat, PointF, RectF, CompositingQualityHighQuality,
    FillModeWinding, LineCapRound, LineJoinRound, PixelOffsetModeHighQuality,
    SmoothingModeAntiAlias, StringAlignmentCenter, StringAlignmentNear,
    StringFormatFlagsMeasureTrailingSpaces, StringFormatFlagsNoWrap,
    StringTrimmingEllipsisCharacter, TextRenderingHintClearTypeGridFit, UnitPixel,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetCapture, ReleaseCapture, SetCapture,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, LoadCursorW, LoadImageW,
    KillTimer, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, TrackPopupMenu, TranslateMessage,
    HICON,
    HWND_TOPMOST, IDC_HAND, IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, MF_UNCHECKED, MSG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE,
    SW_SHOW, TPM_BOTTOMALIGN, TPM_RIGHTBUTTON, WA_ACTIVE, WA_INACTIVE, WM_ACTIVATE,
    WM_APP, WM_CAPTURECHANGED, WM_CLOSE, WM_COMMAND, WM_CONTEXTMENU, WM_DESTROY, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NULL, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SETCURSOR, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_OVERLAPPED, WS_POPUP,
};

const TRAY_CLASS: PCWSTR = w!("AudioKeepAliveTrayWindow");
const TRAY_TITLE: PCWSTR = w!("Audio Keep-Alive Tray");
const MENU_CLASS: PCWSTR = w!("AudioKeepAliveTrayMenu");
const MENU_TITLE: PCWSTR = w!("Audio Keep-Alive Tray Menu");
const TRAY_ICON_ID: u32 = 1;
const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_TRAY_VISIBILITY: u32 = WM_APP + 2;
const WM_TRAY_MENU_HIDE: u32 = WM_APP + 3;
const MENU_POLL_TIMER: usize = 1;

const CMD_SHOW: u32 = 1001;
const CMD_HIDE: u32 = 1002;
const CMD_QUIT: u32 = 1003;
const CMD_TOGGLE_AUTOSTART: u32 = 1004;
const CMD_OPEN_LOGS: u32 = 1005;
const CMD_WRITE_DIAGNOSTICS: u32 = 1006;

/// QA-only override so the light tray palette can be captured without
/// changing the user's Windows theme. Unset in normal use: the tray reads
/// `AppsUseLightTheme` from the registry every time the menu opens.
const TRAY_THEME_OVERRIDE_ENV: &str = "AUDIO_KEEP_ALIVE_TRAY_THEME";

// Menu geometry is expressed in logical pixels (100% DPI) and scaled by the
// DPI of the monitor under the cursor. The panel layout mirrors the GPUI
// `menu_popup()` in `main.rs` without the top title header: 258 px wide,
// 6 px padding, 9 px separators, 38 px rows, 12 px panel radius and 8 px row
// radius.
const MENU_W: f32 = 258.0;
const SHADOW_PAD: f32 = 20.0;
const SHADOW_OFFSET: f32 = 4.0;
const SHADOW_BLUR: f32 = 16.0;
const SHADOW_ALPHA: f32 = 0.32;
const PANEL_RADIUS: f32 = 12.0;
const BORDER_W: f32 = 1.0;
const PAD: f32 = 6.0;
const SEP_H: f32 = 9.0;
const ROW_H: f32 = 38.0;
const ROW_X: f32 = 6.0;
const ROW_W: f32 = 246.0;
const ROW_RADIUS: f32 = 8.0;
const ICON_X: f32 = 16.0;
const ICON_SIZE: f32 = 17.0;
const LABEL_X: f32 = 42.0;
const CHECK_X: f32 = 226.0;
const CHECK_SIZE: f32 = 16.0;
const SEP_X: f32 = 10.0;
const SEP_W: f32 = 238.0;

const PIXEL_FORMAT_32BPP_ARGB: i32 = 0x26200A;

static TRAY_HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static TRAY_VISIBLE: AtomicBool = AtomicBool::new(false);
static TRAY_ADDED: AtomicBool = AtomicBool::new(false);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static TRAY_TX: OnceLock<Mutex<Sender<AppEvent>>> = OnceLock::new();
static MENU_HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static MENU_STATE: Mutex<Option<MenuState>> = Mutex::new(None);
static GDI_TOKEN: OnceLock<usize> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuIcon {
    Logo,
    Chevron,
    Monitor,
    Folder,
    Activity,
    Power,
    Check,
}

#[derive(Clone, Copy, Debug)]
enum MenuEntry {
    Item {
        action: TrayAction,
        label: &'static str,
        icon: MenuIcon,
        checked: bool,
    },
    Separator,
}

const MENU_ENTRIES: &[MenuEntry] = &[
    MenuEntry::Item {
        action: TrayAction::Show,
        label: "Mở Audio Keep-Alive",
        icon: MenuIcon::Logo,
        checked: false,
    },
    MenuEntry::Item {
        action: TrayAction::Hide,
        label: "Ẩn xuống tray",
        icon: MenuIcon::Chevron,
        checked: false,
    },
    MenuEntry::Separator,
    MenuEntry::Item {
        action: TrayAction::ToggleAutostart,
        label: "Khởi động cùng Windows",
        icon: MenuIcon::Monitor,
        checked: true,
    },
    MenuEntry::Item {
        action: TrayAction::OpenLogs,
        label: "Mở thư mục log",
        icon: MenuIcon::Folder,
        checked: false,
    },
    MenuEntry::Item {
        action: TrayAction::WriteDiagnostics,
        label: "Ghi chẩn đoán & mở log",
        icon: MenuIcon::Activity,
        checked: false,
    },
    MenuEntry::Separator,
    MenuEntry::Item {
        action: TrayAction::Quit,
        label: "Thoát",
        icon: MenuIcon::Power,
        checked: false,
    },
];

#[derive(Clone, Copy)]
struct MenuState {
    scale: f32,
    dark: bool,
    hover: Option<usize>,
    checked: bool,
    active: bool,
    open: bool,
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
}

fn send_action(action: TrayAction) {
    if let Some(tx) = TRAY_TX.get() {
        if let Ok(tx) = tx.lock() {
            let _ = tx.send(AppEvent::Tray(action));
        }
    }
}

fn load_tray_icon() -> Option<HICON> {
    unsafe {
        let module = GetModuleHandleW(None).ok()?;
        let handle = LoadImageW(
            Some(module.into()),
            PCWSTR(1 as _),
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        )
        .ok()?;
        Some(HICON(handle.0))
    }
}

fn notify_data(hwnd: HWND, icon: Option<HICON>) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_CALLBACK;
    if let Some(icon) = icon {
        nid.hIcon = icon;
    }
    let tip = "Audio Keep-Alive — đang chạy";
    for (dst, src) in nid.szTip.iter_mut().zip(tip.encode_utf16()) {
        *dst = src;
    }
    nid
}

unsafe fn apply_visible(hwnd: HWND, visible: bool) {
    let added = TRAY_ADDED.load(Ordering::SeqCst);
    if visible && !added {
        let nid = notify_data(hwnd, load_tray_icon());
        if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
            TRAY_ADDED.store(true, Ordering::SeqCst);
            logging::info("tray_icon_added", json!({}));
        } else {
            logging::warn("tray_icon_add_failed", json!({}));
        }
    } else if !visible && added {
        let nid = notify_data(hwnd, None);
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        TRAY_ADDED.store(false, Ordering::SeqCst);
        logging::info("tray_icon_removed", json!({}));
    }
}

// ---------------------------------------------------------------------------
// Native fallback menu
// ---------------------------------------------------------------------------

unsafe fn show_native_tray_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else {
        return;
    };
    let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW as usize, w!("Mở Audio Keep-Alive"));
    let _ = AppendMenuW(menu, MF_STRING, CMD_HIDE as usize, w!("Ẩn xuống tray"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let checked = TRAY_VISIBLE.load(Ordering::SeqCst);
    let _ = AppendMenuW(
        menu,
        MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED },
        CMD_TOGGLE_AUTOSTART as usize,
        w!("Khởi động cùng Windows"),
    );
    let _ = AppendMenuW(menu, MF_STRING, CMD_OPEN_LOGS as usize, w!("Mở thư mục log"));
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_WRITE_DIAGNOSTICS as usize,
        w!("Ghi chẩn đoán & mở log"),
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT as usize, w!("Thoát"));
    let mut point = POINT::default();
    let _ = GetCursorPos(&mut point);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
        point.x,
        point.y,
        Some(0),
        hwnd,
        None,
    );
    let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);
}

// ---------------------------------------------------------------------------
// Custom tray menu: theme, layout & hit testing
// ---------------------------------------------------------------------------

fn apps_theme_value_is_light(value: u32) -> bool {
    value != 0
}

fn system_apps_theme_is_light() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .map(apps_theme_value_is_light)
        .unwrap_or(true)
}

/// `true` = DARK palette. Normal path reads Windows' app theme; the QA env
/// override only exists so the light palette can be verified without changing
/// the desktop's theme setting.
fn tray_theme_is_dark() -> bool {
    if let Ok(value) = std::env::var(TRAY_THEME_OVERRIDE_ENV) {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => return false,
            "dark" => return true,
            _ => {}
        }
    }
    !system_apps_theme_is_light()
}

fn menu_height() -> f32 {
    let mut y = PAD;
    for entry in MENU_ENTRIES {
        y += match entry {
            MenuEntry::Separator => SEP_H,
            MenuEntry::Item { .. } => ROW_H,
        };
    }
    y + PAD
}

fn row_at_logical(lx: f32, ly: f32) -> Option<(usize, TrayAction)> {
    if lx < ROW_X || lx > ROW_X + ROW_W || ly < 0.0 || ly > menu_height() {
        return None;
    }
    let mut y = PAD;
    for (index, entry) in MENU_ENTRIES.iter().enumerate() {
        match entry {
            MenuEntry::Separator => y += SEP_H,
            MenuEntry::Item { action, .. } => {
                if ly >= y && ly < y + ROW_H {
                    return Some((index, *action));
                }
                y += ROW_H;
            }
        }
    }
    None
}

fn click_action_at_logical(lx: f32, ly: f32) -> Option<TrayAction> {
    row_at_logical(lx, ly).map(|(_, action)| action)
}

// ---------------------------------------------------------------------------
// Custom tray menu: GDI+ renderer
// ---------------------------------------------------------------------------

fn ensure_gdiplus() -> bool {
    let token = *GDI_TOKEN.get_or_init(|| unsafe {
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            ..Default::default()
        };
        let mut token = 0usize;
        let status = GdiplusStartup(&mut token, &input, null_mut());
        if status.0 == 0 {
            token
        } else {
            0
        }
    });
    token != 0
}

fn argb(rgb: u32) -> u32 {
    0xFF00_0000 | (rgb & 0x00FF_FFFF)
}

fn argb_channels(rgb: u32) -> (f32, f32, f32) {
    (
        ((rgb >> 16) & 0xFF) as f32,
        ((rgb >> 8) & 0xFF) as f32,
        (rgb & 0xFF) as f32,
    )
}

fn sd_round_rect(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let qx = (px - cx).abs() - (w * 0.5 - r);
    let qy = (py - cy).abs() - (h * 0.5 - r);
    let outside_x = qx.max(0.0);
    let outside_y = qy.max(0.0);
    (outside_x * outside_x + outside_y * outside_y).sqrt() + qx.max(qy).min(0.0) - r
}

unsafe fn create_family(name: &str) -> *mut GpFontFamily {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut family: *mut GpFontFamily = null_mut();
    if GdipCreateFontFamilyFromName(PCWSTR(wide.as_ptr()), null_mut(), &mut family).0 == 0 {
        family
    } else {
        null_mut()
    }
}

unsafe fn create_font(family: *mut GpFontFamily, pixel_size: f32) -> *mut GpFont {
    if family.is_null() {
        return null_mut();
    }
    let mut font: *mut GpFont = null_mut();
    if GdipCreateFont(family, pixel_size, 0, UnitPixel, &mut font).0 == 0 {
        font
    } else {
        null_mut()
    }
}

unsafe fn make_pen(color: u32, width: f32) -> *mut GpPen {
    let mut pen: *mut GpPen = null_mut();
    if GdipCreatePen1(argb(color), width, UnitPixel, &mut pen).0 == 0 {
        let _ = GdipSetPenStartCap(pen, LineCapRound);
        let _ = GdipSetPenEndCap(pen, LineCapRound);
        let _ = GdipSetPenLineJoin(pen, LineJoinRound);
        pen
    } else {
        null_mut()
    }
}

unsafe fn stroke_polyline(g: *mut GpGraphics, pen: *mut GpPen, points: &[(f32, f32)]) {
    let pts: Vec<PointF> = points
        .iter()
        .map(|&(x, y)| PointF { X: x, Y: y })
        .collect();
    if pts.len() >= 2 {
        let _ = GdipDrawLines(g, pen, pts.as_ptr(), pts.len() as i32);
    }
}

unsafe fn round_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> *mut GpPath {
    let mut path: *mut GpPath = null_mut();
    if GdipCreatePath(FillModeWinding, &mut path).0 != 0 {
        return null_mut();
    }
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    let _ = GdipStartPathFigure(path);
    if r > 0.0 {
        let _ = GdipAddPathArc(path, x, y, 2.0 * r, 2.0 * r, 180.0, 90.0);
        let _ = GdipAddPathLine(path, x + r, y, x + w - r, y);
        let _ = GdipAddPathArc(path, x + w - 2.0 * r, y, 2.0 * r, 2.0 * r, 270.0, 90.0);
        let _ = GdipAddPathLine(path, x + w, y + r, x + w, y + h - r);
        let _ = GdipAddPathArc(
            path,
            x + w - 2.0 * r,
            y + h - 2.0 * r,
            2.0 * r,
            2.0 * r,
            0.0,
            90.0,
        );
        let _ = GdipAddPathLine(path, x + w - r, y + h, x + r, y + h);
        let _ = GdipAddPathArc(
            path,
            x,
            y + h - 2.0 * r,
            2.0 * r,
            2.0 * r,
            90.0,
            90.0,
        );
        let _ = GdipAddPathLine(path, x, y + h - r, x, y + r);
    } else {
        let _ = GdipAddPathLine(path, x, y, x + w, y);
        let _ = GdipAddPathLine(path, x + w, y, x + w, y + h);
        let _ = GdipAddPathLine(path, x + w, y + h, x, y + h);
        let _ = GdipAddPathLine(path, x, y + h, x, y);
    }
    let _ = GdipClosePathFigure(path);
    path
}

unsafe fn fill_round_rect(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    color: u32,
) {
    let mut brush: *mut GpSolidFill = null_mut();
    if GdipCreateSolidFill(argb(color), &mut brush).0 != 0 {
        return;
    }
    let path = round_rect_path(x, y, w, h, radius);
    if !path.is_null() {
        let _ = GdipFillPath(g, brush.cast::<GpBrush>(), path);
        let _ = GdipDeletePath(path);
    }
    let _ = GdipDeleteBrush(brush.cast::<GpBrush>());
}

unsafe fn fill_rect(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
) {
    let mut brush: *mut GpSolidFill = null_mut();
    if GdipCreateSolidFill(argb(color), &mut brush).0 == 0 {
        let _ = GdipFillRectangle(g, brush.cast::<GpBrush>(), x, y, w, h);
        let _ = GdipDeleteBrush(brush.cast::<GpBrush>());
    }
}

unsafe fn draw_menu_text(
    g: *mut GpGraphics,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    font: *mut GpFont,
    color: u32,
    center_vertically: bool,
) {
    if font.is_null() {
        return;
    }
    let mut format: *mut GpStringFormat = null_mut();
    if GdipCreateStringFormat(0, 0, &mut format).0 != 0 {
        return;
    }
    let _ = GdipSetStringFormatFlags(
        format,
        StringFormatFlagsNoWrap.0 | StringFormatFlagsMeasureTrailingSpaces.0,
    );
    let _ = GdipSetStringFormatTrimming(format, StringTrimmingEllipsisCharacter);
    let _ = GdipSetStringFormatAlign(format, StringAlignmentNear);
    let _ = GdipSetStringFormatLineAlign(
        format,
        if center_vertically {
            StringAlignmentCenter
        } else {
            StringAlignmentNear
        },
    );
    let mut brush: *mut GpSolidFill = null_mut();
    if GdipCreateSolidFill(argb(color), &mut brush).0 == 0 {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let rect = RectF {
            X: x,
            Y: y,
            Width: w,
            Height: h,
        };
        let _ = GdipDrawString(
            g,
            PCWSTR(wide.as_ptr()),
            wide.len() as i32,
            font,
            &rect,
            format,
            brush.cast::<GpBrush>(),
        );
        let _ = GdipDeleteBrush(brush.cast::<GpBrush>());
    }
    let _ = GdipDeleteStringFormat(format);
}

unsafe fn draw_icon(
    g: *mut GpGraphics,
    icon: MenuIcon,
    x: f32,
    y: f32,
    size: f32,
    color: u32,
) {
    let q = size / 24.0;
    let px = |v: f32| x + v * q;
    let py = |v: f32| y + v * q;

    match icon {
        MenuIcon::Logo => {
            // Same 5-bar mark as the titlebar logo, scaled into the 24-unit box.
            let mut brush: *mut GpSolidFill = null_mut();
            if GdipCreateSolidFill(argb(color), &mut brush).0 == 0 {
                for (bx, by, bw, bh) in [
                    (2.0, 10.0, 2.6, 6.0),
                    (6.7, 6.0, 2.6, 14.0),
                    (11.4, 8.5, 2.6, 9.0),
                    (16.1, 4.5, 2.6, 17.0),
                    (20.8, 9.0, 2.6, 8.0),
                ] {
                    let _ = GdipFillRectangle(
                        g,
                        brush.cast::<GpBrush>(),
                        px(bx),
                        py(by),
                        bw * q,
                        bh * q,
                    );
                }
                let _ = GdipDeleteBrush(brush.cast::<GpBrush>());
            }
        }
        MenuIcon::Monitor => {
            let pen = make_pen(color, 1.8 * q);
            if !pen.is_null() {
                let path = round_rect_path(px(3.5), py(4.5), 17.0 * q, 12.0 * q, 1.5 * q);
                if !path.is_null() {
                    let _ = GdipDrawPath(g, pen, path);
                    let _ = GdipDeletePath(path);
                }
                stroke_polyline(g, pen, &[(px(8.5), py(20.0)), (px(15.5), py(20.0))]);
                stroke_polyline(g, pen, &[(px(12.0), py(16.5)), (px(12.0), py(20.0))]);
                let _ = GdipDeletePen(pen);
            }
        }
        MenuIcon::Folder => {
            let pen = make_pen(color, 1.8 * q);
            if !pen.is_null() {
                stroke_polyline(
                    g,
                    pen,
                    &[
                        (px(3.0), py(19.0)),
                        (px(3.0), py(6.5)),
                        (px(9.0), py(6.5)),
                        (px(11.0), py(8.5)),
                        (px(21.0), py(8.5)),
                        (px(21.0), py(19.0)),
                        (px(3.0), py(19.0)),
                    ],
                );
                let _ = GdipDeletePen(pen);
            }
        }
        MenuIcon::Activity => {
            let pen = make_pen(color, 1.9 * q);
            if !pen.is_null() {
                stroke_polyline(
                    g,
                    pen,
                    &[
                        (px(3.0), py(12.0)),
                        (px(7.0), py(12.0)),
                        (px(9.5), py(5.0)),
                        (px(14.5), py(19.0)),
                        (px(17.0), py(12.0)),
                        (px(21.0), py(12.0)),
                    ],
                );
                let _ = GdipDeletePen(pen);
            }
        }
        MenuIcon::Power => {
            let pen = make_pen(color, 1.9 * q);
            if !pen.is_null() {
                let center_x = 12.0;
                let center_y = 12.5;
                let r = 9.0;
                let _ = GdipDrawArc(
                    g,
                    pen,
                    px(center_x - r),
                    py(center_y - r),
                    2.0 * r * q,
                    2.0 * r * q,
                    -45.0,
                    270.0,
                );
                let _ = GdipDrawLine(g, pen, px(12.0), py(2.0), px(12.0), py(12.0));
                let _ = GdipDeletePen(pen);
            }
        }
        MenuIcon::Chevron => {
            let pen = make_pen(color, 2.0 * q);
            if !pen.is_null() {
                stroke_polyline(
                    g,
                    pen,
                    &[(px(6.0), py(9.0)), (px(12.0), py(15.0)), (px(18.0), py(9.0))],
                );
                let _ = GdipDeletePen(pen);
            }
        }
        MenuIcon::Check => {
            let pen = make_pen(color, 2.2 * q);
            if !pen.is_null() {
                stroke_polyline(
                    g,
                    pen,
                    &[
                        (px(5.0), py(12.6)),
                        (px(9.4), py(17.0)),
                        (px(19.2), py(7.0)),
                    ],
                );
                let _ = GdipDeletePen(pen);
            }
        }
    }
}

unsafe fn draw_separator(
    g: *mut GpGraphics,
    palette: &Palette,
    ox: f32,
    oy: f32,
    scale: f32,
    separator_top: f32,
) {
    fill_rect(
        g,
        ox + SEP_X * scale,
        oy + (separator_top + 4.0) * scale,
        SEP_W * scale,
        scale.max(1.0),
        palette.menu_separator,
    );
}

unsafe fn paint_menu(g: *mut GpGraphics, state: &MenuState, palette: &Palette) {
    let s = state.scale;
    let ox = SHADOW_PAD * s;
    let oy = SHADOW_PAD * s;

    let _ = GdipGraphicsClear(g, argb(palette.menu_bg));
    let _ = GdipSetCompositingQuality(g, CompositingQualityHighQuality);
    let _ = GdipSetPageUnit(g, UnitPixel);
    let _ = GdipSetPixelOffsetMode(g, PixelOffsetModeHighQuality);
    let _ = GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    let _ = GdipSetTextRenderingHint(g, TextRenderingHintClearTypeGridFit);

    let regular_family = create_family("Segoe UI");
    let label_font = create_font(regular_family, 13.5 * s);

    let mut y = PAD;

    for (index, entry) in MENU_ENTRIES.iter().enumerate() {
        match entry {
            MenuEntry::Separator => {
                draw_separator(g, palette, ox, oy, s, y);
                y += SEP_H;
            }
            MenuEntry::Item {
                label,
                icon,
                checked,
                ..
            } => {
                if state.hover == Some(index) {
                    fill_round_rect(
                        g,
                        ox + ROW_X * s,
                        oy + y * s,
                        ROW_W * s,
                        ROW_H * s,
                        ROW_RADIUS * s,
                        palette.menu_hover,
                    );
                }
                draw_icon(
                    g,
                    *icon,
                    ox + ICON_X * s,
                    oy + (y + (ROW_H - ICON_SIZE) * 0.5) * s,
                    ICON_SIZE * s,
                    palette.text_muted,
                );
                let label_width = if *checked && state.checked {
                    CHECK_X - 8.0 - LABEL_X
                } else {
                    ROW_X + ROW_W - 10.0 - LABEL_X
                };
                draw_menu_text(
                    g,
                    label,
                    ox + LABEL_X * s,
                    oy + y * s,
                    label_width * s,
                    ROW_H * s,
                    label_font,
                    palette.text,
                    true,
                );
                if *checked && state.checked {
                    draw_icon(
                        g,
                        MenuIcon::Check,
                        ox + CHECK_X * s,
                        oy + (y + (ROW_H - CHECK_SIZE) * 0.5) * s,
                        CHECK_SIZE * s,
                        palette.blue,
                    );
                }
                y += ROW_H;
            }
        }
    }

    if !label_font.is_null() {
        let _ = GdipDeleteFont(label_font);
    }
    if !regular_family.is_null() {
        let _ = GdipDeleteFontFamily(regular_family);
    }
}

unsafe fn apply_rounded_alpha(bits: *mut u8, width: i32, height: i32, state: &MenuState) {
    let s = state.scale;
    let panel_x = SHADOW_PAD * s;
    let panel_y = SHADOW_PAD * s;
    let panel_w = MENU_W * s;
    let panel_h = menu_height() * s;
    let radius = PANEL_RADIUS * s;
    let border_w = BORDER_W * s;
    let palette = if state.dark { &DARK } else { &LIGHT };
    let (border_r, border_g, border_b) = argb_channels(palette.border);
    let shadow_alpha = SHADOW_ALPHA;
    let pixels = std::slice::from_raw_parts_mut(bits, (width as usize) * (height as usize) * 4);

    // Interior bounds strictly inside the border/corner regions: these pixels
    // are fully opaque panel content and need no SDF/sqrt evaluation.
    let inner_x0 = panel_x + border_w + 1.0;
    let inner_x1 = panel_x + panel_w - border_w - 1.0;
    let inner_y0 = panel_y + border_w + 1.0;
    let inner_y1 = panel_y + panel_h - border_w - 1.0;
    let mid_x0 = panel_x + radius + 1.0;
    let mid_x1 = panel_x + panel_w - radius - 1.0;
    let mid_y0 = panel_y + radius + 1.0;
    let mid_y1 = panel_y + panel_h - radius - 1.0;

    for y in 0..height {
        let py = y as f32 + 0.5;
        let in_inner_y = py >= inner_y0 && py <= inner_y1;
        let in_mid_y = py >= mid_y0 && py <= mid_y1;
        for x in 0..width {
            let index = ((y * width + x) * 4) as usize;
            let px = x as f32 + 0.5;
            if (in_inner_y && px >= mid_x0 && px <= mid_x1)
                || (in_mid_y && px >= inner_x0 && px <= inner_x1)
            {
                pixels[index + 3] = 255;
                continue;
            }
            let distance = sd_round_rect(px, py, panel_x, panel_y, panel_w, panel_h, radius);
            let outer = (0.5 - distance).clamp(0.0, 1.0);
            let inner = (0.5
                - sd_round_rect(
                    px,
                    py,
                    panel_x + border_w,
                    panel_y + border_w,
                    (panel_w - 2.0 * border_w).max(0.0),
                    (panel_h - 2.0 * border_w).max(0.0),
                    (radius - border_w).max(0.0),
                ))
            .clamp(0.0, 1.0);
            let border_coverage = (outer - inner).clamp(0.0, 1.0);
            let border_mix = if outer > 0.0 {
                (border_coverage / outer).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let shadow_distance = sd_round_rect(
                px,
                py,
                panel_x,
                panel_y + SHADOW_OFFSET * s,
                panel_w,
                panel_h,
                radius,
            );
            let shadow = if shadow_distance > 0.0 {
                shadow_alpha
                    * (1.0 - shadow_distance / (SHADOW_BLUR * s))
                        .clamp(0.0, 1.0)
                        .powi(2)
            } else {
                0.0
            };

            let alpha = outer + shadow * (1.0 - outer);
            if alpha <= 0.0 {
                pixels[index] = 0;
                pixels[index + 1] = 0;
                pixels[index + 2] = 0;
                pixels[index + 3] = 0;
                continue;
            }

            if outer > 0.0 {
                let b = pixels[index] as f32;
                let g = pixels[index + 1] as f32;
                let r = pixels[index + 2] as f32;
                let r = r * (1.0 - border_mix) + border_r * border_mix;
                let g = g * (1.0 - border_mix) + border_g * border_mix;
                let b = b * (1.0 - border_mix) + border_b * border_mix;
                pixels[index] = (b * outer).round().clamp(0.0, 255.0) as u8;
                pixels[index + 1] = (g * outer).round().clamp(0.0, 255.0) as u8;
                pixels[index + 2] = (r * outer).round().clamp(0.0, 255.0) as u8;
            } else {
                // Shadow is black; premultiplied RGB is zero.
                pixels[index] = 0;
                pixels[index + 1] = 0;
                pixels[index + 2] = 0;
            }
            pixels[index + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

unsafe fn render_menu_window(state: &MenuState) -> Result<(), String> {
    if !ensure_gdiplus() {
        return Err("GDI+ startup failed".into());
    }
    let menu_hwnd = HWND(MENU_HWND.load(Ordering::SeqCst));
    if menu_hwnd.0.is_null() {
        return Err("menu window is not available".into());
    }
    let width = state.win_w;
    let height = state.win_h;
    if width < 1 || height < 1 {
        return Err("invalid menu dimensions".into());
    }

    let palette = if state.dark { &DARK } else { &LIGHT };
    let screen_dc = GetDC(None);
    if screen_dc.0.is_null() {
        return Err("GetDC failed".into());
    }
    let memory_dc = CreateCompatibleDC(Some(screen_dc));
    if memory_dc.0.is_null() {
        let _ = ReleaseDC(None, screen_dc);
        return Err("CreateCompatibleDC failed".into());
    }

    let bitmap_info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = null_mut();
    let bitmap = match CreateDIBSection(
        Some(screen_dc),
        &bitmap_info,
        DIB_RGB_COLORS,
        &mut bits,
        None,
        0,
    ) {
        Ok(bitmap) => bitmap,
        Err(error) => {
            let _ = DeleteDC(memory_dc);
            let _ = ReleaseDC(None, screen_dc);
            return Err(format!("CreateDIBSection failed: {error}"));
        }
    };
    if bits.is_null() {
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory_dc);
        let _ = ReleaseDC(None, screen_dc);
        return Err("CreateDIBSection returned null bits".into());
    }
    let old_bitmap = SelectObject(memory_dc, bitmap.into());

    let mut gp_bitmap: *mut GpBitmap = null_mut();
    let status = GdipCreateBitmapFromScan0(
        width,
        height,
        width * 4,
        PIXEL_FORMAT_32BPP_ARGB,
        Some(bits as *const u8),
        &mut gp_bitmap,
    );
    if status.0 != 0 {
        SelectObject(memory_dc, old_bitmap);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory_dc);
        let _ = ReleaseDC(None, screen_dc);
        return Err(format!("GdipCreateBitmapFromScan0 failed: {}", status.0));
    }
    let mut graphics: *mut GpGraphics = null_mut();
    let status = GdipGetImageGraphicsContext(gp_bitmap.cast::<GpImage>(), &mut graphics);
    if status.0 != 0 {
        let _ = GdipDisposeImage(gp_bitmap.cast::<GpImage>());
        SelectObject(memory_dc, old_bitmap);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory_dc);
        let _ = ReleaseDC(None, screen_dc);
        return Err(format!("GdipGetImageGraphicsContext failed: {}", status.0));
    }

    paint_menu(graphics, state, palette);
    let _ = GdipDeleteGraphics(graphics);
    let _ = GdipDisposeImage(gp_bitmap.cast::<GpImage>());

    apply_rounded_alpha(bits as *mut u8, width, height, state);

    let destination = POINT {
        x: state.win_x,
        y: state.win_y,
    };
    let size = SIZE {
        cx: width,
        cy: height,
    };
    let source = POINT { x: 0, y: 0 };
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let result = update_layered_window(
        menu_hwnd,
        screen_dc,
        &destination,
        &size,
        memory_dc,
        &source,
        &blend,
    );

    SelectObject(memory_dc, old_bitmap);
    let _ = DeleteObject(bitmap.into());
    let _ = DeleteDC(memory_dc);
    let _ = ReleaseDC(None, screen_dc);

    result.map_err(|error| format!("UpdateLayeredWindow failed: {error}"))
}

/// Small wrapper so the render function reads cleanly; calls the windows-rs
/// binding with the arguments it expects.
unsafe fn update_layered_window(
    hwnd: HWND,
    screen_dc: windows::Win32::Graphics::Gdi::HDC,
    destination: &POINT,
    size: &SIZE,
    source_dc: windows::Win32::Graphics::Gdi::HDC,
    source: &POINT,
    blend: &BLENDFUNCTION,
) -> Result<(), String> {
    use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};
    UpdateLayeredWindow(
        hwnd,
        Some(screen_dc),
        Some(destination),
        Some(size),
        Some(source_dc),
        Some(source),
        COLORREF(0),
        Some(blend),
        ULW_ALPHA,
    )
    .map_err(|error| error.to_string())
}

// ---------------------------------------------------------------------------
// Custom tray menu: placement, window lifecycle, input
// ---------------------------------------------------------------------------

unsafe fn monitor_metrics(point: POINT) -> (f32, RECT) {
    let monitor: HMONITOR = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut work = RECT {
        left: 0,
        top: 0,
        right: GetSystemMetrics(windows::Win32::UI::WindowsAndMessaging::SM_CXSCREEN),
        bottom: GetSystemMetrics(windows::Win32::UI::WindowsAndMessaging::SM_CYSCREEN),
    };
    if GetMonitorInfoW(monitor, &mut info).as_bool() {
        work = info.rcWork;
    }
    let mut dpi_x = 96u32;
    let mut dpi_y = 96u32;
    if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_err() || dpi_x == 0 {
        let system_dpi = GetDpiForSystem();
        dpi_x = if system_dpi == 0 { 96 } else { system_dpi };
    }
    ((dpi_x as f32 / 96.0).clamp(1.0, 4.0), work)
}

fn place_menu_in_work_area(cursor: POINT, scale: f32, work: RECT) -> (i32, i32, i32, i32) {
    let panel_w = MENU_W * scale;
    let panel_h = menu_height() * scale;
    let work_left = work.left as f32;
    let work_top = work.top as f32;
    let work_right = work.right as f32;
    let work_bottom = work.bottom as f32;
    let margin = 8.0 * scale;

    let mut panel_x = cursor.x as f32 + 4.0 * scale;
    if panel_x + panel_w > work_right - margin {
        panel_x = work_right - margin - panel_w;
    }
    if panel_x < work_left + margin {
        panel_x = work_left + margin;
    }

    let below_work_area = cursor.y as f32 >= work_bottom;
    let bottom = if below_work_area {
        work_bottom - margin
    } else {
        cursor.y as f32 - 4.0 * scale
    };
    let mut panel_y = bottom - panel_h;
    if panel_y < work_top + margin {
        panel_y = (cursor.y as f32 + 14.0 * scale)
            .min(work_bottom - margin - panel_h)
            .max(work_top + margin);
    }

    let pad_px = SHADOW_PAD * scale;
    let win_w = (panel_w + 2.0 * pad_px).ceil() as i32;
    let win_h = (panel_h + 2.0 * pad_px).ceil() as i32;
    let win_x = (panel_x - pad_px).round() as i32;
    let win_y = (panel_y - pad_px).round() as i32;
    (win_x, win_y, win_w, win_h)
}

fn state_snapshot() -> Option<MenuState> {
    MENU_STATE.lock().ok().and_then(|state| *state)
}

fn set_menu_state(state: Option<MenuState>) {
    if let Ok(mut current) = MENU_STATE.lock() {
        *current = state;
    }
}

fn client_to_logical(state: &MenuState, lparam: LPARAM) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as u16 as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as f32;
    (
        x / state.scale - SHADOW_PAD,
        y / state.scale - SHADOW_PAD,
    )
}

unsafe fn hide_menu() {
    let menu_hwnd = HWND(MENU_HWND.load(Ordering::SeqCst));
    let was_open = state_snapshot().map(|state| state.open).unwrap_or(false);
    let mut state = state_snapshot().unwrap_or(MenuState {
        scale: 1.0,
        dark: true,
        hover: None,
        checked: false,
        active: false,
        open: false,
        win_x: 0,
        win_y: 0,
        win_w: 0,
        win_h: 0,
    });
    state.open = false;
    state.hover = None;
    state.active = false;
    set_menu_state(Some(state));
    if !menu_hwnd.0.is_null() {
        let _ = KillTimer(Some(menu_hwnd), MENU_POLL_TIMER);
        if GetCapture() == menu_hwnd {
            let _ = ReleaseCapture();
        }
        if was_open {
            let _ = ShowWindow(menu_hwnd, SW_HIDE);
        }
    }
}

unsafe fn activate_menu_action(action: TrayAction) {
    hide_menu();
    send_action(action);
}

unsafe fn refresh_menu_for_hover(lparam: LPARAM) {
    let Some(mut state) = state_snapshot() else {
        return;
    };
    if !state.open {
        return;
    }
    let (lx, ly) = client_to_logical(&state, lparam);
    let hover = row_at_logical(lx, ly).map(|(index, _)| index);
    if hover == state.hover {
        return;
    }
    state.hover = hover;
    set_menu_state(Some(state));
    if let Err(error) = render_menu_window(&state) {
        logging::warn("tray_error", json!({ "context": "menu_hover", "error": error }));
    }
}

unsafe fn refresh_menu_theme() {
    let Some(mut state) = state_snapshot() else {
        return;
    };
    if !state.open {
        return;
    }
    let dark = tray_theme_is_dark();
    if dark == state.dark {
        return;
    }
    state.dark = dark;
    set_menu_state(Some(state));
    if let Err(error) = render_menu_window(&state) {
        logging::warn("tray_error", json!({ "context": "menu_theme", "error": error }));
    }
}

unsafe fn show_custom_tray_menu() -> bool {
    if !ensure_gdiplus() {
        return false;
    }
    let menu_hwnd = HWND(MENU_HWND.load(Ordering::SeqCst));
    if menu_hwnd.0.is_null() {
        return false;
    }
    hide_menu();
    let mut cursor = POINT::default();
    if GetCursorPos(&mut cursor).is_err() {
        return false;
    }
    let (scale, work) = monitor_metrics(cursor);
    let (win_x, win_y, win_w, win_h) = place_menu_in_work_area(cursor, scale, work);
    let dark = tray_theme_is_dark();
    let state = MenuState {
        scale,
        dark,
        hover: None,
        checked: TRAY_VISIBLE.load(Ordering::SeqCst),
        active: false,
        open: true,
        win_x,
        win_y,
        win_w,
        win_h,
    };
    // Hide after the preliminary hide_menu() above; state is set before the
    // first render so any messages arriving during ShowWindow are handled.
    set_menu_state(Some(state));
    if let Err(error) = render_menu_window(&state) {
        logging::warn("tray_error", json!({ "context": "menu_render", "error": error }));
        set_menu_state(None);
        return false;
    }
    let _ = ShowWindow(menu_hwnd, SW_SHOW);
    let _ = SetWindowPos(
        menu_hwnd,
        Some(HWND_TOPMOST),
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    let _ = SetForegroundWindow(menu_hwnd);
    let _ = SetCapture(menu_hwnd);
    // Even if Windows denies foreground activation (e.g. when the menu is
    // opened programmatically), this lightweight poll still dismisses the
    // popup when the user clicks anywhere outside it.
    let _ = SetTimer(Some(menu_hwnd), MENU_POLL_TIMER, 50, None);
    logging::info(
        "tray_menu_opened",
        json!({
            "theme": if dark { "dark" } else { "light" },
            "autostart": state.checked,
        }),
    );
    true
}

unsafe fn show_tray_menu(hwnd: HWND) {
    if !show_custom_tray_menu() {
        logging::warn(
            "tray_error",
            json!({ "context": "show_menu", "error": "custom menu unavailable; using native menu" }),
        );
        show_native_tray_menu(hwnd);
    }
}

unsafe extern "system" fn menu_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            refresh_menu_for_hover(lparam);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let Some(state) = state_snapshot() else {
                return LRESULT(0);
            };
            let (lx, ly) = client_to_logical(&state, lparam);
            if let Some(action) = click_action_at_logical(lx, ly) {
                activate_menu_action(action);
            } else {
                hide_menu();
            }
            LRESULT(0)
        }
        WM_RBUTTONDOWN => {
            hide_menu();
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u32;
            match vk {
                0x1B => {
                    // Esc
                    hide_menu();
                }
                0x26 | 0x28 | 0x09 => {
                    // Up / Down / Tab: cycle through items.
                    let Some(mut state) = state_snapshot() else {
                        return LRESULT(0);
                    };
                    if !state.open {
                        return LRESULT(0);
                    }
                    let item_indices: Vec<usize> = MENU_ENTRIES
                        .iter()
                        .enumerate()
                        .filter_map(|(index, entry)| {
                            matches!(entry, MenuEntry::Item { .. }).then_some(index)
                        })
                        .collect();
                    if item_indices.is_empty() {
                        return LRESULT(0);
                    }
                    let backwards = vk == 0x26;
                    let next = match state.hover.and_then(|current| {
                        item_indices.iter().position(|&index| index == current)
                    }) {
                        Some(position) if backwards => {
                            (position + item_indices.len() - 1) % item_indices.len()
                        }
                        Some(position) => (position + 1) % item_indices.len(),
                        None if backwards => item_indices.len() - 1,
                        None => 0,
                    };
                    state.hover = Some(item_indices[next]);
                    set_menu_state(Some(state));
                    if let Err(error) = render_menu_window(&state) {
                        logging::warn(
                            "tray_error",
                            json!({ "context": "menu_keyboard", "error": error }),
                        );
                    }
                }
                0x0D => {
                    // Enter activates the highlighted row.
                    if let Some(state) = state_snapshot() {
                        if state.open {
                            if let Some(index) = state.hover {
                                if let Some(MenuEntry::Item { action, .. }) = MENU_ENTRIES.get(index)
                                {
                                    activate_menu_action(*action);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            if let Some(state) = state_snapshot() {
                if state.open {
                    let mut cursor = POINT::default();
                    if GetCursorPos(&mut cursor).is_ok() {
                        let mut client = cursor;
                        let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut client);
                        let lparam =
                            LPARAM((((client.y as u32) << 16) | (client.x as u32 & 0xFFFF)) as isize);
                        let (lx, ly) = client_to_logical(&state, lparam);
                        if row_at_logical(lx, ly).is_some() {
                            if let Ok(hand) = LoadCursorW(None, IDC_HAND) {
                                SetCursor(Some(hand));
                                return LRESULT(1);
                            }
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_ACTIVATE => {
            let low = (wparam.0 & 0xFFFF) as u32;
            if let Some(mut state) = state_snapshot() {
                if state.open {
                    if low == WA_ACTIVE {
                        state.active = true;
                        set_menu_state(Some(state));
                    } else if low == WA_INACTIVE && state.active {
                        hide_menu();
                    }
                }
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if state_snapshot().map(|state| state.open && state.active).unwrap_or(false) {
                hide_menu();
            }
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            refresh_menu_theme();
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == MENU_POLL_TIMER => {
            if let Some(state) = state_snapshot() {
                if state.open {
                    let left_down = (GetAsyncKeyState(0x01) as u16 & 0x8000) != 0;
                    let right_down = (GetAsyncKeyState(0x02) as u16 & 0x8000) != 0;
                    if left_down || right_down {
                        let mut point = POINT::default();
                        if GetCursorPos(&mut point).is_ok() {
                            let mut client = point;
                            let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut client);
                            let lparam = LPARAM(
                                (((client.y as u32) << 16) | (client.x as u32 & 0xFFFF)) as isize,
                            );
                            let (lx, ly) = client_to_logical(&state, lparam);
                            let inside = lx >= 0.0
                                && lx <= MENU_W
                                && ly >= 0.0
                                && ly <= menu_height();
                            if !inside {
                                hide_menu();
                            }
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            hide_menu();
            LRESULT(0)
        }
        WM_DESTROY => {
            set_menu_state(None);
            MENU_HWND.store(null_mut(), Ordering::SeqCst);
            LRESULT(0)
        }
        _ => {
            // Explorer broadcasts `TaskbarCreated` directly to top-level
            // WndProcs when it restarts; re-register the icon if enabled.
            let taskbar_created = TASKBAR_CREATED.load(Ordering::Relaxed);
            if taskbar_created != 0 && msg == taskbar_created {
                TRAY_ADDED.store(false, Ordering::SeqCst);
                apply_visible(hwnd, TRAY_VISIBLE.load(Ordering::SeqCst));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

// ---------------------------------------------------------------------------
// Tray window thread
// ---------------------------------------------------------------------------

unsafe extern "system" fn tray_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_CALLBACK => {
            let event = (lparam.0 as u32) & 0xFFFF;
            match event {
                WM_LBUTTONUP => {
                    hide_menu();
                    send_action(TrayAction::Show);
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => show_tray_menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = (wparam.0 as u32) & 0xFFFF;
            match id {
                CMD_SHOW => send_action(TrayAction::Show),
                CMD_HIDE => send_action(TrayAction::Hide),
                CMD_QUIT => send_action(TrayAction::Quit),
                CMD_TOGGLE_AUTOSTART => send_action(TrayAction::ToggleAutostart),
                CMD_OPEN_LOGS => send_action(TrayAction::OpenLogs),
                CMD_WRITE_DIAGNOSTICS => send_action(TrayAction::WriteDiagnostics),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TRAY_VISIBILITY => {
            let visible = (wparam.0 & 1) != 0;
            if !visible {
                hide_menu();
            }
            apply_visible(hwnd, visible);
            LRESULT(0)
        }
        WM_TRAY_MENU_HIDE => {
            hide_menu();
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            let menu_hwnd = HWND(MENU_HWND.load(Ordering::SeqCst));
            if !menu_hwnd.0.is_null() {
                let _ = PostMessageW(Some(menu_hwnd), msg, wparam, lparam);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            hide_menu();
            apply_visible(hwnd, false);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            hide_menu();
            let menu_hwnd = HWND(MENU_HWND.load(Ordering::SeqCst));
            if !menu_hwnd.0.is_null() {
                let _ = DestroyWindow(menu_hwnd);
            }
            MENU_HWND.store(null_mut(), Ordering::SeqCst);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => {
            // Explorer broadcasts `TaskbarCreated` directly to top-level
            // WndProcs when it restarts; re-register the icon if enabled.
            let taskbar_created = TASKBAR_CREATED.load(Ordering::Relaxed);
            if taskbar_created != 0 && msg == taskbar_created {
                TRAY_ADDED.store(false, Ordering::SeqCst);
                apply_visible(hwnd, TRAY_VISIBLE.load(Ordering::SeqCst));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

fn tray_thread() {
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            logging::warn("tray_error", json!({ "error": "GetModuleHandleW failed" }));
            return;
        };
        let hinstance: HINSTANCE = module.into();
        static REGISTERED: OnceLock<()> = OnceLock::new();
        REGISTERED.get_or_init(|| {
            let tray_class = WNDCLASSW {
                lpfnWndProc: Some(tray_wndproc),
                hInstance: hinstance,
                lpszClassName: TRAY_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&tray_class);
            let menu_class = WNDCLASSW {
                lpfnWndProc: Some(menu_wndproc),
                hInstance: hinstance,
                lpszClassName: MENU_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&menu_class);
        });
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::SeqCst);
        let hwnd = match CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
            TRAY_CLASS,
            TRAY_TITLE,
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance),
            None,
        ) {
            Ok(hwnd) => hwnd,
            Err(error) => {
                logging::warn("tray_error", json!({ "error": error.to_string() }));
                return;
            }
        };
        TRAY_HWND.store(hwnd.0, Ordering::SeqCst);
        let menu_hwnd = match CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            MENU_CLASS,
            MENU_TITLE,
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(hinstance),
            None,
        ) {
            Ok(menu_hwnd) => {
                MENU_HWND.store(menu_hwnd.0, Ordering::SeqCst);
                Some(menu_hwnd)
            }
            Err(error) => {
                logging::warn("tray_error", json!({ "error": error.to_string() }));
                None
            }
        };
        let _ = menu_hwnd;
        let visible = TRAY_VISIBLE.load(Ordering::SeqCst);
        apply_visible(hwnd, visible);
        logging::info("tray_ready", json!({ "icon_visible": visible }));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        TRAY_HWND.store(null_mut(), Ordering::SeqCst);
        TRAY_ADDED.store(false, Ordering::SeqCst);
    }
}

/// Start the tray message-loop thread. `visible` should be the autostart state:
/// the icon only exists while "Khởi động cùng Windows" is enabled.
pub fn spawn(event_tx: Sender<AppEvent>, visible: bool) {
    TRAY_VISIBLE.store(visible, Ordering::SeqCst);
    if TRAY_TX.set(Mutex::new(event_tx)).is_err() {
        set_visible(visible);
        return;
    }
    if let Err(error) = std::thread::Builder::new()
        .name("system-tray".into())
        .spawn(tray_thread)
    {
        logging::warn("tray_error", json!({ "error": error.to_string() }));
    }
}

/// Show or hide the notification-area icon without stopping the tray thread.
pub fn set_visible(visible: bool) {
    let previous = TRAY_VISIBLE.swap(visible, Ordering::SeqCst);
    let hwnd = HWND(TRAY_HWND.load(Ordering::SeqCst));
    if !hwnd.0.is_null() {
        unsafe {
            if !visible {
                let _ = PostMessageW(Some(hwnd), WM_TRAY_MENU_HIDE, WPARAM(0), LPARAM(0));
            }
            let _ = PostMessageW(
                Some(hwnd),
                WM_TRAY_VISIBILITY,
                WPARAM(visible as usize),
                LPARAM(0),
            );
        }
    }
    if previous != visible {
        logging::info("tray_icon_changed", json!({ "visible": visible }));
    }
}

/// Remove the icon and stop the tray thread (used when quitting the app).
pub fn shutdown() {
    TRAY_VISIBLE.store(false, Ordering::SeqCst);
    let hwnd = HWND(TRAY_HWND.load(Ordering::SeqCst));
    if !hwnd.0.is_null() {
        unsafe {
            apply_visible(hwnd, false);
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_theme_value_maps_to_light_or_dark() {
        assert!(apps_theme_value_is_light(1));
        assert!(!apps_theme_value_is_light(0));
    }

    #[test]
    fn tray_menu_layout_matches_main_menu_proportions() {
        // 6 rows + 2 separators + 12 px panel padding (no title header).
        assert_eq!(menu_height(), 258.0);
        assert_eq!(MENU_ENTRIES.len(), 8);
        let items = MENU_ENTRIES
            .iter()
            .filter(|entry| matches!(entry, MenuEntry::Item { .. }))
            .count();
        assert_eq!(items, 6);
    }

    #[test]
    fn tray_menu_hit_testing_skips_separators_and_outside() {
        // First row center (panel top padding + half row).
        assert_eq!(
            row_at_logical(50.0, PAD + ROW_H * 0.5).map(|(_, action)| action),
            Some(TrayAction::Show)
        );
        // Row 2 is "Ẩn xuống tray".
        assert_eq!(
            click_action_at_logical(50.0, PAD + ROW_H * 1.5),
            Some(TrayAction::Hide)
        );
        // The group separator just after the first two rows is not clickable.
        let sep_y = PAD + ROW_H * 2.0 + SEP_H * 0.5;
        assert!(row_at_logical(50.0, sep_y).is_none());
        // Autostart, logs, diagnostics, quit.
        assert_eq!(
            click_action_at_logical(50.0, 110.0),
            Some(TrayAction::ToggleAutostart)
        );
        assert_eq!(
            click_action_at_logical(50.0, 148.0),
            Some(TrayAction::OpenLogs)
        );
        assert_eq!(
            click_action_at_logical(50.0, 186.0),
            Some(TrayAction::WriteDiagnostics)
        );
        assert_eq!(click_action_at_logical(50.0, 233.0), Some(TrayAction::Quit));
        // Panel padding and outside coordinates do not hit any row.
        assert!(row_at_logical(50.0, 2.0).is_none());
        assert!(row_at_logical(50.0, 255.0).is_none());
        assert!(row_at_logical(2.0, 100.0).is_none());
        assert!(row_at_logical(300.0, 100.0).is_none());
    }
}
