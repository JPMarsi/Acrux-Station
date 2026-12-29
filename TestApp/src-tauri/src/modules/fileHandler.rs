use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

// =========================
// VARIABLES GLOBALES
// =========================

lazy_static::lazy_static! {
    pub static ref var_text_from_serial_to_json_telemetry: Mutex<Option<String>> = Mutex::new(None);
    pub static ref var_text_from_csv_to_json_telemetry: Mutex<Option<String>> = Mutex::new(None);

    static ref BASE_PATH: Mutex<String> = Mutex::new("./data".to_string());

    static ref TELEMETRY_FILES: Mutex<HashMap<u32, String>> = Mutex::new(HashMap::new());
    static ref TELEMETRY_RECORDING_ACTIVE: Mutex<bool> = Mutex::new(false);
}

pub const CONTAINER_FILE_ID: u32 = 1;
pub const POCKETQUBE_FILE_ID: u32 = 2;
pub const CONTAINER_HEADER: &str = "ID,MISSION_TIME,PACKET_COUNT,COMMAND_COUNT,MODE,ALTITUDE,PRESSURE,TEMPERATURE,BATT_V,BATT_I,MECH_STATE,STATE,CMD_ECHO";
pub const POCKETQUBE_HEADER: &str = "ID,MODE,MISSION_TIME,PACKET_COUNT,COMMAND_COUNT,ALTITUDE,TEMPERATURE,PRESSURE,VOLTAGE,CURRENT,GNSS_TIME,GNSS_ALTITUDE,GNSS_LATITUDE,GNSS_LONGITUDE,GNSS_SATS,ROT_RATE_X,ROT_RATE_Y,ROT_RATE_Z,ACCEL_X,ACCEL_Y,ACCEL_Z,MAG_X,MAG_Y,MAG_Z,SOLAR_1,SOLAR_2,MECH_STATE,CMD_ECHO,IMAGE_STABILIZATION,SCIENCE_EXP";

// =========================
// PATH
// =========================

pub fn file_path(p: &str) {
    set_csv_output_directory(p).unwrap();
}

pub fn set_csv_output_directory(p: &str) -> Result<String, String> {
    let path = PathBuf::from(p);
    if !path.exists() {
        fs::create_dir_all(&path)
            .map_err(|e| format!("Could not create {}: {}", path.display(), e))?;
    }
    if !path.is_dir() {
        return Err(format!("{} is not a directory", path.display()));
    }

    let normalized = path.to_string_lossy().to_string();
    *BASE_PATH.lock().map_err(|e| e.to_string())? = normalized.clone();
    Ok(normalized)
}

// =========================
// TIME
// =========================

pub fn timestamp() -> String {
    use chrono::{Datelike, Local, Timelike};

    let d = Local::now();

    let Y = d.year();
    let M = format!("{:02}", d.month());
    let D = format!("{:02}", d.day());

    let h = format!("{:02}", d.hour());
    let m = format!("{:02}", d.minute());
    let s = format!("{:02}", d.second());

    format!("{}_{}_{}_{}_{}_{}", Y, M, D, h, m, s)
}

// =========================
// JSON -> CSV
// =========================

pub fn data_getHandle_from_json_to_csv(data: &HashMap<String, String>) -> Option<String> {
    if data.is_empty() {
        return None;
    }

    let values: Vec<String> = data.values().cloned().collect();
    Some(values.join(","))
}

// =========================
// JSON -> TXT
// =========================

pub fn data_get_from_json_to_txt(data: &HashMap<String, String>, format: &str) -> Option<String> {
    if data.is_empty() {
        return None;
    }

    let mut out: Vec<String> = Vec::new();

    if format == "var" {
        for (k, v) in data {
            out.push(format!("{} = {}", k, v));
        }
    }

    if format == "cmd" || format == "msg" {
        for (k, v) in data {
            out.push(format!("{} {}", k, v));
        }
    }

    Some(out.join("\n"))
}

// =========================
// CSV GENERICO
// =========================

pub fn file_csv_create(name: &str) -> String {
    let base = BASE_PATH.lock().unwrap();
    let mut full = PathBuf::from(base.as_str());
    full.push(name);

    fs::write(&full, "").unwrap();

    full.to_string_lossy().to_string()
}

// =========================
// CSV TELEMETRY
// =========================

pub fn file_csv_create_telemetry(id: u32, team: u32) -> String {
    let name = format!("telemetry_team{}_id{:04}_{}.csv", team, id, timestamp());

    let base = BASE_PATH.lock().unwrap();
    let mut full = PathBuf::from(base.as_str());
    full.push(&name);

    fs::write(&full, "").unwrap();

    TELEMETRY_FILES
        .lock()
        .unwrap()
        .insert(id, full.to_string_lossy().to_string());

    full.to_string_lossy().to_string()
}

pub fn file_csv_create_flight_telemetry(id: u32, team: u32) -> String {
    let name = format!("Flight_{}.csv", team);

    let base = BASE_PATH.lock().unwrap();
    let mut full = PathBuf::from(base.as_str());
    full.push(&name);

    fs::write(&full, "").unwrap();

    TELEMETRY_FILES
        .lock()
        .unwrap()
        .insert(id, full.to_string_lossy().to_string());

    full.to_string_lossy().to_string()
}

