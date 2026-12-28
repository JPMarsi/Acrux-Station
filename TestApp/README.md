# ACRUX Ground Station

ACRUX receives Container (`4093C`) and PocketQube (`4093P`) telemetry through the ESP-NOW receiver's serial port. Container contains both command groups and the only CSV control. The PocketQube dashboard displays angular rates and acceleration on three axes. Flight Tracking shows the offline map, relative attitude, mission events and compared altitude.

## Bench test

1. Flash `hardware/test/dual_link_simulator/primary_espnow/primary_espnow.ino` to an ESP32-WROOM.
2. Close the Arduino Serial Monitor and Plotter. Choose the receiver COM port and **115200 baud** under **Commands CTR**.
3. Press **START TELEMETRY**. Expect one packet per second per payload.
4. Enter **HELP** for the command list or **HELP SIM FILE** for a short description. Press **Up/Down** to recall commands and scroll the output to read earlier messages.
5. Verify command responses in **CMD_ECHO**. The station's send message reports serial delivery. **ZERO ATTITUDE** changes the station visualization.
6. Toggle **CSV** and verify `Flight_4093C.csv` and `Flight_4093P.csv` inside the new dated run folder under the app data directory's `csv` subdirectory.

## Terminal ports and USB export

- `PORTS` lists available serial ports. `PORT COM13` selects the ESP-NOW receiver port and keeps the current baud rate.
- `USB` selects the only drive that Windows reports as removable, or lists all removable drives if several are connected. Use `USB E:` to choose explicitly. The selection lasts for the current app session.
- `SEND` plus Space lists available recordings. Choose the CSV under its run folder to copy it to the matching folder on the USB drive. Existing files are preserved.
- Type `PORT `, `USB `, or `SEND ` and use Up/Down to navigate choices. Enter runs the selected command. Tab fills the argument so you can review it before running.

For simulations, type **SIM FILE** and select a TXT or CSV file with one pressure value in Pa or one `CMD,4093,SIMP,<Pa>` line per sample. An optional `PRESSURE_PA` header and lines starting with `#` are supported. ACRUX enables and activates simulation, then sends the file at 1 Hz. **SIM STOP** cancels playback and disables simulation. For manual simulation, use **SIM ENABLE**, **SIM ACTIVATE**, **SIMP <Pa>**, then **SIM DISABLE**.

## Development

Run `npm ci`, then `npm run tauri dev`. Use `npm run check` for frontend diagnostics. CSV tests share a test directory, so run Rust tests with `cargo test --manifest-path src-tauri/Cargo.toml --lib -- --test-threads=1`.

## Estación distribuida

Usar el mismo ejecutable de ACRUX en cada equipo. Sin argumentos se abre
la configuración. **Solo esta PC** abre las tres ventanas sin servidor.

1. En la principal, elegir **Principal** y **Crear sala**. En Windows la
   opción **Crear Wi-Fi local** intenta iniciar un punto de acceso mediante
   Wi-Fi Direct. La PC debe admitir el modo de propietario de grupo con
   clientes convencionales. No hace falta acceso a internet.
2. En las secundarias elegir **Unirme**, ingresar la clave de sala y pulsar
   **Conectar**. Esto cambia la red Wi-Fi de la secundaria. Si Windows
   bloquea la conexión automática, los cuatro caracteres antes del guion
   identifican la red `ACRUX-XXXX` y los diez restantes son la contraseña.
   En ese caso conectarse desde Windows y elegir **Red existente**.
3. Con Ethernet o Wi-Fi ya conectado, elegir **Red existente** en cada PC.
   La búsqueda se hace por UDP IPv4 en el puerto 38027. Si la difusión está
   bloqueada, indicar la IPv4 de la principal. La red debe permitir tráfico
   entre equipos y el firewall debe admitir UDP 38027 y TCP 8080 en la
   principal. La aplicación no cambia el firewall. El servidor escucha en
   todas las interfaces IPv4. Usar únicamente redes de confianza.
4. Cada secundaria elige PocketQube o Flight Tracking. Container siempre
   queda en la principal. Para usar dos equipos, en la principal pulsar la
   vista que quedará local. Una reserva caduca tras cuatro segundos sin
   respuesta mientras la sala está en preparación.
5. Con las tres vistas asignadas, pulsar **Iniciar estación** en la principal.
   Los clientes esperan esa indicación. Para ensayar sin hardware, escribir
   `DEMO START` en Container. Si se corta la LAN, mantener abiertas las
   ventanas para que los clientes se reconecten automáticamente.

### Inicio directo opcional

Con `--local` se omite la configuración y se abren las tres ventanas.
Los siguientes argumentos también omiten la sala de espera y requieren
una conexión de red existente. Ejecutar una línea por equipo.
El ejemplo usa 192.168.50.1 y el puerto TCP 8080.

```powershell
.\acrux.exe --host 192.168.50.1:8080
.\acrux.exe --client pocketqube 192.168.50.1:8080
.\acrux.exe --client flight 192.168.50.1:8080
```

