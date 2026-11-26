<script lang="ts">
  import { onMount } from 'svelte';
  import { base } from '$app/paths';
  import { containerTelemetry, pocketQubeTelemetry } from '../stores/telemetry';
  import StationToolbar from './StationToolbar.svelte';
  import FlightSummary from './FlightSummary.svelte';
  import {
    aeroclub, cubeTransform, identity, integrateRotation, mapPosition, staleAfterMs
  } from '../services/flightTracking';

  export let demo = false;

  type Sample = {
    packet_count: number;
    rot_rate_x: number;
    rot_rate_y: number;
    rot_rate_z: number;
    gnss_latitude: number;
    gnss_longitude: number;
    gnss_sats: number;
  };

  let rotation = identity;
  let rates = [0, 0, 0];
  let sampleAt: number | null = null;
  let packet: number | null = null;
  let position: ReturnType<typeof mapPosition> = null;
  let trail: string[][] = [];
  let relativeAngles = [0, 0, 0];
  let hasFix = false;
  let stale = false;
  let transform = cubeTransform(identity);

  function orientationAt(now: number) {
    if (sampleAt === null) return rotation;
    return integrateRotation(rotation, rates, Math.min(now - sampleAt, staleAfterMs));
  }

  function receive(sample: Sample) {
    const now = performance.now();
    const nextRates = [sample.rot_rate_x, sample.rot_rate_y, sample.rot_rate_z];
    const point = mapPosition(sample.gnss_latitude, sample.gnss_longitude, sample.gnss_sats);
    const empty = sample.packet_count === 0 && !point && nextRates.every((rate) => rate === 0);
    if (empty || (packet !== null && sample.packet_count < packet)) {
      rotation = identity;
      sampleAt = null;
      packet = null;
      position = null;
      trail = [];
      hasFix = false;
      stale = false;
      if (empty) return;
    }
    if (sample.packet_count === packet) return;

    rotation = orientationAt(now);
    const [x, y, z, w] = rotation;
    relativeAngles = [
      Math.atan2(2 * (w * x + y * z), 1 - 2 * (x * x + y * y)),
      Math.asin(Math.max(-1, Math.min(1, 2 * (w * y - z * x)))),
      Math.atan2(2 * (w * z + x * y), 1 - 2 * (y * y + z * z))
    ].map((angle) => angle * 180 / Math.PI);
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
    }

    const render = (now: number) => {
      stale = sampleAt !== null && now - sampleAt >= staleAfterMs;
      transform = cubeTransform(orientationAt(now));
      frame = requestAnimationFrame(render);
    };
    let frame = requestAnimationFrame(render);

    return () => {
      cancelAnimationFrame(frame);
      if (timer !== undefined) window.clearInterval(timer);
      unsubscribe?.();
    };
  });

  $: gyroStatus = packet === null ? 'Esperando telemetría'
    : stale ? 'Telemetría atrasada · orientación congelada' : 'Orientación relativa al inicio';
  $: gpsStatus = !position ? 'Esperando posición GNSS'
    : !hasFix || stale ? 'Última posición conocida' : 'Posición GNSS recibida';
</script>

