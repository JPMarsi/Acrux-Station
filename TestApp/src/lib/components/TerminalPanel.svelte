<script>
  const terminalLines = [
    '[INFO] Sistema inicializado',
    '[INFO] Waiting for telemetry...',
    '[WARN] No critical events'
  ];
</script>

<section class="panel terminal-panel">
  <div class="panel-title">Terminal</div>

  <div class="terminal-window">
    {#each terminalLines as line}
      <p>{line}</p>
    {/each}
  </div>
</section>