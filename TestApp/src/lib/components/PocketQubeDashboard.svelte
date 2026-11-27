<script>
  import PocketQubeTelemetryPanel from './PocketQubeTelemetryPanel.svelte';
  import PocketQubeChartsGrid from './PocketQubeChartsGrid.svelte';
  import StationToolbar from './StationToolbar.svelte';
  import { pocketQubeTelemetry } from '../stores/telemetry';
</script>

<!-- Todo lo contenido aqui pertenece a la vista del PocketQube. -->
<main class="dashboard payload-dashboard container-redesign pocket-redesign" aria-label="PocketQube dashboard">
  <StationToolbar title="PocketQube" missionTime={$pocketQubeTelemetry.mission_time} showCsv={false} />
  <PocketQubeTelemetryPanel />
  <PocketQubeChartsGrid />
</main>
