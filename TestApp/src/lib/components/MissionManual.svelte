<script lang="ts">
  import { tick } from 'svelte';
  import { manualOpen } from '../stores/manual';
  import { helpGroups, teamId } from '../services/commandCatalog';

  let dialog: HTMLDialogElement;
  let content: HTMLElement;
  let checked = new Set<string>();

  const phases = [
    { id: 'general', title: 'General use', items: [
      ['Select the receiver in ACRUX', 'With the equipment ready, type `PORTS` and choose the receiver with `PORT COM13` using its actual port.'],
      ['Start telemetry', 'Use START TELEMETRY in Commands CTR for the Container. Use TELEMETRY ON in Commands PQ when the PocketQube is powered and ready. Confirm that packet counters and charts update.'],
      ['Check the sensors', 'Keep the PocketQube still for `CAL GYRO`. Use `CAL POCKET` to zero its barometric altitude at the test site. Verify latitude and longitude after the GNSS gets a fix.'],
      ['Record the run', 'Use `CSV START MISSION` for a mission or `CSV START TEST` for a bench run. Each command creates two CSVs in a new dated folder. Use `CSV STOP` when the run ends. Start again whenever you need a separate recording.'],
      ['Export the CSV files', `Select the drive with \`USB E:\` using its actual letter. Type \`SEND\` and a space, then use the arrow keys to choose \`Flight_${teamId}C.csv\` and \`Flight_${teamId}P.csv\` from the same run. Send each file and check the run folder on the drive.`]
    ] },
    { id: 'filters', title: 'Filter comparison', items: [
      ['Prepare the comparison in ACRUX', 'Start PocketQube telemetry and check that pressure is updating. Use the same pressure profile with SIM FILE for both runs.'],
      ['Record without a filter', 'Send `FILTER BARO REMOVE` and `FILTER APPLY`. Use `CSV START TEST`, then `SIM FILE`. When playback completes, use `CSV STOP` and `SIM STOP`. Note the run folder.'],
      ['Record with a filter', 'Send `FILTER BARO IIRQ SET FIX 2 5`, then `FILTER APPLY`. Use `CSV START TEST` again and replay the same file. When done, use `CSV STOP` and `SIM STOP`. Note the second run folder.'],
      ['Compare the PocketQube CSVs', 'Export the PocketQube CSV from each run. Plot PRESSURE against elapsed time and align the start of each playback. Compare how much the pressure varies and how quickly it responds.'],
      ['Restore the test settings', 'Use `FILTER BARO REMOVE` and `FILTER APPLY` if the PocketQube should return to unfiltered pressure.']
    ] }
  ];
  const total = phases.reduce((sum, phase) => sum + phase.items.length, 0);

  $: syncDialog(dialog, $manualOpen);

  function syncDialog(element: HTMLDialogElement | undefined, open: boolean) {
    if (!element || open === element.open) return;
    if (open) element.showModal();
    else element.close();
  }

  function toggle(key: string, enabled: boolean) {
    const next = new Set(checked);
    if (enabled) next.add(key);
    else next.delete(key);
    checked = next;
  }

  async function goTo(id: string) {
    await tick();
    const heading = content.querySelector<HTMLHeadingElement>(`#manual-phase-${id}`);
    heading?.scrollIntoView({ block: 'start' });
    heading?.focus({ preventScroll: true });
  }
</script>

