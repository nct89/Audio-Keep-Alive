//! Audio output + Bluetooth device discovery on Windows.
//!
//! We combine two Windows views:
//! * Core Audio / MMDevices render endpoints (what WASAPI can actually open).
//! * `Enum\BTHENUM` + `BTHPORT` registry data (paired Bluetooth devices, MAC,
//!   Class of Device), including devices that are paired but currently off.
//!
//! The two are joined by the Bluetooth MAC found in the endpoint's device
//! interface path (`BTHENUM\{0000110B...}\...&<MAC>_...`). This is the same
//! mapping verified on this machine for LG SP2(B2), HUAWEI FreeBuds SE 4 ANC
//! and Soundcore R100.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

const MM_RENDER_ROOT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";
const BTHENUM_ENUM_ROOT: &str = r"SYSTEM\CurrentControlSet\Enum\BTHENUM";
const BTHPORT_DEVICES_ROOT: &str = r"SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices";

const PROP_DESC: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},2";
const PROP_DEVICE_NAME: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},26";
const PROP_DEVICE_INTERFACE: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},39";
const PROP_FRIENDLY_NAME: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},14";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Speaker,
    Headphones,
    Other,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioDevice {
    /// Stable app identity: `bt:<MAC>` for Bluetooth, `ep:<endpoint-guid>` otherwise.
    pub id: String,
    pub name: String,
    pub kind: DeviceKind,
    pub is_bluetooth: bool,
    pub connected: bool,
    pub is_default: bool,
    pub bt_address: Option<String>,
    /// Full WASAPI endpoint id, e.g. `{0.0.0.00000000}.{endpoint-guid}`.
    pub endpoint_id: Option<String>,
    pub endpoint_guid: Option<String>,
    pub container_id: Option<String>,
    /// `A2DP`, `HFP`, `WASAPI` ...
    pub profile: String,
    pub sample_rate: Option<u32>,
}

impl AudioDevice {
    pub fn type_label(&self) -> &'static str {
        match (self.is_bluetooth, self.kind) {
            (true, DeviceKind::Speaker) => "Loa Bluetooth",
            (true, DeviceKind::Headphones) => "Tai nghe Bluetooth",
            (true, DeviceKind::Other) => "Thiết bị Bluetooth",
            (false, DeviceKind::Speaker) => "Loa",
            (false, DeviceKind::Headphones) => "Tai nghe",
            (false, DeviceKind::Other) => "Thiết bị âm thanh",
        }
    }

    pub fn state_label(&self) -> &'static str {
        if self.connected {
            "Đã kết nối"
        } else {
            "Chưa kết nối"
        }
    }

    /// Small detail line under the selector. Mirrors the reference UI:
    /// `Mặc định · A2DP · WASAPI 48 kHz`.
    pub fn detail(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.connected {
            parts.push(if self.is_default {
                "Mặc định".into()
            } else {
                "Không mặc định".into()
            });
        } else {
            parts.push("Chờ kết nối".into());
        }
        if self.profile != "WASAPI" && !self.profile.is_empty() {
            parts.push(self.profile.clone());
        }
        match self.sample_rate {
            Some(rate) => parts.push(format!("WASAPI {} kHz", rate / 1000)),
            None => parts.push("WASAPI".into()),
        }
        parts.join(" · ")
    }

}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanResult {
    pub devices: Vec<AudioDevice>,
    pub default_endpoint_id: Option<String>,
    pub duration_ms: u64,
    pub active_endpoints: usize,
    pub paired_bluetooth: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActiveEndpoint {
    pub endpoint_id: String,
    pub endpoint_guid: String,
    pub is_default: bool,
    pub profile: String,
    pub sample_rate: Option<u32>,
}

#[derive(Clone, Debug)]
struct RawEndpoint {
    guid: String,
    endpoint_id: String,
    desc: String,
    device_name: String,
    name: String,
    active: bool,
    default: bool,
    bt_mac: Option<String>,
    profile: String,
    kind: DeviceKind,
    sample_rate: Option<u32>,
}

#[derive(Clone, Debug)]
struct RawBtDevice {
    mac: String,
    name: String,
    container_id: Option<String>,
    cod: u32,
}

fn trim_nul(value: &str) -> String {
    value.trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_string()
}

fn get_prop(key: &RegKey, name: &str) -> Option<String> {
    key.get_value::<String, _>(name)
        .ok()
        .map(|v| trim_nul(&v))
        .filter(|v| !v.is_empty())
}

fn get_prop_any(key: &RegKey, name: &str) -> Option<String> {
    if let Some(v) = get_prop(key, name) {
        return Some(v);
    }
    key.get_raw_value(name).ok().and_then(|raw| {
        let bytes = raw.bytes;
        if bytes.len() >= 2 && bytes.len() % 2 == 0 {
            let words: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            let s = String::from_utf16_lossy(&words);
            let s = trim_nul(&s);
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        } else {
            None
        }
    })
}

/// Extract the 12-hex-digit Bluetooth MAC from a BTHENUM device interface path.
pub fn mac_from_interface_path(path: &str) -> Option<String> {
    let lower = path.to_ascii_lowercase();
    if !lower.contains("bthenum") {
        return None;
    }
    let tail = path.rsplit('\\').next()?;
    let tail = tail.split('_').next()?;
    let candidate = tail.rsplit('&').next()?;
    if candidate.len() == 12 && candidate.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(candidate.to_ascii_uppercase())
    } else {
        None
    }
}

