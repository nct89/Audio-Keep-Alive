#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

//! Audio Keep-Alive — a small GPUI desktop utility that keeps a selected
//! audio output (speaker/headset) from going to sleep when nothing is playing.
//!
//! The UI follows the approved warm/light four-state design. All important
//! events (scans, device selection, stream transitions, reconnects, errors)
//! are written to `logs/events.jsonl` and `logs/audio-keepalive.log`.

mod audio;
mod devices;
mod engine;
mod events;
mod icons;
mod logging;
mod scanner;
mod settings;
mod theme;
mod tray;
mod winutil;

use devices::{AudioDevice, DeviceKind, ScanResult};
use engine::{EngineCommand, EnginePhase, EngineSnapshot};
use events::{AppEvent, TrayAction};
use gpui_x::{
    deferred, div, prelude::*, px, rgb, size, App, Bounds, Context, Div, FontWeight,
    MouseButton, SharedString, Stateful, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowOptions,
};
use gpui_x_platform::application;
use scanner::ScanCommand;
use serde_json::json;
use settings::{AppSettings, SignalProfile};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use theme::{Palette, ThemeMode};

// Windows 11 Fluent Design geometry: 36 px chrome titlebar, flush 46x36
// caption buttons, 32 px uniform controls with 5 px corner radius and 8 px
// overlay/card radius on a clean 4 px spacing grid.
const BODY_PAD_X: f32 = 20.0;
const BODY_PAD_TOP: f32 = 14.0;
const CONTROL_H: f32 = 32.0;
const CONTROL_RADIUS: f32 = 5.0;
const OVERLAY_RADIUS: f32 = 8.0;
const DEVICE_ROW_GAP: f32 = 8.0;
const SCAN_BTN_W: f32 = 98.0;
const DEVICE_SELECTOR_W: f32 =
    theme::WINDOW_W - BODY_PAD_X * 2.0 - DEVICE_ROW_GAP - SCAN_BTN_W;
const TITLEBAR_H: f32 = 36.0;
const CAPTION_BTN_W: f32 = 46.0;
const THEME_TOGGLE_W: f32 = 104.0;
const THEME_TOGGLE_H: f32 = 24.0;
const THEME_SEGMENT_W: f32 = 49.0;
const THEME_ANIM_MS: u64 = 220;

/// Tray/close policy shared with the platform close hook (Alt+F4, taskbar
/// Close, system close): with autostart enabled the window hides to the tray
/// instead of exiting; an explicit Quit temporarily allows the close through.
static AUTOSTART_ACTIVE: AtomicBool = AtomicBool::new(false);
static ALLOW_CLOSE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    None,
    Devices,
    Menu,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Off,
    Scanning,
    Starting,
    Running,
    Waiting,
    Error,
}

struct HeaderSpec {
    bg: u32,
    fg: u32,
    badge_bg: u32,
    title: String,
    badge: &'static str,
}

#[derive(Clone, Copy)]
struct ThemeAnimation {
    from: Palette,
    to: Palette,
    from_pos: f32,
    to_pos: f32,
    started: Instant,
    generation: u64,
}

struct AppView {
    scan_tx: Sender<ScanCommand>,
    engine_tx: Sender<EngineCommand>,
    last_saved_settings: Option<AppSettings>,
    devices: Vec<AudioDevice>,
    selected_id: Option<String>,
    scan_seq: u64,
    scanning: bool,
    scan_error: Option<String>,
    overlay: Overlay,
    phase: EnginePhase,
    phase_detail: Option<String>,
    enabled: bool,
    auto_start_pending: bool,
    profile: SignalProfile,
    autostart: bool,
    uptime_secs: u64,
    waiting_secs: u64,
    frames_written: u64,
    reconnects: u32,
    cpu_percent: f32,
    last_scan_duration_ms: u64,
    status_notice: Option<String>,
    log_dir: PathBuf,
    theme_mode: ThemeMode,
    theme_palette: Palette,
    theme_toggle_pos: f32,
    theme_anim: Option<ThemeAnimation>,
    theme_anim_generation: u64,
}

