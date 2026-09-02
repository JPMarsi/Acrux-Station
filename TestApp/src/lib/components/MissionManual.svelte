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
          <h2 id="manual-title">Manual de misión ACRUX</h2>
          <p>Procedimiento operativo según las funciones disponibles actualmente</p>
        </div>
        <button type="button" class="manual-close" on:click={closeManual} aria-label="Cerrar manual">×</button>
      </header>

      <div class="manual-content">
        <article class="manual-section important">
          <h3>Antes de comenzar</h3>
          <label><input type="checkbox" /> Cerrar el Monitor Serie y el Plotter Serie de Arduino IDE.</label>
          <label><input type="checkbox" /> Conectar el receptor ESP-NOW y, si está disponible, la XBee de respaldo.</label>
          <label><input type="checkbox" /> Confirmar que Windows asignó dos puertos COM diferentes.</label>
          <p>Un puerto abierto en Arduino IDE producirá el error <strong>“Acceso denegado”</strong>.</p>
        </article>

        <article class="manual-section">
          <h3>1. Configurar los enlaces</h3>
          <ol>
            <li>En <strong>ESP-NOW</strong>, seleccionar el COM del receptor principal y su baudrate.</li>
            <li>En <strong>XBEE</strong>, seleccionar el COM del receptor de respaldo y su baudrate.</li>
            <li>Usar puertos diferentes. La configuración es compartida por las dos ventanas.</li>
            <li>Las etiquetas están rojas mientras el enlace no se utiliza y verdes cuando transportan telemetría activa.</li>
          </ol>
        </article>

        <article class="manual-section">
          <h3>2. Iniciar recepción</h3>
          <ol>
            <li>Presionar <strong>START TELEMETRY</strong> una sola vez, desde cualquiera de las ventanas.</li>
            <li>Comprobar que cambien los campos y gráficos de Container y PocketQube.</li>
            <li>Verificar que <strong>ESP-NOW</strong> quede verde como enlace principal.</li>
          </ol>
          <p>ACRUX identifica cada paquete por <code>1234C</code> o <code>1234P</code> y lo envía a la ventana correspondiente.</p>
        </article>

        <article class="manual-section">
          <h3>3. Registrar la misión</h3>
          <ol>
            <li>Presionar <strong>CSV</strong> antes del lanzamiento. Verde significa grabando; rojo significa detenido.</li>
            <li>Se generan simultáneamente <code>Flight_1234C.csv</code> y <code>Flight_1234P.csv</code>.</li>
            <li>Los archivos se guardan en la carpeta interna de datos de ACRUX, dentro de <code>csv</code>.</li>
            <li>No cerrar la aplicación ni presionar CSV nuevamente durante el vuelo.</li>
          </ol>
        </article>

        <article class="manual-section">
          <h3>4. Operación durante el vuelo</h3>
          <ul>
            <li>Container muestra sus 13 campos oficiales y grafica altitud, temperatura y corriente.</li>
            <li>PocketQube muestra sus 30 campos base y las gráficas requeridas disponibles.</li>
            <li>Usar <strong>CAL ALTITUDE</strong> solamente cuando corresponda al procedimiento de misión.</li>
            <li>El historial <strong>SEND CUSTOM COMMAND</strong> informa comandos enviados y errores.</li>
          </ul>
        </article>

        <article class="manual-section">
          <h3>5. Respaldo automático</h3>
          <ul>
            <li>ESP-NOW tiene prioridad.</li>
            <li>Si deja de entregar paquetes válidos durante aproximadamente 2,5 segundos, ACRUX acepta XBee.</li>
            <li>Los paquetes repetidos recibidos por ambos enlaces no se duplican en gráficos ni CSV.</li>
            <li>ESP-NOW recupera la prioridad después de cuatro paquetes consecutivos válidos.</li>
            <li>Si Container y PocketQube utilizan radios diferentes, ambas etiquetas pueden aparecer verdes.</li>
          </ul>
        </article>

        <article class="manual-section">
          <h3>6. Finalizar la misión</h3>
          <ol>
            <li>Presionar <strong>CSV</strong> para detener y cerrar el registro.</li>
            <li>Presionar <strong>END TELEMETRY</strong>.</li>
            <li>Verificar que existan los dos archivos oficiales antes de desconectar los receptores.</li>
            <li>Copiar los archivos a la memoria USB que se entregará a los jueces.</li>
          </ol>
        </article>

        <article class="manual-section troubleshooting">
          <h3>Problemas frecuentes</h3>
          <dl>
            <dt>Acceso denegado al COM</dt>
            <dd>Cerrar monitores seriales, plotters y otras instancias que estén usando el puerto.</dd>
            <dt>No llega telemetría</dt>
            <dd>Revisar COM, baudrate, alimentación y que el paquete termine con el marcador esperado por el receptor.</dd>
            <dt>Puerto desconectado</dt>
            <dd>ACRUX intenta reabrirlo cada dos segundos mientras la telemetría está activa.</dd>
            <dt>No permite cambiar el COM</dt>
            <dd>Detener la telemetría antes de modificar puertos o baudrates.</dd>
          </dl>
        </article>
      </div>
    </div>
  </div>
{/if}
