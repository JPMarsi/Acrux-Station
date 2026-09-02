<script>
  import '../styles/dashboard.css';
  import { onMount, onDestroy } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  import ContainerDashboard from './ContainerDashboard.svelte';
  import PocketQubeDashboard from './PocketQubeDashboard.svelte';
  import MissionManual from './MissionManual.svelte';

  import {
    initTelemetry,
    destroyTelemetryListener
  } from '../services/telemetry';

  let payloadView = 'container';

  onMount(async () => {
    try {
      payloadView = getCurrentWindow().label === 'pocketqube' ? 'pocketqube' : 'container';
    } catch {
      // Permite revisar ambas ventanas desde el navegador durante el desarrollo.
      payloadView = new URLSearchParams(window.location.search).get('view') === 'pocketqube'
        ? 'pocketqube'
        : 'container';
    }
    await initTelemetry();
  });

  onDestroy(() => {
    destroyTelemetryListener();
  });
</script>

{#if payloadView === 'pocketqube'}
  <PocketQubeDashboard />
{:else}
  <ContainerDashboard />
{/if}

<MissionManual />
