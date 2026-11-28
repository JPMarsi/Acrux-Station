<script lang="ts">
  import { attitudeView, cubeTransform, identity } from '../services/flightTracking';
  import AttitudeFrames from './AttitudeFrames.svelte';

  export let title: string;
  export let status: string;
  export let rotation = identity;
  export let cylindrical = false;
  export let zUp = false;

  const cameraTransform = `rotateX(${attitudeView.pitch}deg) rotateY(${attitudeView.yaw}deg)`;
  const sides = Array.from({ length: 12 }, (_, index) => index * 30);
  $: transform = cubeTransform(rotation);
</script>

<section class="panel attitude" aria-label={title}>
  <h2 class="panel-title">{title}</h2>
  <div class="stage" title={status}>
    <div class="camera" style:transform={cameraTransform} aria-hidden="true">
      <div class="model" class:cylindrical style:transform>
        {#if cylindrical}
          {#each sides as angle}
            <span class="side" style:--angle={`${angle}deg`}></span>
          {/each}
        {:else}
          <span class="front"></span>
          <span class="back"></span>
          <span class="right"></span>
          <span class="left"></span>
        {/if}
        <span class="top"></span>
        <span class="bottom"></span>
      </div>
    </div>
    <div class="frames-slot"><AttitudeFrames {rotation} {zUp} /></div>
    <small class="status">{status}</small>
  </div>
</section>

<style>
  .attitude { display: grid; grid-template-rows: auto minmax(0, 1fr); padding: 0; }
  .stage {
    display: grid;
    place-items: center;
    min-height: 0;
    position: relative;
    overflow: hidden;
    perspective: 800px;
    background: #edf3f7;
  }
  .camera, .model {
    --edge: clamp(45px, 9vh, 85px);
    --half: calc(var(--edge) / 2);
    width: var(--edge);
    height: calc(2 * var(--edge));
    transform-style: preserve-3d;
  }
  .camera { translate: 0 -18%; }
  .model { position: relative; }
  .model span {
    position: absolute;
    inset: 0;
    border: 2px solid #132333;
    background: #204b70;
    backface-visibility: hidden;
  }
  .model .front { transform: translateZ(var(--half)); }
  .model .back { transform: rotateY(180deg) translateZ(var(--half)); }
  .model .right { transform: rotateY(90deg) translateZ(var(--half)); }
  .model .left { transform: rotateY(-90deg) translateZ(var(--half)); }
  .model .top, .model .bottom {
    top: var(--half);
    bottom: auto;
    height: var(--edge);
    background: #396b95;
  }
  .model .top { transform: rotateX(90deg) translateZ(var(--edge)); }
  .model .bottom { transform: rotateX(-90deg) translateZ(var(--edge)); }
  .cylindrical .top, .cylindrical .bottom { border-radius: 50%; }
  .cylindrical .side {
    left: calc(var(--edge) * .366);
    width: calc(var(--edge) * .268);
    border-width: 1px;
    transform: rotateY(var(--angle)) translateZ(var(--half));
  }
  .cylindrical .side:nth-child(even) { background: #2d5c86; }
  .frames-slot { position: absolute; left: 6px; bottom: 6px; }
  .status {
    position: absolute;
    top: 7px;
    right: 8px;
    left: 8px;
    text-align: right;
    color: #344d67;
    font-size: .72rem;
  }
</style>
