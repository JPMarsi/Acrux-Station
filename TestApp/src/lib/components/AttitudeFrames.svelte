<script lang="ts">
  import { identity, projectAttitudeAxes } from '../services/flightTracking';

  export let rotation: number[];
  export let zUp = false;

  const axes = [
    { label: 'X', color: '#b52932' },
    { label: 'Y', color: '#167444' },
    { label: 'Z', color: '#1b50a7' }
  ];
  $: fixed = projectAttitudeAxes(identity, zUp);
  $: body = projectAttitudeAxes(rotation, zUp);
  $: frames = [{ title: 'Reference frame', points: fixed }, { title: 'Body frame', points: body }];
</script>

<div class="frames">
  {#each frames as { title, points }}
    <figure>
      <svg viewBox="0 0 72 66" role="img" aria-label={title + ' axes'}>
        <circle cx="36" cy="33" r="2.8" fill="#1a2b41" />
        {#each points as point, index}
          {@const axis = axes[index]}
          {@const angle = Math.atan2(point.y, point.x)}
          {@const length = Math.hypot(point.x, point.y)}
          {@const tipX = 36 + 20 * point.x}
          {@const tipY = 33 + 20 * point.y}
          {#if length > 0.14}
            <line x1="36" y1="33" x2={tipX} y2={tipY} stroke={axis.color} stroke-width="2" />
            <path d="M -5 -2.7 L 0 0 L -5 2.7 Z" fill={axis.color}
              transform={`translate(${tipX} ${tipY}) rotate(${angle * 180 / Math.PI})`} />
          {:else}
            <circle cx={tipX} cy={tipY} r="3" fill="none" stroke={axis.color} stroke-width="1.5" />
          {/if}
          <text x={36 + (20 * length + 8) * Math.cos(angle)}
            y={33 + (20 * length + 8) * Math.sin(angle)} fill={axis.color}
            text-anchor="middle" dominant-baseline="central">{axis.label}</text>
        {/each}
      </svg>
      <figcaption>{title}</figcaption>
    </figure>
  {/each}
</div>

<style>
  .frames { display: flex; gap: 4px; }
  figure {
    width: 76px;
    margin: 0;
    text-align: center;
    background: #fffffff0;
    border: 1px solid #c3d1dd;
    border-radius: 5px;
  }
  svg { display: block; width: 100%; height: 62px; }
  text {
    font: 700 11px "Segoe UI", sans-serif;
    paint-order: stroke;
    stroke: white;
    stroke-width: 2px;
  }
  figcaption { font-size: .65rem; font-weight: 700; padding: 0 2px 3px; }
</style>
