<script>
  import HeaderTeam from './HeaderTeam.svelte';
  import PocketQubeTelemetryPanel from './PocketQubeTelemetryPanel.svelte';
  import PocketQubeChartsGrid from './PocketQubeChartsGrid.svelte';
  import CommandsPanel from './CommandsPanel.svelte';
</script>

<!-- Todo lo contenido aqui pertenece a la vista del PocketQube. -->
<main class="dashboard payload-dashboard pocketqube-dashboard" aria-label="Dashboard del PocketQube">
  <div class="pocketqube-topbar">
    <HeaderTeam manualOnLogo={true} showManualButton={false} />
    <CommandsPanel horizontal={true} showXbee={false} />
  </div>
  <PocketQubeTelemetryPanel />
  <PocketQubeChartsGrid />
</main>