<dialog class="mission-manual" bind:this={dialog} aria-labelledby="mission-manual-title"
  on:close={() => manualOpen.set(false)}>
  <header class="mission-manual-header">
    <div>
      <p>ACRUX NOVA · CanSat 2027</p>
      <h2 id="mission-manual-title">ACRUX User Manual</h2>
    </div>
    <form method="dialog">
      <button type="submit" aria-label="Close manual">×</button>
    </form>
  </header>

  <div class="manual-progress">
    <label for="mission-progress">{checked.size} of {total} complete</label>
    <progress id="mission-progress" value={checked.size} max={total}></progress>
  </div>

  <nav class="manual-nav" aria-label="Manual sections">
    {#each phases as phase, index}
      <button type="button" on:click={() => goTo(phase.id)}>{index + 1}. {phase.title}</button>
    {/each}
    <button type="button" on:click={() => goTo('commands')}>3. Command reference</button>
  </nav>

  <div class="manual-scroll" bind:this={content}>
    {#each phases as phase, index}
      <section class="mission-phase" aria-labelledby={`manual-phase-${phase.id}`}>
        <h3 id={`manual-phase-${phase.id}`} tabindex="-1">{index + 1}. {phase.title}</h3>
        <ul>
          {#each phase.items as [action, detail], item}
            {@const key = phase.id + '-' + item}
            <li class:complete={checked.has(key)}>
              <input id={'mission-check-' + key} type="checkbox" checked={checked.has(key)}
                on:change={(event) => toggle(key, event.currentTarget.checked)} />
              <div>
                <label for={'mission-check-' + key}>
                  {#each action.split('`') as part, segment}
                    {#if segment % 2}<code>{part}</code>{:else}{part}{/if}
                  {/each}
                </label>
                <p>
                  {#each detail.split('`') as part, segment}
                    {#if segment % 2}<code>{part}</code>{:else}{part}{/if}
                  {/each}
                </p>
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
    <section class="mission-phase command-reference" aria-labelledby="manual-phase-commands">
      <h3 id="manual-phase-commands" tabindex="-1">3. Command reference</h3>
      {#each helpGroups as [heading, commands]}
        <h4>{heading}</h4>
        <dl>
          {#each commands as [syntax, description]}
            <div>
              <dt><code>{syntax}</code></dt>
              <dd>{description}</dd>
            </div>
          {/each}
        </dl>
      {/each}
    </section>
  </div>

  <footer class="mission-manual-footer">
    <span>Ground station · Team {teamId}</span>
    <button type="button" disabled={!checked.size} on:click={() => checked = new Set()}>Clear checks</button>
  </footer>
</dialog>

<style>
  .mission-manual {
    --manual-navy: #142d50;
    --manual-line: #a2b4c7;
    position: fixed;
    inset: 0;
    margin: auto;
    width: min(920px, calc(100vw - 24px));
    max-width: none;
    height: min(820px, calc(100dvh - 28px));
    max-height: none;
    border: 1px solid var(--manual-line);
    border-radius: 8px;
    color: #15263b;
    background: #f3f7fb;
    overflow: hidden;
  }
  .mission-manual[open] { display: grid; grid-template-rows: auto auto auto minmax(0, 1fr) auto; }
  .mission-manual::backdrop { background: #1020369c; }
  .mission-manual-header, .mission-manual-footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 10px 16px;
  }
  .mission-manual-header { background: var(--manual-navy); color: white; }
  .mission-manual-header p { font-size: .78rem; font-weight: 700; color: #e0ebf8; }
  .mission-manual-header h2 { margin-top: 2px; font-size: clamp(1.1rem, 2.4vw, 1.55rem); }
  .mission-manual button {
    font: 700 .85rem var(--font-main);
    color: var(--manual-navy);
    background: #eaf2fa;
    border: 1px solid var(--manual-line);
    border-radius: 4px;
    padding: 5px 8px;
    cursor: pointer;
  }
  .mission-manual button:hover:enabled { background: #dbeafb; }
  .mission-manual button:disabled { opacity: .55; cursor: default; }
  .mission-manual button:focus-visible, .mission-manual input:focus-visible {
    outline: 2px solid #1d52aa;
    outline-offset: 2px;
  }
  .mission-manual-header button { width: 34px; height: 34px; padding: 0; font-size: 1.5rem; }
  .manual-progress { display: flex; align-items: center; gap: 12px; padding: 8px 16px 0; font-size: .9rem; font-weight: 700; }
  progress { flex: 1; height: .75rem; accent-color: #086634; }
  .manual-nav { display: flex; flex-wrap: wrap; gap: 5px; padding: 8px 16px; border-bottom: 1px solid var(--manual-line); }
  .manual-scroll { min-height: 0; overflow: auto; padding: 10px 16px 14px; }
  .mission-phase { margin-bottom: 10px; border: 1px solid var(--manual-line); border-radius: 6px; overflow: hidden; background: #fff; }
  .mission-phase h3 { background: var(--manual-navy); color: white; padding: 7px 10px; font-size: .98rem; scroll-margin-top: 10px; }
  .mission-phase ul { list-style: none; }
  .mission-phase li { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 9px; padding: 9px 11px; }
  .mission-phase li + li { border-top: 1px solid #dce6f0; }
  .mission-phase li.complete { background: #eef7f1; }
  .mission-phase input { height: 18px; width: 18px; margin-top: 2px; accent-color: #086634; }
  .mission-phase label { font-size: .99rem; font-weight: 700; }
  .mission-phase label { cursor: pointer; }
  .mission-phase p { margin-top: 3px; color: #354b63; font-size: .91rem; line-height: 1.42; }
  .mission-phase code { color: #14365e; background: #edf3fa; padding: 1px 3px; border-radius: 3px; font-family: var(--font-mono); font-weight: 700; overflow-wrap: anywhere; }
  .command-reference h4 { padding: 8px 11px; background: #eaf1f8; }
  .command-reference dl > div {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.65fr);
    gap: 6px 12px;
    border-top: 1px solid #dce6f0;
    padding: 7px 11px;
    font-size: .91rem;
  }
  .command-reference dd { margin: 0; color: #354b63; }
  @media (max-width: 540px) {
    .command-reference dl > div { grid-template-columns: 1fr; }
  }
  .mission-manual-footer { border-top: 1px solid var(--manual-line); font-size: .8rem; background: #eaf1f8; }
</style>
