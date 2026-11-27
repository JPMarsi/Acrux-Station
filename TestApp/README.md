# ACRUX Ground Station

ACRUX receives Container (`1234C`) and PocketQube (`1234P`) telemetry through the ESP-NOW receiver's serial port. Container contains both command groups and the only CSV control. The PocketQube dashboard displays angular rates and acceleration on three axes. Flight Tracking shows the offline map, relative attitude, mission events and compared altitude.

## Bench test

1. Flash `hardware/test/dual_link_simulator/primary_espnow/primary_espnow.ino` to an ESP32-WROOM.
2. Close the Arduino Serial Monitor and Plotter. Choose the receiver COM port and **115200 baud** under **Commands CTR**.
3. Press **START TELEMETRY**. Expect one packet per second per payload.
4. Enter **HELP** for the command list or **HELP SIM FILE** for a short description. Press **Up/Down** to recall commands and scroll the output to read earlier messages.
5. Verify command responses in **CMD_ECHO**. The station's send message reports serial delivery. **ZERO ATTITUDE** changes the station visualization.
6. Toggle **CSV** and verify `Flight_1234C.csv` and `Flight_1234P.csv` under the app data directory's `csv` subdirectory.

## Terminal ports and USB export

- `PORTS` lists available serial ports. `PORT COM13` selects the ESP-NOW receiver port and keeps the current baud rate.
- `USB E:` selects a drive that Windows reports as removable. The selection lasts for the current app session.
- `SEND Flight_1234C.csv` copies the selected file to the USB drive. Existing files are preserved.
- Type `PORT `, `USB `, or `SEND ` and use Up/Down to navigate choices. Enter runs the selected command. Tab fills the argument so you can review it before running.

For simulations, type **SIM FILE** and select a TXT or CSV file with one pressure value in Pa or one `CMD,1234,SIMP,<Pa>` line per sample. An optional `PRESSURE_PA` header and lines starting with `#` are supported. ACRUX enables and activates simulation, then sends the file at 1 Hz. **SIM STOP** cancels playback and disables simulation. For manual simulation, use **SIM ENABLE**, **SIM ACTIVATE**, **SIMP <Pa>**, then **SIM DISABLE**.

## Development

Run `npm ci`, then `npm run tauri dev`. Use `npm run check` for frontend diagnostics. CSV tests share a test directory, so run Rust tests with `cargo test --manifest-path src-tauri/Cargo.toml --lib -- --test-threads=1`.
