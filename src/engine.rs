//! Keep-alive engine state machine.
//!
//! Runs on its own worker thread. The UI sends `Start`/`Stop` commands and
//! receives `EngineSnapshot` events. The worker owns the WASAPI stream and
//! polls the selected endpoint's state so it can wait for a paired Bluetooth
//! device to return, reopen the stream, and log every transition.

use crate::audio::{self, WasapiStream};
use crate::devices::{self, AudioDevice};
use crate::events::AppEvent;
use crate::logging;
use crate::settings::SignalProfile;
use crate::winutil;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnginePhase {
    Off,
    Starting,
    Running,
    Waiting,
    Error,
}

impl EnginePhase {
    pub fn as_str(self) -> &'static str {
        match self {
            EnginePhase::Off => "off",
            EnginePhase::Starting => "starting",
            EnginePhase::Running => "running",
            EnginePhase::Waiting => "waiting",
            EnginePhase::Error => "error",
        }
    }
}

#[derive(Clone, Debug)]
pub enum EngineCommand {
    Start {
        device: AudioDevice,
        profile: SignalProfile,
    },
    Stop,
    RequestSnapshot,
    Shutdown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EngineSnapshot {
    pub phase: EnginePhase,
    pub detail: Option<String>,
    pub device_id: Option<String>,
    pub device_name: Option<String>,
    pub endpoint_id: Option<String>,
    pub uptime_secs: u64,
    pub waiting_secs: u64,
    pub frames_written: u64,
    pub reconnects: u32,
    pub cpu_percent: f32,
    pub profile: String,
}

/// Spawn the keep-alive worker. Returns immediately.
pub fn spawn_engine(event_tx: Sender<AppEvent>, cmd_rx: Receiver<EngineCommand>) {
    let _ = std::thread::Builder::new()
        .name("keepalive-engine".into())
        .spawn(move || {
            audio::ensure_com();
            logging::info(
                "engine_thread_started",
                json!({ "profile_default": "Ultrasonic" }),
            );
            let mut runner = EngineRunner::new(event_tx, cmd_rx);
            runner.run();
            logging::info("engine_thread_exit", json!({}));
        });
}

struct EngineRunner {
    tx: Sender<AppEvent>,
    rx: Receiver<EngineCommand>,
    enabled: bool,
    target: Option<AudioDevice>,
    profile: SignalProfile,
    stream: Option<WasapiStream>,
    stream_endpoint: Option<String>,
    phase: EnginePhase,
    detail: Option<String>,
    started_at: Option<Instant>,
    waiting_since: Option<Instant>,
    frames_written: u64,
    reconnects: u32,
    ever_started: bool,
    last_probe: Instant,
    last_open_attempt: Option<Instant>,
    open_backoff: Duration,
    open_failures: u32,
    last_error: Option<String>,
    last_snapshot_at: Instant,
    last_heartbeat_log: Instant,
    cpu_last_sample: (Instant, f64),
    cpu_percent: f32,
    shutdown: bool,
}

impl EngineRunner {
    fn new(tx: Sender<AppEvent>, rx: Receiver<EngineCommand>) -> Self {
        let now = Instant::now();
        Self {
            tx,
            rx,
            enabled: false,
            target: None,
            profile: SignalProfile::Ultrasonic,
            stream: None,
            stream_endpoint: None,
            phase: EnginePhase::Off,
            detail: None,
            started_at: None,
            waiting_since: None,
            frames_written: 0,
            reconnects: 0,
            ever_started: false,
            last_probe: now - Duration::from_secs(1),
            last_open_attempt: None,
            open_backoff: Duration::from_millis(500),
            open_failures: 0,
            last_error: None,
            last_snapshot_at: now,
            last_heartbeat_log: now,
            cpu_last_sample: (now, audio::process_cpu_seconds().unwrap_or(0.0)),
            cpu_percent: 0.0,
            shutdown: false,
        }
    }

    fn next_wait(&self, now: Instant) -> Option<Duration> {
        if !self.enabled {
            // While OFF there is no stream to feed and no endpoint to watch:
            // sleep until a Start/RequestSnapshot/Shutdown command arrives.
            return None;
        }
        if self.stream.is_some() {
            // 80 ms still leaves >100 ms headroom in the 200 ms WASAPI buffer
            // and cuts streaming wakeups to 12.5/s.
            return Some(Duration::from_millis(80));
        }
        // Waiting / Error without an open stream: wake only when the 1 s
        // endpoint probe (or visible UI snapshot) is due instead of every 80 ms.
        let until_probe = Duration::from_millis(1000)
            .saturating_sub(now.duration_since(self.last_probe));
        Some(until_probe.clamp(Duration::from_millis(50), Duration::from_millis(1000)))
    }

