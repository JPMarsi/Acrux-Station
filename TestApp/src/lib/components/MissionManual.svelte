<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { manualOpen } from '../stores/manual';

  function closeManual() {
    manualOpen.set(false);
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') closeManual();
  }

  onMount(() => window.addEventListener('keydown', handleKeydown));
  onDestroy(() => window.removeEventListener('keydown', handleKeydown));
</script>

{#if $manualOpen}
  <div class="manual-overlay" role="presentation" on:click|self={closeManual}>
    <div class="manual-dialog" role="dialog" aria-modal="true" aria-labelledby="manual-title">
      <header class="manual-header">
        <div>
          <h2 id="manual-title">ACRUX Mission Manual</h2>
          <p>Ground station operating guide</p>
        </div>
        <button type="button" class="manual-close" on:click={closeManual} aria-label="Close manual">×</button>
      </header>

      <div class="manual-content">
        <article class="manual-section important">
          <h3>Before you start</h3>
          <label><input type="checkbox" /> Close the Arduino Serial Monitor and Serial Plotter.</label>
          <label><input type="checkbox" /> Connect the ESP-NOW receiver.</label>
          <label><input type="checkbox" /> Check the COM port assigned by Windows.</label>
        </article>
        <article class="manual-section">
          <h3>1. Connect and receive telemetry</h3>
          <ol>
            <li>In <strong>Commands CTR</strong>, choose the receiver port and baud rate, then press <strong>START TELEMETRY</strong>.</li>
            <li>Verify that both payloads update. ACRUX routes packets using <code>1234C</code> and <code>1234P</code>.</li>
            <li>Watch the received and lost packet counts. ACRUX estimates losses from gaps after the first packet.</li>
          </ol>
        </article>
        <article class="manual-section">
          <h3>2. Record the flight</h3>
          <p>Press <strong>CSV</strong> in <strong>Commands CTR</strong> before launch. ACRUX records <code>Flight_1234C.csv</code> and <code>Flight_1234P.csv</code> in the app data <code>csv</code> directory. Press it again to stop recording.</p>
        </article>
        <article class="manual-section">
          <h3>3. Use the command terminal</h3>
          <ul>
            <li>Enter <code>HELP</code> for the command list or <code>HELP SIM FILE</code> for a short description. Use Up and Down to recall commands.</li>
            <li><strong>SET TIME</strong> uses the station UTC clock. <strong>CAL ALTITUDE</strong> sends the payload calibration command. <strong>ZERO ATTITUDE</strong> sets the 3D reference in Flight Tracking.</li>
            <li>A sent message confirms that ACRUX wrote to serial. Check <code>CMD_ECHO</code> for the payload response.</li>
            <li><strong>Commands PQ</strong> contains the PocketQube mechanism controls.</li>
          </ul>
        </article>
        <article class="manual-section">
          <h3>4. Run a pressure simulation</h3>
          <p>Enter <code>SIM FILE</code> to choose a file with one pressure in Pa or one <code>CMD,1234,SIMP,&lt;Pa&gt;</code> line per sample. ACRUX enables and activates simulation, then sends one sample per second. Enter <code>SIM STOP</code> to cancel and disable simulation, or <code>SIMP &lt;Pa&gt;</code> to send an individual sample in active simulation.</p>
        </article>
        <article class="manual-section">
          <h3>5. Review the flight and finish</h3>
          <p>Flight Tracking shows the offline map, relative attitude, both altitudes and recent station events. Stop CSV recording, press <strong>END TELEMETRY</strong>, then verify the two CSV files before disconnecting the receiver.</p>
        </article>
        <article class="manual-section troubleshooting">
          <h3>Troubleshooting</h3>
          <dl>
            <dt>Access denied</dt><dd>Close the serial monitor, plotter and other apps using the port.</dd>
            <dt>No telemetry</dt><dd>Check the COM port, baud rate, receiver power and packet format.</dd>
            <dt>Receiver disconnected</dt><dd>ACRUX attempts to reopen the selected port while telemetry is active.</dd>
          </dl>
        </article>
      </div>
    </div>
  </div>
{/if}