impl AppView {
    fn new(window: &mut Window, cx: &mut Context<Self>, from_autostart: bool) -> Self {
        let settings = settings::load();
        let log_dir = settings::log_dir();
        let autostart = winutil::autostart_enabled();
        AUTOSTART_ACTIVE.store(autostart, Ordering::SeqCst);
        ALLOW_CLOSE.store(false, Ordering::SeqCst);
        let system_appearance = window.appearance();
        let theme_mode = ThemeMode::from_appearance(system_appearance);
        let theme_palette = *theme_mode.palette();
        let theme_toggle_pos = if theme_mode.is_dark() { 1.0 } else { 0.0 };
        let (events_tx, incoming) = mpsc::channel::<AppEvent>();
        let (scan_tx, scan_rx) = mpsc::channel::<ScanCommand>();
        let (engine_tx, engine_rx) = mpsc::channel::<EngineCommand>();
        scanner::spawn_scanner(events_tx.clone(), scan_rx);
        engine::spawn_engine(events_tx.clone(), engine_rx);
        tray::spawn(events_tx.clone(), autostart);

        let enabled = settings.enabled;
        let phase = if enabled {
            EnginePhase::Starting
        } else {
            EnginePhase::Off
        };
        let view = Self {
            scan_tx,
            engine_tx,
            last_saved_settings: Some(settings.clone()),
            devices: Vec::new(),
            selected_id: settings.selected_device_id.clone(),
            scan_seq: 1,
            scanning: true,
            scan_error: None,
            overlay: Overlay::None,
            phase,
            phase_detail: None,
            enabled,
            auto_start_pending: enabled,
            profile: settings.signal_profile,
            autostart,
            uptime_secs: 0,
            waiting_secs: 0,
            frames_written: 0,
            reconnects: 0,
            cpu_percent: 0.0,
            last_scan_duration_ms: 0,
            status_notice: None,
            log_dir,
            theme_mode,
            theme_palette,
            theme_toggle_pos,
            theme_anim: None,
            theme_anim_generation: 0,
        };
        Self::start_pump(incoming, cx);
        let _ = view.scan_tx.send(ScanCommand::Scan {
            seq: view.scan_seq,
            reason: "startup".into(),
        });
        // Follow Windows light/dark changes live. GPUI's Windows backend
        // reports appearance updates for WM_SETTINGCHANGE "ImmersiveColorSet".
        cx.observe_window_appearance(window, |this, window, cx| {
            let mode = ThemeMode::from_appearance(window.appearance());
            this.apply_theme(mode, "system", cx);
        })
        .detach();
        // Alt+F4 / taskbar Close / WM_CLOSE also hide to tray while autostart
        // is enabled. The titlebar X button and tray Quit use the same policy.
        window.on_window_should_close(cx, |_, _| {
            if !AUTOSTART_ACTIVE.load(Ordering::SeqCst) || ALLOW_CLOSE.load(Ordering::SeqCst) {
                return true;
            }
            let hidden = winutil::hide_main_window();
            logging::info(
                "window_hidden_to_tray",
                json!({ "reason": "os_close_request", "hidden": hidden }),
            );
            false
        });
        logging::info(
            "theme_initial",
            json!({
                "mode": theme_mode.as_str(),
                "source": "system",
                "system_appearance": format!("{system_appearance:?}"),
            }),
        );
        // One-time trim after the initial render has settled. This frees
        // resident pages while keeping private commit/state untouched.
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(10))
                .await;
            // Never trim while minimized: GPUI may keep touching its pages
            // for the taskbar thumbnail, which would cause page-fault churn.
            // Hidden-to-tray already trims in `hide_main_window`.
            if winutil::main_window_active() {
                winutil::trim_working_set();
            }
        })
        .detach();
        logging::info(
            "app_view_ready",
            json!({
                "from_autostart": from_autostart,
                "enabled_from_settings": enabled,
                "selected_device_id": view.selected_id,
                "selected_device_name": settings.selected_device_name,
                "autostart_enabled": autostart,
                "signal_profile": format!("{:?}", view.profile),
                "log_dir": view.log_dir,
                "log_dir_exists": view.log_dir.exists(),
            }),
        );
        view
    }

    fn start_pump(mut incoming: Receiver<AppEvent>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let (rx, event) = cx
                    .background_executor()
                    .spawn(async move {
                        let event = incoming.recv().ok();
                        (incoming, event)
                    })
                    .await;
                incoming = rx;
                let Some(event) = event else {
                    break;
                };
                let alive = this.update(cx, |view, cx| view.handle_event(event, cx));
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn handle_event(&mut self, event: AppEvent, cx: &mut Context<Self>) {
        match event {
            AppEvent::Devices {
                seq,
                manual,
                reason,
                result,
                duration_ms,
            } => {
                let current_manual = manual && seq == self.scan_seq;
                match result {
                    Ok(scan) => {
                        self.last_scan_duration_ms = duration_ms;
                        self.scan_error = None;
                        if manual {
                            self.status_notice = None;
                        }
                        self.apply_scan(scan, &reason);
                        if current_manual {
                            self.scanning = false;
                        }
                    }
                    Err(error) => {
                        logging::warn(
                            "ui_devices_error",
                            json!({
                                "scan_seq": seq,
                                "manual": manual,
                                "reason": reason,
                                "error": error,
                            }),
                        );
                        if manual {
                            self.scanning = false;
                            self.scan_error = Some(error);
                        }
                    }
                }
                cx.notify();
            }
            AppEvent::Engine(snapshot) => {
                self.apply_snapshot(snapshot);
                // While hidden in the tray or minimized, GPUI needs no repaint;
                // the next snapshot after the window becomes visible redraws it.
                if winutil::main_window_active() {
                    cx.notify();
                }
            }
            AppEvent::Tray(action) => match action {
                TrayAction::Show => {
                    let shown = winutil::show_main_window();
                    logging::info("tray_action", json!({ "action": "show", "shown": shown }));
                    let _ = self.engine_tx.send(EngineCommand::RequestSnapshot);
                    cx.notify();
                }
                TrayAction::Hide => {
                    let hidden = winutil::hide_main_window();
                    logging::info("tray_action", json!({ "action": "hide", "hidden": hidden }));
                }
                TrayAction::Quit => {
                    logging::info("tray_action", json!({ "action": "quit" }));
                    self.on_quit(cx);
                }
                TrayAction::ToggleAutostart => {
                    logging::info("tray_action", json!({ "action": "toggle_autostart" }));
                    self.on_toggle_autostart(cx);
                }
                TrayAction::OpenLogs => {
                    logging::info("tray_action", json!({ "action": "open_log_folder" }));
                    self.on_open_logs(cx);
                }
                TrayAction::WriteDiagnostics => {
                    logging::info("tray_action", json!({ "action": "write_diagnostics" }));
                    self.on_write_diagnostics(cx);
                }
            },
        }
    }

    fn apply_snapshot(&mut self, snapshot: EngineSnapshot) {
        if snapshot.phase == EnginePhase::Running {
            self.status_notice = None;
        }
        self.phase = snapshot.phase;
        self.phase_detail = snapshot.detail;
        self.uptime_secs = snapshot.uptime_secs;
        self.waiting_secs = snapshot.waiting_secs;
        self.frames_written = snapshot.frames_written;
        self.reconnects = snapshot.reconnects;
        self.cpu_percent = snapshot.cpu_percent;
    }

    fn palette(&self) -> Palette {
        self.theme_palette
    }

    /// Apply an effective theme, cross-fading the palette and sliding the
    /// titlebar toggle over ~220 ms. `source` is `"system"` when Windows
    /// changed appearance or `"manual"` when the titlebar switch was clicked.
    fn apply_theme(&mut self, mode: ThemeMode, source: &'static str, cx: &mut Context<Self>) {
        // Ignore clicks on the already-selected side, including while the
        // corresponding animation is still running.
        if self.theme_mode == mode {
            return;
        }
        let from = self.theme_mode;
        let from_palette = self.theme_palette;
        let from_pos = self.theme_toggle_pos;
        let to_palette = *mode.palette();
        let to_pos = if mode.is_dark() { 1.0 } else { 0.0 };
        self.theme_mode = mode;
        self.theme_anim_generation = self.theme_anim_generation.wrapping_add(1);
        let generation = self.theme_anim_generation;
        self.theme_anim = Some(ThemeAnimation {
            from: from_palette,
            to: to_palette,
            from_pos,
            to_pos,
            started: Instant::now(),
            generation,
        });
        logging::info(
            "theme_changed",
            json!({
                "from": from.as_str(),
                "to": mode.as_str(),
                "source": source,
            }),
        );
        winutil::apply_dwm_dark_mode(mode.is_dark());
        cx.notify();
        self.start_theme_animation(cx, generation);
    }

    /// Drive the animation from the foreground executor, one 16 ms tick at a
    /// time. A newer theme change bumps the generation and lets the old task
    /// exit immediately.
    fn start_theme_animation(&mut self, cx: &mut Context<Self>, generation: u64) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let keep_going = this.update(cx, |view, cx| {
                    if view.theme_anim_generation != generation {
                        return false;
                    }
                    let more = view.step_theme_animation();
                    cx.notify();
                    more
                });
                if !matches!(keep_going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    fn step_theme_animation(&mut self) -> bool {
        let Some(anim) = self.theme_anim else {
            return false;
        };
        if anim.generation != self.theme_anim_generation {
            self.theme_anim = None;
            return false;
        }
        let raw = (anim.started.elapsed().as_secs_f32() / (THEME_ANIM_MS as f32 / 1000.0))
            .min(1.0);
        // Smoothstep: soft start/end for both the palette cross-fade and the
        // sliding pill, avoiding a harsh one-frame jump.
        let eased = raw * raw * (3.0 - 2.0 * raw);
        self.theme_palette = anim.from.lerp(anim.to, eased);
        self.theme_toggle_pos = anim.from_pos + (anim.to_pos - anim.from_pos) * eased;
        if raw >= 1.0 {
            self.theme_palette = anim.to;
            self.theme_toggle_pos = anim.to_pos;
            self.theme_anim = None;
            false
        } else {
            true
        }
    }

    fn on_select_theme(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        logging::info(
            "ui_action",
            json!({
                "action": "theme_selected",
                "requested": mode.as_str(),
                "current": self.theme_mode.as_str(),
            }),
        );
        self.apply_theme(mode, "manual", cx);
    }

    fn pick_fallback(&self) -> Option<String> {
        self.devices
            .iter()
            .find(|d| d.is_bluetooth && d.connected && d.is_default)
            .or_else(|| self.devices.iter().find(|d| d.is_bluetooth && d.connected))
            .or_else(|| self.devices.iter().find(|d| d.connected && d.is_default))
            .or_else(|| self.devices.iter().find(|d| d.connected))
            .or_else(|| self.devices.iter().find(|d| d.is_bluetooth))
            .or_else(|| self.devices.first())
            .map(|d| d.id.clone())
    }

    fn apply_scan(&mut self, scan: ScanResult, reason: &str) {
        let previous_selected = self.selected_id.clone();
        self.devices = scan.devices;
        let selected_exists = self
            .selected_id
            .as_ref()
            .map(|id| self.devices.iter().any(|device| &device.id == id))
            .unwrap_or(false);
        let mut lost_selected = false;

        if !selected_exists {
            let fallback = self.pick_fallback();
            if previous_selected.is_some() && (self.enabled || self.auto_start_pending) {
                lost_selected = true;
            }
            logging::info(
                "scan_selection_reconcile",
                json!({
                    "reason": reason,
                    "previous": previous_selected,
                    "fallback": fallback,
                    "lost_selected": lost_selected,
                    "enabled": self.enabled,
                    "auto_start_pending": self.auto_start_pending,
                }),
            );
            self.selected_id = fallback;
        }

        if lost_selected {
            logging::warn(
                "selected_device_missing",
                json!({
                    "previous": previous_selected,
                    "reason": reason,
                }),
            );
            self.enabled = false;
            self.auto_start_pending = false;
            self.phase = EnginePhase::Off;
            self.phase_detail = None;
            self.uptime_secs = 0;
            self.waiting_secs = 0;
            self.status_notice =
                Some("Không tìm thấy thiết bị đã chọn — hãy chọn lại.".into());
            let _ = self.engine_tx.send(EngineCommand::Stop);
            self.save_settings();
        } else if !selected_exists {
            // First selection or fallback while OFF.
            self.save_settings();
        }

        if self.auto_start_pending && !lost_selected {
            if let Some(device) = self.selected_device().cloned() {
                logging::info(
                    "auto_start_resume",
                    json!({
                        "device_id": device.id,
                        "device_name": device.name,
                        "connected": device.connected,
                        "endpoint_id": device.endpoint_id,
                        "bt_address": device.bt_address,
                    }),
                );
                self.auto_start_pending = false;
                self.enabled = true;
                self.phase = if device.connected {
                    EnginePhase::Starting
                } else {
                    EnginePhase::Waiting
                };
                self.phase_detail = if device.connected {
                    Some("Đang mở luồng âm thanh...".into())
                } else {
                    Some("Thiết bị chưa kết nối — sẽ tự bật khi thiết bị quay lại".into())
                };
                self.uptime_secs = 0;
                self.waiting_secs = 0;
                let _ = self.engine_tx.send(EngineCommand::Start {
                    device,
                    profile: self.profile,
                });
            } else {
                self.auto_start_pending = false;
                self.enabled = false;
                self.phase = EnginePhase::Off;
                self.phase_detail = None;
                logging::warn("auto_start_no_device", json!({}));
                self.save_settings();
            }
        } else if selected_exists && !lost_selected {
            // Keep selected metadata in sync after an auto-scan changed
            // connection/default details.
            self.save_settings();
        }
    }

    fn selected_device(&self) -> Option<&AudioDevice> {
        let id = self.selected_id.as_deref()?;
        self.devices.iter().find(|device| device.id == id)
    }

    fn device_by_id(&self, id: &str) -> Option<AudioDevice> {
        self.devices
            .iter()
            .find(|device| device.id == id)
            .cloned()
    }

    fn view_mode(&self) -> ViewMode {
        if self.scanning {
            return ViewMode::Scanning;
        }
        if !self.enabled {
            return ViewMode::Off;
        }
        match self.phase {
            EnginePhase::Running => ViewMode::Running,
            EnginePhase::Waiting => ViewMode::Waiting,
            EnginePhase::Error => ViewMode::Error,
            EnginePhase::Starting => ViewMode::Starting,
            EnginePhase::Off => ViewMode::Starting,
        }
    }

    fn header_spec(&self, mode: ViewMode) -> HeaderSpec {
        let p = self.palette();
        let name = self
            .selected_device()
            .map(|d| d.name.clone())
            .unwrap_or_else(|| "thiết bị".into());
        match mode {
            ViewMode::Off => HeaderSpec {
                bg: p.off_bg,
                fg: p.off_fg,
                badge_bg: p.off_badge,
                title: "Audio Keep-Alive đang tắt".into(),
                badge: "TẮT",
            },
            ViewMode::Scanning => HeaderSpec {
                bg: p.wait_bg,
                fg: p.wait_fg,
                badge_bg: p.wait_badge,
                title: "Đang quét thiết bị âm thanh...".into(),
                badge: "ĐANG QUÉT",
            },
            ViewMode::Starting => HeaderSpec {
                bg: p.wait_bg,
                fg: p.wait_fg,
                badge_bg: p.wait_badge,
                title: "Đang bật giữ kết nối...".into(),
                badge: "ĐANG BẬT",
            },
            ViewMode::Running => HeaderSpec {
                bg: p.on_bg,
                fg: p.on_fg,
                badge_bg: p.on_badge,
                title: "Đang giữ kết nối âm thanh".into(),
                badge: "ĐANG GIỮ KẾT NỐI",
            },
            ViewMode::Waiting => HeaderSpec {
                bg: p.wait_bg,
                fg: p.wait_fg,
                badge_bg: p.wait_badge,
                title: format!("Đang chờ {name}..."),
                badge: "ĐANG CHỜ",
            },
            ViewMode::Error => HeaderSpec {
                bg: p.wait_bg,
                fg: p.wait_fg,
                badge_bg: p.off_badge,
                title: "Không thể bật giữ kết nối".into(),
                badge: "LỖI",
            },
        }
    }

    fn status_line(&self, mode: ViewMode) -> (String, u32) {
        let p = self.palette();
        match mode {
            ViewMode::Scanning => ("Vui lòng chờ trong giây lát...".into(), p.wait_status),
            ViewMode::Running => (
                format!(
                    "Đang chạy {} · {} · CPU {:.1}%",
                    fmt_duration(self.uptime_secs),
                    self.profile.short_label(),
                    self.cpu_percent
                ),
                p.run_status,
            ),
            ViewMode::Waiting => {
                let noun = self
                    .selected_device()
                    .map(|d| match d.kind {
                        DeviceKind::Speaker => "loa",
                        DeviceKind::Headphones => "tai nghe",
                        DeviceKind::Other => "thiết bị",
                    })
                    .unwrap_or("thiết bị");
                (
                    format!(
                        "Sẽ tự bật lại khi {noun} quay lại · đã chờ {}",
                        fmt_duration(self.waiting_secs)
                    ),
                    p.wait_status,
                )
            }
            ViewMode::Starting => ("Đang mở luồng âm thanh...".into(), p.wait_status),
            ViewMode::Error => (
                self.phase_detail
                    .clone()
                    .unwrap_or_else(|| "Không thể mở luồng âm thanh — đang thử lại".into()),
                p.danger,
            ),
            ViewMode::Off => {
                if let Some(notice) = &self.status_notice {
                    let color = if notice.starts_with("Không") || notice.starts_with("Lỗi") {
                        p.danger
                    } else {
                        p.text_muted
                    };
                    return (notice.clone(), color);
                }
                if let Some(error) = &self.scan_error {
                    return (format!("Không quét được thiết bị: {error}"), p.danger);
                }
                if self.devices.is_empty() {
                    return (
                        "Chưa tìm thấy thiết bị âm thanh — nhấn Quét lại".into(),
                        p.text_muted,
                    );
                }
                if self.selected_device().is_none() {
                    return (
                        "Hãy chọn một thiết bị âm thanh".into(),
                        p.text_muted,
                    );
                }
                let text = if self.selected_device().map(|d| d.connected).unwrap_or(false) {
                    "Sẵn sàng — chọn thiết bị rồi bấm Bật"
                } else {
                    "Thiết bị chưa kết nối — bạn vẫn có thể bấm Bật để chờ"
                };
                (text.into(), p.text_muted)
            }
        }
    }

    fn detail_line(&self, mode: ViewMode) -> String {
        if mode == ViewMode::Scanning {
            return "Đang quét cổng âm thanh & thiết bị Bluetooth...".into();
        }
        match self.selected_device() {
            Some(device) => device.detail(),
            None => "Chưa có thiết bị âm thanh".into(),
        }
    }

    fn build_settings(&self) -> AppSettings {
        let device = self.selected_device();
        AppSettings {
            selected_device_id: self.selected_id.clone(),
            selected_device_name: device.map(|d| d.name.clone()),
            selected_endpoint_id: device.and_then(|d| d.endpoint_id.clone()),
            selected_bt_address: device.and_then(|d| d.bt_address.clone()),
            enabled: self.enabled,
            signal_profile: self.profile,
        }
    }

    fn save_settings(&mut self) {
        let next = self.build_settings();
        if self.last_saved_settings.as_ref() == Some(&next) {
            return;
        }
        settings::save_logged(&next);
        self.last_saved_settings = Some(next);
    }

    fn toggle_overlay(&mut self, next: Overlay, cx: &mut Context<Self>) {
        self.overlay = if self.overlay == next {
            Overlay::None
        } else {
            next
        };
        logging::debug(
            "ui_overlay",
            json!({ "overlay": match self.overlay { Overlay::None => "none", Overlay::Devices => "devices", Overlay::Menu => "menu" } }),
        );
        cx.notify();
    }

    fn close_overlay(&mut self, cx: &mut Context<Self>) {
        if self.overlay != Overlay::None {
            self.overlay = Overlay::None;
            cx.notify();
        }
    }

    fn on_scan(&mut self, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }
        self.scan_seq += 1;
        self.scanning = true;
        self.scan_error = None;
        self.status_notice = None;
        self.overlay = Overlay::None;
        logging::info(
            "ui_action",
            json!({
                "action": "scan_clicked",
                "scan_seq": self.scan_seq,
                "selected_device_id": self.selected_id,
                "enabled": self.enabled,
            }),
        );
        let _ = self.scan_tx.send(ScanCommand::Scan {
            seq: self.scan_seq,
            reason: "manual".into(),
        });
        cx.notify();
    }

    fn on_start(&mut self, cx: &mut Context<Self>) {
        if self.scanning || self.enabled {
            return;
        }
        let Some(device) = self.selected_device().cloned() else {
            self.status_notice = Some("Chưa có thiết bị âm thanh để bật.".into());
            cx.notify();
            return;
        };
        logging::info(
            "ui_action",
            json!({
                "action": "start_keepalive",
                "device_id": device.id,
                "device_name": device.name,
                "connected": device.connected,
                "endpoint_id": device.endpoint_id,
                "bt_address": device.bt_address,
                "profile": format!("{:?}", self.profile),
            }),
        );
        self.enabled = true;
        self.auto_start_pending = false;
        self.phase = if device.connected {
            EnginePhase::Starting
        } else {
            EnginePhase::Waiting
        };
        self.phase_detail = if device.connected {
            Some("Đang mở luồng âm thanh...".into())
        } else {
            Some("Thiết bị chưa kết nối — sẽ tự bật khi thiết bị quay lại".into())
        };
        self.uptime_secs = 0;
        self.waiting_secs = 0;
        self.frames_written = 0;
        self.reconnects = 0;
        self.cpu_percent = 0.0;
        self.status_notice = None;
        self.save_settings();
        let _ = self.engine_tx.send(EngineCommand::Start {
            device,
            profile: self.profile,
        });
        cx.notify();
    }

    fn on_stop(&mut self, cx: &mut Context<Self>) {
        if !self.enabled && self.phase == EnginePhase::Off {
            return;
        }
        logging::info(
            "ui_action",
            json!({
                "action": "stop_keepalive",
                "device_id": self.selected_id,
                "uptime_secs": self.uptime_secs,
                "waiting_secs": self.waiting_secs,
                "frames_written": self.frames_written,
                "reconnects": self.reconnects,
            }),
        );
        self.enabled = false;
        self.auto_start_pending = false;
        self.phase = EnginePhase::Off;
        self.phase_detail = None;
        self.uptime_secs = 0;
        self.waiting_secs = 0;
        self.frames_written = 0;
        self.reconnects = 0;
        self.cpu_percent = 0.0;
        self.status_notice = None;
        self.save_settings();
        let _ = self.engine_tx.send(EngineCommand::Stop);
        cx.notify();
    }

    fn on_select_device(&mut self, id: &str, cx: &mut Context<Self>) {
        self.overlay = Overlay::None;
        let Some(device) = self.device_by_id(id) else {
            logging::warn("ui_select_missing_device", json!({ "device_id": id }));
            cx.notify();
            return;
        };
        if self.selected_id.as_deref() == Some(id) {
            cx.notify();
            return;
        }
        let was_enabled = self.enabled;
        logging::info(
            "ui_action",
            json!({
                "action": "device_selected",
                "device_id": device.id,
                "device_name": device.name,
                "connected": device.connected,
                "was_enabled": was_enabled,
            }),
        );
        self.selected_id = Some(device.id.clone());
        self.status_notice = None;
        if was_enabled {
            self.phase = if device.connected {
                EnginePhase::Starting
            } else {
                EnginePhase::Waiting
            };
            self.phase_detail = if device.connected {
                Some("Đang chuyển sang thiết bị mới...".into())
            } else {
                Some("Thiết bị chưa kết nối — sẽ tự bật khi thiết bị quay lại".into())
            };
            self.uptime_secs = 0;
            self.waiting_secs = 0;
            self.frames_written = 0;
            self.reconnects = 0;
            self.cpu_percent = 0.0;
            self.save_settings();
            let _ = self.engine_tx.send(EngineCommand::Start {
                device,
                profile: self.profile,
            });
        } else {
            self.save_settings();
        }
        cx.notify();
    }

    fn on_open_sound_settings(&mut self, cx: &mut Context<Self>) {
        logging::info("ui_action", json!({ "action": "open_sound_settings" }));
        if let Err(error) = winutil::open_sound_settings() {
            logging::error("open_sound_settings_failed", json!({ "error": error }));
            self.status_notice = Some(format!("Không mở được cài đặt âm thanh: {error}"));
        }
        self.overlay = Overlay::None;
        cx.notify();
    }

    fn on_open_logs(&mut self, cx: &mut Context<Self>) {
        logging::info(
            "ui_action",
            json!({ "action": "open_log_folder", "log_dir": self.log_dir }),
        );
        if let Err(error) = winutil::open_folder(&self.log_dir) {
            logging::error("open_log_folder_failed", json!({ "error": error }));
            self.status_notice = Some(format!("Không mở được thư mục log: {error}"));
        }
        self.overlay = Overlay::None;
        cx.notify();
    }

    fn on_write_diagnostics(&mut self, cx: &mut Context<Self>) {
        let snapshot = EngineSnapshot {
            phase: self.phase,
            detail: self.phase_detail.clone(),
            device_id: self.selected_id.clone(),
            device_name: self.selected_device().map(|d| d.name.clone()),
            endpoint_id: self.selected_device().and_then(|d| d.endpoint_id.clone()),
            uptime_secs: self.uptime_secs,
            waiting_secs: self.waiting_secs,
            frames_written: self.frames_written,
            reconnects: self.reconnects,
            cpu_percent: self.cpu_percent,
            profile: format!("{:?}", self.profile),
        };
        let enabled = self.enabled;
        let autostart = self.autostart;
        let selected_id = self.selected_id.clone();
        let devices = self.devices.clone();
        let last_scan_duration_ms = self.last_scan_duration_ms;
        let log_dir = self.log_dir.clone();
        self.status_notice = Some("Đã ghi chẩn đoán vào log.".into());
        self.overlay = Overlay::None;
        cx.notify();
        // `power_diagnostics` spawns 3 `powercfg` subprocesses; run off the UI
        // thread so clicking the menu item never stalls GPUI rendering.
        cx.background_executor()
            .spawn(async move {
                logging::info(
                    "diagnostic_snapshot",
                    json!({
                        "action": "user_requested",
                        "version": env!("CARGO_PKG_VERSION"),
                        "enabled": enabled,
                        "autostart": autostart,
                        "selected_id": selected_id,
                        "devices": devices,
                        "engine": snapshot,
                        "last_scan_duration_ms": last_scan_duration_ms,
                        "power": devices::power_diagnostics(),
                        "settings_path": settings::settings_path(),
                        "log_paths": logging::paths(),
                    }),
                );
                logging::info("ui_action", json!({ "action": "write_diagnostics" }));
                if let Err(error) = winutil::open_folder(&log_dir) {
                    logging::error("open_log_folder_failed", json!({ "error": error }));
                }
            })
            .detach();
    }

    fn on_toggle_autostart(&mut self, cx: &mut Context<Self>) {
        let next = !self.autostart;
        logging::info(
            "ui_action",
            json!({
                "action": "toggle_autostart",
                "requested": next,
                "exe": std::env::current_exe().ok().map(|p| p.to_string_lossy().to_string()),
            }),
        );
        match winutil::set_autostart(next) {
            Ok(()) => {
                self.autostart = winutil::autostart_enabled();
                logging::info(
                    "autostart_changed",
                    json!({ "enabled": self.autostart, "command": winutil::autostart_command() }),
                );
                // Tray icon exists while "Khởi động cùng Windows" is enabled.
                AUTOSTART_ACTIVE.store(self.autostart, Ordering::SeqCst);
                tray::set_visible(self.autostart);
                self.status_notice = Some(if self.autostart {
                    "Đã bật khởi động cùng Windows.".into()
                } else {
                    "Đã tắt khởi động cùng Windows.".into()
                });
            }
            Err(error) => {
                logging::error("autostart_change_failed", json!({ "error": error }));
                self.status_notice = Some(format!("Lỗi khởi động cùng Windows: {error}"));
            }
        }
        self.overlay = Overlay::None;
        cx.notify();
    }

    fn on_quit(&mut self, cx: &mut Context<Self>) {
        logging::info(
            "ui_action",
            json!({
                "action": "quit",
                "enabled": self.enabled,
                "phase": self.phase.as_str(),
                "frames_written": self.frames_written,
            }),
        );
        self.save_settings();
        ALLOW_CLOSE.store(true, Ordering::SeqCst);
        let _ = self.engine_tx.send(EngineCommand::Shutdown);
        tray::shutdown();
        cx.quit();
    }

    // ---------------------------------------------------------------------
    // Rendering helpers
    // ---------------------------------------------------------------------

    fn theme_segment(
        &self,
        id: &'static str,
        label: &'static str,
        icon_kind: &'static str,
        fg: u32,
        weight: FontWeight,
        target: ThemeMode,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .w(px(THEME_SEGMENT_W))
            .h_full()
            .rounded(px(9.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(3.5))
            .cursor_pointer()
            .text_size(px(10.5))
            .font_weight(weight)
            .text_color(rgb(fg))
            .child(icons::icon(icon_kind, rgb(fg), 11.))
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| this.on_select_theme(target, cx)))
    }

    /// Compact Fluent-style Sáng/Tối switch for the titlebar. A blue pill
    /// slides between the two labels while the palette cross-fades; the
    /// selected side always reflects the effective theme. Windows appearance
    /// changes update it automatically; clicking selects a theme for this run.
    fn theme_toggle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let pos = self.theme_toggle_pos.clamp(0.0, 1.0);
        let left_fg = theme::lerp_color(p.toggle_selected_fg, p.toggle_idle_fg, pos);
        let right_fg = theme::lerp_color(p.toggle_selected_fg, p.toggle_idle_fg, 1.0 - pos);
        let left_weight = if pos < 0.5 {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        };
        let right_weight = if pos >= 0.5 {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        };
        let indicator_left = 2.0 + THEME_SEGMENT_W * pos;
        div()
            .id("theme-toggle")
            .relative()
            .w(px(THEME_TOGGLE_W))
            .h(px(THEME_TOGGLE_H))
            .p(px(2.))
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(p.toggle_border))
            .bg(rgb(p.toggle_track))
            .flex()
            .items_center()
            .child(
                div()
                    .absolute()
                    .top(px(2.))
                    .left(px(indicator_left))
                    .w(px(THEME_SEGMENT_W))
                    .h(px(18.))
                    .rounded(px(9.))
                    .bg(rgb(p.toggle_selected_bg)),
            )
            .child(self.theme_segment(
                "theme-light-btn",
                "Sáng",
                "sun",
                left_fg,
                left_weight,
                ThemeMode::Light,
                cx,
            ))
            .child(self.theme_segment(
                "theme-dark-btn",
                "Tối",
                "moon",
                right_fg,
                right_weight,
                ThemeMode::Dark,
                cx,
            ))
    }

    fn titlebar(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let minimize = div()
            .id("window-minimize")
            .w(px(CAPTION_BTN_W))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(p.title_min_hover)))
            .window_control_area(WindowControlArea::Min)
            .on_click(cx.listener(|this, _, window, cx| {
                logging::info(
                    "ui_action",
                    json!({
                        "action": "window_minimize",
                        "autostart": this.autostart,
                        "hide_to_tray": this.autostart,
                    }),
                );
                if this.autostart {
                    // Tray mode: minimize behaves like close and hides to the
                    // tray, so the resident working set can be trimmed (GPUI
                    // keeps a taskbar-minimized window alive for thumbnails
                    // and page-faults if trimmed while iconic).
                    let hidden = winutil::hide_main_window();
                    logging::info(
                        "window_hidden_to_tray",
                        json!({ "reason": "window_minimize_autostart", "hidden": hidden }),
                    );
                } else {
                    window.minimize_window();
                }
                cx.notify();
            }))
            .child(icons::icon_centered("minus", rgb(p.title_button_icon), 11.));
        let close = div()
            .id("window-close")
            .group("win-close")
            .w(px(CAPTION_BTN_W))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(p.title_close_hover)))
            .window_control_area(WindowControlArea::Close)
            .on_click(cx.listener(|this, _, window, cx| {
                let hide_to_tray = this.autostart;
                logging::info(
                    "ui_action",
                    json!({
                        "action": "window_close",
                        "enabled": this.enabled,
                        "autostart": this.autostart,
                        "hide_to_tray": hide_to_tray,
                    }),
                );
                if hide_to_tray {
                    let hidden = winutil::hide_main_window();
                    logging::info(
                        "window_hidden_to_tray",
                        json!({ "reason": "window_close_autostart", "hidden": hidden }),
                    );
                } else {
                    cx.notify();
                    window.remove_window();
                }
            }))
            .child(
                icons::icon_centered("close", rgb(p.title_button_icon), 11.)
                    .group_hover("win-close", |style| style.text_color(rgb(0xFFFFFF))),
            );
        div()
            .h(px(TITLEBAR_H))
            .flex_shrink_0()
            .w_full()
            .bg(rgb(p.titlebar_bg))
            .flex()
            .items_center()
            .child(
                div()
                    .pl(px(BODY_PAD_X))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h_full()
                    .flex_grow(1.)
                    .window_control_area(WindowControlArea::Drag)
                    // 16x16 app icon aligned with the body grid + 12.5 px title.
                    .child(
                        div()
                            .w(px(16.))
                            .h(px(16.))
                            .rounded(px(4.))
                            .bg(rgb(0xFBFAF7))
                            .border_1()
                            .border_color(rgb(0xDDD8CF))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(0.9))
                            .child(
                                div()
                                    .w(px(1.8))
                                    .h(px(4.5))
                                    .rounded_full()
                                    .bg(rgb(0x1587E8)),
                            )
                            .child(
                                div()
                                    .w(px(1.8))
                                    .h(px(8.2))
                                    .rounded_full()
                                    .bg(rgb(0x0C7DE0)),
                            )
                            .child(
                                div()
                                    .w(px(1.8))
                                    .h(px(9.0))
                                    .rounded_full()
                                    .bg(rgb(0x0D8BE6)),
                            )
                            .child(
                                div()
                                    .w(px(1.8))
                                    .h(px(4.8))
                                    .rounded_full()
                                    .bg(rgb(0x18A8EA)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.title_text))
                            .child("Audio Keep-Alive"),
                    ),
            )
            .child(self.theme_toggle(cx))
            .child(div().w(px(8.)))
            .child(minimize)
            .child(close)
    }

    fn header_element(&self, spec: &HeaderSpec) -> Div {
        let p = self.palette();
        div()
            .h(px(44.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px(px(14.))
            .rounded(px(OVERLAY_RADIUS))
            .bg(rgb(spec.bg))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(spec.fg))
                    .child(spec.title.clone()),
            )
            .child(
                div()
                    .px(px(8.))
                    .py(px(3.5))
                    .rounded(px(CONTROL_RADIUS))
                    .bg(rgb(spec.badge_bg))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.badge_text))
                    .child(spec.badge),
            )
    }

    fn device_selector(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let scanning = self.scanning;
        let selected = self.selected_device().cloned();

        let border = if scanning {
            p.border_soft
        } else {
            p.border
        };
        let bg = if scanning { p.combo_scanning_bg } else { p.surface };
        let mut combo = div()
            .id("device-combo")
            .w(px(DEVICE_SELECTOR_W))
            .min_w(px(0.))
            .h(px(CONTROL_H))
            .rounded(px(CONTROL_RADIUS))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(bg))
            .flex()
            .items_center()
            .gap(px(7.))
            .px(px(11.));

        if scanning {
            combo = combo
                .child(icons::icon("refresh", rgb(p.combo_scan_icon), 15.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(13.))
                        .text_color(rgb(p.text_faint))
                        .child("Đang tìm thiết bị..."),
                )
                .child(icons::icon("chevron", rgb(p.combo_scan_chevron), 14.5));
        } else if let Some(device) = &selected {
            let type_label = device.type_label();
            let state_label = device.state_label();
            let state_color = if device.connected {
                p.on_fg
            } else {
                p.wait_fg
            };
            let mut texts = div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(13.));
            texts = texts
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text_strong))
                        .child(device.name.clone()),
                )
                .child(
                    div()
                        .text_color(rgb(p.text_muted))
                        .child(format!("  ·  {type_label}  ·  ")),
                )
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(state_color))
                        .child(state_label),
                );
            combo = combo
                .child(icons::icon(device_kind_icon(device), rgb(p.combo_icon), 15.5))
                .child(texts);
            if !device.connected {
                combo = combo.child(
                    div()
                        .w(px(6.5))
                        .h(px(6.5))
                        .rounded_full()
                        .bg(rgb(p.wait_badge)),
                );
            }
            combo = combo.child(icons::icon("chevron", rgb(p.combo_chevron), 14.5));
        } else {
            combo = combo
                .child(icons::icon("alert", rgb(p.combo_alert), 15.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(13.))
                        .text_color(rgb(p.text_faint))
                        .child("Chưa có thiết bị âm thanh"),
                )
                .child(icons::icon("chevron", rgb(p.combo_chevron), 14.5));
        }

        if !scanning {
            combo = combo
                .cursor_pointer()
                .hover(move |style| {
                    style
                        .bg(rgb(p.combo_hover_bg))
                        .border_color(rgb(p.border_strong))
                })
                .on_click(cx.listener(|this, _, _, cx| this.toggle_overlay(Overlay::Devices, cx)));
        }
        combo
    }

    fn device_popup(&self, cx: &mut Context<Self>) -> gpui_x::Deferred {
        let p = self.palette();
        let mut panel = div()
            .w(px(DEVICE_SELECTOR_W))
            .rounded(px(OVERLAY_RADIUS))
            .bg(rgb(p.menu_bg))
            .border_1()
            .border_color(rgb(p.border))
            .shadow_lg()
            .p(px(4.))
            .occlude()
            .flex()
            .flex_col();

        if self.devices.is_empty() {
            panel = panel
                .child(
                    div()
                        .px(px(10.))
                        .pt(px(7.))
                        .pb(px(3.))
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.text_strong))
                        .child("Không tìm thấy thiết bị âm thanh"),
                )
                .child(
                    div()
                        .px(px(10.))
                        .pb(px(8.))
                        .text_size(px(11.))
                        .text_color(rgb(p.text_muted))
                        .child("Bật Bluetooth/loa rồi nhấn Quét lại."),
                );
        } else {
            for (index, device) in self.devices.iter().enumerate() {
                let selected = self.selected_id.as_deref() == Some(device.id.as_str());
                let device_id = device.id.clone();
                let mut row = div()
                    .id(SharedString::from(format!("device-option-{index}")))
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(9.))
                    .rounded(px(CONTROL_RADIUS))
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(p.menu_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.on_select_device(&device_id, cx)
                    }))
                    .child(icons::icon(
                        device_kind_icon(device),
                        rgb(p.combo_icon),
                        17.,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(px(13.))
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(rgb(p.text_strong))
                            .child(device.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(if device.connected {
                                p.text_muted
                            } else {
                                p.wait_fg
                            }))
                            .child(device.state_label()),
                    );
                if selected {
                    row = row.child(icons::icon("check", rgb(p.blue), 16.));
                }
                panel = panel.child(row);
            }
        }

        deferred(
            div()
                .absolute()
                .top(px(CONTROL_H + 5.0))
                .left_0()
                .occlude()
                .child(panel),
        )
        .with_priority(20)
    }

    fn menu_popup(&self, cx: &mut Context<Self>) -> gpui_x::Deferred {
        let p = self.palette();
        let panel = div()
            .w(px(258.))
            .rounded(px(OVERLAY_RADIUS))
            .bg(rgb(p.menu_bg))
            .border_1()
            .border_color(rgb(p.border))
            .shadow_lg()
            .p(px(5.))
            .occlude()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(10.))
                    .pt(px(7.))
                    .pb(px(7.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text_strong))
                            .child("Audio Keep-Alive"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(p.text_faint))
                            .child(format!("GPUI · Rust · v{}", env!("CARGO_PKG_VERSION"))),
                    ),
            )
            .child(menu_separator(p))
            .child(menu_row(
                "menu-autostart",
                "Khởi động cùng Windows",
                "windows",
                self.autostart,
                p,
                cx,
                |this, cx| this.on_toggle_autostart(cx),
            ))
            .child(menu_row(
                "menu-open-logs",
                "Mở thư mục log",
                "folder",
                false,
                p,
                cx,
                |this, cx| this.on_open_logs(cx),
            ))
            .child(menu_row(
                "menu-diagnostics",
                "Ghi chẩn đoán & mở log",
                "activity",
                false,
                p,
                cx,
                |this, cx| this.on_write_diagnostics(cx),
            ))
            .child(menu_separator(p))
            .child(menu_row(
                "menu-quit",
                "Thoát",
                "power",
                false,
                p,
                cx,
                |this, cx| this.on_quit(cx),
            ));

        deferred(
            div()
                .absolute()
                .right_0()
                .bottom(px(CONTROL_H + 6.0))
                .occlude()
                .child(panel),
        )
        .with_priority(20)
    }
}