    fn run(&mut self) {
        loop {
            let received = match self.next_wait(Instant::now()) {
                None => match self.rx.recv() {
                    Ok(command) => Some(command),
                    Err(_) => {
                        logging::info("engine_command_channel_closed", json!({}));
                        self.stop_stream("channel_closed");
                        break;
                    }
                },
                Some(timeout) => match self.rx.recv_timeout(timeout) {
                    Ok(command) => Some(command),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        logging::info("engine_command_channel_closed", json!({}));
                        self.stop_stream("channel_closed");
                        break;
                    }
                },
            };
            if let Some(command) = received {
                self.handle_command(command);
            }
            if self.shutdown {
                break;
            }
            let now = Instant::now();
            if self.enabled {
                self.tick_io(now);
            }
            if self.enabled && now.duration_since(self.last_snapshot_at) >= Duration::from_secs(1) {
                self.last_snapshot_at = now;
                // Only push periodic UI updates when the window is visible;
                // phase transitions via `set_phase` and `RequestSnapshot` on
                // tray restore still update immediately.
                if winutil::main_window_active() {
                    self.update_cpu(now);
                    self.send_snapshot();
                }
            }
            if now.duration_since(self.last_heartbeat_log) >= Duration::from_secs(60) {
                self.last_heartbeat_log = now;
                if self.enabled {
                    self.update_cpu(now);
                    self.log_heartbeat();
                }
            }
        }
        self.stop_stream("runner_exit");
    }

    fn handle_command(&mut self, command: EngineCommand) {
        match command {
            EngineCommand::Start { device, profile } => {
                let target_changed = self
                    .target
                    .as_ref()
                    .map(|t| t.id != device.id)
                    .unwrap_or(true);
                let profile_changed = profile != self.profile;
                logging::info(
                    "engine_command_start",
                    json!({
                        "device_id": device.id,
                        "device_name": device.name,
                        "connected": device.connected,
                        "bt_address": device.bt_address,
                        "endpoint_id": device.endpoint_id,
                        "profile": format!("{:?}", profile),
                        "target_changed": target_changed,
                        "profile_changed": profile_changed,
                        "was_running": self.stream.is_some(),
                    }),
                );

                if target_changed {
                    self.stop_stream("switch_target");
                    self.reconnects = 0;
                    self.ever_started = false;
                    self.frames_written = 0;
                }
                if profile_changed {
                    self.stop_stream("profile_changed");
                    self.profile = profile;
                }

                self.enabled = true;
                self.target = Some(device.clone());
                self.last_error = None;
                self.open_failures = 0;
                self.open_backoff = Duration::from_millis(500);
                self.last_open_attempt = None;
                self.last_probe = Instant::now() - Duration::from_secs(1);

                if self.stream.is_some() && !target_changed && !profile_changed {
                    // Same target/profile is already running; nothing to restart.
                    self.send_snapshot();
                    return;
                }

                if device.connected {
                    self.waiting_since = None;
                    self.set_phase(
                        EnginePhase::Starting,
                        Some("Đang mở luồng âm thanh...".into()),
                    );
                } else {
                    self.waiting_since = Some(Instant::now());
                    self.set_phase(
                        EnginePhase::Waiting,
                        Some("Thiết bị chưa kết nối — sẽ tự bật khi thiết bị quay lại".into()),
                    );
                }
            }
            EngineCommand::Stop => {
                logging::info(
                    "engine_command_stop",
                    json!({
                        "device_id": self.target.as_ref().map(|d| d.id.clone()),
                        "frames_written": self.frames_written,
                        "uptime_secs": self.started_at.map(|t| t.elapsed().as_secs()),
                    }),
                );
                self.enabled = false;
                self.stop_stream("user_stop");
                self.target = None;
                self.waiting_since = None;
                self.last_error = None;
                self.set_phase(EnginePhase::Off, None);
            }
            EngineCommand::RequestSnapshot => {
                let now = Instant::now();
                self.update_cpu(now);
                self.last_snapshot_at = now;
                self.send_snapshot();
            }
            EngineCommand::Shutdown => {
                logging::info("engine_command_shutdown", json!({}));
                self.enabled = false;
                self.stop_stream("shutdown");
                self.target = None;
                self.shutdown = true;
            }
        }
    }

