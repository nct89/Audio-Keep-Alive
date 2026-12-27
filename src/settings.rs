//! Persistent settings and application paths.
//!
//! Settings live next to the project (or in `AUDIO_KEEP_ALIVE_HOME` when set)
//! so logs, configuration and source stay together on this machine.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SignalProfile {
    /// 18 kHz at -60 dBFS + 1 kHz at -78 dBFS. Verified on LG SP2.
    #[default]
    Ultrasonic,
    /// Adds more audible-band energy for firmware that ignores ultrasound.
    AudibleGuard,
    /// Zero samples; for devices that only need an active A2DP stream.
    Silence,
}

impl SignalProfile {
    pub fn short_label(self) -> &'static str {
        match self {
            SignalProfile::Ultrasonic => "18 kHz guard",
            SignalProfile::AudibleGuard => "dải nghe",
            SignalProfile::Silence => "im lặng",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppSettings {
    pub selected_device_id: Option<String>,
    pub selected_device_name: Option<String>,
    pub selected_endpoint_id: Option<String>,
    pub selected_bt_address: Option<String>,
    pub enabled: bool,
    pub signal_profile: SignalProfile,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            selected_device_id: None,
            selected_device_name: None,
            selected_endpoint_id: None,
            selected_bt_address: None,
            enabled: false,
            signal_profile: SignalProfile::Ultrasonic,
        }
    }
}

/// The repository/app home. All demo logs and settings on this machine live here.
pub fn app_home() -> PathBuf {
    if let Some(custom) = std::env::var_os("AUDIO_KEEP_ALIVE_HOME") {
        return PathBuf::from(custom);
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest.exists() {
        return manifest;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn log_dir() -> PathBuf {
    app_home().join("logs")
}

pub fn settings_path() -> PathBuf {
    app_home().join("settings.json")
}

pub fn load() -> AppSettings {
    let path = settings_path();
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<AppSettings>(&text) {
            Ok(settings) => {
                crate::logging::info(
                    "settings_loaded",
                    serde_json::json!({
                        "path": path,
                        "selected_device_id": settings.selected_device_id,
                        "selected_device_name": settings.selected_device_name,
                        "enabled": settings.enabled,
                        "signal_profile": format!("{:?}", settings.signal_profile),
                    }),
                );
                settings
            }
            Err(error) => {
                let backup = path.with_extension("json.corrupt");
                let _ = fs::copy(&path, &backup);
                crate::logging::warn(
                    "settings_corrupt",
                    serde_json::json!({
                        "path": path,
                        "error": error.to_string(),
                        "backup": backup,
                    }),
                );
                AppSettings::default()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            crate::logging::info(
                "settings_default",
                serde_json::json!({ "path": path, "reason": "not_found" }),
            );
            AppSettings::default()
        }
        Err(error) => {
            crate::logging::warn(
                "settings_read_failed",
                serde_json::json!({ "path": path, "error": error.to_string() }),
            );
            AppSettings::default()
        }
    }
}

pub fn save(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    let temp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("serialize settings: {e}"))?;
    fs::write(&temp, text).map_err(|e| format!("write {}: {e}", temp.display()))?;
    fs::rename(&temp, &path).map_err(|e| format!("replace {}: {e}", path.display()))?;
    crate::logging::debug(
        "settings_saved",
        serde_json::json!({
            "path": path,
            "selected_device_id": settings.selected_device_id,
            "selected_device_name": settings.selected_device_name,
            "enabled": settings.enabled,
            "signal_profile": format!("{:?}", settings.signal_profile),
        }),
    );
    Ok(())
}

pub fn save_logged(settings: &AppSettings) {
    if let Err(error) = save(settings) {
        crate::logging::error("settings_save_failed", serde_json::json!({ "error": error }));
    }
}