fn device_kind_icon(device: &AudioDevice) -> &'static str {
    if device.is_bluetooth {
        "bluetooth"
    } else if device.kind == DeviceKind::Headphones {
        "headphones"
    } else {
        "speaker"
    }
}

fn main_button(
    id: &'static str,
    label: &'static str,
    icon_kind: &'static str,
    enabled: bool,
    primary: bool,
    palette: Palette,
    cx: &mut Context<AppView>,
    action: impl Fn(&mut AppView, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let p = palette;
    let (bg, border, fg, icon_color) = if !enabled {
        (
            p.disabled_bg,
            p.disabled_border,
            p.disabled_text,
            p.disabled_icon,
        )
    } else if primary {
        (p.blue, p.blue, p.blue_icon, p.blue_icon)
    } else {
        (
            p.surface,
            p.border,
            p.text_strong,
            p.text_muted,
        )
    };

    let mut button = div()
        .id(id)
        .h(px(CONTROL_H))
        .rounded(px(CONTROL_RADIUS))
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(bg))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(fg))
        .child(icons::icon(icon_kind, rgb(icon_color), 14.5))
        .child(label);
    if enabled {
        button = button.cursor_pointer();
        button = if primary {
            button.hover(move |style| style.bg(rgb(p.blue_hover)))
        } else {
            button.hover(move |style| style.bg(rgb(p.surface_hover)))
        };
        button = button.on_click(cx.listener(move |this, _, _, cx| action(this, cx)));
    }
    button
}