fn kind_from_text(text: &str) -> DeviceKind {
    let lower = text.to_ascii_lowercase();
    if [
        "headphone", "headset", "buds", "freebuds", "airpods", "earbud", "earphone", "tws",
        "wh-", "wf-", "soundcore",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        DeviceKind::Headphones
    } else if ["speaker", "soundbar", "sound bar", "loa", "sp2", "boombox", "party"]
        .iter()
        .any(|word| lower.contains(word))
    {
        DeviceKind::Speaker
    } else {
        DeviceKind::Other
    }
}

fn kind_from_cod(cod: u32) -> Option<DeviceKind> {
    let major = (cod >> 8) & 0x1f;
    if major != 0x04 {
        return None;
    }
    let minor = (cod >> 2) & 0x3f;
    match minor {
        0x01 | 0x02 | 0x06 | 0x07 => Some(DeviceKind::Headphones),
        0x05 | 0x0a | 0x0f => Some(DeviceKind::Speaker),
        _ => None,
    }
}

fn is_audio_cod(cod: u32) -> bool {
    ((cod >> 8) & 0x1f) == 0x04
}

fn kind_for_device(name: &str, desc: &str, cod: u32, known: Option<DeviceKind>) -> DeviceKind {
    kind_from_cod(cod)
        .or(known)
        .or_else(|| {
            let by_desc = kind_from_text(desc);
            if by_desc != DeviceKind::Other {
                Some(by_desc)
            } else {
                None
            }
        })
        .or_else(|| {
            let by_name = kind_from_text(name);
            if by_name != DeviceKind::Other {
                Some(by_name)
            } else {
                None
            }
        })
        .unwrap_or(DeviceKind::Other)
}

fn read_bt_devices() -> Vec<RawBtDevice> {
    let mut result = Vec::new();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(enum_root) = hklm.open_subkey(BTHENUM_ENUM_ROOT) else {
        crate::logging::warn(
            "bt_registry_unavailable",
            serde_json::json!({ "key": BTHENUM_ENUM_ROOT }),
        );
        return result;
    };
    let bthport = hklm.open_subkey(BTHPORT_DEVICES_ROOT).ok();

    for key_name in enum_root.enum_keys().flatten() {
        let upper = key_name.to_ascii_uppercase();
        let Some(mac) = upper.strip_prefix("DEV_") else {
            continue;
        };
        if mac.len() != 12 || !mac.chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let Ok(device_key) = enum_root.open_subkey(&key_name) else {
            continue;
        };
        let Some(instance_name) = device_key.enum_keys().flatten().next() else {
            continue;
        };
        let Ok(instance_key) = device_key.open_subkey(&instance_name) else {
            continue;
        };
        let name = get_prop(&instance_key, "FriendlyName").unwrap_or_default();
        let container_id = get_prop(&instance_key, "ContainerID");
        let cod = bthport
            .as_ref()
            .and_then(|root| root.open_subkey(mac.to_ascii_lowercase()).ok())
            .and_then(|key| key.get_value::<u32, _>("COD").ok())
            .unwrap_or(0);
        result.push(RawBtDevice {
            mac: mac.to_string(),
            name,
            container_id,
            cod,
        });
    }
    result.sort_by(|a, b| a.mac.cmp(&b.mac));
    result
}

