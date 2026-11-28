<script>
  import { pocketQubeTelemetryHistory } from '../stores/telemetryHistory';
  import { pocketQubeTelemetry } from '../stores/telemetry';

  // Campos visuales exclusivos del PocketQube.
  $: telemetryRows = Object.entries($pocketQubeTelemetry);
</script>

<section class="panel telemetry-panel">
  <div class="panel-title">PocketQube Telemetry</div>
  <ul class="telemetry-list">
    {#each telemetryRows as [label, value]}
      <li><span>{label.toUpperCase()}</span><strong>= {value ?? '--'}</strong></li>
    {/each}
    <li><span>PACKETS RECEIVED</span><strong>{$pocketQubeTelemetryHistory.received}</strong></li>
    <li><span>PACKETS LOST</span><strong>{$pocketQubeTelemetryHistory.lost}</strong></li>
  </ul>
</section>
