<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { base } from '$app/paths';
  import { containerTelemetry, pocketQubeTelemetry } from '../stores/telemetry';
  import { demoOffset } from '../services/telemetry';
  import StationToolbar from './StationToolbar.svelte';
  import FlightSummary from './FlightSummary.svelte';
  import AttitudePanel from './AttitudePanel.svelte';
  import {
    aeroclub, groundTrackViewBox, identity, integrateRotation, mapPosition, staleAfterMs
  } from '../services/flightTracking';

  export let demo = false;

  type Sample = {
    packet_count: number;
    mission_time?: string;
    rot_rate_x: number | null;
    rot_rate_y: number | null;
    rot_rate_z: number | null;
    gnss_latitude: number | null;
    gnss_longitude: number | null;
    gnss_sats: number | null;
  };

  let lastDemoTime: number | null = null;
  let rotation = identity;
  let rates = [0, 0, 0];
  let sampleAt: number | null = null;
  let packet: number | null = null;
  let position: ReturnType<typeof mapPosition> = null;
  let mapWidth = 0;
  let mapHeight = 0;
  let trail: string[][] = [];
  let hasFix = false;
  let stale = false;
  let zeroedWhileStale = false;
  let displayRotation = identity;

  function orientationAt(now: number) {
    if (sampleAt === null || zeroedWhileStale) return rotation;
    return integrateRotation(rotation, rates, Math.min(now - sampleAt, staleAfterMs));
  }

  function receive(sample: Sample) {
    const now = performance.now();
    // The model's vertical Y is the PocketQube's physical Z.
    const nextRates = [sample.rot_rate_x ?? 0, sample.rot_rate_z ?? 0, -(sample.rot_rate_y ?? 0)];
    const { gnss_latitude, gnss_longitude, gnss_sats } = sample;
    const point = gnss_latitude === null || gnss_longitude === null || gnss_sats === null
      ? null
      : mapPosition(gnss_latitude, gnss_longitude, gnss_sats);
    const empty = sample.packet_count === 0 && !point && nextRates.every((rate) => rate === 0);
    if (empty || (packet !== null && sample.packet_count < packet)) {
      rotation = identity;
      lastDemoTime = null;
      sampleAt = null;
      packet = null;
      position = null;
      trail = [];
      hasFix = false;
      stale = false;
      zeroedWhileStale = false;
      if (empty) return;
    }
    if (sample.packet_count === packet) return;

    // Replay batches arrive together. Use the payload clock for demo integration.
    const demoTime = $demoOffset ? Number(sample.mission_time) : null;
    rotation = demoTime !== null && lastDemoTime !== null && !zeroedWhileStale
      ? integrateRotation(rotation, rates, Math.max(0, demoTime - lastDemoTime) * 1000)
      : orientationAt(now);
    lastDemoTime = demoTime;
    zeroedWhileStale = false;
    rates = nextRates;
    sampleAt = now;
    packet = sample.packet_count;
    if (point?.inside) {
      const coordinate = `${point.x},${point.y}`;
      trail = hasFix && position?.inside && !stale && trail.length
        ? [...trail.slice(0, -1), [...trail[trail.length - 1], coordinate].slice(-120)]
        : [...trail, [coordinate]].slice(-12);
    }
    hasFix = Boolean(point);
    if (point) position = point;
  }

  onMount(() => {
    let timer: number | undefined;
    let unsubscribe: (() => void) | undefined;
    let stopZeroListener: (() => void) | undefined;
    let mounted = true;
    if (demo) {
      let step = 0;
      const simulate = () => {
        const angle = step * 0.13;
        receive({
          packet_count: ++step,
          rot_rate_x: 18 + 12 * Math.sin(angle),
          rot_rate_y: -14,
          rot_rate_z: 30,
          gnss_latitude: aeroclub.latitude + 0.008 * Math.sin(angle),
          gnss_longitude: aeroclub.longitude + 0.01 * Math.cos(angle),
          gnss_sats: 8
        });
      };
      simulate();
      timer = window.setInterval(simulate, 1000);
    } else {
      unsubscribe = pocketQubeTelemetry.subscribe(receive);
      void listen('zero-attitude', () => {
        rotation = identity;
        lastDemoTime = null;
        zeroedWhileStale = stale;
        if (sampleAt !== null && !stale) sampleAt = performance.now();
      }).then((stop) => {
        if (mounted) stopZeroListener = stop;
        else stop();
      }).catch(() => {});
    }

    const render = (now: number) => {
      stale = sampleAt !== null && now - sampleAt >= staleAfterMs;
      displayRotation = orientationAt(now);
      frame = requestAnimationFrame(render);
    };
    let frame = requestAnimationFrame(render);

    return () => {
      mounted = false;
      stopZeroListener?.();
      cancelAnimationFrame(frame);
      if (timer !== undefined) window.clearInterval(timer);
      unsubscribe?.();
    };
  });

  $: landed = $demoOffset && $pocketQubeTelemetry.packet_count > 0 && $pocketQubeTelemetry.altitude === 0;
  $: flightClock = $demoOffset && $pocketQubeTelemetry.packet_count > 0
    ? ($demoOffset + Number($pocketQubeTelemetry.mission_time)).toFixed(3)
    : $containerTelemetry.mission_time;
  $: gyroStatus = packet === null ? 'Waiting for telemetry'
    : landed ? 'PocketQube landed'
    : stale ? 'Attitude frozen · telemetry stale' : 'Relative to initial reference';
  $: gpsStatus = !position ? 'Waiting for a GNSS fix'
    : !hasFix || stale ? 'Last known position' : 'GNSS fix received';
