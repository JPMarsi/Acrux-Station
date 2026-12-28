<script>
  import '../styles/dashboard.css';
  import { onMount, onDestroy } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  import StationSetup from './StationSetup.svelte';
  import ContainerDashboard from './ContainerDashboard.svelte';
  import PocketQubeDashboard from './PocketQubeDashboard.svelte';
  import FlightDashboard from './FlightDashboard.svelte';
  import MissionManual from './MissionManual.svelte';
  import { manualOpen } from '../stores/manual';

  import {
    initTelemetry,
    destroyTelemetryListener
  } from '../services/telemetry';

  let payloadView = '';
  let demo = false;
  /** @type {ReturnType<typeof getCurrentWindow> | undefined} */
  let appWindow;

  /** @param {KeyboardEvent} event */
  async function handleFullscreenKey(event) {
    if (!appWindow || event.defaultPrevented || event.repeat
      || (event.key === 'Escape' && event.target instanceof HTMLInputElement && event.target.dataset.selecting === 'true')
      || (event.key !== 'F11' && (event.key !== 'Escape' || $manualOpen))) return;
    event.preventDefault();
    try {
      const fullscreen = await appWindow.isFullscreen();
      if (event.key === 'F11' || fullscreen) await appWindow.setFullscreen(!fullscreen);
    } catch (error) {
      console.error('Could not switch display mode:', error);
    }
  }

  onMount(async () => {
    try {
      appWindow = getCurrentWindow();
      payloadView = appWindow.label;
    } catch {
      const params = new URLSearchParams(window.location.search);
      payloadView = params.get('view') ?? 'container';
      demo = params.get('demo') === '1';
      return;
    }
    if (payloadView !== 'setup') await initTelemetry();
  });

  onDestroy(() => {
    destroyTelemetryListener();
  });
</script>

<svelte:window on:keydown|capture={handleFullscreenKey} />

{#if payloadView === 'setup'}
  <StationSetup />
{:else if payloadView === 'pocketqube'}
  <PocketQubeDashboard />
{:else if payloadView === 'flight'}
  <FlightDashboard {demo} />
{:else if payloadView}
  <ContainerDashboard />
{/if}

{#if payloadView && payloadView !== 'setup'}
  <MissionManual />
{/if}
