<script>
  import { containerTelemetryHistory } from '../stores/telemetryHistory';
  import { containerTelemetry } from '../stores/telemetry';

  // Campos visuales exclusivos del Container.
  $: telemetryRows = Object.entries($containerTelemetry);
</script>

<section class="panel telemetry-panel">
  <div class="panel-title">Container Telemetry</div>
  <ul class="telemetry-list">
    {#each telemetryRows as [label, value]}
      <li><span>{label.toUpperCase()}</span><strong>= {value}</strong></li>
    {/each}
    <li><span>PACKETS RECEIVED</span><strong>{$containerTelemetryHistory.received}</strong></li>
    <li><span>PACKETS LOST</span><strong>{$containerTelemetryHistory.lost}</strong></li>
  </ul>
</section>
