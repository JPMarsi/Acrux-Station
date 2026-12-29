use std::collections::{HashSet, VecDeque};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::parser::{
    identify_telemetry_source, parse_container_telemetry, parse_pocketqube_telemetry,
    TelemetrySource,
};
use super::serial_service;
use super::state::AppState;
use crate::modules::fileHandler;
use crate::modules::serialController;

const RECONNECT_INTERVAL: Duration = Duration::from_secs(2);
const STATUS_INTERVAL: Duration = Duration::from_millis(500);
const DEDUP_CAPACITY: usize = 512;

#[derive(Default)]
struct Deduplicator {
    order: VecDeque<String>,
    keys: HashSet<String>,
}

impl Deduplicator {
    fn insert_new(&mut self, key: String) -> bool {
        if !self.keys.insert(key.clone()) {
            return false;
        }
        self.order.push_back(key);
        if self.order.len() > DEDUP_CAPACITY {
            if let Some(oldest) = self.order.pop_front() {
                self.keys.remove(&oldest);
            }
        }
        true
    }
}

#[derive(Clone, Serialize)]
pub struct LinkStatus {
    pub espnow_connected: bool,
}

fn packet_key(line: &str, source: TelemetrySource) -> Option<String> {
    let fields: Vec<&str> = telemetry_csv_line(line).split(',').collect();
    let packet_index = match source {
        TelemetrySource::Container => 2,
        TelemetrySource::PocketQube => 3,
    };
    Some(format!("{}:{}", fields.first()?, fields.get(packet_index)?))
}

fn telemetry_csv_line(line: &str) -> &str {
    line.split(",,").next().unwrap_or(line).trim()
}

fn process_line(app: &AppHandle, line: &str, deduplicator: &mut Deduplicator) -> bool {
    let clean = line.trim();
    if clean.is_empty() || !clean.contains(",,telemetry") {
        return false;
    }
    let Some(source) = identify_telemetry_source(clean) else {
        return false;
    };
    let Some(key) = packet_key(clean, source) else {
        return false;
    };
    if !deduplicator.insert_new(key) {
        return true;
    }
    match source {
        TelemetrySource::Container => {
            let Some(telemetry) = parse_container_telemetry(clean) else {
                return false;
            };
            *app.state::<AppState>().container_telemetry.lock().unwrap() = telemetry.clone();
            let _ = app.emit("container-telemetry-update", telemetry);
            fileHandler::file_csv_writeLine_telemetry_if_recording(
                fileHandler::CONTAINER_FILE_ID,
                telemetry_csv_line(clean),
            );
        }
        TelemetrySource::PocketQube => {
            let Some(telemetry) = parse_pocketqube_telemetry(clean) else {
                return false;
            };
            *app.state::<AppState>().pocketqube_telemetry.lock().unwrap() = telemetry.clone();
            let _ = app.emit("pocketqube-telemetry-update", telemetry);
            fileHandler::file_csv_writeLine_telemetry_if_recording(
                fileHandler::POCKETQUBE_FILE_ID,
                telemetry_csv_line(clean),
            );
        }
    }
    true
}

pub fn start_serial_telemetry_reader(app: &AppHandle) {
    let app_handle = app.clone();
    thread::spawn(move || {
        let mut deduplicator = Deduplicator::default();
        let mut session = serial_service::session_generation();
        let mut last_reconnect = Instant::now();
        let mut last_status = Instant::now();

        loop {
            let current_session = serial_service::session_generation();
            if current_session != session {
                deduplicator = Deduplicator::default();
                session = current_session;
            }
            let now = Instant::now();
            if serial_service::is_telemetry_active()
                && now.duration_since(last_reconnect) >= RECONNECT_INTERVAL
            {
                if !serialController::serial_is_open() {
                    let _ = serialController::serial_init();
                }
                last_reconnect = now;
            }

            match serialController::serial_read_lines() {
                Ok(lines) => {
                    for line in lines {
                        if let Some((_, code)) = line
                            .strip_prefix("# P ,,b,log,")
                            .and_then(|event| event.strip_suffix(",e"))
                            .and_then(|event| event.split_once(','))
                            .filter(|(_, code)| code.starts_with("CAL_"))
                        {
                            let _ = app_handle.emit("pocket-calibration-update", code);
                            continue;
                        }
                        process_line(&app_handle, &line, &mut deduplicator);
                    }
                }
                Err(error) => eprintln!("{}", error),
            }

            if now.duration_since(last_status) >= STATUS_INTERVAL {
                let _ = app_handle.emit(
                    "link-status-update",
                    LinkStatus {
                        espnow_connected: serialController::serial_is_open(),
                    },
                );
                last_status = now;
            }
            thread::sleep(Duration::from_millis(15));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{packet_key, Deduplicator};
    use crate::app::parser::TelemetrySource;

    #[test]
    fn packet_keys_follow_each_official_format() {
        assert_eq!(
            packet_key("4039C,1.0,27,F", TelemetrySource::Container).unwrap(),
            "4039C:27"
        );
        assert_eq!(
            packet_key("4039P,F,1.0,31", TelemetrySource::PocketQube).unwrap(),
            "4039P:31"
        );
    }

    #[test]
    fn duplicate_packet_is_rejected() {
        let mut dedup = Deduplicator::default();
        assert!(dedup.insert_new("4039C:1".into()));
        assert!(!dedup.insert_new("4039C:1".into()));
    }
}
