export const teamPrefix = 'CMD,1234,';

export const containerCommands = [
  ['START TELEMETRY', 'CX ON'], ['END TELEMETRY', 'CX OFF'],
  ['CAL ALTITUDE', 'CAL'], ['SET TIME', 'ST GPS'],
  ['ZERO ATTITUDE', 'ZERO ATTITUDE'], ['ENABLE SIM', 'SIM ENABLE'],
  ['ACTIVATE SIM', 'SIM ACTIVATE'], ['DEACTIVATE SIM', 'SIM DISABLE']
];

export const pocketCommands = [
  ['TELEMETRY ON', 'CX ON'], ['TELEMETRY OFF', 'CX OFF'],
  ['MEC SOLAR 1', 'MEC SOLAR_1 DEPLOY'], ['MEC SOLAR 2', 'MEC SOLAR_2 DEPLOY'],
  ['MEC BOOM', 'MEC BOOM DEPLOY'], ['MEC CAMERA ON', 'MEC CAMERA ON'],
  ['MEC CAMERA OFF', 'MEC CAMERA OFF'], ['MEC CAMERA +90', 'MEC CAMERA_ROTATE 90'],
  ['MEC CAMERA -90', 'MEC CAMERA_ROTATE -90']
];

/** @type {[string, [string, string][]][]} */
const helpGroups = [
  ['Telemetry and calibration', [
    ['CX ON', 'Start telemetry for both payloads.'],
    ['CX OFF', 'Stop telemetry for both payloads.'],
    ['ST GPS', 'Set mission time from the station UTC clock.'],
    ['ST HH:MM:SS', 'Set a specific mission time in UTC.'],
    ['CAL', 'Calibrate the payload altitude reference.'],
    ['ZERO ATTITUDE', 'Set the current attitude as zero in Flight Tracking.']
  ]],
  ['Network diagnostics', [
    ['NET STATUS', 'List connected LAN clients and presentation delay.'],
    ['NET STATS', 'Show reception, jitter and rendering measurements.'],
    ['NET RESET', 'Reset measurements without clearing telemetry.'],
    ['NET BUFFER <ms>', 'Set LAN display delay from 0 to 1000 ms. Default 0.']
  ]],
  ['Internal flight demo', [
    ['DEMO START', 'Run a full synthetic flight locally and on connected LAN displays.'],
    ['DEMO STATUS', 'Show elapsed time and flight progress.'],
    ['DEMO STOP', 'Clear simulated telemetry and leave demo mode.']
  ]],
  ['Simulation', [
    ['SIM ENABLE', 'Enable pressure simulation.'],
    ['SIM ACTIVATE', 'Activate pressure simulation after enabling it.'],
    ['SIM DISABLE', 'Exit pressure simulation.'],
    ['SIMP <Pa>', 'Send one pressure sample while simulation is active.'],
    ['SIM FILE', 'Send samples from a pressure file at 1 Hz.'],
    ['SIM STOP', 'Stop file playback and disable simulation.']
  ]],
  ['PocketQube mechanisms', [
    ['MEC SOLAR_1 DEPLOY', 'Deploy solar panel 1.'],
    ['MEC SOLAR_2 DEPLOY', 'Deploy solar panel 2.'],
    ['MEC BOOM DEPLOY', 'Deploy the boom.'],
    ['MEC CAMERA ON', 'Turn the camera on.'],
    ['MEC CAMERA OFF', 'Turn the camera off.'],
    ['MEC CAMERA_ROTATE 90', 'Rotate the camera by +90°.'],
    ['MEC CAMERA_ROTATE -90', 'Rotate the camera by −90°.']
  ]],
  ['Station', [
    ['PORTS', 'List available serial ports.'],
    ['PORT <COM>', 'Select the ESP-NOW serial port. Press Space, then use Up or Down to select a port.'],
    ['USB <drive>', 'Select a removable drive. Press Space, then use Up or Down to select a drive letter.'],
    ['SEND <filename.csv>', 'Copy a named CSV to the selected USB drive. Press Space, then use Up or Down to select a file.'],
    ['CSV START', 'Start recording both payloads.'],
    ['CSV STOP', 'Stop recording both payloads.'],
    ['RESET', 'Close the serial port, stop recording, and clear live data.'],
    ['CMD,1234,...', 'Send a raw protocol command.'],
    ['HELP <command>', 'Show the syntax and a short description of a command.']
  ]],
  ['Test firmware', [
    ['TEST GNSS ON', 'Restore simulated GNSS.'],
    ['TEST GNSS OFF', 'Simulate GNSS loss.'],
    ['TEST DROP', 'Skip the next pair of telemetry packets.']
  ]]
];

