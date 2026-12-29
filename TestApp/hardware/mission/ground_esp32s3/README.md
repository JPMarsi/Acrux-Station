# ESP32-S3 de tierra · ACRUX 4039

El firmware recibe la telemetría por ESP-NOW y la entrega a ACRUX por USB
serial a 115200. Reenvía cada paquete al recibirlo. La cadencia de misión de
1 Hz se configura en el firmware de vuelo de cada equipo.

| Equipo | MAC Wi-Fi STA | ID de telemetría |
| --- | --- | --- |
| ESP32-S3 de tierra | `74:4D:BD:87:CE:34` | |
| XIAO Container | `E0:72:A1:F9:D2:E0` | `4039C` |
| XIAO PocketQube | `E0:72:A1:F9:36:0C` | `4039P` |

## Carga y prueba

1. En Arduino IDE, abrí `ground_esp32s3.ino` y seleccioná **ESP32S3 Dev Module** con el core Arduino-ESP32 3.3.1. Para el conector USB nativo de la ESP32-S3, seleccioná **USB Mode → Hardware CDC and JTAG** y **USB CDC On Boot → Enabled**. Si usás el conector UART con conversor USB, dejá **USB CDC On Boot → Disabled**.
2. Cargá el sketch en la placa de tierra. Abrí el monitor serie a **115200** y reiniciá la placa. Confirmá que la línea de inicio muestra **4039**, la MAC de tierra y el **canal 1**. Configurá la MAC de tierra como destino en las XIAO y usá el mismo canal.
3. Cerrá el monitor y conectá ACRUX al COM de la placa por **ESP-NOW** a **115200**. Ejecutá `CX ON`, verificá que aumente el contador de cada equipo que esté encendido y activá el registro CSV si corresponde. Terminá la prueba con `CX OFF`.
4. Si necesitás aislar un enlace en banco, cerrá ACRUX y enviá `CMD,4039C,CX,ON` o `CMD,4039P,CX,ON` desde el monitor serie con fin de línea. Verificá que salgan filas del ID correspondiente terminadas en `,,telemetry`. El mensaje `Command queued` solo confirma que ESP-NOW aceptó el envío para procesarlo. Revisá `CMD_ECHO` u observá la respuesta del equipo para confirmar la ejecución.
5. Para diagnosticar el PocketQube con el Container apagado, enviá `CMD,4039P,CX,OFF` y luego `CMD,4039P,CX,ON`. El monitor muestra la trama exacta enviada y `Radio P: ACK` si la entrega se confirmó a nivel radio. Si aparece el ACK y la telemetría no cambia, compará la trama con el parser del sketch cargado en la XIAO. Si aparece `Radio P: NO ACK`, verificá que la MAC STA del PocketQube coincida con la tabla y que esté escuchando en el canal 1.

## Interfaz con el firmware de vuelo

- Cada envío de radio lleva una fila ASCII. Se espera `4039C` con 13 campos o `4039P` con al menos 30, en el orden del parser de ACRUX. Si la fila trae un sufijo como `,,e`, el puente entrega a ACRUX el CSV seguido de `,,telemetry`.
- Los comandos de ACRUX con un destino explícito (`4039C` o `4039P`) se envían a esa MAC. Con `4039`, `CAL` y `ARM` se envían al Container, `MEC` al PocketQube y los demás comandos se envían por separado a ambos.
- Por radio, el formato predeterminado es `,,b,cmd,CMD,4039C,CX,ON,e` para Container, y análogo con `4039P`. Si el firmware de vuelo implementa `CMD,4039,...` sin sufijo, configurá `kAddressCommandsByPayload = false` en el sketch de tierra. La selección de MAC sigue siendo la misma.
- El sketch de banco `Aire.ino` que emite `TEST,4039,...` sirve para probar su propio enlace. Para que ACRUX muestre y registre datos de misión, la XIAO debe emitir la telemetría de `4039C` o `4039P` indicada arriba y reconocer los comandos de misión.
