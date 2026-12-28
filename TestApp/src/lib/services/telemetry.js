import { invoke } from '@tauri-apps/api/core';
import { emit, listen } from '@tauri-apps/api/event';
import { get, writable } from 'svelte/store';
import { containerTelemetry, pocketQubeTelemetry } from '../stores/telemetry';
import { containerTelemetryHistory, pocketQubeTelemetryHistory } from '../stores/telemetryHistory';
import { csvRecording } from '../stores/csvRecording';
import { linkStatus } from '../stores/linkStatus';
import { commandConsole } from '../stores/commandConsole';
import { presentation, metrics } from './telemetryNetwork';

export const demoOffset = writable(0);
export const lanOffline = writable(false);
const defaults = { container: get(containerTelemetry), pocketqube: get(pocketQubeTelemetry) };
/** @type {Array<() => void>} */
const cleanup = [];

/** @param {typeof defaults & {demo_offset?: number | null}} data */
function applyReset(data) {
  demoOffset.set(data.demo_offset ?? 0);
  containerTelemetry.set(data.container);
  pocketQubeTelemetry.set(data.pocketqube);
  containerTelemetryHistory.reset();
  pocketQubeTelemetryHistory.reset();
}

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

/** @type {Record<string, (sample: any) => void>} */
const handlers = {
  'pocket-calibration-update': (payload) => {
    const code = String(payload);
    if (!Object.hasOwn(calibrationMessages, code)) return;
    const message = calibrationMessages[code];
    commandConsole.push(message, message.startsWith('[ERROR]') ? 'error'
      : message.startsWith('[OK]') ? 'success' : 'idle');
  },
  'container-telemetry-update': (sample) => {
    containerTelemetry.set(sample);
    containerTelemetryHistory.append(sample);
  },
  'pocketqube-telemetry-update': (sample) => {
    pocketQubeTelemetry.set(sample);
    pocketQubeTelemetryHistory.append(sample);
  },
  'csv-recording-update': csvRecording.set,
  'link-status-update': linkStatus.set,
  'telemetry-session-reset': applyReset
};

export async function initTelemetry() {
  const endpoint = await invoke('telemetry_endpoint');
  if (endpoint === 'benchmark') {
    demoOffset.set(27);
    cleanup.push(await listen('pocketqube-telemetry-update', e => handlers[e.event](e.payload)));
    await invoke('start_receiver');
    return;
  }
  if (typeof endpoint === 'string') {
    lanOffline.set(true);
    const display = presentation({
      ...handlers,
      'zero-attitude': () => void emit('zero-attitude')
    }, () => applyReset(defaults), lanOffline.set);
    cleanup.push(display.destroy,
      await listen('lan-frame', e => display.receive(e.payload)),
      await listen('lan-disconnected', display.disconnect));
    let last = performance.now();
    let animation = 0, frames = 0, since = last;
    /** @param {number} now */
    function monitor(now) {
      metrics.gap = Math.max(metrics.gap, Math.round(now - last));
      frames++;
      last = now;
      animation = requestAnimationFrame(monitor);
    }
    animation = requestAnimationFrame(monitor);
    const report = window.setInterval(() => {
      const now = performance.now();
      const fps = Math.round(frames * 1000 / Math.max(1, now - since));
      frames = 0;
      since = now;
      void invoke('render_stats', { stats: { ...metrics, fps } });
    }, 1000);
    cleanup.push(() => { cancelAnimationFrame(animation); window.clearInterval(report); });
    await invoke('start_receiver');
    return;
  }
  const initialData = await invoke('get_telemetry');
  applyReset(initialData);
  csvRecording.set(await invoke('get_csv_recording_status'));
  for (const [name, handle] of Object.entries(handlers)) {
    cleanup.push(await listen(name, (event) => handle(event.payload)));
  }
}

export function resetTelemetrySession() {
  return invoke('reset_app');
}

export function destroyTelemetryListener() {
  for (const stop of cleanup.splice(0)) stop();
}
