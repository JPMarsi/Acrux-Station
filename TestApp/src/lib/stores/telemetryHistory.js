import { writable } from 'svelte/store';

const MAX_POINTS = 20;

/** @param {{ received: number, lost: number, labels: number[] }} history @param {number} packet */
function packetCounts(history, packet) {
  const previous = history.labels.at(-1);
  if (previous === undefined || packet < previous) return { received: 1, lost: 0 };
  return {
    received: history.received + Number(packet !== previous),
    lost: history.lost + Math.max(0, packet - previous - 1)
  };
}

/** @param {(number | null)[]} times @param {unknown} value */
function pushMissionTime(times, value) {
  const parts = String(value ?? '').trim().split(':');
  const seconds = parts.length === 3
    ? Number(parts[0]) * 3600 + Number(parts[1]) * 60 + Number(parts[2])
    : parts[0] && parts.length === 1 ? Number(parts[0]) : NaN;
  return [...times, Number.isFinite(seconds) ? Math.round(Number(seconds)) : null].slice(-MAX_POINTS);
}

/** @param {number[]} array @param {unknown} value */
function pushLimited(array, value) {
  return [...array, Number(value ?? 0)].slice(-MAX_POINTS);
}

function createContainerHistory() {
  /** @type {{labels:number[], received:number, lost:number, missionTimes:(number | null)[], altitude:number[], temperature:number[], batt_v:number[], batt_i:number[]}} */
  const initial = { labels: [], received: 0, lost: 0, missionTimes: [], altitude: [], temperature: [], batt_v: [], batt_i: [] };
  const { subscribe, update, set } = writable(initial);
  return {
    subscribe,
    reset: () => set(initial),
    /** @param {any} sample */
    append: (sample) => update((history) => ({
      ...packetCounts(history, sample.packet_count),
      labels: pushLimited(history.labels, sample.packet_count),
      missionTimes: pushMissionTime(history.missionTimes, sample.mission_time),
      altitude: pushLimited(history.altitude, sample.altitude),
      temperature: pushLimited(history.temperature, sample.temperature),
      batt_v: pushLimited(history.batt_v, sample.batt_v),
      batt_i: pushLimited(history.batt_i, sample.batt_i)
    }))
  };
}

/** @param {(number | null)[]} values @param {number | null} value */
function pushMeasurement(values, value) {
  return [...values, Number.isFinite(value) ? value : null].slice(-MAX_POINTS);
}

function createPocketQubeHistory() {
  /** @type {{labels:number[], received:number, lost:number, missionTimes:(number | null)[], altitude:(number | null)[], temperature:(number | null)[], voltage:(number | null)[], current:(number | null)[], rot_rate_x:(number | null)[], rot_rate_y:(number | null)[], rot_rate_z:(number | null)[], accel_x:(number | null)[], accel_y:(number | null)[], accel_z:(number | null)[], gnss_latitude:(number | null)[], gnss_longitude:(number | null)[], solar_1:(number | null)[], solar_2:(number | null)[]}} */
  const initial = {
    labels: [], received: 0, lost: 0, missionTimes: [], altitude: [], temperature: [], voltage: [], current: [],
    accel_x: [], accel_y: [], accel_z: [],
    rot_rate_x: [], rot_rate_y: [], rot_rate_z: [], gnss_latitude: [], gnss_longitude: [],
    solar_1: [], solar_2: []
  };
  const { subscribe, update, set } = writable(initial);
  return {
    subscribe,
    reset: () => set(initial),
    /** @param {any} sample */
    append: (sample) => update((history) => ({
      ...packetCounts(history, sample.packet_count),
      labels: pushLimited(history.labels, sample.packet_count),
      missionTimes: pushMissionTime(history.missionTimes, sample.mission_time),
      altitude: pushMeasurement(history.altitude, sample.altitude),
      temperature: pushMeasurement(history.temperature, sample.temperature),
      voltage: pushMeasurement(history.voltage, sample.voltage),
      current: pushMeasurement(history.current, sample.current),
      rot_rate_x: pushMeasurement(history.rot_rate_x, sample.rot_rate_x),
      rot_rate_y: pushMeasurement(history.rot_rate_y, sample.rot_rate_y),
      rot_rate_z: pushMeasurement(history.rot_rate_z, sample.rot_rate_z),
      accel_x: pushMeasurement(history.accel_x, sample.accel_x),
      accel_y: pushMeasurement(history.accel_y, sample.accel_y),
      accel_z: pushMeasurement(history.accel_z, sample.accel_z),
      gnss_latitude: pushMeasurement(history.gnss_latitude, sample.gnss_latitude),
      gnss_longitude: pushMeasurement(history.gnss_longitude, sample.gnss_longitude),
      solar_1: pushMeasurement(history.solar_1, sample.solar_1),
      solar_2: pushMeasurement(history.solar_2, sample.solar_2)
    }))
  };
}

export const containerTelemetryHistory = createContainerHistory();
export const pocketQubeTelemetryHistory = createPocketQubeHistory();
