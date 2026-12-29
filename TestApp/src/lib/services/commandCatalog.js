export const teamId = '4039';
export const teamPrefix = `CMD,${teamId},`;
const rawCommandSyntax = teamPrefix + '...';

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
export const helpGroups = [
  ['Telemetry and calibration', [
    ['CX ON', 'Start telemetry for both payloads.'],
    ['CX OFF', 'Stop telemetry for both payloads.'],
    ['ST GPS', 'Set mission time from the station UTC clock.'],
    ['ST HH:MM:SS', 'Set a specific mission time in UTC.'],
    ['CAL', 'Send altitude calibration to the Container.'],
    ['CAL POCKET', 'Zero PocketQube barometric altitude in flight mode using the current pressure.'],
    ['CAL GYRO', 'Hold the PocketQube still for about two seconds to calibrate gyro bias on all three axes.'],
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
    ['SIM ENABLE', 'Allow pressure simulation while continuing physical measurements.'],
    ['SIM ACTIVATE', 'Switch to simulated pressure. Send SIMP to supply the first sample.'],
    ['SIM DISABLE', 'Stop any file playback and return to physical pressure measurements.'],
    ['SIMP <Pa>', 'Send one pressure sample while simulation is active.'],
    ['SIM FILE', 'Send samples from a pressure file at 1 Hz.'],
    ['SIM STOP', 'Stop file playback and disable simulation.']
  ]],
  ['PocketQube diagnostics and filters', [
    ['PING', 'Query the PocketQube radio. Look for XIAO_PONG in the ground serial monitor.'],
    ['NADIR TESTDIR ENABLE', 'Enable the nadir report when telemetry and attitude measurements are available.'],
    ['NADIR TESTDIR DISABLE', 'Stop the nadir report.'],
    ['FILTER BARO IIRQ SET FIX 2 5', 'Prepare a second-order 5 Hz barometer low-pass filter. Coefficients are calculated on the Nano.'],
    ['FILTER NADIR CONV SET WIND 8', 'Prepare an eight-sample moving average for nadir.'],
    ['FILTER BARO REMOVE', 'Remove the pending barometer filter. Replace BARO with NADIR for the nadir filter.'],
    ['FILTER RESET', 'Clear and apply both filters. The settings are saved if the Nano SD card is available.'],
    ['FILTER APPLY', 'Apply pending filters and save them if the Nano SD card is available.'],
    ['FILTER TEST ENABLE', 'Enable raw and filtered barometer reports on the Nano UART while telemetry is active.'],
    ['FILTER TEST DISABLE', 'Stop the barometer test report. The active filter keeps running.']
  ]],
  ['PocketQube camera servos', [
    ['MEC CAMERA ENABLE', 'Enable automatic camera stabilization on the Nano.'],
    ['MEC CAMERA DISABLE', 'Disable automatic camera stabilization on the Nano.'],
    ['MEC YAW <µs>', 'Set the Nano yaw servo pulse from 1000 to 2000 µs.'],
    ['MEC PITCH <µs>', 'Set the Nano pitch servo pulse from 1000 to 2000 µs.'],
    ['MEC ROLL <µs>', 'Set the Nano roll servo pulse from 1000 to 2000 µs.']
  ]],
  ['Mechanism shortcuts for compatible firmware', [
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
    ['USB', 'Select the only removable drive, or list all drives if several are connected.'],
    ['USB <drive>', 'Select a removable drive. Press Space, then use Up or Down to select a drive letter.'],
    ['SEND', 'List the station CSV files available to export.'],
    ['SEND <filename.csv>', 'Copy a selected run CSV to the USB drive. Press Space, then use Up or Down to select a file.'],
    ['CSV START', 'Start a mission recording. The CSV button does the same.'],
    ['CSV START MISSION', 'Record both payloads in a dated Mission folder.'],
    ['CSV START TEST', 'Record both payloads in a dated Test folder.'],
    ['CSV STOP', 'Stop recording both payloads.'],
    ['RESET', 'Close the serial port, stop recording, and clear live data.'],
    [rawCommandSyntax, 'Send a raw protocol command.'],
    ['HELP', 'List the terminal commands.'],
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
    : canonical.startsWith('CMD,') ? rawCommandSyntax
    : /^ST \d{2}:\d{2}:\d{2}$/.test(canonical) ? 'ST HH:MM:SS'
    : /^SIMP \d/.test(canonical) ? 'SIMP'
    : /^CSV START FLIGHT$/.test(canonical) ? 'CSV START'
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
  if (value === 'CAL POCKET') return `CMD,${teamId}P,CAL,BARO`;
  if (value === 'CAL GYRO') return `CMD,${teamId}P,CAL,GYRO`;
  if (/^(?:PING|NADIR TESTDIR (?:ENABLE|DISABLE)|FILTER (?:TEST (?:ENABLE|DISABLE)|APPLY|RESET|(?:BARO|NADIR) (?:REMOVE|CONV SET WIND [1-9]\d*|IIRQ SET FIX [1-4] -?\d+(?:\.\d+)?(?: -?\d+(?:\.\d+)?)*)))$/.test(value)) {
    return `CMD,${teamId}P,` + value.replaceAll(' ', ',');
  }
  const servo = /^MEC (YAW|PITCH|ROLL) (\d+)$/.exec(value);
  if (servo) {
    const pulse = Number(servo[2]);
    if (pulse < 1000 || pulse > 2000) throw new Error('Servo pulse must be between 1000 and 2000 µs.');
    return `CMD,${teamId}P,MEC,${servo[1]},${pulse}`;
  }
  if (/^MEC CAMERA (?:ENABLE|DISABLE)$/.test(value)) {
    return `CMD,${teamId}P,` + value.replaceAll(' ', ',');
  }
  if (/^(?:CX (?:ON|OFF)|CAL|SIM (?:ENABLE|ACTIVATE|DISABLE)|MEC (?:SOLAR_[12] DEPLOY|BOOM DEPLOY|CAMERA (?:ON|OFF)|CAMERA_ROTATE -?90)|TEST (?:GNSS (?:ON|OFF)|DROP))$/.test(value)) {
    return teamPrefix + value.replaceAll(' ', ',');
  }
  if (/^CSV (?:START(?: MISSION| FLIGHT| TEST)?|STOP)$/.test(value)) return value;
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
