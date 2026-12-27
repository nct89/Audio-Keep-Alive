//! Background device-scan worker.
//!
//! Manual scans (startup button) always report back and are logged. Periodic
//! auto scans only emit an event when the device snapshot actually changes, so
//! the UI updates when a speaker is turned on/off without spamming the log.

use crate::devices;
use crate::events::AppEvent;
use crate::logging;
use crate::winutil;
use serde_json::json;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// Auto-scan cadence while the window is actually visible. The engine keeps a
/// cheap endpoint watchdog (1 s) for audio loss; the UI list does not need a
/// registry + Core Audio scan every 2 seconds.
const AUTO_SCAN_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Clone, Debug)]
pub enum ScanCommand {
    Scan { seq: u64, reason: String },
}

pub fn spawn_scanner(event_tx: Sender<AppEvent>, cmd_rx: Receiver<ScanCommand>) {
    let _ = std::thread::Builder::new()
        .name("device-scanner".into())
        .spawn(move || {
            logging::info("scanner_thread_started", json!({}));
            run_scanner(event_tx, cmd_rx);
            logging::info("scanner_thread_exit", json!({}));
        });
}

fn digest_of(scan: &devices::ScanResult) -> String {
    serde_json::to_string(&scan.devices).unwrap_or_default()
}

fn device_briefs(scan: &devices::ScanResult) -> Vec<serde_json::Value> {
    scan.devices
        .iter()
        .map(|d| {
            json!({
                "id": d.id,
                "name": d.name,
                "kind": d.kind,
                "connected": d.connected,
                "default": d.is_default,
                "endpoint_id": d.endpoint_id,
                "bt_address": d.bt_address,
                "profile": d.profile,
                "sample_rate": d.sample_rate,
            })
        })
        .collect()
}

fn run_scanner(event_tx: Sender<AppEvent>, cmd_rx: Receiver<ScanCommand>) {
    let mut last_digest: Option<String> = None;
    let mut last_error: Option<String> = None;
    loop {
        let (seq, reason) = match cmd_rx.recv_timeout(AUTO_SCAN_INTERVAL) {
            Ok(ScanCommand::Scan { seq, reason }) => (seq, reason),
            Err(RecvTimeoutError::Timeout) => {
                // Hidden in tray or minimized: don't burn CPU scanning for a
                // UI nobody is looking at. The next tick after the window is
                // visible again refreshes the list within 5 seconds; manual
                // scans always run immediately.
                if !winutil::main_window_active() {
                    continue;
                }
                (0u64, "auto".to_string())
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };
        let manual = seq != 0;
        let started = Instant::now();
        if manual {
            logging::info(
                "scan_started",
                json!({ "scan_seq": seq, "reason": reason, "manual": true }),
            );
        }
        let scan_outcome = devices::scan();
        // Keep the "Đang quét" state visible long enough for the user to see
        // that scanning actually happened. The scan itself is fast (~10 ms);
        // this sleep happens on the background thread and never blocks the UI.
        if manual {
            let elapsed = started.elapsed();
            let minimum = Duration::from_millis(320);
            if elapsed < minimum {
                std::thread::sleep(minimum - elapsed);
            }
        }
        match scan_outcome {
            Ok(scan) => {
                let duration_ms = started.elapsed().as_millis() as u64;
                let digest = digest_of(&scan);
                let changed = last_digest.as_deref() != Some(digest.as_str());
                if manual || changed {
                    if manual {
                        logging::info(
                            "scan_finished",
                            json!({
                                "scan_seq": seq,
                                "reason": reason,
                                "duration_ms": duration_ms,
                                "device_count": scan.devices.len(),
                                "connected_count": scan.devices.iter().filter(|d| d.connected).count(),
                                "bluetooth_count": scan.devices.iter().filter(|d| d.is_bluetooth).count(),
                                "default_endpoint_id": scan.default_endpoint_id,
                                "devices": device_briefs(&scan),
                            }),
                        );
                    } else {
                        logging::info(
                            "scan_auto_changed",
                            json!({
                                "duration_ms": duration_ms,
                                "device_count": scan.devices.len(),
                                "devices": device_briefs(&scan),
                            }),
                        );
                    }
                    last_digest = Some(digest);
                    last_error = None;
                    let _ = event_tx.send(AppEvent::Devices {
                        seq,
                        manual,
                        reason,
                        result: Ok(scan),
                        duration_ms,
                    });
                }
            }
            Err(error) => {
                if manual || last_error.as_deref() != Some(error.as_str()) {
                    logging::error(
                        "scan_failed",
                        json!({
                            "scan_seq": seq,
                            "reason": reason,
                            "error": error,
                            "duration_ms": started.elapsed().as_millis() as u64,
                        }),
                    );
                    last_error = Some(error.clone());
                    if manual {
                        let _ = event_tx.send(AppEvent::Devices {
                            seq,
                            manual,
                            reason,
                            result: Err(error),
                            duration_ms: started.elapsed().as_millis() as u64,
                        });
                    }
                }
            }
        }
    }
}
