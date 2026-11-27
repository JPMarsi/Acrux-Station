<script>
  import { manualOpen } from '../stores/manual';

  function openManual() {
    manualOpen.set(true);
  }
</script>

<section class="panel team-panel">
  <div class="team-brand">
    <button
      type="button"
      class="team-logo team-logo-button"
      on:click={openManual}
      aria-label="Open mission manual"
      title="Open mission manual"
    ></button>

    <div class="team-info">
      <h1>ACRUX</h1>
      <p>NOVA </p>
    </div>

  </div>
</section>
