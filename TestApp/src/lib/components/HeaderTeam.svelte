<script>
  import { manualOpen } from '../stores/manual';

  export let manualOnLogo = false;
  export let showManualButton = true;

  function openManual() {
    manualOpen.set(true);
  }
</script>

<section class="panel team-panel">
  <div class="team-brand">
    {#if manualOnLogo}
      <button
        type="button"
        class="team-logo team-logo-button"
        on:click={openManual}
        aria-label="Abrir manual de misión"
        title="Abrir manual de misión"
      ></button>
    {:else}
      <div class="team-logo" aria-hidden="true"></div>
    {/if}

    <div class="team-info">
      <h1>ACRUX</h1>
      <p>NOVA </p>
    </div>

    {#if showManualButton}
      <button type="button" class="manual-button" on:click={openManual}>
        Manual
      </button>
    {/if}
  </div>
</section>