<main class="flight container-redesign">
  <StationToolbar title="Seguimiento de vuelo" missionTime={$containerTelemetry.mission_time} />
  <section class="panel attitude" aria-label="Orientación del PocketQube" title={gyroStatus}>
    <h2 class="panel-title">Actitud del PocketQube</h2>
    <div class="attitude-layout">
    <div class="stage" aria-hidden="true">
      <div class="camera">
        <div class="cube" style:transform>
          <span class="front"></span>
          <span class="back"></span>
          <span class="right"></span>
          <span class="left"></span>
          <span class="top"></span>
          <span class="bottom"></span>
        </div>
      </div>
    </div>
    <div class="attitude-values">
      <strong>Actitud relativa</strong>
      {#each ['Roll', 'Pitch', 'Yaw'] as label, index}
        <p><span>{label}</span><b>{packet === null ? '—' : `${relativeAngles[index].toFixed(1)}°`}</b></p>
      {/each}
      <strong>Velocidad angular</strong>
      {#each ['X', 'Y', 'Z'] as label, index}
        <p><span>{label}</span><b>{packet === null ? '—' : `${rates[index].toFixed(1)} °/s`}</b></p>
      {/each}
      <small>{gyroStatus}</small>
    </div>
    </div>
  </section>

  <section class="panel tracking" aria-label="Mapa de seguimiento">
    <h2 class="panel-title">Trayectoria · mapa offline</h2>
    <div class="map" title={gpsStatus + (position && !position.inside ? ' · fuera de cobertura' : '')}>
      <svg viewBox="0 0 1000 1000" role="img" aria-label="Mapa del Aeroclub Villa Mercedes con posición del PocketQube">
        <image href="{base}/maps/aeroclub-villa-mercedes.svg" width="1000" height="1000" />
        {#each trail as segment}
          <polyline points={segment.join(' ')} fill="none" stroke="#1d52aa" stroke-width="5" />
        {/each}
        <circle cx="500" cy="500" r="498" fill="none" stroke="#394552" stroke-width="3" stroke-dasharray="10 8" />
        <circle cx="500" cy="500" r="7" fill="#fff" stroke="#18232c" stroke-width="4" />
        <text x="485" y="490" text-anchor="end">Punto de prueba</text>
        <path d="M940 125V60l-10 16m10-16 10 16M55 930v12h125v-12" fill="none" stroke="#18232c" stroke-width="4" />
        <text x="940" y="48" text-anchor="middle">N</text>
        <text x="117" y="924" text-anchor="middle">500 m</text>
        <text class="attribution" x="990" y="985" text-anchor="end">© OpenStreetMap contributors · ODbL</text>
        {#if position?.inside}
          <circle cx={position.x} cy={position.y} r="11" fill={stale || !hasFix ? '#706351' : '#005fac'} stroke="white" stroke-width="4" />
          <text
            x={position.x + (position.x > 815 ? -16 : 16)}
            y={position.y < 36 ? position.y + 30 : position.y - 13}
            text-anchor={position.x > 815 ? 'end' : 'start'}
          >PocketQube</text>
        {/if}
      </svg>
    </div>
  </section>
  <FlightSummary />
</main>

<style>
  .flight {
    display: grid;
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.2fr);
    grid-template-rows: auto minmax(0, 1.55fr) minmax(155px, 1fr);
    gap: 8px;
    height: calc(100dvh - 1.6vh);
    padding: 8px;
    background: #e8eef5;
  }
  .flight :global(.container-toolbar) { grid-area: auto; grid-column: 1 / -1; }
  .flight section {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    padding: 0;
  }
  .attitude-layout { display: grid; grid-template-columns: minmax(0, 1.65fr) minmax(125px, 1fr); min-height: 0; }
  .attitude-values { display: grid; align-content: center; gap: 4px; padding: 8px; font-size: .84rem; }
  .attitude-values p { display: flex; justify-content: space-between; gap: 4px; }
  .attitude-values strong:not(:first-child) { margin-top: 6px; }
  .stage, .map {
    display: grid;
    place-items: center;
    min-height: 0;
    background: #edf3f7;
    border: 1px solid #a4b3be;
    border-radius: 6px;
    overflow: hidden;
  }
  .stage { perspective: 800px; }
  .camera, .cube {
    --edge: clamp(55px, 9vh, 100px);
    --half: calc(var(--edge) / 2);
    width: var(--edge);
    height: calc(2 * var(--edge));
    transform-style: preserve-3d;
  }
  .camera { transform: rotateX(-23deg) rotateY(30deg); }
  .cube { position: relative; }
  .cube span {
    position: absolute;
    inset: 0;
    border: 3px solid #132333;
    background: #204b70;
    backface-visibility: hidden;
  }
  .cube .front { transform: translateZ(var(--half)); }
  .cube .back { transform: rotateY(180deg) translateZ(var(--half)); }
  .cube .right { transform: rotateY(90deg) translateZ(var(--half)); }
  .cube .left { transform: rotateY(-90deg) translateZ(var(--half)); }
  .cube .top, .cube .bottom {
    top: var(--half);
    bottom: auto;
    height: var(--edge);
    background: #396b95;
  }
  .cube .top { transform: rotateX(90deg) translateZ(var(--edge)); }
  .cube .bottom { transform: rotateX(-90deg) translateZ(var(--edge)); }
  svg { width: 100%; height: 100%; min-height: 0; display: block; }
  svg text {
    fill: #18232c;
    paint-order: stroke;
    stroke: #fff;
    stroke-width: 5px;
    font-size: 24px;
    font-weight: 700;
  }
  svg .attribution { font-size: 16px; }
</style>
