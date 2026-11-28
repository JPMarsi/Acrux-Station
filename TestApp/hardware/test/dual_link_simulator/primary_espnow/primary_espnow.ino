#include <WiFi.h>
#include <esp_now.h>
#include <esp_arduino_version.h>
#include <freertos/queue.h>
#include <math.h>

#define ACRUX_TEAM_ID "4093"
static constexpr char COMMAND_PREFIX[] = "CMD," ACRUX_TEAM_ID ",";
static constexpr size_t COMMAND_PREFIX_LENGTH = sizeof(COMMAND_PREFIX) - 1;

// Banco de ensayo de ACRUX. Todos los datos y mecanismos son simulados.
static const uint8_t BROADCAST_MAC[] = {0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF};
static const uint32_t TELEMETRY_PERIOD_MS = 1000; // 1 Hz por payload.
static const double BASE_LAT = -33.648272;
static const double BASE_LON = -65.420338;
static const double REFERENCE_PRESSURE_PA = 95300.0;

struct Command {
  char text[121];
};

QueueHandle_t radioCommands = nullptr;
bool radioReady = false;
bool primaryUsbEnabled = true;
bool telemetryEnabled = false;
bool simEnabled = false;
bool simActive = false;
bool gnssAvailable = true;
bool dropNextPair = false;
uint32_t lastTelemetry = 0;
uint32_t clockStarted = 0;
uint32_t clockOffset = 0;
uint32_t packetCount = 0;
uint32_t containerCommands = 0;
uint32_t pocketCommands = 0;
double pressureOverride = 0;
double calibrationAltitude = 0;
uint8_t mechanisms = 0;
int cameraAngle = 0;
const char *containerEcho = "NONE";
const char *pocketEcho = "NONE";