pub fn official_flight_file_name(team: u32, payload_suffix: char) -> String {
    format!("Flight_{}{}.csv", team, payload_suffix)
}

#[derive(Clone, Copy)]
pub enum RecordingKind {
    Mission,
    Test,
}

impl RecordingKind {
    fn folder_prefix(self) -> &'static str {
        match self {
            Self::Mission => "Mission",
            Self::Test => "Test",
        }
    }
}

/// Creates one directory per run so the official filenames can be reused safely.
pub fn file_csv_start_official_flight_recording(team: u32, kind: RecordingKind) -> Result<(String, String), String> {
    let mut active = TELEMETRY_RECORDING_ACTIVE.lock().map_err(|e| e.to_string())?;
    if *active {
        return Err("CSV recording is already active. Stop it before starting another recording.".into());
    }

    let base = PathBuf::from(BASE_PATH.lock().map_err(|e| e.to_string())?.as_str());
    let stamp = timestamp();
    let prefix = kind.folder_prefix();
    let mut sequence = 1;
    let directory = loop {
        let name = if sequence == 1 {
            format!("{prefix}_{stamp}")
        } else {
            format!("{prefix}_{stamp}_{sequence}")
        };
        let directory = base.join(name);
        match fs::create_dir(&directory) {
            Ok(()) => break directory,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => sequence += 1,
            Err(error) => return Err(format!("Could not create {}: {error}", directory.display())),
        }
    };

    let container = directory.join(official_flight_file_name(team, 'C'));
    let pocketqube = directory.join(official_flight_file_name(team, 'P'));
    let mut files = TELEMETRY_FILES.lock().map_err(|e| e.to_string())?;
    let write_header = |path: &std::path::Path, header: &str| {
        fs::OpenOptions::new().write(true).create_new(true).open(path)?
            .write_all(format!("{header}\r\n").as_bytes())
    };
    if let Err(error) = write_header(&container, CONTAINER_HEADER)
        .and_then(|_| write_header(&pocketqube, POCKETQUBE_HEADER))
    {
        return Err(format!("Could not initialize CSVs in {}: {error}", directory.display()));
    }

    let container = container.to_string_lossy().into_owned();
    let pocketqube = pocketqube.to_string_lossy().into_owned();
    files.insert(CONTAINER_FILE_ID, container.clone());
    files.insert(POCKETQUBE_FILE_ID, pocketqube.clone());
    *active = true;

    Ok((container, pocketqube))
}

pub fn file_csv_start_recording(id: u32, team: u32, format: &str) -> Result<String, String> {
    file_path("./data");

    let file = match format.to_ascii_lowercase().as_str() {
        "session" | "local" | "timestamp" => file_csv_create_telemetry(id, team),
        "mission" | "flight" => file_csv_create_flight_telemetry(id, team),
        _ => {
            return Err(format!(
                "Formato CSV no reconocido: {}. Usar SESSION o MISSION",
                format
            ));
        }
    };

    let mut active = TELEMETRY_RECORDING_ACTIVE.lock().unwrap();
    *active = true;

    Ok(file)
}

pub fn file_csv_stop_recording() {
    let mut active = TELEMETRY_RECORDING_ACTIVE.lock().unwrap();
    *active = false;
}

pub fn file_csv_is_recording() -> bool {
    *TELEMETRY_RECORDING_ACTIVE.lock().unwrap()
}

pub fn file_csv_writeHeader_telemetry(id: u32, header: &str) {
    let files = TELEMETRY_FILES.lock().unwrap();
    let file = match files.get(&id) {
        Some(f) => f,
        None => return,
    };

    let mut content = header.to_string();
    content.push_str("\r\n");

    fs::OpenOptions::new()
        .append(true)
        .open(file)
        .unwrap()
        .write_all(content.as_bytes())
        .unwrap();
}

pub fn file_csv_writeLine_telemetry(id: u32, line: &str) {
    let files = TELEMETRY_FILES.lock().unwrap();
    let file = match files.get(&id) {
        Some(f) => f,
        None => return,
    };

    let mut content = line.to_string();
    content.push_str("\r\n");

    let _ = fs::OpenOptions::new()
        .append(true)
        .open(file)
        .and_then(|mut output| output.write_all(content.as_bytes()));
}

pub fn file_csv_writeLine_telemetry_if_recording(id: u32, line: &str) {
    let active = TELEMETRY_RECORDING_ACTIVE.lock().unwrap();
    if *active {
        file_csv_writeLine_telemetry(id, line);
    }
}

use std::io::Write;

/// Copies the source bytes while row appends are paused, so export sees complete rows.
pub fn read_csv_snapshot(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let _files = TELEMETRY_FILES.lock().map_err(|error| error.to_string())?;
    fs::read(path).map_err(|error| format!("Could not read CSV: {error}"))
}