/// `probe_audio = true` reads names and asks Core Audio for the default
/// endpoint and mix format — needed for the UI device list. The engine's
/// 500 ms/1 s endpoint watchdog passes `false`: it only needs the registry
/// interface path + DeviceState, so it avoids COM probes and default-device
/// lookups entirely.
fn read_render_endpoints(probe_audio: bool) -> Result<Vec<RawEndpoint>, String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let root = hklm
        .open_subkey(MM_RENDER_ROOT)
        .map_err(|e| format!("open {MM_RENDER_ROOT}: {e}"))?;
    let probe = if probe_audio {
        crate::audio::AudioProbe::new()
    } else {
        None
    };
    let default_id = probe
        .as_ref()
        .and_then(|p| p.default_render_endpoint_id());
    let mut result = Vec::new();

    for key_name in root.enum_keys().flatten() {
        if !key_name.starts_with('{') {
            continue;
        }
        let Ok(key) = root.open_subkey(&key_name) else {
            continue;
        };
        let state: u32 = key.get_value("DeviceState").unwrap_or(0);
        let active = (state & 1) == 1;
        // Watchdog mode only inspects active endpoints; skip disconnected keys
        // before opening `Properties` or reading device interface paths.
        if !probe_audio && !active {
            continue;
        }
        let Ok(props) = key.open_subkey("Properties") else {
            continue;
        };
        let interface_path = get_prop_any(&props, PROP_DEVICE_INTERFACE).unwrap_or_default();
        let (desc, device_name, friendly) = if probe_audio {
            (
                get_prop_any(&props, PROP_DESC).unwrap_or_default(),
                get_prop_any(&props, PROP_DEVICE_NAME).unwrap_or_default(),
                get_prop_any(&props, PROP_FRIENDLY_NAME).unwrap_or_default(),
            )
        } else {
            (String::new(), String::new(), String::new())
        };

        let name = if !probe_audio {
            String::new()
        } else if !friendly.is_empty() {
            friendly
        } else if !device_name.is_empty() {
            format!("{desc} ({device_name})")
        } else {
            desc.clone()
        };

        let bt_mac = mac_from_interface_path(&interface_path);
        let lower_path = interface_path.to_ascii_lowercase();
        let profile = if bt_mac.is_some() || lower_path.contains("bthenum") {
            if lower_path.contains("{0000110b-") {
                "A2DP"
            } else if lower_path.contains("{0000111e-") || desc.to_ascii_lowercase().contains("headset") {
                "HFP"
            } else {
                "Bluetooth"
            }
        } else {
            "WASAPI"
        }
        .to_string();

        let endpoint_id = format!("{{0.0.0.00000000}}.{key_name}");
        let default = probe_audio
            && default_id
                .as_deref()
                .map(|id| id.eq_ignore_ascii_case(&endpoint_id))
                .unwrap_or(false);
        let sample_rate = if probe_audio && active {
            probe.as_ref().and_then(|p| p.probe_mix_rate(&endpoint_id))
        } else {
            None
        };
        let kind = if probe_audio {
            kind_from_text(&format!("{desc} {name}"))
        } else {
            DeviceKind::Other
        };
        result.push(RawEndpoint {
            guid: key_name.clone(),
            endpoint_id,
            desc,
            device_name,
            name,
            active,
            default,
            bt_mac,
            profile,
            kind,
            sample_rate,
        });
    }
    Ok(result)
}

fn pick_best_endpoint<'a>(endpoints: &[&'a RawEndpoint]) -> Option<&'a RawEndpoint> {
    endpoints
        .iter()
        .copied()
        .max_by_key(|ep| {
            let a2dp = ep.profile == "A2DP";
            let looks_like_output =
                !ep.desc.to_ascii_lowercase().contains("headset") && !ep.name.to_ascii_lowercase().contains("hands-free");
            let default = ep.default;
            (ep.active, a2dp, looks_like_output, default)
        })
}

