<script lang="ts">
  import { demoOffset } from '../services/telemetry';
  import ChartCard from './ChartCard.svelte';
  import { csvRecording } from '../stores/csvRecording';
  import { linkStatus } from '../stores/linkStatus';
  import { containerTelemetry, pocketQubeTelemetry } from '../stores/telemetry';
  import { containerTelemetryHistory, pocketQubeTelemetryHistory } from '../stores/telemetryHistory';

  const phases = [
    ['LAUNCH_PAD', 'Preflight'], ['ASCENT', 'Ascent'], ['APOGEE', 'Apogee'],
    ['DESCENT', 'Descent'], ['LANDED', 'Landing']
  ];
  type History = { missionTimes: (number | null)[]; altitude: (number | null)[] };
  const observed = new Map<string, string>();
  let seenPhases = new Set<string>();
  let events: { time: string; origin: string; description: string }[] = [];
  let previousPacket: number | null = null;

  function altitudeByTime(history: History, offset = 0) {
    const result = new Map<number, number | null>();
    history.missionTimes.forEach((time, index) => {
      if (time !== null) result.set(time + offset, history.altitude[index]);
    });
    return result;
  }

  function record(key: string, value: string, time: string, origin: string, description: string) {
    if (observed.get(key) === value) return;
    observed.set(key, value);
    events = [{ time, origin, description }, ...events].slice(0, 20);
  }

  function observeContainer(sample: typeof $containerTelemetry) {
    if (previousPacket !== null && sample.packet_count < previousPacket) {
      observed.clear();
      seenPhases = new Set();
      events = [];
    }
    previousPacket = sample.packet_count;
    if (!sample.packet_count) return;
    seenPhases = new Set([...seenPhases, sample.state]);
    record('state', sample.state, sample.mission_time, 'Container', `State: ${sample.state}`);
  }

  $: containerAltitude = altitudeByTime($containerTelemetryHistory);
  $: pocketAltitude = altitudeByTime($pocketQubeTelemetryHistory, $demoOffset);
  $: times = [...new Set([...containerAltitude.keys(), ...pocketAltitude.keys()])].sort((a, b) => a - b);
  $: series = [
    { label: 'Container', values: times.map((time) => containerAltitude.get(time) ?? null), color: '#1d52aa' },
    { label: 'PocketQube', values: times.map((time) => pocketAltitude.get(time) ?? null), color: '#a64a12' }
  ];
  $: observeContainer($containerTelemetry);
  $: if ($pocketQubeTelemetry.packet_count > 0) {
    record('pocket', 'receiving', $pocketQubeTelemetry.mission_time, 'PocketQube', 'Telemetry received');
  }
  $: if ($linkStatus.espnow_connected || observed.has('link')) {
    record('link', String($linkStatus.espnow_connected), $containerTelemetry.mission_time,
      'Ground Station', $linkStatus.espnow_connected ? 'ESP-NOW connected' : 'ESP-NOW disconnected');
  }
  $: if ($csvRecording.active || observed.has('csv')) {
    record('csv', String($csvRecording.active), $containerTelemetry.mission_time,
      'Ground Station', $csvRecording.active ? 'CSV recording started' : 'CSV recording stopped');
  }
</script>

<div class="flight-summary">
  <ChartCard title="Altitude by Mission Time" labels={times} {series} unit=" m" />
  <section class="panel flight-events">
    <h2 class="panel-title">Mission Timeline</h2>
    <ol aria-label="Flight phases">
      {#each phases as [key, label]}
        <li class:observed={seenPhases.has(key)} class:active={$containerTelemetry.packet_count > 0 && $containerTelemetry.state === key}>
          <span aria-hidden="true">{seenPhases.has(key) ? '✓' : '●'}</span>{label}
        </li>
      {/each}
    </ol>
    <h3>General Events</h3>
    <div class="flight-event-list">
      {#if events.length}
        <table>
          <thead><tr><th>Mission Time</th><th>Source</th><th>Event</th></tr></thead>
          <tbody>
            {#each events as event}
              <tr><td>{event.time}</td><td>{event.origin}</td><td>{event.description}</td></tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p>Waiting for station events.</p>
      {/if}
    </div>
  </section>
</div>
