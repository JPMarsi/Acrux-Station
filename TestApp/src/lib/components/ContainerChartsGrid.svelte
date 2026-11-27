<script>
  import { containerTelemetryHistory } from '../stores/telemetryHistory';
  import ChartCard from './ChartCard.svelte';
</script>

<section class="panel charts-panel">
  <div class="chart-grid">
    <ChartCard title="Altitude" labels={$containerTelemetryHistory.labels} values={$containerTelemetryHistory.altitude} color="#1d52aa" unit=" m" />
    <ChartCard title="Temperature" labels={$containerTelemetryHistory.labels} values={$containerTelemetryHistory.temperature} color="#1d52aa" unit=" °C" />
    <ChartCard title="Battery Voltage" labels={$containerTelemetryHistory.labels} values={$containerTelemetryHistory.batt_v} color="#1d52aa" unit=" V" />
    <ChartCard title="Battery Current" labels={$containerTelemetryHistory.labels} values={$containerTelemetryHistory.batt_i} color="#1d52aa" unit=" mA" />
  </div>
</section>
