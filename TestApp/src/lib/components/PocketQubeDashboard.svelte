<script>
  import PocketQubeTelemetryPanel from './PocketQubeTelemetryPanel.svelte';
  import PocketQubeChartsGrid from './PocketQubeChartsGrid.svelte';
  import CommandsPanel from './CommandsPanel.svelte';
  import StationToolbar from './StationToolbar.svelte';
  import { pocketQubeTelemetry } from '../stores/telemetry';
</script>

<!-- Todo lo contenido aqui pertenece a la vista del PocketQube. -->
<main class="dashboard payload-dashboard container-redesign pocket-redesign" aria-label="Dashboard del PocketQube">
  <StationToolbar title="PocketQube" missionTime={$pocketQubeTelemetry.mission_time} />
  <PocketQubeTelemetryPanel />
  <aside class="pocket-controls">
    <section class="panel">
      <div class="panel-title">Estado del PocketQube</div>
      <ul class="telemetry-list">
        <li><span>MECH_STATE</span><strong>{$pocketQubeTelemetry.mech_state}</strong></li>
        <li><span>CMD_ECHO</span><strong>{$pocketQubeTelemetry.cmd_echo}</strong></li>
      </ul>
    </section>
    <CommandsPanel showXbee={false} payload="pocketqube" />
  </aside>
  <PocketQubeChartsGrid />
</main>
