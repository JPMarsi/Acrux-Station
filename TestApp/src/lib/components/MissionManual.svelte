<script lang="ts">
  import { tick } from 'svelte';
  import { manualOpen } from '../stores/manual';
  import { teamId } from '../services/commandCatalog';

  let dialog: HTMLDialogElement;
  let content: HTMLElement;
  let checked = new Set<string>();

  const phases = [
    { id: 'prepare', title: 'Prepare the station', items: [
      ['Preserve the previous flight logs', 'If you need the existing CSVs, export them before starting another recording. Starting a new recording can replace the station copies.'],
      ['Connect the ESP-NOW receiver and insert the designated USB drive', 'Close Arduino Serial Monitor, Serial Plotter and any other ACRUX version using the COM port.'],
      ['Confirm the assignment with the team', `ACRUX is configured for team ${teamId}. Check the receiver baud rate, launch round and who will operate the station and hand over the USB drive.`]
    ] },
    { id: 'connect', title: 'Connect and verify telemetry', items: [
      ['Type `PORTS`, then select the receiver with `PORT <COM>`', 'For example, type `PORT COM13`. Use the baud rate configured on the receiver. The bench simulator uses 115200 baud.'],
      ['Wait for Container power-up, then start telemetry', 'Use START TELEMETRY in Commands CTR. Verify that the Container packet counter and graphs update. The PocketQube should remain off until release in flight.'],
      ['Check live data on all three windows', 'Use Alt+Tab to switch windows. Container telemetry and plots should be updating. Flight Tracking will show the PocketQube position only after a GNSS fix.']
    ] },
    { id: 'preflight', title: 'Record and complete preflight checks', items: [
      ['Start the flight recording with `CSV START`', 'The CSV button in Commands CTR does the same. Look for REC and confirm that the terminal reports both filenames.'],
      ['Calibrate the Container when the judge requests it', 'Press CAL ALTITUDE. Confirm the payload response in CMD_ECHO and verify that Container altitude settles near zero.'],
      ['Verify the Container ARM procedure with the flight firmware', 'When requested by the judge, use the ARM command agreed by the flight software team and confirm the onboard response. This build has no dedicated ARM button.']
    ] },
    { id: 'flight', title: 'Monitor the flight', items: [
      ['Watch the Container flight states', 'Watch for LAUNCH_PAD, ASCENT, APOGEE and PQ_RELEASE. Confirm PocketQube release on descent near 90% of peak altitude.'],
      ['Confirm PocketQube telemetry and solar deployment', 'Expect PocketQube packets at 4 Hz after power-up. Around five seconds after release, check solar deployment and voltage, and expect the Container to switch from 4 Hz to 1 Hz.'],
      ['Perform the requested PocketQube commands', 'Use MEC BOOM when directed. After 30 seconds of PocketQube flight, use MEC CAMERA +90 or MEC CAMERA -90 in the direction given by the judge. Check CMD_ECHO and the observed mechanism response.']
    ] },
    { id: 'finish', title: 'Close out and hand over the CSVs', items: [
      ['Finish recording after telemetry ends', 'Use `CSV STOP`, then END TELEMETRY. Use `SEND` without an argument to see the available station CSVs.'],
      ['Select the judge’s USB drive', 'Type `USB` if only one removable drive is connected, or specify the drive with a command such as `USB E:`. Check the destination in the terminal.'],
      ['Copy both flight files', `Run \`SEND Flight_${teamId}C.csv\` and \`SEND Flight_${teamId}P.csv\`. The app reports the destination of each copy.`],
      ['Verify the drive and turn it in', 'Verify both CSVs on the USB drive, then safely eject it and deliver it to the CSV judge. Keep the station logs for the post-flight review.']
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
      <h2 id="mission-manual-title">Mission Operations Checklist</h2>
    </div>
    <form method="dialog">
      <button type="submit" aria-label="Close manual">×</button>
    </form>
  </header>

  <div class="manual-progress">
    <label for="mission-progress">{checked.size} of {total} complete</label>
    <progress id="mission-progress" value={checked.size} max={total}></progress>
  </div>

  <nav class="manual-nav" aria-label="Mission phases">
    {#each phases as phase, index}
      <button type="button" on:click={() => goTo(phase.id)}>{index + 1}. {phase.title}</button>
    {/each}
    <button type="button" on:click={() => goTo('support')}>Simulation & terminal</button>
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
    <section class="mission-phase manual-support" aria-labelledby="manual-phase-support">
      <h3 id="manual-phase-support" tabindex="-1">Simulation & terminal</h3>
      <ul>
        <li><div><strong>Pressure profile</strong><p>For an authorized bench or contingency run, use <code>SIM FILE</code> and select the pressure profile. The app sends one sample in Pa per second. Use <code>SIM STOP</code> to cancel playback and return to flight mode.</p></div></li>
        <li><div><strong>Command help</strong><p>Use <code>HELP</code> for the list and <code>HELP SEND</code> for details. In <code>PORT</code>, <code>USB</code> and <code>SEND</code>, press Space and use Up or Down to navigate, Tab to fill, or Enter to run the selection.</p></div></li>
        <li><div><strong>Command confirmation</strong><p>A sent message confirms the station wrote to serial. Check <code>CMD_ECHO</code> or the payload’s state to confirm execution. If the port is busy, close other programs using it and recheck the COM port and baud rate.</p></div></li>
      </ul>
    </section>
  </div>

  <footer class="mission-manual-footer">
    <span>Ground station checklist · Mission Guide 2027, rev. 1.2e</span>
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
  .mission-phase label, .mission-phase strong { font-size: .99rem; font-weight: 700; }
  .mission-phase label { cursor: pointer; }
  .mission-phase p { margin-top: 3px; color: #354b63; font-size: .91rem; line-height: 1.42; }
  .mission-phase code { color: #14365e; background: #edf3fa; padding: 1px 3px; border-radius: 3px; font-family: var(--font-mono); font-weight: 700; overflow-wrap: anywhere; }
  .manual-support li { display: block; }
  .mission-manual-footer { border-top: 1px solid var(--manual-line); font-size: .8rem; background: #eaf1f8; }
</style>
