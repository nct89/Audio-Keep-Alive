//! Structured event logging for Audio Keep-Alive.
//!
//! Every important UI action, device scan, stream transition and reconnect is
//! written to two files under `<app_home>/logs`:
//!
//! * `events.jsonl` — one JSON object per event, easy to filter/inspect later.
//! * `audio-keepalive.log` — human-readable lines for quick reading.
//!
//! Logging is intentionally synchronous and flushes every line so a crash or
//! forced termination still leaves the last event on disk.

use chrono::{Local, SecondsFormat};
use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const ROTATE_AT_BYTES: u64 = 5_000_000;

/// Envelope fields are owned by the logger. Event fields must never replace
/// them (for example a scan sequence must be logged as `scan_seq`, not `seq`).
/// If a caller ever passes a colliding name anyway, the value is preserved
/// under `field_<name>` while the envelope stays authoritative.
const RESERVED_FIELDS: [&str; 6] = ["ts", "level", "event", "session", "seq", "pid"];

struct RotatingFile {
    path: PathBuf,
    file: Option<File>,
    bytes: u64,
    max_bytes: u64,
}

impl RotatingFile {
    fn open(path: PathBuf, max_bytes: u64) -> std::io::Result<Self> {
        rotate_if_large(&path, max_bytes);
        let file = open_append(&path)?;
        let bytes = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(Self {
            path,
            file: Some(file),
            bytes,
            max_bytes,
        })
    }

    fn write_raw_line(&mut self, line: &str) {
        let incoming = line.len() as u64 + 1;
        if self.bytes.saturating_add(incoming) > self.max_bytes && self.bytes > 0 {
            // Close the handle before renaming — required on Windows.
            self.file = None;
            rotate_now(&self.path);
            match open_append(&self.path) {
                Ok(file) => {
                    self.file = Some(file);
                    self.bytes = 0;
                }
                Err(_) => return,
            }
        }
        if let Some(file) = self.file.as_mut() {
            if writeln!(file, "{line}").is_ok() {
                let _ = file.flush();
                self.bytes = self.bytes.saturating_add(incoming);
            }
        }
    }
}

