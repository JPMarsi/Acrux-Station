use serde::Serialize;
use serialport::available_ports;
use tauri::{AppHandle, Emitter, State};

use super::container_telemetry::ContainerTelemetry;
use super::pocketqube_telemetry::PocketQubeTelemetry;
use super::protocol::{self, TEAM_ID};
use super::serial_service;
use super::state::AppState;
use crate::modules::fileHandler;
use crate::modules::serialController::{self, SerialConfig};

#[derive(Clone, Serialize)]
pub struct TelemetrySnapshot {
    pub demo_offset: Option<u32>,
    pub container: ContainerTelemetry,
    pub pocketqube: PocketQubeTelemetry,
}

#[derive(Clone, Serialize)]
pub struct CsvRecordingStatus {
    pub active: bool,
}

fn current_csv_status() -> CsvRecordingStatus {
    CsvRecordingStatus {
        active: fileHandler::file_csv_is_recording(),
    }
}

#[tauri::command]
pub fn get_csv_recording_status() -> CsvRecordingStatus {
    current_csv_status()
}

#[tauri::command]
pub fn get_telemetry(state: State<AppState>) -> TelemetrySnapshot {
    TelemetrySnapshot {
        demo_offset: super::demo_runtime::SESSION.lock().unwrap().offset(),
        container: state.container_telemetry.lock().unwrap().clone(),
        pocketqube: state.pocketqube_telemetry.lock().unwrap().clone(),
    }
}

#[tauri::command]
pub fn send_custom_command(
    command: String,
    _state: State<AppState>,
    app: AppHandle,
) -> Result<String, String> {
    let clean = command.trim();

    if clean.starts_with("NET ") {
        return super::network::command(clean);
    }
    let mut demo = super::demo_runtime::SESSION.lock().unwrap();
    let normalized = clean.to_ascii_uppercase();
    if normalized.starts_with("DEMO ") {
        return demo.command(&app, &normalized);
    }
    if demo.offset().is_some() {
        return Err("DEMO active. Use DEMO STOP before serial or CSV commands.".into());
    }

    if clean.is_empty() {
        return Err("The command is empty".into());
    }

    if clean.eq_ignore_ascii_case("START TELEMETRY")
        || clean.eq_ignore_ascii_case(&protocol::build_start_telemetry())
    {
        return serial_service::start_telemetry(&app);
    }

    if clean.eq_ignore_ascii_case("END TELEMETRY")
        || clean.eq_ignore_ascii_case(&protocol::build_stop_telemetry())
    {
        return serial_service::stop_telemetry();
    }

    if clean.to_uppercase().starts_with("CSV ") {
        return handle_csv_command(clean, &app);
    }

    if clean.to_uppercase().starts_with("CMD,") {
        let target = clean
            .split(',')
            .nth(1)
            .unwrap_or_default()
            .trim()
            .to_ascii_uppercase();
        let target_id = target.strip_suffix(['C', 'P']).unwrap_or(&target);
        if target_id != TEAM_ID.to_string() {
            return Err(format!("Commands must target team {TEAM_ID}."));
        }
        return serial_service::send_protocol_line(&app, clean);
    }

    Err(format!("Unknown command: {}", clean))
}

fn handle_csv_command(command: &str, app: &AppHandle) -> Result<String, String> {
    let normalized = command.to_ascii_uppercase();
    let parts: Vec<&str> = normalized.split_whitespace().collect();

    match parts.as_slice() {
        ["CSV", "START"] | ["CSV", "START", "MISSION" | "FLIGHT" | "TEST"] => {
            let kind = if parts.last() == Some(&"TEST") {
                fileHandler::RecordingKind::Test
            } else {
                fileHandler::RecordingKind::Mission
            };
            let (container, pocketqube) =
                fileHandler::file_csv_start_official_flight_recording(TEAM_ID, kind)?;
            let _ = app.emit("csv-recording-update", current_csv_status());
            Ok(format!(
                "Flight CSV recording started: Container={} | PocketQube={}",
                container, pocketqube
            ))
        }
        ["CSV", "STOP"] => {
            fileHandler::file_csv_stop_recording();
            let _ = app.emit("csv-recording-update", current_csv_status());
            Ok("CSV recording stopped".into())
        }
        _ => Err("Invalid CSV command. Use CSV START MISSION, CSV START TEST, or CSV STOP".into()),
    }
}

#[tauri::command]
pub fn reset_app(state: State<AppState>, app: AppHandle) -> Result<TelemetrySnapshot, String> {
    let mut demo = super::demo_runtime::SESSION.lock().unwrap();
    demo.cancel();
    serial_service::reset_serial_session();
    clear_snapshot(&state, &app, None)
}

pub(super) fn clear_snapshot(
    state: &AppState,
    app: &AppHandle,
    demo_offset: Option<u32>,
) -> Result<TelemetrySnapshot, String> {
    let container = super::create_default_container_telemetry();
    let pocketqube = super::create_default_pocketqube_telemetry();
    {
        *state
            .container_telemetry
            .lock()
            .map_err(|e| e.to_string())? = container.clone();
        *state
            .pocketqube_telemetry
            .lock()
            .map_err(|e| e.to_string())? = pocketqube.clone();
    }

    fileHandler::file_csv_stop_recording();
    let _ = app.emit("csv-recording-update", current_csv_status());

    let snapshot = TelemetrySnapshot {
        demo_offset,
        container,
        pocketqube,
    };
    let _ = app.emit("telemetry-session-reset", &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn list_serial_ports() -> Result<Vec<String>, String> {
    let ports = available_ports().map_err(|e| format!("Could not list serial ports: {}", e))?;

    let filtered = ports
        .into_iter()
        .map(|p| p.port_name)
        .filter(|name| {
            name.starts_with("COM") || name.contains("ttyUSB") || name.contains("ttyACM")
        })
        .collect();

    Ok(filtered)
}

#[tauri::command]
pub fn get_serial_config() -> SerialConfig {
    serialController::get_serial_config()
}

#[tauri::command]
pub fn set_serial_config(
    app: AppHandle,
    espnow_port: String,
    espnow_baud_rate: u32,
) -> Result<SerialConfig, String> {
    let config = serialController::set_serial_config(SerialConfig {
        espnow_port,
        espnow_baud_rate,
    })?;
    let _ = app.emit("serial-config-update", &config);
    Ok(config)
}
