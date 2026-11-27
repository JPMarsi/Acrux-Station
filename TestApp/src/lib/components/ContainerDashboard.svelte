<script>
  import StationToolbar from './StationToolbar.svelte';
  import ContainerTelemetryPanel from './ContainerTelemetryPanel.svelte';
  import ContainerChartsGrid from './ContainerChartsGrid.svelte';
  import RightSidebar from './RightSidebar.svelte';
  import CommandsPanel from './CommandsPanel.svelte';
  import { containerTelemetry } from '../stores/telemetry';
  import '../styles/container-redesign.css';
</script>

<!-- Todo lo contenido aqui pertenece a la vista del Container. -->
<main class="dashboard payload-dashboard container-redesign" aria-label="Container dashboard">
  <StationToolbar title="Container" missionTime={$containerTelemetry.mission_time} />
  <aside class="container-left">
    <ContainerTelemetryPanel />
    <CommandsPanel payload="pocketqube" />
  </aside>
  <ContainerChartsGrid />
  <RightSidebar />
</main>
