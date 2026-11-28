import { parsePressure, teamId, teamPrefix } from './commandCatalog.js';

/** @param {string} content */
export function readPressureSamples(content) {
  const samples = [];
  for (const [index, raw] of content.replace(/^\uFEFF/, '').split(/\r?\n/).entries()) {
    const line = raw.trim();
    if (!line || line.startsWith('#') || /^(PRESSURE|PRESSURE_PA)$/i.test(line)) continue;
    const field = /^(?:CMD,(\d{4}|TEAM_ID),SIMP,)?(\d+(?:\.\d+)?)$/i.exec(line);
    try {
      if (!field) throw new Error('Expected a pressure value or an ACRUX SIMP command.');
      if (field[1] && ![teamId, 'TEAM_ID'].includes(field[1].toUpperCase())) {
        throw new Error(`Expected a pressure command for team ${teamId}.`);
      }
      samples.push(parsePressure(field[2]));
    } catch (error) {
      throw new Error(`Line ${index + 1}: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
  if (!samples.length) throw new Error('The file contains no pressure samples.');
  return samples;
}

/** @param {number} ms */
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** @param {number[]} samples @param {(command: string) => Promise<unknown>} send @param {AbortSignal} signal */
export async function playPressure(samples, send, signal) {
  if (signal.aborted) return;
  await send(teamPrefix + 'SIM,ENABLE');
  if (signal.aborted) return;
  await send(teamPrefix + 'SIM,ACTIVATE');
  for (const [index, sample] of samples.entries()) {
    if (signal.aborted) return;
    const started = performance.now();
    await send(teamPrefix + 'SIMP,' + sample);
    if (index < samples.length - 1 && !signal.aborted) {
      await delay(Math.max(0, 1000 - (performance.now() - started)));
    }
  }
}