Para una prueba en una sola PC, reemplazar la IP por 127.0.0.1 en las tres
órdenes. En desarrollo se puede iniciar Container con
`npm run tauri dev -- -- -- --host 127.0.0.1:8080` y ejecutar los clientes
con el binario de depuración mientras Vite sigue abierto.

- Solo Container abre el puerto serial, envía comandos y administra los CSV.
- El servidor usa WebSocket sin autenticación ni cifrado. Usar una LAN privada
  de confianza. La dirección de inicio debe existir en la principal y el
  puerto debe estar libre. Un error al reservar el puerto impide iniciar el host.
- El servidor conserva en memoria hasta 32 768 eventos. El reinicio de sesión
  limpia ese historial. Los clientes recuperan los eventos disponibles y omiten
  los ya aplicados. Los gráficos mantienen su ventana original de 20 muestras.
- Si se interrumpe la LAN, la barra indica datos desactualizados y el cliente
  intenta reconectar. Probar desconectando un cliente mientras se graba el CSV
  en Container. Verificar que el otro siga recibiendo y comparar los contadores
  al reconectar. La actitud se integra localmente con el tiempo de llegada,
  por lo que puede diferir tras recuperar un historial. Usar ZERO ATTITUDE
  para establecer una nueva referencia.
- Para validar sin hardware, ejecutar `node --test tests/station.test.mjs`
  y `cargo test --manifest-path src-tauri/Cargo.toml --lib`.

## Vuelo interno sin hardware

Escribir `DEMO START` en la terminal de Container. Funciona tanto en modo
local como en el host LAN. En modo host, PocketQube y Flight reciben el mismo
vuelo por WebSocket. No iniciar una segunda demo en los clientes.

| Tiempo desde el inicio | Evento |
| --- | --- |
| 0 s | Container encendido a 4 Hz en plataforma |
| 6 s | Despegue |
| 20 s | Apogeo de 600 m sobre la plataforma |
| 27 s | Separación a 540 m y encendido del PocketQube a 4 Hz |
| 32 s | Despliegue de paneles y reducción del Container a 1 Hz |
| 81 s | Aterrizaje del Container y fin de sus transmisiones |
| 160,5 s | Aterrizaje del PocketQube y fin del ensayo |

`DEMO STATUS` informa el tiempo y la etapa. El último paquete queda visible
hasta escribir `DEMO STOP`, que limpia el ensayo y habilita nuevamente los
comandos reales. Para repetir, usar `DEMO STOP` y después `DEMO START`.
La terminal admite `HELP DEMO`. No hace falta enviar CX ON.

El perfil es determinista. Usa una elevación de referencia supuesta de 700 m,
deriva sobre el mapa del aeroclub y relojes relativos al encendido de cada
equipo. Flight Tracking suma el tiempo de separación al reloj del PocketQube.
Los voltajes y los movimientos son sintéticos. No se emulan respuestas a
comandos de mecanismos. El ensayo prueba el procesamiento visual y la LAN,
sin pasar por el enlace de radio ni el parser serial.

La demo requiere el puerto cerrado y la grabación detenida. Iniciarla limpia
el historial visual. Nunca escribe en los CSV oficiales. El modo reglamentario
`SIM FILE` se sigue usando por separado con el hardware.

## Medición de fluidez en la versión 0.1.1

Para evaluar una secundaria sin red, elegir **Solo esta PC → Solo PocketQube · Demo**.
Se reproduce la parte del vuelo posterior a la separación a 4 Hz. Cerrá esa
ventana antes de volver a la prueba en red.

En una sala LAN, la recepción WebSocket corre en Rust en cada secundaria.
Container conserva el control de la telemetría y de los comandos.

| Terminal de Container | Efecto |
| --- | --- |
| `NET STATUS` | Clientes con reportes durante los últimos cinco segundos |
| `NET STATS` | Mediciones del enlace y de la interfaz de cada cliente |
| `NET RESET` | Reinicia la ventana de medición, sin borrar telemetría |
| `NET BUFFER 250` | Programa las muestras LAN con 250 ms de margen visual |
| `NET BUFFER 0` | Muestra inmediatamente los datos que llegan, valor inicial |

El rango permitido es de 0 a 1000 ms. El margen se aplica a las secundarias
y no altera los CSV, los comandos ni las ventanas locales. Se usa la marca
temporal de la principal y el menor tiempo relativo de entrega observado.
No exige sincronizar las horas de las PC. Un margen mayor que la variación
de los tiempos de llegada puede suavizar cortes. No elimina bloqueos de la
interfaz ni puede recuperar muestras que todavía no se recibieron.

Para comparar, medir 30 s después de `NET RESET` con PocketQube transmitiendo.
Los intervalos máximos host y RX corresponden a paquetes de PocketQube.
Si la principal mantiene 250 ms pero RX se aleja, revisar el transporte.
Si ambos se mantienen cerca de 250 ms pero UI gap o Chart batch crecen,
revisar la carga gráfica local. Los FPS miden cuadros del navegador, no
paquetes. UDP RTT mide una ida y vuelta independiente con la sala LAN.
Los reportes no autorizan al cliente a enviar comandos. Todos los equipos
deben actualizarse para comparar el comportamiento.
