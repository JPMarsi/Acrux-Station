<script lang="ts">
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
  <div><span>ESP-NOW</span><strong class:online={$linkStatus.espnow_connected}>{$linkStatus.espnow_connected ? 'Connected' : 'Disconnected'}</strong></div>
  {#if showCsv}
    <div><span>CSV</span><strong class:recording={$csvRecording.active}>{$csvRecording.active ? '● REC' : 'Stopped'}</strong></div>
  {/if}
</header>