/// Scan all currently known output devices.
///
/// Bluetooth devices are always listed while paired (connected or not) so the
/// user can select a speaker/headset before turning it on; the engine will
/// wait for it to connect. Non-Bluetooth outputs are listed only while active.
pub fn scan() -> Result<ScanResult, String> {
    let started = Instant::now();
    crate::audio::ensure_com();
    let endpoints = read_render_endpoints(true)?;
    let bt_raw = read_bt_devices();

    let mut by_mac: HashMap<String, Vec<&RawEndpoint>> = HashMap::new();
    for ep in &endpoints {
        if let Some(mac) = &ep.bt_mac {
            by_mac.entry(mac.clone()).or_default().push(ep);
        }
    }

    let mut devices: Vec<AudioDevice> = Vec::new();
    let mut seen_macs: HashSet<String> = HashSet::new();
    let active_endpoint_count = endpoints.iter().filter(|e| e.active).count();

    for bt in &bt_raw {
        let eps = by_mac.get(&bt.mac).cloned().unwrap_or_default();
        let active_eps: Vec<&RawEndpoint> = eps.iter().copied().filter(|e| e.active).collect();
        let active = pick_best_endpoint(&active_eps);
        // A real Bluetooth audio output is either class Audio/Video (major
        // class 4: speaker, headphones, soundbar...) or exposes an A2DP render
        // endpoint. A paired phone (major class 2, HFP only) only exposes
        // an HFP audio-gateway endpoint, so it must not be listed as a target.
        let has_a2dp = eps.iter().any(|e| e.profile == "A2DP");
        let is_audio = is_audio_cod(bt.cod) || has_a2dp;
        if !is_audio {
            continue;
        }
        let known_kind = eps
            .iter()
            .map(|e| e.kind)
            .find(|k| *k != DeviceKind::Other);
        let kind = kind_for_device(&bt.name, "", bt.cod, known_kind);
        let name = if !bt.name.is_empty() {
            bt.name.clone()
        } else if let Some(ep) = active {
            ep.device_name.clone()
        } else if let Some(ep) = eps.first() {
            ep.device_name.clone()
        } else {
            format!("Bluetooth {}", bt.mac)
        };
        let (endpoint_id, endpoint_guid, is_default, profile, sample_rate) = match active {
            Some(ep) => (
                Some(ep.endpoint_id.clone()),
                Some(ep.guid.clone()),
                ep.default,
                ep.profile.clone(),
                ep.sample_rate,
            ),
            None => (None, None, false, "A2DP".to_string(), None),
        };
        seen_macs.insert(bt.mac.clone());
        devices.push(AudioDevice {
            id: format!("bt:{}", bt.mac),
            name,
            kind,
            is_bluetooth: true,
            connected: active.is_some(),
            is_default,
            bt_address: Some(bt.mac.clone()),
            endpoint_id,
            endpoint_guid,
            container_id: bt.container_id.clone(),
            profile,
            sample_rate,
        });
    }

    // Active Bluetooth endpoints whose device was not in Enum\BTHENUM (fallback),
    // plus active non-Bluetooth outputs (HDMI, USB, analog...).
    let mut seen_endpoint_guids: HashSet<String> = HashSet::new();
    for ep in endpoints.iter().filter(|e| e.active) {
        if let Some(mac) = &ep.bt_mac {
            if let Some(device) = devices.iter_mut().find(|d| d.bt_address.as_deref() == Some(mac.as_str())) {
                if !device.connected {
                    device.connected = true;
                    device.endpoint_id = Some(ep.endpoint_id.clone());
                    device.endpoint_guid = Some(ep.guid.clone());
                    device.is_default = ep.default;
                    device.profile = ep.profile.clone();
                    device.sample_rate = ep.sample_rate;
                }
                continue;
            }
            if seen_macs.contains(mac) {
                continue;
            }
            seen_macs.insert(mac.clone());
            devices.push(AudioDevice {
                id: format!("bt:{mac}"),
                name: if ep.device_name.is_empty() {
                    ep.name.clone()
                } else {
                    ep.device_name.clone()
                },
                kind: kind_for_device(&ep.name, &ep.desc, 0, Some(ep.kind)),
                is_bluetooth: true,
                connected: true,
                is_default: ep.default,
                bt_address: Some(mac.clone()),
                endpoint_id: Some(ep.endpoint_id.clone()),
                endpoint_guid: Some(ep.guid.clone()),
                container_id: None,
                profile: ep.profile.clone(),
                sample_rate: ep.sample_rate,
            });
            continue;
        }
        if ep.name.trim().is_empty() || ep.guid.is_empty() {
            continue;
        }
        if !seen_endpoint_guids.insert(ep.guid.clone()) {
            continue;
        }
        devices.push(AudioDevice {
            id: format!("ep:{}", ep.guid),
            name: ep.name.clone(),
            kind: ep.kind,
            is_bluetooth: false,
            connected: true,
            is_default: ep.default,
            bt_address: None,
            endpoint_id: Some(ep.endpoint_id.clone()),
            endpoint_guid: Some(ep.guid.clone()),
            container_id: None,
            profile: "WASAPI".into(),
            sample_rate: ep.sample_rate,
        });
    }

    devices.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| b.is_default.cmp(&a.is_default))
            .then_with(|| b.is_bluetooth.cmp(&a.is_bluetooth))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });

    let paired_bt_audio = devices.iter().filter(|d| d.is_bluetooth).count();
    Ok(ScanResult {
        devices,
        default_endpoint_id: default_id_or_endpoint(&endpoints),
        duration_ms: started.elapsed().as_millis() as u64,
        active_endpoints: active_endpoint_count,
        paired_bluetooth: paired_bt_audio,
    })
}