pub fn file_csv_readLine_telemetry(id: u32, line: usize) -> Option<String> {
    let files = TELEMETRY_FILES.lock().unwrap();
    let file = files.get(&id)?;

    let content = fs::read_to_string(file).ok()?;
    let lines: Vec<&str> = content.lines().collect();

    lines.get(line).map(|s| s.to_string())
}

// --- TESTING ---

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::Path;

    // The recorder uses process-wide state. Keep it exclusive until each
    // test has finished reading its files, even under a parallel test runner.
    static RECORDER: Mutex<()> = Mutex::new(());

    struct TestRecording {
        _lock: std::sync::MutexGuard<'static, ()>,
        directory: PathBuf,
        previous: String,
    }

    impl Drop for TestRecording {
        fn drop(&mut self) {
            file_csv_stop_recording();
            TELEMETRY_FILES.lock().unwrap().clear();
            *BASE_PATH.lock().unwrap() = self.previous.clone();
            fs::remove_dir_all(&self.directory).ok();
        }
    }

    fn setup() -> TestRecording {
        let lock = RECORDER.lock().unwrap_or_else(|err| err.into_inner());
        let previous = BASE_PATH.lock().unwrap().clone();
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir()
            .join(format!("acrux-csv-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        file_path(directory.to_str().unwrap());
        TestRecording { _lock: lock, directory, previous }
    }

    #[test]
    fn test_print() {
        println!("print test");
    }

    #[test]
    fn test_json_to_csv() {
        let mut data = HashMap::new();
        data.insert("a".to_string(), "1".to_string());
        data.insert("b".to_string(), "2".to_string());

        let csv = data_getHandle_from_json_to_csv(&data).unwrap();

        assert!(csv.contains("1"));
        assert!(csv.contains("2"));
    }

    #[test]
    fn test_json_to_txt_var() {
        let mut data = HashMap::new();
        data.insert("temp".to_string(), "25".to_string());

        let txt = data_get_from_json_to_txt(&data, "var").unwrap();

        assert_eq!(txt, "temp = 25");
    }

    #[test]
    fn test_json_to_txt_cmd() {
        let mut data = HashMap::new();
        data.insert("LED".to_string(), "ON".to_string());

        let txt = data_get_from_json_to_txt(&data, "cmd").unwrap();

        assert_eq!(txt, "LED ON");
    }

    #[test]
    fn test_file_create() {
        let _recording = setup();

        let file = file_csv_create("test.csv");

        assert!(Path::new(&file).exists());

    }

    #[test]
    fn test_create_telemetry_file() {
        let _recording = setup();

        let file = file_csv_create_telemetry(1, 2);

        assert!(Path::new(&file).exists());

    }

    #[test]
    fn test_write_and_read() {
        let _recording = setup();

        let id = 10;

        file_csv_create_telemetry(id, 1);

        file_csv_writeHeader_telemetry(id, "A,B,C");
        file_csv_writeLine_telemetry(id, "1,2,3");

        let line0 = file_csv_readLine_telemetry(id, 0).unwrap();
        let line1 = file_csv_readLine_telemetry(id, 1).unwrap();

        assert_eq!(line0, "A,B,C");
        assert_eq!(line1, "1,2,3");

    }

    #[test]
    fn test_timestamp_format() {
        let ts = timestamp();

        assert_eq!(ts.len(), 19);
        assert!(ts.contains("_"));
    }

    #[test]
    fn official_names_and_headers_match_2027_formats() {
        assert_eq!(official_flight_file_name(4039, 'C'), "Flight_4039C.csv");
        assert_eq!(official_flight_file_name(4039, 'P'), "Flight_4039P.csv");
        assert_eq!(CONTAINER_HEADER.split(',').count(), 13);
        assert_eq!(POCKETQUBE_HEADER.split(',').count(), 30);
    }

    #[test]
    fn official_recordings_keep_previous_pairs() {
        let _recording = setup();
        let (first_container, first_pocket) = file_csv_start_official_flight_recording(4039, RecordingKind::Mission).unwrap();
        file_csv_writeLine_telemetry_if_recording(CONTAINER_FILE_ID, "first container");
        file_csv_writeLine_telemetry_if_recording(POCKETQUBE_FILE_ID, "first pocket");
        assert!(file_csv_start_official_flight_recording(4039, RecordingKind::Mission).is_err());
        file_csv_stop_recording();

        let (next_container, next_pocket) = file_csv_start_official_flight_recording(4039, RecordingKind::Test).unwrap();
        file_csv_stop_recording();
        assert!(Path::new(&first_container).parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("Mission_"));
        assert!(Path::new(&next_container).parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("Test_"));
        assert_ne!(first_container, next_container);
        assert_ne!(first_pocket, next_pocket);
        assert!(fs::read_to_string(first_container).unwrap().ends_with("first container\r\n"));
        assert!(fs::read_to_string(first_pocket).unwrap().ends_with("first pocket\r\n"));
        assert_eq!(fs::read_to_string(next_container).unwrap().trim_end(), CONTAINER_HEADER);
        assert_eq!(fs::read_to_string(next_pocket).unwrap().trim_end(), POCKETQUBE_HEADER);
    }
}
