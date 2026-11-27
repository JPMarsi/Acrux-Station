<script>
  import { pocketQubeTelemetryHistory } from '../stores/telemetryHistory';
  import ChartCard from './ChartCard.svelte';

  const blue = '#1d52aa';
  $: history = $pocketQubeTelemetryHistory;
  $: rotation = [
    { label: 'X', values: history.rot_rate_x, color: blue },
    { label: 'Y', values: history.rot_rate_y, color: '#a64a12' },
    { label: 'Z', values: history.rot_rate_z, color: '#187146' }
  ];
  $: acceleration = [
    { label: 'X', values: history.accel_x, color: blue },
    { label: 'Y', values: history.accel_y, color: '#a64a12' },
    { label: 'Z', values: history.accel_z, color: '#187146' }
  ];
</script>

<section class="panel charts-panel pocket-charts">
  <div class="pocket-primary">
    <ChartCard title="Altitude" labels={history.labels} values={history.altitude} color={blue} unit=" m" />
    <ChartCard title="Temperature" labels={history.labels} values={history.temperature} color={blue} unit=" °C" />
    <ChartCard title="Voltage" labels={history.labels} values={history.voltage} color={blue} unit=" V" />
    <ChartCard title="Current" labels={history.labels} values={history.current} color={blue} unit=" mA" />
  </div>
  <div class="pocket-detail">
    <div class="pocket-navigation pocket-inertial">
      <ChartCard title="Angular Rate X / Y / Z" labels={history.labels} series={rotation} unit=" °/s" />
      <ChartCard title="Acceleration X / Y / Z" labels={history.labels} series={acceleration} />
    </div>
    <div class="pocket-navigation">
      <ChartCard title="GNSS Latitude" labels={history.labels} values={history.gnss_latitude} color={blue} unit=" °" />
      <ChartCard title="GNSS Longitude" labels={history.labels} values={history.gnss_longitude} color={blue} unit=" °" />
      <ChartCard title="Solar Panel 1" labels={history.labels} values={history.solar_1} color={blue} unit=" V" />
      <ChartCard title="Solar Panel 2" labels={history.labels} values={history.solar_2} color={blue} unit=" V" />
    </div>
  </div>
</section>