</script>

<main class="flight container-redesign">
  <StationToolbar title="Flight Tracking" missionTime={flightClock} />
  <AttitudePanel title="PocketQube Attitude" status={gyroStatus} rotation={displayRotation} zUp />
  <AttitudePanel title="Container Attitude" status="No attitude telemetry" cylindrical />

  <section class="panel tracking" aria-label="Tracking map">
    <h2 class="panel-title">Ground Track</h2>
    <div class="map" bind:clientWidth={mapWidth} bind:clientHeight={mapHeight}
      title={gpsStatus + (position && !position.inside ? ' · outside map coverage' : '')}>
      <svg class="map-layer" viewBox={groundTrackViewBox(mapWidth, mapHeight, position)} role="img" aria-label="Aeroclub Villa Mercedes map with PocketQube position">
        <image href="{base}/maps/aeroclub-villa-mercedes.svg" width="1000" height="1000" />
        {#each trail as segment}
          <polyline points={segment.join(' ')} fill="none" stroke="#1d52aa" stroke-width="5" />
        {/each}
        <circle cx="500" cy="500" r="498" fill="none" stroke="#394552" stroke-width="3" stroke-dasharray="10 8" />
        <circle cx="500" cy="500" r="7" fill="#fff" stroke="#18232c" stroke-width="4" />
        <text x="485" y="490" text-anchor="end">Test Site</text>
        {#if position?.inside}
          <circle cx={position.x} cy={position.y} r="11" fill={stale || !hasFix ? '#706351' : '#005fac'} stroke="white" stroke-width="4" />
          <text
            x={position.x + (position.x > 815 ? -16 : 16)}
            y={position.y < 36 ? position.y + 30 : position.y - 13}
            text-anchor={position.x > 815 ? 'end' : 'start'}
          >PocketQube</text>
        {/if}
      </svg>
      <div class="map-north" aria-label="North">N <span aria-hidden="true">↑</span></div>
      <div class="map-scale" aria-label="Scale: 500 meters">500 m</div>
      <small class="map-credit">© OpenStreetMap contributors · ODbL</small>
    </div>
  </section>
  <FlightSummary />
</main>

<style>
  .flight {
    display: grid;
    grid-template-columns: minmax(0, .85fr) minmax(0, .85fr) minmax(0, 1.3fr);
    grid-template-rows: auto minmax(0, 1.55fr) minmax(155px, 1fr);
    gap: 8px;
    height: 100dvh;
    padding: 4px;
    background: #e8eef5;
  }
  .flight :global(.container-toolbar) { grid-area: auto; grid-column: 1 / -1; }
  .tracking {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    padding: 0;
  }
  .map {
    position: relative;
    container-type: size;
    min-height: 0;
    overflow: hidden;
  }
  .map-layer { position: absolute; inset: 0; width: 100%; height: 100%; display: block; }
  .map-layer text {
    fill: #18232c;
    paint-order: stroke;
    stroke: #fff;
    stroke-width: 5px;
    font-size: 24px;
    font-weight: 700;
  }
  .map-north, .map-scale, .map-credit {
    position: absolute;
    color: #18232c;
    background: #fffffff0;
    pointer-events: none;
    font-weight: 700;
    text-align: center;
  }
  .map-north { top: 8px; right: 8px; padding: 2px 5px; }
  .map-north span { display: block; font-size: 1.25rem; line-height: 1; }
  .map-scale { bottom: 8px; left: 8px; width: max(12.5cqw, 12.5cqh); border-bottom: 2px solid; font-size: .68rem; }
  .map-credit { bottom: 0; right: 0; padding: 1px 4px; font-size: .62rem; }
</style>
