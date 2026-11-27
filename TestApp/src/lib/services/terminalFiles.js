import { invoke } from '@tauri-apps/api/core';
import { listSerialPorts, getSerialConfig, setSerialConfig } from './serialConfig';

/** @typedef {'PORT' | 'USB' | 'SEND'} SelectionCommand */
let selectedDrive = '';
const listUsbDrives = () => invoke('list_usb_drives');
const listCsvFiles = () => invoke('list_flight_csv_files');

/** @param {SelectionCommand} command @returns {Promise<string[]>} */
export async function commandChoices(command) {
  if (command === 'PORT') return await listSerialPorts();
  if (command === 'USB') return await listUsbDrives();
  return await listCsvFiles();
}

/** @param {string} command */
export function selectionInput(command) {
  const match = /^(PORT|USB|SEND) +(.*)$/i.exec(command.trimStart());
  if (!match) return null;
  return { verb: /** @type {SelectionCommand} */ (match[1].toUpperCase()), query: match[2].toLowerCase() };
}

/** @param {string} input */
export async function terminalFileCommand(input) {
  const match = /^(PORTS?|USB|SEND)(?:\s+(.+))?$/i.exec(input);
  if (!match) return null;

  const verb = match[1].toUpperCase();
  const argument = (match[2] ?? '').trim();
  if (verb === 'PORTS' || !argument) {
    const values = await commandChoices(verb === 'PORTS' ? 'PORT' : /** @type {SelectionCommand} */ (verb));
    const title = verb === 'USB' ? 'Removable USB drives' : verb === 'SEND' ? 'Available CSV files' : 'Available serial ports';
    return `${title}: ${values.length ? values.join(', ') : 'none found.'}`;
  }
  if (verb === 'PORT') {
    const port = (await commandChoices('PORT')).find((candidate) => candidate.toUpperCase() === argument.toUpperCase());
    if (!port) throw new Error('Serial port unavailable. Use PORTS to list ports.');
    const config = await getSerialConfig();
    await setSerialConfig({ ...config, espnow_port: port });
    return `ESP-NOW port set to ${port} at ${config.espnow_baud_rate} baud.`;
  }
  if (verb === 'USB') {
    const drive = argument.toUpperCase().replace(/^([A-Z])$/, '$1:');
    if (!(await commandChoices('USB')).includes(drive)) throw new Error('Removable drive unavailable. Use USB to list drives.');
    selectedDrive = drive;
    return `USB destination set to ${drive}`;
  }
  if (!selectedDrive) throw new Error('Select a USB destination first with USB.');
  const destination = await invoke('export_flight_csv', { filename: argument.replace(/^"(.+)"$/, '$1'), drive: selectedDrive });
  return `CSV copied to ${destination}`;
}
