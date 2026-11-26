<script lang="ts">
  import HeaderTeam from './HeaderTeam.svelte';
  import { linkStatus } from '../stores/linkStatus';
  import { csvRecording } from '../stores/csvRecording';

  export let title: string;
  export let missionTime: string;
  export let manual = false;
</script>

<header class="container-toolbar">
  <HeaderTeam showManualButton={manual} />
  <h2>{title}</h2>
  <div><span>Tiempo de misión</span><strong>{missionTime}</strong></div>
  <div><span>ESP-NOW</span><strong class:online={$linkStatus.espnow_connected}>{$linkStatus.espnow_connected ? 'Conectado' : 'Desconectado'}</strong></div>
  <div><span>XBEE</span><strong class:online={$linkStatus.xbee_connected}>{$linkStatus.xbee_connected ? 'Conectado' : 'Desconectado'}</strong></div>
  <div><span>CSV</span><strong class:recording={$csvRecording.active}>{$csvRecording.active ? '● REC' : 'Detenido'}</strong></div>
</header>
