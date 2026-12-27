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

struct Logger {
    log_dir: PathBuf,
    events_path: PathBuf,
    text_path: PathBuf,
    session: String,
    seq: AtomicU64,
    jsonl: Mutex<File>,
    text: Mutex<File>,
    console: bool,
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

fn rotate_if_large(path: &Path) {
    let too_large = fs::metadata(path)
        .map(|m| m.len() > ROTATE_AT_BYTES)
        .unwrap_or(false);
    if too_large {
        let mut previous = path.as_os_str().to_os_string();
        previous.push(".prev");
        let previous = PathBuf::from(previous);
        let _ = fs::remove_file(&previous);
        let _ = fs::rename(path, &previous);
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
    rotate_if_large(&events_path);
    rotate_if_large(&text_path);
    let jsonl = open_append(&events_path).map_err(|e| format!("open {}: {e}", events_path.display()))?;
    let text = open_append(&text_path).map_err(|e| format!("open {}: {e}", text_path.display()))?;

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
            let _ = writeln!(
                f,
                "\n===== Audio Keep-Alive session {} (pid {}) =====",
                logger.session,
                std::process::id()
            );
            let _ = f.flush();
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
        let _ = writeln!(file, "{json_line}");
        let _ = file.flush();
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
        let _ = writeln!(file, "{text_line}");
        let _ = file.flush();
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
}