#if ESP_ARDUINO_VERSION_MAJOR >= 3
void onReceive(const esp_now_recv_info_t *, const uint8_t *data, int length) {
#else
void onReceive(const uint8_t *, const uint8_t *data, int length) {
#endif
  if (length <= static_cast<int>(COMMAND_PREFIX_LENGTH) || length > 120 ||
      memcmp(data, COMMAND_PREFIX, COMMAND_PREFIX_LENGTH) != 0) return;
  Command command = {};
  memcpy(command.text, data, length);
  xQueueSend(radioCommands, &command, 0);
}

void sendPacket(const char *packet, int length) {
  // Incluye terminador NUL dentro del máximo de 250 bytes de ESP-NOW v1.
  if (length <= 0 || length >= 250) return;
  if (primaryUsbEnabled) Serial.println(packet);
  if (radioReady) {
    esp_now_send(BROADCAST_MAC, reinterpret_cast<const uint8_t *>(packet), length + 1);
  }
}

double flightAltitude(double seconds) {
  const double phase = fmod(seconds, 90.0);
  if (phase < 5 || phase >= 75) return 0;
  if (phase < 35) return (phase - 5) * 5;
  return (75 - phase) * 3.75;
}

double altitudeFromPressure(double pressure) {
  return 44330.0 * (1.0 - pow(pressure / REFERENCE_PRESSURE_PA, 0.1903));
}

double rawAltitude(double seconds) {
  if (simActive && pressureOverride > 0) return altitudeFromPressure(pressureOverride);
  return flightAltitude(seconds);
}

void sendTelemetry(uint32_t now) {
  ++packetCount;
  if (dropNextPair) {
    dropNextPair = false;
    return;
  }

  const double seconds = now / 1000.0;
  const double missionTime = clockOffset + (now - clockStarted) / 1000.0;
  const double phase = fmod(seconds, 90.0);
  const char *state = phase < 5 ? "LAUNCH_PAD" : phase < 35 ? "ASCENT" :
                      phase < 75 ? "DESCENT" : "LANDED";
  const double raw = rawAltitude(seconds);
  const double altitude = raw - calibrationAltitude;
  const double pressure = simActive && pressureOverride > 0 ? pressureOverride :
                          REFERENCE_PRESSURE_PA * pow(1.0 - raw / 44330.0, 1.0 / 0.1903);
  const double temperature = 24.5 - 0.0065 * raw + 0.3 * sin(seconds * 0.1);
  const double battery = 7.6 - 0.15 * (1.0 - cos(seconds * 0.04));
  const double current = 185.0 + 22 * sin(seconds * 0.6);
  const char mode = simActive ? 'S' : 'F';

  char line[250];
  int length = snprintf(line, sizeof(line),
      ACRUX_TEAM_ID "C,%.3f,%lu,%lu,%c,%.1f,%.1f,%.1f,%.2f,%.1f,0x00,%s,%s,,telemetry",
      missionTime, (unsigned long)packetCount, (unsigned long)containerCommands,
      mode, altitude, pressure, temperature, battery, current, state, containerEcho);
  sendPacket(line, length);

  const double angle = seconds * 0.09;
  const double latitude = gnssAvailable ? BASE_LAT + 0.008 * sin(angle) : 0;
  const double longitude = gnssAvailable ? BASE_LON + 0.010 * cos(angle) : 0;
  const unsigned long utc = (12 * 3600UL + now / 1000UL) % 86400UL;

  // CSV del parser de ACRUX: 30 campos base. Velocidades angulares en °/s.
  length = snprintf(line, sizeof(line),
      ACRUX_TEAM_ID "P,%c,%.3f,%lu,%lu,%.1f,%.1f,%.1f,%.2f,%.1f,"
      "%02lu:%02lu:%02lu,%.1f,%.6f,%.6f,%d,"
      "%.1f,%.1f,%.1f,%.2f,%.2f,%.2f,"
      "%.1f,%.1f,%.1f,%.2f,%.2f,0x%02X,%s,%s,CAMERA_%d,,telemetry",
      mode, missionTime, (unsigned long)packetCount, (unsigned long)pocketCommands,
      altitude, temperature - 0.7, pressure, battery - 0.2, current + 25,
      utc / 3600, (utc / 60) % 60, utc % 60, gnssAvailable ? 515 + raw : 0,
      latitude, longitude, gnssAvailable ? 9 : 0,
      24 * sin(angle), 18 * cos(angle), 30.0, sin(angle), cos(angle), 9.8,
      120 * cos(angle), 120 * sin(angle), 310.0,
      mechanisms & 1 ? 4.6 + 0.2 * sin(angle) : 0.0,
      mechanisms & 2 ? 4.6 + 0.2 * cos(angle) : 0.0,
      (unsigned int)mechanisms, pocketEcho, mechanisms & 8 ? "STABLE" : "NONE",
      cameraAngle);
  delay(4); // Separación entre los envíos C y P por ESP-NOW.
  sendPacket(line, length);
}

void acknowledge(const char *echo, bool pocketOnly = false) {
  if (!pocketOnly) {
    ++containerCommands;
    containerEcho = echo;
  }
  ++pocketCommands;
  pocketEcho = echo;
}

bool applyMechanism(const char *arg) {
  if (strcmp(arg, "SOLAR_1,DEPLOY") == 0) mechanisms |= 1;
  else if (strcmp(arg, "SOLAR_2,DEPLOY") == 0) mechanisms |= 2;
  else if (strcmp(arg, "BOOM,DEPLOY") == 0) mechanisms |= 4;
  else if (strcmp(arg, "CAMERA,ON") == 0) mechanisms |= 8;
  else if (strcmp(arg, "CAMERA,OFF") == 0) mechanisms &= ~8;
  else if (strcmp(arg, "CAMERA_ROTATE,90") == 0) cameraAngle = (cameraAngle + 90) % 360;
  else if (strcmp(arg, "CAMERA_ROTATE,-90") == 0) cameraAngle = (cameraAngle - 90) % 360;
  else return false;
  return true;
}

void handleCommand(const char *line) {
  if (strncmp(line, COMMAND_PREFIX, COMMAND_PREFIX_LENGTH) != 0) return;
  const char *command = line + COMMAND_PREFIX_LENGTH;
  if (strcmp(command, "CX,ON") == 0) {
    if (!telemetryEnabled) lastTelemetry = millis() - TELEMETRY_PERIOD_MS;
    telemetryEnabled = true;
    acknowledge("CXON");
  } else if (strcmp(command, "CX,OFF") == 0) {
    telemetryEnabled = false;
    acknowledge("CXOFF");
  } else if (strcmp(command, "CAL") == 0) {
    calibrationAltitude = rawAltitude(millis() / 1000.0);
    acknowledge("CAL");
  } else if (strncmp(command, "ST,", 3) == 0) {
    int hour, minute, second;
    char extra;
    if (sscanf(command + 3, "%2d:%2d:%2d%c", &hour, &minute, &second, &extra) == 3 &&
        hour >= 0 && hour < 24 && minute >= 0 && minute < 60 && second >= 0 && second < 60) {
      clockOffset = hour * 3600UL + minute * 60UL + second;
      clockStarted = millis();
      acknowledge("ST");
    }
  } else if (strcmp(command, "SIM,ENABLE") == 0) {
    simEnabled = true;
    acknowledge("SIMENABLE");
  } else if (strcmp(command, "SIM,ACTIVATE") == 0 && simEnabled) {
    simActive = true;
    acknowledge("SIMACTIVATE");
  } else if (strcmp(command, "SIM,DISABLE") == 0) {
    simEnabled = simActive = false;
    pressureOverride = 0;
    acknowledge("SIMDISABLE");
  } else if (strncmp(command, "SIMP,", 5) == 0 && simActive) {
    char *end;
    const double pressure = strtod(command + 5, &end);
    if (end != command + 5 && *end == '\0' && pressure >= 10000 && pressure <= 120000) {
      pressureOverride = pressure;
      acknowledge("SIMP");
    }
  } else if (strncmp(command, "MEC,", 4) == 0 && applyMechanism(command + 4)) {
    acknowledge("MEC", true);
  } else if (strcmp(command, "PRIMARY,OFF") == 0) {
    primaryUsbEnabled = false;
    acknowledge("PRIMARYOFF");
  } else if (strcmp(command, "PRIMARY,ON") == 0) {
    primaryUsbEnabled = true;
    acknowledge("PRIMARYON");
  } else if (strcmp(command, "TEST,GNSS,OFF") == 0) {
    gnssAvailable = false;
    acknowledge("GNSSOFF", true);
  } else if (strcmp(command, "TEST,GNSS,ON") == 0) {
    gnssAvailable = true;
    acknowledge("GNSSON", true);
  } else if (strcmp(command, "TEST,DROP") == 0) {
    dropNextPair = true;
    acknowledge("TESTDROP");
  }
}

void readCommands() {
  static Command command = {};
  static size_t length = 0;
  static bool overflow = false;
  while (Serial.available()) {
    const char c = static_cast<char>(Serial.read());
    if (c == '\r' || c == '\n') {
      if (length > 0 && !overflow) {
        command.text[length] = '\0';
        handleCommand(command.text);
      }
      length = 0;
      overflow = false;
    } else if (length < sizeof(command.text) - 1) {
      command.text[length++] = c;
    } else {
      overflow = true;
    }
  }

  Command radioCommand;
  while (radioCommands && xQueueReceive(radioCommands, &radioCommand, 0) == pdTRUE) {
    // Usa otro buffer para preservar comandos USB fragmentados.
    handleCommand(radioCommand.text);
  }
}

void setup() {
  Serial.begin(115200);
  clockStarted = millis();
  radioCommands = xQueueCreate(8, sizeof(Command));
  WiFi.mode(WIFI_STA);
  if (!radioCommands || esp_now_init() != ESP_OK) return;

  esp_now_peer_info_t peer = {};
  memcpy(peer.peer_addr, BROADCAST_MAC, sizeof(BROADCAST_MAC));
  if (esp_now_add_peer(&peer) != ESP_OK) return;
  radioReady = esp_now_register_recv_cb(onReceive) == ESP_OK;
}

void loop() {
  readCommands();
  const uint32_t now = millis();
  if (telemetryEnabled && now - lastTelemetry >= TELEMETRY_PERIOD_MS) {
    lastTelemetry += ((now - lastTelemetry) / TELEMETRY_PERIOD_MS) * TELEMETRY_PERIOD_MS;
    sendTelemetry(now);
  }
  delay(1);
}