fn outline_button(
    id: &'static str,
    label: &'static str,
    icon_kind: &'static str,
    icon_right: bool,
    enabled: bool,
    palette: Palette,
    cx: &mut Context<AppView>,
    action: impl Fn(&mut AppView, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let p = palette;
    let (fg, icon_color) = if enabled {
        (p.text_strong, p.outline_icon)
    } else {
        (p.disabled_text, p.disabled_icon)
    };
    let mut button = div()
        .id(id)
        .h(px(CONTROL_H))
        .rounded(px(CONTROL_RADIUS))
        .border_1()
        .border_color(rgb(if enabled {
            p.border
        } else {
            p.disabled_border
        }))
        .bg(rgb(if enabled {
            p.surface
        } else {
            p.disabled_bg
        }))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg));
    if icon_right {
        button = button
            .child(label)
            .child(icons::icon(icon_kind, rgb(icon_color), 14.5));
    } else {
        button = button
            .child(icons::icon(icon_kind, rgb(icon_color), 14.5))
            .child(label);
    }
    if enabled {
        button = button
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(p.surface_hover)))
            .on_click(cx.listener(move |this, _, _, cx| action(this, cx)));
    }
    button
}

fn menu_separator(palette: Palette) -> Div {
    div()
        .h(px(1.))
        .mx(px(4.))
        .my(px(4.))
        .bg(rgb(palette.menu_separator))
}

