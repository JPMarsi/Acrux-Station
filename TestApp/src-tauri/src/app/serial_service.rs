use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

use tauri::AppHandle;

use crate::modules::serialController;

use super::protocol;
use super::serial_runtime;

static SERIAL_RUNTIME_STARTED: OnceLock<()> = OnceLock::new();
static TELEMETRY_ACTIVE: AtomicBool = AtomicBool::new(false);
static SESSION: AtomicU64 = AtomicU64::new(0);

pub fn ensure_serial_ready(app: &AppHandle) -> Result<String, String> {
    serialController::serial_init()?;
    SERIAL_RUNTIME_STARTED.get_or_init(|| serial_runtime::start_serial_telemetry_reader(app));
    Ok("Link open: ESP-NOW".into())
}

pub fn start_telemetry(app: &AppHandle) -> Result<String, String> {
    let connection_status = ensure_serial_ready(app)?;
    let line = protocol::build_start_telemetry();
    serialController::serial_write(&line)
        .map_err(|e| format!("Could not send serial command: {}", e))?;
    TELEMETRY_ACTIVE.store(true, Ordering::SeqCst);
    Ok(format!(
        "{} | Sent via ESP-NOW: {}",
        connection_status, line
    ))
}

pub fn stop_telemetry() -> Result<String, String> {
    if !serialController::serial_is_open() {
        TELEMETRY_ACTIVE.store(false, Ordering::SeqCst);
        return Ok("Telemetry is already stopped".into());
    }
    let line = protocol::build_stop_telemetry();
    serialController::serial_write(&line)
        .map_err(|e| format!("Could not send serial command: {}", e))?;
    TELEMETRY_ACTIVE.store(false, Ordering::SeqCst);
    Ok(format!("Sent via ESP-NOW: {}", line))
}

pub fn reset_serial_session() {
    TELEMETRY_ACTIVE.store(false, Ordering::SeqCst);
    serialController::serial_close();
    SESSION.fetch_add(1, Ordering::SeqCst);
}

pub fn session_generation() -> u64 {
    SESSION.load(Ordering::SeqCst)
}

pub fn send_protocol_line(app: &AppHandle, line: &str) -> Result<String, String> {
    ensure_serial_ready(app)?;
    serialController::serial_write(line)
        .map_err(|e| format!("Could not send serial command: {}", e))?;
    Ok(format!("Sent via ESP-NOW: {}", line))
}

pub fn is_telemetry_active() -> bool {
    TELEMETRY_ACTIVE.load(Ordering::SeqCst)
}
