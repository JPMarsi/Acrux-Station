use serde::{Deserialize, Serialize};
use serialport::SerialPort;
use std::io::{ErrorKind, Read, Write};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerialConfig {
    pub espnow_port: String,
    pub espnow_baud_rate: u32,
}

impl Default for SerialConfig {
    fn default() -> Self {
        Self {
            espnow_port: "COM6".into(),
            espnow_baud_rate: 115_200,
        }
    }
}

struct SerialConnection {
    port: Box<dyn SerialPort>,
    line_buffer: Vec<u8>,
}

static SERIAL_CONFIG: LazyLock<Mutex<SerialConfig>> =
    LazyLock::new(|| Mutex::new(SerialConfig::default()));
static CONNECTION: Mutex<Option<SerialConnection>> = Mutex::new(None);

pub fn serial_init() -> Result<(), String> {
    let config = SERIAL_CONFIG.lock().map_err(|e| e.to_string())?;
    let mut slot = CONNECTION.lock().map_err(|e| e.to_string())?;
    if slot.is_some() {
        return Ok(());
    }
    let (port_path, baud) = (&config.espnow_port, config.espnow_baud_rate);
    if port_path.trim().is_empty() {
        return Err("ESP-NOW port is not configured".into());
    }
    let port = serialport::new(port_path, baud)
        .timeout(Duration::from_millis(8))
        .open()
        .map_err(|e| format!("Could not open {} at {} baud: {}", port_path, baud, e))?;
    *slot = Some(SerialConnection {
        port,
        line_buffer: Vec::with_capacity(512),
    });
    Ok(())
}

pub fn serial_close() {
    if let Ok(mut slot) = CONNECTION.lock() {
        *slot = None;
    }
}

pub fn serial_is_open() -> bool {
    CONNECTION.lock().is_ok_and(|slot| slot.is_some())
}

pub fn serial_read_lines() -> Result<Vec<String>, String> {
    let mut slot = CONNECTION.lock().map_err(|e| e.to_string())?;
    let Some(connection) = slot.as_mut() else {
        return Ok(Vec::new());
    };
    let mut incoming = [0_u8; 256];
    loop {
        match connection.port.read(&mut incoming) {
            Ok(0) => break,
            Ok(count) => connection.line_buffer.extend_from_slice(&incoming[..count]),
            Err(error) if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
                break
            }
            Err(error) => {
                *slot = None;
                return Err(format!("ESP-NOW disconnected: {}", error));
            }
        }
    }
    let mut lines = Vec::new();
    while let Some(end) = connection
        .line_buffer
        .iter()
        .position(|byte| *byte == b'\n' || *byte == b'\r')
    {
        let raw: Vec<u8> = connection.line_buffer.drain(..end).collect();
        while matches!(connection.line_buffer.first(), Some(b'\n' | b'\r')) {
            connection.line_buffer.remove(0);
        }
        let line = String::from_utf8_lossy(&raw).trim().to_string();
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if connection.line_buffer.len() > 16_384 {
        connection.line_buffer.clear();
        return Err("ESP-NOW buffer cleared because no line ending was received".into());
    }
    Ok(lines)
}

pub fn serial_write(line: &str) -> Result<(), String> {
    let mut slot = CONNECTION.lock().map_err(|e| e.to_string())?;
    let Some(connection) = slot.as_mut() else {
        return Err("ESP-NOW port is not open".into());
    };
    let payload = format!("{}\r\n", line.trim());
    if let Err(error) = connection
        .port
        .write_all(payload.as_bytes())
        .and_then(|_| connection.port.flush())
    {
        *slot = None;
        return Err(format!("Could not write via ESP-NOW: {}", error));
    }
    Ok(())
}

pub fn get_serial_config() -> SerialConfig {
    SERIAL_CONFIG.lock().unwrap().clone()
}

pub fn set_serial_config(config: SerialConfig) -> Result<SerialConfig, String> {
    if config.espnow_baud_rate == 0 {
        return Err("Baud rate must be greater than zero".into());
    }
    let mut current = SERIAL_CONFIG.lock().map_err(|e| e.to_string())?;
    if current.espnow_port != config.espnow_port
        || current.espnow_baud_rate != config.espnow_baud_rate
    {
        let mut slot = CONNECTION.lock().map_err(|e| e.to_string())?;
        *slot = None;
        *current = config.clone();
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::{set_serial_config, SerialConfig};

    #[test]
    fn rejects_zero_baud_before_changing_the_port() {
        let config = SerialConfig {
            espnow_baud_rate: 0,
            ..SerialConfig::default()
        };
        assert!(set_serial_config(config).is_err());
    }
}