fn menu_row(
    id: &'static str,
    label: &'static str,
    icon_kind: &'static str,
    checked: bool,
    palette: Palette,
    cx: &mut Context<AppView>,
    action: impl Fn(&mut AppView, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let p = palette;
    let mut row = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(9.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(CONTROL_RADIUS))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(p.menu_hover)))
        .child(icons::icon(icon_kind, rgb(p.text_muted), 16.))
        .child(
            div()
                .flex_1()
                .text_size(px(13.))
                .text_color(rgb(p.text))
                .child(label),
        );
    if checked {
        row = row.child(icons::icon("check", rgb(p.blue), 16.));
    }
    row.on_click(cx.listener(move |this, _, _, cx| action(this, cx)))
}

fn fmt_duration(total_secs: u64) -> String {
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

impl Render for AppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let mode = self.view_mode();
        let header = self.header_spec(mode);
        let (status_text, status_color) = self.status_line(mode);
        let detail_text = self.detail_line(mode);
        let selected = self.selected_device().cloned();
        let can_start = !self.scanning && !self.enabled && selected.is_some();
        let can_stop = !self.scanning && self.enabled;

        let mut root = div()
            .id("audio-keep-alive-root")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .font_family("Segoe UI");

        root = root.child(self.titlebar(cx));

        let mut body = div()
            .flex()
            .flex_col()
            .flex_1()
            .px(px(BODY_PAD_X))
            .pt(px(BODY_PAD_TOP))
            .pb(px(16.));

        body = body.child(self.header_element(&header));

        body = body.child(
            div()
                .mt(px(12.))
                .mb(px(5.))
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(p.section_label))
                .child("THIẾT BỊ ÂM THANH"),
        );

        // Device selector row + dropdown popup.
        let mut device_row = div()
            .relative()
            .flex()
            .w_full()
            .gap(px(DEVICE_ROW_GAP));
        device_row = device_row.child(self.device_selector(cx));
        let scanning = self.scanning;
        device_row = device_row.child(
            outline_button(
                "scan-btn",
                if scanning { "Đang quét" } else { "Quét lại" },
                "refresh",
                false,
                !scanning,
                p,
                cx,
                |this, cx| this.on_scan(cx),
            )
            .w(px(SCAN_BTN_W)),
        );
        if self.overlay == Overlay::Devices {
            let popup = self.device_popup(cx);
            device_row = device_row.child(popup);
        }
        body = body.child(device_row);

        body = body.child(
            div()
                .mt(px(6.))
                .text_size(px(12.))
                .text_color(rgb(p.text_muted))
                .child(detail_text),
        );

        let mut button_row = div().mt(px(12.)).flex().w_full().gap(px(8.));
        button_row = button_row
            .child(
                main_button(
                    "start-btn",
                    "Bật giữ kết nối",
                    "play",
                    can_start,
                    can_start,
                    p,
                    cx,
                    |this, cx| this.on_start(cx),
                )
                .flex_1(),
            )
            .child(
                main_button(
                    "stop-btn",
                    "Tắt giữ kết nối",
                    "pause",
                    can_stop,
                    can_stop,
                    p,
                    cx,
                    |this, cx| this.on_stop(cx),
                )
                .flex_1(),
            );
        body = body.child(button_row);

        body = body.child(
            div()
                .mt(px(8.))
                .text_size(px(12.))
                .text_color(rgb(status_color))
                .child(status_text),
        );

        // Bottom row: Open Windows sound settings + Menu (with popup).
        let mut bottom_row = div().mt(px(12.)).flex().w_full().gap(px(8.));
        bottom_row = bottom_row.child(
            outline_button(
                "open-sound-btn",
                "Mở cài đặt âm thanh",
                "speaker",
                false,
                true,
                p,
                cx,
                |this, cx| this.on_open_sound_settings(cx),
            )
            .flex_1(),
        );
        let mut menu_area = div().relative().flex_1();
        menu_area = menu_area.child(
            outline_button(
                "menu-btn",
                "Menu",
                "dots",
                true,
                true,
                p,
                cx,
                |this, cx| this.toggle_overlay(Overlay::Menu, cx),
            )
            .w_full(),
        );
        if self.overlay == Overlay::Menu {
            let popup = self.menu_popup(cx);
            menu_area = menu_area.child(popup);
        }
        bottom_row = bottom_row.child(menu_area);
        body = body.child(bottom_row);

        root = root.child(body);

        if self.overlay != Overlay::None {
            root = root.child(
                deferred(
                    div()
                        .absolute()
                        .top(px(TITLEBAR_H))
                        .left_0()
                        .w(px(720.))
                        .h(px(520.))
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| this.close_overlay(cx)),
                        ),
                )
                .with_priority(1),
            );
        }

        root
    }
}