    fn tick_io(&mut self, now: Instant) {
        let Some(target) = self.target.clone() else {
            return;
        };

        // Registry-only endpoint check (no Core Audio probes), once per second.
        // WASAPI write errors are handled immediately in the write path below.
        if now.duration_since(self.last_probe) >= Duration::from_millis(1000) {
            self.last_probe = now;
            match devices::resolve_active_endpoint(&target) {
                Some(active) => {
                    if self.stream.is_some()
                        && self.stream_endpoint.as_deref() != Some(active.endpoint_id.as_str())
                    {
                        logging::warn(
                            "stream_endpoint_changed",
                            json!({
                                "device_id": target.id,
                                "old_endpoint": self.stream_endpoint,
                                "new_endpoint": active.endpoint_id,
                            }),
                        );
                        self.stop_stream("endpoint_changed");
                        self.waiting_since = Some(now);
                        self.last_open_attempt = None;
                        self.open_backoff = Duration::from_millis(500);
                        self.open_failures = 0;
                    }
                    if self.stream.is_none() {
                        self.try_open(&active, now);
                    }
                }
                None => {
                    if self.stream.is_some() {
                        logging::warn(
                            "device_lost",
                            json!({
                                "device_id": target.id,
                                "device_name": target.name,
                                "bt_address": target.bt_address,
                                "endpoint_id": self.stream_endpoint,
                                "frames_written": self.frames_written,
                            }),
                        );
                        self.stop_stream("device_lost");
                        self.waiting_since = Some(now);
                        self.last_open_attempt = None;
                        self.open_backoff = Duration::from_millis(500);
                        self.open_failures = 0;
                    }
                    if self.phase != EnginePhase::Waiting {
                        self.waiting_since.get_or_insert(now);
                        self.last_open_attempt = None;
                        self.open_backoff = Duration::from_millis(500);
                        self.open_failures = 0;
                        self.set_phase(
                            EnginePhase::Waiting,
                            Some("Thiết bị chưa kết nối — sẽ tự bật khi thiết bị quay lại".into()),
                        );
                        logging::info(
                            "engine_waiting",
                            json!({
                                "device_id": target.id,
                                "device_name": target.name,
                                "bt_address": target.bt_address,
                            }),
                        );
                    }
                }
            }
        }

        // Feed the WASAPI buffer. Do not hold a borrow of self.stream while
        // mutating other fields.
        let write_result = if let Some(stream) = self.stream.as_mut() {
            stream.write_available().map(|frames| {
                (
                    frames,
                    stream.profile(),
                    stream.endpoint_id().to_string(),
                    stream.frames_written(),
                )
            })
        } else {
            Ok((0, self.profile, String::new(), 0))
        };
        match write_result {
            Ok((frames, _profile, _endpoint, _total)) => {
                self.frames_written += frames as u64;
            }
            Err(error) => {
                logging::error(
                    "stream_write_failed",
                    json!({
                        "device_id": target.id,
                        "endpoint_id": self.stream_endpoint,
                        "error": error,
                        "frames_written": self.frames_written,
                    }),
                );
                self.stop_stream("write_error");
                self.started_at = None;
                self.waiting_since = Some(now);
                self.last_open_attempt = None;
                self.open_backoff = Duration::from_millis(500);
                self.open_failures = 0;
                self.set_phase(
                    EnginePhase::Waiting,
                    Some("Luồng âm thanh tạm dừng — đang thử mở lại".into()),
                );
            }
        }
    }

    fn try_open(&mut self, active: &devices::ActiveEndpoint, now: Instant) {
        if let Some(last) = self.last_open_attempt {
            if now.duration_since(last) < self.open_backoff {
                return;
            }
        }
        self.last_open_attempt = Some(now);
        let Some(target) = self.target.clone() else {
            return;
        };
        let should_log_attempt =
            self.open_failures < 3 || self.open_failures % 20 == 0;
        if should_log_attempt {
            logging::info(
                "stream_open_attempt",
                json!({
                    "device_id": target.id,
                    "device_name": target.name,
                    "endpoint_id": active.endpoint_id,
                    "sample_rate": active.sample_rate,
                    "profile": format!("{:?}", self.profile),
                    "attempt": self.open_failures.saturating_add(1),
                    "backoff_ms": self.open_backoff.as_millis() as u64,
                }),
            );
        }
        match WasapiStream::open(&active.endpoint_id, self.profile) {
            Ok(stream) => {
                let sample_rate = stream.sample_rate();
                let channels = stream.channels();
                let buffer_frames = stream.buffer_frames();
                let was_reconnect = self.ever_started;
                if was_reconnect {
                    self.reconnects = self.reconnects.saturating_add(1);
                }
                self.ever_started = true;
                self.stream_endpoint = Some(active.endpoint_id.clone());
                self.stream = Some(stream);
                self.started_at = Some(Instant::now());
                self.waiting_since = None;
                self.open_failures = 0;
                self.open_backoff = Duration::from_millis(500);
                self.last_error = None;
                logging::info(
                    if was_reconnect {
                        "stream_reconnected"
                    } else {
                        "stream_started"
                    },
                    json!({
                        "device_id": target.id,
                        "device_name": target.name,
                        "endpoint_id": active.endpoint_id,
                        "sample_rate": sample_rate,
                        "channels": channels,
                        "buffer_frames": buffer_frames,
                        "profile": format!("{:?}", self.profile),
                        "reconnects": self.reconnects,
                    }),
                );
                self.set_phase(EnginePhase::Running, None);
            }
            Err(error) => {
                let error_changed = self.last_error.as_deref() != Some(error.as_str());
                self.open_failures = self.open_failures.saturating_add(1);
                // Fast retry (0.5..5 s) for transient glitches; escalate cap
                // to 30 s after repeated failures so a broken endpoint never
                // spins or floods logs during multi-week uptime.
                let max_backoff = if self.open_failures >= 6 {
                    Duration::from_secs(30)
                } else {
                    Duration::from_secs(5)
                };
                self.open_backoff = (self.open_backoff * 2).min(max_backoff);
                self.last_error = Some(error.clone());
                if error_changed || self.open_failures <= 3 || self.open_failures % 20 == 0 {
                    logging::error(
                        "stream_open_failed",
                        json!({
                            "device_id": target.id,
                            "endpoint_id": active.endpoint_id,
                            "error": error,
                            "attempt": self.open_failures,
                            "next_retry_ms": self.open_backoff.as_millis() as u64,
                            "profile": format!("{:?}", self.profile),
                        }),
                    );
                }
                self.set_phase(
                    EnginePhase::Error,
                    Some(format!("Không thể mở luồng âm thanh: {error}")),
                );
            }
        }
    }

