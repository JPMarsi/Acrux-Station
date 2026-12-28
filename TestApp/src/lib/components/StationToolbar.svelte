<script lang="ts">
  import { demoOffset, lanOffline } from '../services/telemetry';
  import HeaderTeam from './HeaderTeam.svelte';
  import { linkStatus } from '../stores/linkStatus';
  import { csvRecording } from '../stores/csvRecording';

  export let title: string;
  export let missionTime: string;
  export let showCsv = true;
</script>

<header class="container-toolbar">
  <HeaderTeam />
  <h2>{title}</h2>
  <div><span>Mission Time</span><strong>{missionTime}</strong></div>
  {#if $lanOffline}
    <div><span>LAN</span><strong>Offline · stale data</strong></div>
  {:else if $demoOffset}
    <div><span>Source</span><strong>DEMO</strong></div>
  {:else}
    <div><span>ESP-NOW</span><strong class:online={$linkStatus.espnow_connected}>{$linkStatus.espnow_connected ? 'Connected' : 'Disconnected'}</strong></div>
  {/if}
  {#if showCsv}
    <div><span>CSV</span><strong class:recording={!$lanOffline && $csvRecording.active}>{$lanOffline ? '—' : $csvRecording.active ? '● REC' : 'Stopped'}</strong></div>
  {/if}
</header>