fn init_logging_and_dirs(args: &[String]) -> (bool, PathBuf) {
    let console = cfg!(debug_assertions) || args.iter().any(|a| a == "--console");
    let log_dir = settings::log_dir();
    let _ = logging::init(&log_dir, console);
    (console, log_dir)
}

fn print_scan_json() -> i32 {
    crate::audio::ensure_com();
    match devices::scan() {
        Ok(scan) => {
            let scan_path = settings::log_dir().join("scan-latest.json");
            let text = serde_json::to_string_pretty(&scan).unwrap_or_default();
            if let Err(error) = std::fs::write(&scan_path, &text) {
                logging::error(
                    "cli_scan_write_failed",
                    json!({ "path": scan_path, "error": error.to_string() }),
                );
            }
            logging::info(
                "cli_scan",
                json!({
                    "device_count": scan.devices.len(),
                    "duration_ms": scan.duration_ms,
                    "scan_path": scan_path,
                    "devices": scan.devices,
                }),
            );
            println!("{text}");
            0
        }
        Err(error) => {
            logging::error("cli_scan_failed", json!({ "error": error }));
            eprintln!("scan failed: {error}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (console, log_dir) = init_logging_and_dirs(&args);
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    logging::info(
        "app_boot",
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "exe": std::env::current_exe().ok().map(|p| p.to_string_lossy().to_string()),
            "cwd": std::env::current_dir().ok().map(|p| p.to_string_lossy().to_string()),
            "manifest_dir": manifest_dir,
            "log_dir": log_dir,
            "console": console,
            "args": args,
            "os": "windows",
        }),
    );

    if args.iter().any(|arg| arg == "--scan") {
        let code = print_scan_json();
        logging::info("app_exit", json!({ "reason": "cli_scan", "code": code }));
        std::process::exit(code);
    }

    let from_autostart = args.iter().any(|arg| arg == "--autostart");
    let guard = winutil::InstanceGuard::acquire();
    if guard.already_running() {
        if from_autostart {
            logging::info("second_instance_ignored", json!({ "reason": "autostart" }));
        } else if winutil::show_main_window() {
            // A second launch (desktop shortcut etc.) wakes the instance that
            // may be hidden in the tray instead of showing an error dialog.
            logging::info("second_instance_focus_existing", json!({}));
        } else {
            logging::warn("second_instance_blocked", json!({}));
            winutil::show_already_running_message();
        }
        logging::info("app_exit", json!({ "reason": "second_instance" }));
        return;
    }

    // When Windows starts us via the Run entry with autostart still enabled,
    // keep the window hidden under the tray icon and keep-alive running.
    let start_hidden = from_autostart && winutil::autostart_enabled();
    application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _window_id| {
            logging::info("window_closed", json!({}));
            if cx.windows().is_empty() {
                tray::shutdown();
                logging::info("app_exit", json!({ "reason": "window_closed" }));
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(
            None,
            size(px(theme::WINDOW_W), px(theme::WINDOW_H)),
            cx,
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Audio Keep-Alive 1.0".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                is_resizable: false,
                window_min_size: Some(size(px(theme::WINDOW_W), px(theme::WINDOW_H))),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| AppView::new(window, cx, from_autostart)),
        )
        .expect("open Audio Keep-Alive window");
        winutil::apply_round_corners();
        if start_hidden {
            let hidden = winutil::hide_main_window();
            logging::info(
                "started_hidden_to_tray",
                json!({ "hidden": hidden, "autostart": true }),
            );
        } else {
            cx.activate(true);
        }
    });

    drop(guard);
    logging::info("app_exit", json!({ "reason": "event_loop_returned" }));
}