/** @param {string} [topic] */
export function commandHelp(topic = '') {
  const query = topic.trim().toUpperCase().replace(/\s+/g, ' ');
  if (!query) {
    return ['Use HELP <command> for details.', ...helpGroups.map(([heading, entries]) =>
      [heading, ...entries.map(([syntax]) => `  ${syntax}`)].join('\n')
    )].join('\n\n');
  }

  const alias = [...containerCommands, ...pocketCommands].find(([label]) => label === query);
  const canonical = alias?.[1] ?? query;
  const lookup = canonical === 'RESET APP' ? 'RESET'
    : canonical.startsWith('CMD,') ? 'CMD,1234,...'
    : /^ST \d{2}:\d{2}:\d{2}$/.test(canonical) ? 'ST HH:MM:SS'
    : /^SIMP \d/.test(canonical) ? 'SIMP'
    : /^CSV START (?:MISSION|FLIGHT)$/.test(canonical) ? 'CSV START'
    : canonical;
  const entries = helpGroups.flatMap(([, commands]) => commands);
  const matches = entries.filter(([syntax]) => {
    const upper = syntax.toUpperCase();
    return upper === lookup || upper.startsWith(lookup + ' ') || (lookup === 'CMD' && upper.startsWith('CMD,'));
  });
  return matches.length
    ? matches.map(([syntax, description]) => `${syntax}\n  ${description}`).join('\n\n')
    : `Unknown help topic: ${topic.trim()}. Type HELP to list commands.`;
}

/** Convert a terminal alias to its wire format. @param {string} command */
export function wireCommand(command) {
  const normalized = command.trim().toUpperCase().replace(/\s+/g, ' ');
  const alias = [...containerCommands, ...pocketCommands].find(([label]) => label === normalized);
  const value = alias?.[1] ?? normalized;
  if (/^NET (STATUS|STATS|RESET|BUFFER (?:[0-9]{1,3}|1000))$/.test(value)) return value;
  if (/^DEMO (START|STATUS|STOP)$/.test(value)) return value;
  if (value.startsWith('CMD,')) {
    if (/[\r\n]/.test(command.trim())) throw new Error('Enter one command per line.');
    return command.trim().split(',').map((part) => part.trim()).join(',');
  }
  if (value === 'ST GPS') return teamPrefix + 'ST,' + new Date().toISOString().slice(11, 19);
  if (value.startsWith('ST ')) {
    const time = value.slice(3);
    if (!/^(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d$/.test(time)) {
      throw new Error('Use ST GPS or ST HH:MM:SS (UTC).');
    }
    return teamPrefix + 'ST,' + time;
  }
  if (value.startsWith('SIMP ')) return teamPrefix + 'SIMP,' + parsePressure(value.slice(5));
  if (/^(?:CX (?:ON|OFF)|CAL|SIM (?:ENABLE|ACTIVATE|DISABLE)|MEC (?:SOLAR_[12] DEPLOY|BOOM DEPLOY|CAMERA (?:ON|OFF)|CAMERA_ROTATE -?90)|TEST (?:GNSS (?:ON|OFF)|DROP))$/.test(value)) {
    return teamPrefix + value.replaceAll(' ', ',');
  }
  if (/^CSV (?:START(?: MISSION| FLIGHT)?|STOP)$/.test(value)) return value;
  throw new Error('Unknown command. Type HELP to list available commands.');
}

/** @param {string} text */
export function parsePressure(text) {
  const value = Number(text);
  if (!/^\d+(?:\.\d+)?$/.test(text) || value < 10000 || value > 120000) {
    throw new Error('Pressure must be between 10000 and 120000 Pa.');
  }
  return value;
}
