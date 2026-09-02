<script>
  import { manualOpen } from '../stores/manual';
</script>

<section class="panel team-panel">
  <div class="team-brand">
    <div class="team-logo"></div>

    <div class="team-info">
      <h1>ACRUX</h1>
      <p>NOVA </p>
    </div>

    <button type="button" class="manual-button" on:click={() => manualOpen.set(true)}>
      Manual
    </button>
  </div>
</section>
