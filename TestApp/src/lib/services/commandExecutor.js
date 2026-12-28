import { emit } from '@tauri-apps/api/event';
import { get } from 'svelte/store';
import { sendCustomCommand } from './commands';
import { resetTelemetrySession } from './telemetry';
import { commandConsole } from '../stores/commandConsole';
import { commandHelp, teamId, teamPrefix, wireCommand } from './commandCatalog';
import { playPressure, readPressureSamples } from './pressurePlayback';
import { terminalFileCommand } from './terminalFiles';

/** @type {{ controller: AbortController, done: Promise<void> } | null} */
let playback = null;

/** @param {File} file */
export async function startPressureFile(file) {
  if (playback || get(commandConsole).loading) {
    commandConsole.push('[ERROR] Another operation is in progress.', 'error');
    return;
  }
  const controller = new AbortController();
  const done = (async () => {
    try {
      const samples = readPressureSamples(await file.text());
      if (controller.signal.aborted) return;
      commandConsole.push(`[SIM] Playing ${file.name}: ${samples.length} samples at 1 Hz.`);
      await playPressure(samples, sendCustomCommand, controller.signal);
      if (!controller.signal.aborted) {
        commandConsole.push('[OK] Playback complete. Use SIM DISABLE to exit simulation.', 'success');
      }
    } catch (error) {
      commandConsole.push(`[ERROR] ${String(error)}`, 'error');
    }
  })();
  playback = { controller, done };
  try {
    await done;
  } finally {
    playback = null;
  }
}

/** @param {string} command */
export async function executeProtocolCommand(command) {
  const trimmed = command.trim();
  const normalized = trimmed.toUpperCase().replace(/\s+/g, ' ');
  if (!trimmed || get(commandConsole).loading) return;

  if (normalized === 'HELP' || normalized.startsWith('HELP ')) {
    commandConsole.push(commandHelp(trimmed.slice(4)));
    return;
  }
  if (normalized === 'SIM FILE') {
    commandConsole.push('Type SIM FILE in the command terminal to choose a pressure file.');
    return;
  }

  commandConsole.push(`> ${trimmed}`);
  commandConsole.setLoading(true);
  try {
    const localResponse = await terminalFileCommand(trimmed);
    if (localResponse !== null) {
      commandConsole.push(`[OK] ${localResponse}`, 'success');
      return;
    }
    if (playback && normalized === 'DEMO START') {
      throw new Error('Stop pressure playback with SIM STOP first.');
    }
    const reset = normalized === 'RESET' || normalized === 'RESET APP';
    const disable = teamPrefix + 'SIM,DISABLE';
    const wire = reset || normalized === 'ZERO ATTITUDE' ? ''
      : normalized === 'SIM STOP' ? disable : wireCommand(trimmed);

    const simulationDisable = ['', 'P', 'C'].some(
      (suffix) => wire.toUpperCase() === `CMD,${teamId}${suffix},SIM,DISABLE`
    );
    if (playback && (reset || simulationDisable)) {
      playback.controller.abort();
      await playback.done;
    } else if (playback && /,SIM(?:P)?,/i.test(wire)) {
      throw new Error('Stop file playback with SIM STOP before sending another simulation command.');
    }

    if (reset) {
      await resetTelemetrySession();
      commandConsole.push('[OK] Session reset. Serial port closed and CSV recording stopped.', 'success');
    } else if (normalized === 'ZERO ATTITUDE') {
      await emit('zero-attitude');
      commandConsole.push('[OK] Flight Tracking attitude reference set to zero.', 'success');
    } else {
      const response = await sendCustomCommand(wire);
      commandConsole.push(`[OK] ${response}`, 'success');
    }
  } catch (error) {
    commandConsole.push(`[ERROR] ${String(error)}`, 'error');
  } finally {
    commandConsole.setLoading(false);
  }
}
