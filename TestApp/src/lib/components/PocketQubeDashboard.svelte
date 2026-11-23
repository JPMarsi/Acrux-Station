<script>
  import PocketQubeTelemetryPanel from './PocketQubeTelemetryPanel.svelte';
  import PocketQubeChartsGrid from './PocketQubeChartsGrid.svelte';
  import CommandsPanel from './CommandsPanel.svelte';
</script>

<!-- Todo lo contenido aqui pertenece a la vista del PocketQube. -->
<main class="dashboard payload-dashboard pocketqube-dashboard" aria-label="Dashboard del PocketQube">
  <PocketQubeTelemetryPanel />
  <CommandsPanel horizontal={true} showXbee={false} payload="pocketqube" />
  <PocketQubeChartsGrid />
</main>