    fn stop_stream(&mut self, reason: &str) {
        if let Some(stream) = self.stream.take() {
            let endpoint = stream.endpoint_id().to_string();
            let frames = stream.frames_written();
            logging::info(
                "stream_stopped",
                json!({
                    "reason": reason,
                    "endpoint_id": endpoint,
                    "frames_written": frames,
                    "uptime_secs": stream.started_at.elapsed().as_secs(),
                }),
            );
            stream.stop();
        }
        self.stream_endpoint = None;
        self.started_at = None;
    }

    fn set_phase(&mut self, phase: EnginePhase, detail: Option<String>) {
        let changed = self.phase != phase || self.detail != detail;
        if !changed {
            return;
        }
        let previous = self.phase;
        self.phase = phase;
        self.detail = detail.clone();
        logging::info(
            "engine_phase",
            json!({
                "from": previous.as_str(),
                "to": phase.as_str(),
                "detail": detail,
                "device_id": self.target.as_ref().map(|d| d.id.clone()),
                "device_name": self.target.as_ref().map(|d| d.name.clone()),
                "endpoint_id": self.stream_endpoint,
                "reconnects": self.reconnects,
                "frames_written": self.frames_written,
            }),
        );
        self.send_snapshot();
        self.last_snapshot_at = Instant::now();
    }

    fn update_cpu(&mut self, now: Instant) {
        let cpu = audio::process_cpu_seconds().unwrap_or(0.0);
        let elapsed = now.duration_since(self.cpu_last_sample.0).as_secs_f64();
        if elapsed >= 0.25 {
            let delta = (cpu - self.cpu_last_sample.1).max(0.0);
            self.cpu_percent = (delta / elapsed * 100.0) as f32;
            self.cpu_last_sample = (now, cpu);
        }
    }

    fn snapshot(&self) -> EngineSnapshot {
        let now = Instant::now();
        let uptime_secs = match (self.phase, self.started_at) {
            (EnginePhase::Running, Some(started)) => now.duration_since(started).as_secs(),
            _ => 0,
        };
        let waiting_secs = if self.enabled && self.phase != EnginePhase::Running {
            self.waiting_since
                .map(|t| now.duration_since(t).as_secs())
                .unwrap_or(0)
        } else {
            0
        };
        EngineSnapshot {
            phase: self.phase,
            detail: self.detail.clone(),
            device_id: self.target.as_ref().map(|d| d.id.clone()),
            device_name: self.target.as_ref().map(|d| d.name.clone()),
            endpoint_id: self.stream_endpoint.clone(),
            uptime_secs,
            waiting_secs,
            frames_written: self.frames_written,
            reconnects: self.reconnects,
            cpu_percent: self.cpu_percent,
            profile: format!("{:?}", self.profile),
        }
    }

    fn send_snapshot(&self) {
        let _ = self.tx.send(AppEvent::Engine(self.snapshot()));
    }

    fn log_heartbeat(&self) {
        let snap = self.snapshot();
        logging::info(
            "heartbeat",
            json!({
                "phase": snap.phase.as_str(),
                "device_id": snap.device_id,
                "device_name": snap.device_name,
                "endpoint_id": snap.endpoint_id,
                "uptime_secs": snap.uptime_secs,
                "waiting_secs": snap.waiting_secs,
                "frames_written": snap.frames_written,
                "reconnects": snap.reconnects,
                "cpu_percent": (snap.cpu_percent * 10.0).round() / 10.0,
                "profile": snap.profile,
            }),
        );
    }
}
