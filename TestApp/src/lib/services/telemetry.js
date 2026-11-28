import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { containerTelemetry, pocketQubeTelemetry } from '../stores/telemetry';
import { containerTelemetryHistory, pocketQubeTelemetryHistory } from '../stores/telemetryHistory';
import { csvRecording } from '../stores/csvRecording';
import { linkStatus } from '../stores/linkStatus';
import { commandConsole } from '../stores/commandConsole';

/** @type {null | (() => void)} */
let unlistenContainer = null;
/** @type {null | (() => void)} */
let unlistenPocketQube = null;
/** @type {null | (() => void)} */
let unlistenCsvRecording = null;
/** @type {null | (() => void)} */
let unlistenLinkStatus = null;
/** @type {null | (() => void)} */
let unlistenReset = null;
/** @type {null | (() => void)} */
let unlistenCalibration = null;

/** @type {Record<string, string>} */
const calibrationMessages = {
  CAL_BARO_OK: '[OK] PocketQube barometric altitude reference set.',
  CAL_BARO_SIMULATION: '[ERROR] Exit pressure simulation before calibrating altitude.',
  CAL_BARO_NO_PRESSURE: '[ERROR] No valid barometric pressure for calibration.',
  CAL_GYRO_START: '[CAL] Keep PocketQube still for about two seconds.',
  CAL_GYRO_OK: '[OK] PocketQube gyro bias calibrated.',
  CAL_GYRO_NO_SAMPLE: '[ERROR] Gyro or accelerometer sample unavailable.',
  CAL_GYRO_MOVING: '[ERROR] Gyro calibration cancelled. Keep PocketQube still and retry.',
  CAL_GYRO_BUSY: '[ERROR] Gyro calibration already in progress.'
};

export async function initTelemetry() {
  try {
    const initialData = await invoke('get_telemetry');
    containerTelemetry.set(initialData.container);
    pocketQubeTelemetry.set(initialData.pocketqube);
    const initialCsvStatus = await invoke('get_csv_recording_status');
    csvRecording.set(initialCsvStatus);
  } catch (error) {
    console.error('Error loading initial telemetry:', error);
  }

  unlistenContainer = await listen('container-telemetry-update', (event) => {
    const sample = event.payload;
    containerTelemetry.set(sample);
    containerTelemetryHistory.append(sample);
  });

  unlistenPocketQube = await listen('pocketqube-telemetry-update', (event) => {
    const sample = event.payload;
    pocketQubeTelemetry.set(sample);
    pocketQubeTelemetryHistory.append(sample);
  });

  unlistenCsvRecording = await listen('csv-recording-update', (event) => {
    csvRecording.set(event.payload);
  });

  unlistenLinkStatus = await listen('link-status-update', (event) => {
    linkStatus.set(event.payload);
  });
  unlistenReset = await listen('telemetry-session-reset', (event) => applyReset(event.payload));
  unlistenCalibration = await listen('pocket-calibration-update', (event) => {
    const code = String(event.payload);
    if (!Object.hasOwn(calibrationMessages, code)) return;
    const message = calibrationMessages[code];
    commandConsole.push(message, message.startsWith('[ERROR]') ? 'error'
      : message.startsWith('[OK]') ? 'success' : 'idle');
  });

}

/** @param {{container: any, pocketqube: any}} resetData */
function applyReset(resetData) {
  containerTelemetry.set(resetData.container);
  pocketQubeTelemetry.set(resetData.pocketqube);
  containerTelemetryHistory.reset();
  pocketQubeTelemetryHistory.reset();
}

export async function resetTelemetrySession() {
  const resetData = await invoke('reset_app');
  return resetData;
}

export function destroyTelemetryListener() {
  if (unlistenContainer) unlistenContainer();
  if (unlistenPocketQube) unlistenPocketQube();
  if (unlistenCsvRecording) unlistenCsvRecording();
  if (unlistenLinkStatus) unlistenLinkStatus();
  if (unlistenReset) unlistenReset();
  if (unlistenCalibration) unlistenCalibration();
  unlistenContainer = null;
  unlistenPocketQube = null;
  unlistenCsvRecording = null;
  unlistenLinkStatus = null;
  unlistenReset = null;
  unlistenCalibration = null;
}
