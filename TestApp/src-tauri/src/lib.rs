mod app;
//mod modules;
pub mod modules;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let station = app::lan::Station::parse(&std::env::args().skip(1).collect::<Vec<_>>())
        .expect("Invalid station arguments");

    use tauri::Manager;
    tauri::Builder::default()
        .manage(station)
        .manage(app::lan::Endpoint::default())
        .plugin(tauri_plugin_opener::init())
        .manage(app::create_initial_state())
        .invoke_handler(move |invoke| {
            let webview = invoke.message.webview();
            let cmd = invoke.message.command();
            let setup = matches!(
                cmd,
                "setup_wifi" | "host_room" | "probe_room" | "enter_station"
            );
            if setup != (webview.label() == "setup")
                || (!setup
                    && webview
                        .state::<app::lan::Endpoint>()
                        .0
                        .lock()
                        .unwrap()
                        .is_some()
                    && !matches!(
                        cmd,
                        "telemetry_endpoint" | "start_receiver" | "render_stats"
                    ))
            {
                return false;
            }
            let handler: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
                app::lan::telemetry_endpoint,
                app::network::start_receiver,
                app::network::render_stats,
                app::lobby::host_room,
                app::lobby::probe_room,
                app::lobby::enter_station,
                app::lobby::setup_wifi,
                app::ui_runtime::get_telemetry,
                app::ui_runtime::reset_app,
                app::ui_runtime::send_custom_command,
                app::ui_runtime::get_csv_recording_status,
                app::ui_runtime::list_serial_ports,
                app::ui_runtime::get_serial_config,
                app::ui_runtime::set_serial_config,
                app::usb_export::list_usb_drives,
                app::usb_export::list_flight_csv_files,
                app::usb_export::export_flight_csv
            ];
            handler(invoke)
        })
        .setup(|app| {
            app::lan::setup(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
