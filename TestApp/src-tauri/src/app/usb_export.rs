use crate::modules::fileHandler::read_csv_snapshot;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
}

#[tauri::command]
pub fn list_usb_drives() -> Vec<String> {
    #[cfg(windows)]
    {
        const DRIVE_REMOVABLE: u32 = 2;
        // Drive roots are four UTF-16 units including the terminator.
        let mask = unsafe { GetLogicalDrives() };
        return (0..26)
            .filter_map(|index| {
                let letter = b'A' + index;
                let root = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
                (mask & (1 << index) != 0
                    && unsafe { GetDriveTypeW(root.as_ptr()) } == DRIVE_REMOVABLE)
                    .then(|| format!("{}:", char::from(letter)))
            })
            .collect();
    }
    #[cfg(not(windows))]
    Vec::new()
}

fn csv_directory(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|directory| directory.join("csv"))
        .map_err(|error| format!("Could not locate the CSV directory: {error}"))
}

#[tauri::command]
pub fn list_flight_csv_files(app: AppHandle) -> Result<Vec<String>, String> {
    let directory = csv_directory(&app)?;
    let mut names = Vec::new();
    for entry in
        fs::read_dir(directory).map_err(|error| format!("Could not list CSV files: {error}"))?
    {
        let entry =
            entry.map_err(|error| format!("Could not read a CSV directory entry: {error}"))?;
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let folder = entry.file_name();
            if let Some(run) = folder.to_str().filter(|name| is_run_name(name)) {
                for file in fs::read_dir(entry.path()).map_err(|error| error.to_string())? {
                    let file = file.map_err(|error| error.to_string())?;
                    if file.file_type().is_ok_and(|kind| kind.is_file()) {
                        if let Some(name) = file.file_name().to_str().filter(|name| is_csv_name(name)) {
                            names.push(format!("{run}/{name}"));
                        }
                    }
                }
            }
        }
        if entry.file_type().is_ok_and(|kind| kind.is_file()) {
            if let Some(name) = entry.file_name().to_str().filter(|name| is_csv_name(name)) {
                names.push(name.to_owned());
            }
        }
    }
    names.sort_unstable();
    Ok(names)
}

fn is_run_name(name: &str) -> bool {
    ["Run_", "Mission_", "Test_"].iter().find_map(|prefix| name.strip_prefix(*prefix)).is_some_and(|stamp| {
        !stamp.is_empty() && stamp.bytes().all(|byte| byte.is_ascii_digit() || byte == b'_')
    })
}

fn is_csv_name(name: &str) -> bool {
    !name.contains(['/', '\\', ':'])
        && Path::new(name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
}

fn copy_csv(source: &Path, destination: &Path) -> Result<(), String> {
    let snapshot = read_csv_snapshot(source)?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|error| {
            if error.kind() == ErrorKind::AlreadyExists {
                format!("A file already exists at {}.", destination.display())
            } else {
                format!("Could not create the USB file: {error}")
            }
        })?;
    let result = output.write_all(&snapshot).and_then(|_| output.sync_all());
    drop(output);
    if let Err(error) = result {
        let cleanup = fs::remove_file(destination);
        return Err(if cleanup.is_ok() {
            format!("Could not copy the CSV: {error}")
        } else {
            format!(
                "Could not copy the CSV: {error}. A partial file may remain at {}.",
                destination.display()
            )
        });
    }
    Ok(())
}

#[tauri::command]
pub async fn export_flight_csv(
    app: AppHandle,
    filename: String,
    drive: String,
) -> Result<String, String> {
    let (run, name) = match filename.split_once('/') {
        Some((run, name)) if is_run_name(run) && is_csv_name(name) => (Some(run), name),
        None if is_csv_name(&filename) => (None, filename.as_str()),
        _ => return Err("Choose a CSV from the list shown by SEND.".into()),
    };
    if !list_usb_drives().contains(&drive) {
        return Err("The selected USB drive is unavailable. Use USB to select it again.".into());
    }
    let mut source_directory = csv_directory(&app)?;
    let mut destination_directory = PathBuf::from(format!("{drive}\\"));
    if let Some(run) = run {
        source_directory.push(run);
        if !fs::symlink_metadata(&source_directory).is_ok_and(|metadata| metadata.is_dir()) {
            return Err("Recording folder not found. Use SEND to list available files.".into());
        }
        destination_directory.push(run);
    }
    let source = source_directory.join(name);
    if !fs::symlink_metadata(&source).is_ok_and(|metadata| metadata.is_file()) {
        return Err("CSV file not found. Use SEND and press Space to list available files.".into());
    }
    let destination = destination_directory.join(name);
    let run_folder = run.is_some();
    tauri::async_runtime::spawn_blocking(move || {
        if run_folder {
            match fs::create_dir(&destination_directory) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::AlreadyExists
                    && fs::symlink_metadata(&destination_directory).is_ok_and(|metadata| metadata.is_dir()) => {}
                Err(error) => return Err(format!("Could not create the USB recording folder: {error}")),
            }
        }
        copy_csv(&source, &destination)?;
        Ok(destination.display().to_string())
    })
    .await
    .map_err(|error| format!("USB copy task failed: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::{copy_csv, is_csv_name};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_ID: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn only_csv_basenames_are_allowed() {
        assert!(is_csv_name("Flight_4039C.csv"));
        assert!(is_csv_name("Flight test.CSV"));
        assert!(!is_csv_name("../Flight_4039C.csv"));
        assert!(!is_csv_name("C:\\Flight_4039C.csv"));
        assert!(!is_csv_name("Flight_4039C.csv:stream"));
        assert!(!is_csv_name("flight.txt"));
    }

    #[test]
    fn copies_bytes_and_preserves_an_existing_destination() {
        let id = TEST_ID.fetch_add(1, Ordering::Relaxed);
        let directory =
            std::env::temp_dir().join(format!("acrux-usb-test-{}-{id}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let source = directory.join("source.csv");
        let destination = directory.join("destination.csv");
        let recording = b"ID,ALTITUDE\r\n4039C,12.3\r\n";
        fs::write(&source, recording).unwrap();
        copy_csv(&source, &destination).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), recording);
        fs::write(&source, b"changed").unwrap();
        assert!(copy_csv(&source, &destination).is_err());
        assert_eq!(fs::read(&destination).unwrap(), recording);
        fs::remove_file(source).unwrap();
        fs::remove_file(destination).unwrap();
        fs::remove_dir(directory).unwrap();
    }
}