fn default_id_or_endpoint(endpoints: &[RawEndpoint]) -> Option<String> {
    endpoints.iter().find(|e| e.default).map(|e| e.endpoint_id.clone())
}

/// Resolve the currently active WASAPI endpoint for a selected device.
/// This is used by the audio engine while waiting for a paired device to
/// reappear and to detect that a running stream lost its endpoint.
pub fn resolve_active_endpoint(device: &AudioDevice) -> Option<ActiveEndpoint> {
    let endpoints = read_render_endpoints(false).ok()?;
    let active: Vec<&RawEndpoint> = endpoints.iter().filter(|e| e.active).collect();

    let candidates: Vec<&RawEndpoint> = if let Some(mac) = &device.bt_address {
        active
            .iter()
            .copied()
            .filter(|ep| ep.bt_mac.as_deref() == Some(mac.as_str()))
            .collect()
    } else if let Some(endpoint_id) = &device.endpoint_id {
        active
            .iter()
            .copied()
            .filter(|ep| ep.endpoint_id.eq_ignore_ascii_case(endpoint_id))
            .collect()
    } else {
        Vec::new()
    };

    let ep = pick_best_endpoint(&candidates)?;
    Some(ActiveEndpoint {
        endpoint_id: ep.endpoint_id.clone(),
        endpoint_guid: ep.guid.clone(),
        is_default: ep.default,
        profile: ep.profile.clone(),
        sample_rate: ep.sample_rate,
    })
}

/// Lightweight snapshot of power-related facts for diagnostics. This does not
/// modify any setting; it only records what Windows/powercfg currently reports.
pub fn power_diagnostics() -> serde_json::Value {
    use std::process::Command;
    let run = |args: &[&str]| -> String {
        Command::new("powercfg")
            .args(args)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let active = run(&["/getactivescheme"]);
    let usb = run(&["/query", "SCHEME_CURRENT", "2a737441-1930-4402-8d77-b2bebba308a3", "48e6b7a6-50f5-4782-a5d4-53bb8f07e226"]);
    let sleep = run(&["/query", "SCHEME_CURRENT", "238c9fa8-0aad-41ed-83f4-97be242c8f20", "29f6c1db-86da-48c5-9fdb-f2b67b1f44da"]);
    serde_json::json!({
        "active_scheme": active.lines().next().unwrap_or(""),
        "usb_selective_suspend": usb.lines().rev().take(3).collect::<Vec<_>>(),
        "sleep_after": sleep.lines().rev().take(3).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bt_mac_from_interface_path() {
        let path = r"{1}.BTHENUM\{0000110B-0000-1000-8000-00805F9B34FB}_LOCALMFG&0002\7&20BF3426&0&A1B2C3D4E5F6_C00000000";
        assert_eq!(mac_from_interface_path(path).as_deref(), Some("A1B2C3D4E5F6"));
        assert_eq!(mac_from_interface_path(r"INTELAUDIO\CTLR_DEV_7728"), None);
    }

    #[test]
    fn classifies_cod_minor() {
        assert_eq!(kind_from_cod(0x342428), Some(DeviceKind::Speaker)); // LG SP2
        assert_eq!(kind_from_cod(0x240418), Some(DeviceKind::Headphones)); // HUAWEI
        assert_eq!(kind_from_cod(0x240404), Some(DeviceKind::Headphones)); // Soundcore
        assert_eq!(kind_from_cod(0x000000), None);
    }

    #[test]
    fn kind_from_text_names() {
        assert_eq!(kind_from_text("LG SP2(B2)"), DeviceKind::Speaker);
        assert_eq!(kind_from_text("HUAWEI FreeBuds SE 4 ANC"), DeviceKind::Headphones);
        assert_eq!(kind_from_text("Soundcore R100"), DeviceKind::Headphones);
    }
}
