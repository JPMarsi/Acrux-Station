<script>
  import '../styles/dashboard.css';
  import { onMount, onDestroy } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  import ContainerDashboard from './ContainerDashboard.svelte';
  import PocketQubeDashboard from './PocketQubeDashboard.svelte';
  import FlightDashboard from './FlightDashboard.svelte';
  import MissionManual from './MissionManual.svelte';

  import {
    initTelemetry,
    destroyTelemetryListener
  } from '../services/telemetry';

  let payloadView = '';
  let demo = false;

  onMount(async () => {
    try {
      payloadView = getCurrentWindow().label;
    } catch {
      const params = new URLSearchParams(window.location.search);
      payloadView = params.get('view') ?? 'container';
      demo = params.get('demo') === '1';
      return;
    }
    await initTelemetry();
  });

  onDestroy(() => {
    destroyTelemetryListener();
  });
</script>

{#if payloadView === 'pocketqube'}
  <PocketQubeDashboard />
{:else if payloadView === 'flight'}
  <FlightDashboard {demo} />
{:else if payloadView}
  <ContainerDashboard />
{/if}

{#if payloadView && payloadView !== 'flight'}
  <MissionManual />
{/if}
