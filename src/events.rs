//! Events sent from background worker threads to the GPUI app.

use crate::devices::ScanResult;
use crate::engine::EngineSnapshot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    Hide,
    Quit,
    ToggleAutostart,
    OpenLogs,
    WriteDiagnostics,
}

#[derive(Clone, Debug)]
pub enum AppEvent {
    Devices {
        seq: u64,
        manual: bool,
        reason: String,
        result: Result<ScanResult, String>,
        duration_ms: u64,
    },
    Engine(EngineSnapshot),
    Tray(TrayAction),
}
