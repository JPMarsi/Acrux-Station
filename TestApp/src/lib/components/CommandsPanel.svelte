<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { containerCommands, pocketCommands } from '../services/commandCatalog';
  import { executeProtocolCommand } from '../services/commandExecutor';
  import { commandConsole } from '../stores/commandConsole';
  import { csvRecording } from '../stores/csvRecording';
  import { linkStatus } from '../stores/linkStatus';
  import {
    listSerialPorts,
    getSerialConfig,
    setSerialConfig
  } from '../services/serialConfig';

  export let payload: 'container' | 'pocketqube' = 'container';
  $: commandButtons = payload === 'pocketqube' ? pocketCommands : containerCommands;

  const baudOptions = [9600, 19200, 38400, 57600, 115200];

  let availablePorts: string[] = [];
  let espnowPort = 'COM6';
  let espnowBaud = 115200;

  onMount(() => {
    if (payload !== 'container') return;
    let mounted = true;
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        const stop = await listen<{ espnow_port: string; espnow_baud_rate: number }>('serial-config-update', ({ payload: config }) => {
          if (!availablePorts.includes(config.espnow_port)) {
            availablePorts = [...availablePorts, config.espnow_port];
          }
          espnowPort = config.espnow_port;
          espnowBaud = config.espnow_baud_rate;
        });
        if (!mounted) { stop(); return; }
        unlisten = stop;
        availablePorts = await listSerialPorts();
        const config = await getSerialConfig();
        espnowPort = config.espnow_port;
        espnowBaud = config.espnow_baud_rate;
      } catch (error) {
        console.error('Error loading serial config:', error);
      }
    })();
    return () => {
      mounted = false;
      unlisten?.();
    };
  });
  async function refreshPorts() {
  try {
    availablePorts = await listSerialPorts();

    commandConsole.push(
      `[OK] ${availablePorts.length} serial ports found`,
      'success'
    );
  } catch (error) {
    commandConsole.push(
      `[ERROR] ${String(error)}`,
      'error'
    );
  }
}

  async function handleCommand(command: string) {
    if (!command) return;
    await executeProtocolCommand(command);
  }

  async function handleCsvToggle() {
    if ($csvRecording.active) {
      await executeProtocolCommand('CSV STOP');
      return;
    }

    await executeProtocolCommand('CSV START');
  }

  async function saveSerialConfig() {
    try {
      await setSerialConfig({
        espnow_port: espnowPort,
        espnow_baud_rate: espnowBaud
      });
      commandConsole.push(`[OK] Link configured: ESP-NOW ${espnowPort}`, 'success');
    } catch (error) {
      commandConsole.push(`[ERROR] ${String(error)}`, 'error');
    }
  }
</script>

<section class="panel commands-panel">
  <div class="panel-title">{payload === 'container' ? 'Commands CTR' : 'Commands PQ'}</div>

  <div class="commands-grid">
    {#each commandButtons as [label, command]}
      <button
        type="button"
        on:click={() => handleCommand(command)}
        disabled={$commandConsole.loading}
      >
        {label}
      </button>
    {/each}

    {#if payload === 'container'}
      <button
        type="button"
        class="csv-toggle"
        class:recording={$csvRecording.active}
        on:click={handleCsvToggle}
        disabled={$commandConsole.loading}
        title={$csvRecording.active ? 'Stop CSV recording' : 'Start CSV recording'}
      >
        CSV
      </button>

      <div class="link-config">
        <label
          for="espnow-port"
          class:active={$linkStatus.espnow_connected}
          title={$linkStatus.espnow_connected ? 'ESP-NOW connected' : 'ESP-NOW disconnected'}
        >ESP-NOW</label>
        <select id="espnow-port" class="command-select" bind:value={espnowPort} on:click={refreshPorts} on:change={saveSerialConfig} disabled={$commandConsole.loading}>
          {#if availablePorts.length === 0}<option value={espnowPort}>No ports</option>{:else}{#each availablePorts as port}<option value={port}>{port}</option>{/each}{/if}
        </select>
        <select class="command-select" aria-label="Baudrate ESP-NOW" bind:value={espnowBaud} on:change={saveSerialConfig} disabled={$commandConsole.loading}>
          {#each baudOptions as baud}<option value={baud}>{baud}</option>{/each}
        </select>
      </div>
    {/if}

  </div>
</section>
