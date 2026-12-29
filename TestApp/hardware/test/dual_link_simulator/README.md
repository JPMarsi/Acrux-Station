# Ensayo de ACRUX con ESP32

La ESP32 principal simula el Container y el PocketQube. Con telemetría habilitada
envía un CSV `4039C` de 13 campos y un CSV `4039P` de 30 campos cada segundo
(1 Hz por equipo, 2 líneas por segundo). Cada línea lleva el sufijo de
transporte `,,telemetry` que espera ACRUX. El puerto USB funciona a 115200, 8N1.
Los sensores, la trayectoria, la cámara y los mecanismos son simulados.

## Preparación

1. En Arduino IDE, con el paquete de placas **esp32 de Espressif**, elegir
   **ESP32 Dev Module** para una ESP32-WROOM y cargar
   `primary_espnow/primary_espnow.ino`.
2. Para verificar el enlace de respaldo, cargar
   `xbee_backup/xbee_backup.ino` en una segunda ESP32. La principal replica cada
   paquete por ESP-NOW y la segunda lo entrega a la aplicación por su USB.
3. Cerrar el monitor serie. En ACRUX configurar el COM de la principal como
   **ESP-NOW** y, si se usa, el COM de la segunda como **XBEE**, ambos a 115200.
4. Pulsar **START TELEMETRY**. La placa arranca en espera de `CMD,4039,CX,ON`.
   Si abrir el COM reinicia la placa, esperar su arranque y pulsar el botón de nuevo.

## Pruebas desde ACRUX

| Prueba | Resultado esperado |
|---|---|
| Arrancar la telemetría | Ambos dashboards actualizan contadores y gráficos una vez por segundo. El modelo gira en tres ejes y el punto se mueve cerca del aeroclub. |
| Activar y detener **CSV** | El contador sigue avanzando mientras se controla por separado la grabación. Con ambos enlaces conectados se registra una sola copia por paquete. |
| **CAL ALTITUDE** | Cambia la referencia de altitud y aparece `CAL` en el eco. |
| `CMD,4039,ST,12:00:00` | Ajusta el reloj de misión. El paquete expresa la hora como segundos desde medianoche. |
| `CMD,4039,SIM,ENABLE`, `CMD,4039,SIM,ACTIVATE`, `CMD,4039,SIMP,94000` | Cambia al modo `S`. La presión en Pa modifica la altitud simulada. |
| `CMD,4039,SIM,DISABLE` | Vuelve al perfil de vuelo sintético en modo `F`. |
| Botones **MEC** de PocketQube | Cambian los bits de `MECH_STATE` (solar 1, solar 2, boom y cámara), las lecturas solares y el estado de cámara. El ángulo aparece en `SCIENCE_EXP`. |
| `CMD,4039,TEST,GNSS,OFF` y después `CMD,4039,TEST,GNSS,ON` | El modelo sigue girando. El mapa retiene la última posición válida hasta que vuelve el GNSS. |
| `CMD,4039,TEST,DROP` | Omite el siguiente par y avanza el contador. El modelo se congela brevemente y reanuda al recibir datos. |
| **END TELEMETRY**, seguido de **START TELEMETRY** | Ambas transmisiones se detienen y luego reanudan conservando el contador. |

Enviar **ST**, **SIM**, **SIMP** y **TEST** por el comando personalizado. La
presión se puede probar punto por punto. La reproducción automática de un
archivo de presión requiere soporte en la aplicación.

## Pruebas con dos placas

- En condiciones normales, ACRUX prefiere **ESP-NOW** y deduplica las copias.
- Enviar `CMD,4039,PRIMARY,OFF`. La principal suspende su salida USB y
  sigue replicando al respaldo. Tras el umbral de conmutación, ACRUX indica **XBEE**.
- Enviar `CMD,4039,PRIMARY,ON`. Se recupera la salida USB de la principal y
  ACRUX vuelve a **ESP-NOW** después de recibir varios paquetes consecutivos.

El respaldo emula el puerto XBee usando una segunda ESP32. El broadcast ESP-NOW
y los actuadores virtuales están destinados al banco de ensayo.