struct Logger {
    log_dir: PathBuf,
    events_path: PathBuf,
    text_path: PathBuf,
    session: String,
    seq: AtomicU64,
    jsonl: Mutex<RotatingFile>,
    text: Mutex<RotatingFile>,
    console: bool,
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

fn rotate_now(path: &Path) {
    let mut previous = path.as_os_str().to_os_string();
    previous.push(".prev");
    let previous = PathBuf::from(previous);
    let _ = fs::remove_file(&previous);
    let _ = fs::rename(path, &previous);
}

fn rotate_if_large(path: &Path, max_bytes: u64) {
    let too_large = fs::metadata(path)
        .map(|m| m.len() > max_bytes)
        .unwrap_or(false);
    if too_large {
        rotate_now(path);
    }
}

fn open_append(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// Initialise the logger. Safe to call more than once; later calls are no-ops.
pub fn init(log_dir: &Path, console: bool) -> Result<PathBuf, String> {
    if LOGGER.get().is_some() {
        return Ok(log_dir.to_path_buf());
    }
    fs::create_dir_all(log_dir).map_err(|e| format!("create log dir {}: {e}", log_dir.display()))?;
    let events_path = log_dir.join("events.jsonl");
    let text_path = log_dir.join("audio-keepalive.log");
    let jsonl = RotatingFile::open(events_path.clone(), ROTATE_AT_BYTES)
        .map_err(|e| format!("open {}: {e}", events_path.display()))?;
    let text = RotatingFile::open(text_path.clone(), ROTATE_AT_BYTES)
        .map_err(|e| format!("open {}: {e}", text_path.display()))?;

    let session = format!(
        "{}-{}",
        Local::now().format("%Y%m%d-%H%M%S"),
        std::process::id()
    );
    let logger = Logger {
        log_dir: log_dir.to_path_buf(),
        events_path: events_path.clone(),
        text_path: text_path.clone(),
        session,
        seq: AtomicU64::new(0),
        jsonl: Mutex::new(jsonl),
        text: Mutex::new(text),
        console,
    };
    if LOGGER.set(logger).is_err() {
        return Ok(log_dir.to_path_buf());
    }

    // Make a visible separator in the human-readable log for each launch.
    if let Some(logger) = LOGGER.get() {
        if let Ok(mut f) = logger.text.lock() {
            f.write_raw_line(&format!(
                "\n===== Audio Keep-Alive session {} (pid {}) =====",
                logger.session,
                std::process::id()
            ));
        }
        info(
            "logging_started",
            serde_json::json!({
                "log_dir": logger.log_dir,
                "events_path": logger.events_path,
                "text_path": logger.text_path,
            }),
        );
    }
    Ok(log_dir.to_path_buf())
}

fn compact(value: &Value) -> String {
    match value {
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| format!("{s:?}")),
        _ => serde_json::to_string(value).unwrap_or_else(|_| "?".into()),
    }
}

fn insert_event_fields(object: &mut Map<String, Value>, fields: Value) {
    match fields {
        Value::Object(map) => {
            for (key, value) in map {
                if RESERVED_FIELDS.contains(&key.as_str()) {
                    object.insert(format!("field_{key}"), value);
                } else {
                    object.insert(key, value);
                }
            }
        }
        Value::Null => {}
        other => {
            object.insert("data".into(), other);
        }
    }
}

fn write_line(level: &str, event: &str, fields: Value) {
    let Some(logger) = LOGGER.get() else {
        return;
    };
    let seq = logger.seq.fetch_add(1, Ordering::Relaxed);
    let ts = Local::now().to_rfc3339_opts(SecondsFormat::Millis, true);

    let mut object = Map::new();
    object.insert("ts".into(), Value::String(ts.clone()));
    object.insert("level".into(), Value::String(level.to_ascii_uppercase()));
    object.insert("event".into(), Value::String(event.to_string()));
    object.insert("session".into(), Value::String(logger.session.clone()));
    object.insert("seq".into(), Value::from(seq));
    object.insert("pid".into(), Value::from(std::process::id()));
    insert_event_fields(&mut object, fields);

    let json_line = serde_json::to_string(&Value::Object(object.clone())).unwrap_or_default();
    if let Ok(mut file) = logger.jsonl.lock() {
        file.write_raw_line(&json_line);
    }

    let mut extras = Vec::new();
    for (key, value) in &object {
        if matches!(key.as_str(), "ts" | "level" | "event" | "session" | "seq" | "pid") {
            continue;
        }
        extras.push(format!("{key}={}", compact(value)));
    }
    let text_line = format!(
        "{} {:5} [{}#{}] {}{}",
        ts,
        level.to_ascii_uppercase(),
        logger.session,
        seq,
        event,
        if extras.is_empty() {
            String::new()
        } else {
            format!(" {}", extras.join(" "))
        }
    );
    if let Ok(mut file) = logger.text.lock() {
        file.write_raw_line(&text_line);
    }
    if logger.console {
        println!("{text_line}");
    }
}

pub fn info(event: &str, fields: Value) {
    write_line("info", event, fields);
}

pub fn warn(event: &str, fields: Value) {
    write_line("warn", event, fields);
}

pub fn error(event: &str, fields: Value) {
    write_line("error", event, fields);
}

pub fn debug(event: &str, fields: Value) {
    if cfg!(debug_assertions) {
        write_line("debug", event, fields);
    }
}

/// Returns `(log_dir, events.jsonl, audio-keepalive.log)`.
pub fn paths() -> Option<(PathBuf, PathBuf, PathBuf)> {
    LOGGER.get().map(|l| {
        (
            l.log_dir.clone(),
            l.events_path.clone(),
            l.text_path.clone(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn event_fields_cannot_overwrite_envelope_fields() {
        let mut object = Map::new();
        object.insert("ts".into(), json!("2026-12-27T10:00:00.000+07:00"));
        object.insert("level".into(), json!("INFO"));
        object.insert("event".into(), json!("scan_started"));
        object.insert("session".into(), json!("20261227-100000-1234"));
        object.insert("seq".into(), json!(7));
        object.insert("pid".into(), json!(1234));

        insert_event_fields(
            &mut object,
            json!({
                "seq": 1,
                "ts": "fake",
                "pid": 9999,
                "scan_seq": 1,
                "reason": "manual",
            }),
        );

        // The logger envelope stays intact and unique.
        assert_eq!(object["seq"], json!(7));
        assert_eq!(object["ts"], json!("2026-12-27T10:00:00.000+07:00"));
        assert_eq!(object["pid"], json!(1234));
        assert_eq!(object["event"], json!("scan_started"));
        assert_eq!(object["session"], json!("20261227-100000-1234"));
        // Colliding custom values are preserved under a prefixed key.
        assert_eq!(object["field_seq"], json!(1));
        assert_eq!(object["field_ts"], json!("fake"));
        assert_eq!(object["field_pid"], json!(9999));
        // Non-colliding event fields work as before.
        assert_eq!(object["scan_seq"], json!(1));
        assert_eq!(object["reason"], json!("manual"));
    }

    #[test]
    fn rotating_file_rotates_at_runtime_on_windows() {
        let dir = std::env::temp_dir().join(format!(
            "audio-keep-alive-log-rot-{}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("test.log");
        let prev = dir.join("test.log.prev");
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&prev);

        let mut rf = RotatingFile::open(path.clone(), 40).expect("open rotating file");
        rf.write_raw_line("first line twenty five!!");
        rf.write_raw_line("second line triggers rotate!");
        drop(rf);

        let prev_text = fs::read_to_string(&prev).expect("rotated prev file exists");
        let curr_text = fs::read_to_string(&path).expect("current file exists");
        assert!(prev_text.contains("first line"));
        assert!(curr_text.contains("second line"));

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&prev);
        let _ = fs::remove_dir(&dir);
    }
}
