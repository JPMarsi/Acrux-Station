#include <WiFi.h>
#include <esp_now.h>
#include <esp_wifi.h>
#include <freertos/queue.h>

constexpr uint8_t kChannel = 1;
constexpr unsigned long kBaud = 115200;
constexpr char kTeam[] = "4039";
constexpr bool kAddressCommandsByPayload = true;
constexpr uint8_t kGroundMac[] = {0x74, 0x4D, 0xBD, 0x87, 0xCE, 0x34};

struct Payload {
  char suffix;
  uint8_t mac[6];
  unsigned minFields;
};

constexpr Payload kContainer = {'C', {0xE0, 0x72, 0xA1, 0xF9, 0xD2, 0xE0}, 13};
constexpr Payload kPocketQube = {'P', {0xE0, 0x72, 0xA1, 0xF9, 0x36, 0x0C}, 30};
constexpr size_t kRadioCapacity = ESP_NOW_MAX_DATA_LEN_V2;
constexpr size_t kCommandCapacity = ESP_NOW_MAX_DATA_LEN;

struct RadioPacket {
  const Payload *source;
  size_t length;
  bool hasRssi;
  int8_t rssi;
  char data[kRadioCapacity + 1];
};

QueueHandle_t radioQueue;
QueueHandle_t deliveryQueue;
bool radioReady = false;

struct Delivery {
  char suffix;
  esp_now_send_status_t status;
};

void reportDelivery(const esp_now_send_info_t *info, esp_now_send_status_t status) {
  if (!info || !info->des_addr) return;
  const char suffix = memcmp(info->des_addr, kContainer.mac, 6) == 0
                      ? kContainer.suffix : kPocketQube.suffix;
  const Delivery delivery = {suffix, status};
  xQueueSend(deliveryQueue, &delivery, 0);
}

bool check(const char *operation, esp_err_t result) {
  if (result == ESP_OK) return true;
  Serial.printf("# ERROR %s: %s\n", operation, esp_err_to_name(result));
  return false;
}

bool addPeer(const Payload &payload) {
  esp_now_peer_info_t peer{};
  memcpy(peer.peer_addr, payload.mac, sizeof(peer.peer_addr));
  peer.channel = kChannel;
  peer.ifidx = WIFI_IF_STA;
  return check("ESP-NOW add peer", esp_now_add_peer(&peer));
}

// Wi-Fi task callback. Keep USB I/O and CSV handling in loop().
void receivePacket(const esp_now_recv_info_t *info, const uint8_t *data, int length) {
  if (!info || !data || length <= 0 || size_t(length) > kRadioCapacity) return;
  const Payload *source = nullptr;
  if (memcmp(info->src_addr, kContainer.mac, 6) == 0) source = &kContainer;
  if (memcmp(info->src_addr, kPocketQube.mac, 6) == 0) source = &kPocketQube;
  if (!source) return;

  // This callback runs serially in the Wi-Fi task. The queue copies each item.
  static RadioPacket packet;
  packet.source = source;
  packet.length = length;
  packet.hasRssi = info->rx_ctrl != nullptr;
  packet.rssi = packet.hasRssi ? info->rx_ctrl->rssi : 0;
  memcpy(packet.data, data, length);
  xQueueSend(radioQueue, &packet, 0);
}

void forwardTelemetry(RadioPacket &packet) {
  size_t length = packet.length;
  while (length && (packet.data[length - 1] == '\0' ||
                    packet.data[length - 1] == '\r' ||
                    packet.data[length - 1] == '\n')) {
    --length;
  }
  packet.data[length] = '\0';
  if (strncmp(packet.data, ",,b,log,", 8) == 0) {
    for (size_t i = 0; i < length; ++i) {
      if (packet.data[i] < ' ' || packet.data[i] > '~') return;
    }
    Serial.printf("# %c %s\n", packet.source->suffix, packet.data);
    return;
  }
  char *metadata = strstr(packet.data, ",,");
  if (metadata) *metadata = '\0';

  char expected[8];
  snprintf(expected, sizeof(expected), "%s%c,", kTeam, packet.source->suffix);
  if (strncmp(packet.data, expected, strlen(expected)) != 0) {
    Serial.printf("# Ignored non-telemetry packet from %c\n", packet.source->suffix);
    return;
  }

  unsigned fields = 1;
  const char *end = metadata ? metadata : packet.data + length;
  for (const char *cursor = packet.data; cursor < end; ++cursor) {
    if (*cursor < ' ' || *cursor > '~') return;
    if (*cursor == ',') ++fields;
  }
  if (fields < packet.source->minFields ||
      (packet.source == &kContainer && fields != kContainer.minFields)) {
    Serial.printf("# Invalid field count from %c: %u\n", packet.source->suffix, fields);
    return;
  }
  Serial.print(packet.data);
  if (packet.hasRssi) Serial.printf(",,telemetry,RSSI=%d\n", packet.rssi);
  else Serial.println(",,telemetry");
}

void sendCommand(const Payload &payload, const char *command) {
  char frame[kCommandCapacity + 1];
  char suffix[] = {payload.suffix, '\0'};
  int length = snprintf(frame, sizeof(frame), ",,b,cmd,CMD,%s%s,%s,e",
                        kTeam, kAddressCommandsByPayload ? suffix : "", command);
  if (length < 0 || size_t(length) >= sizeof(frame)) {
    Serial.println("# ERROR command too long");
    return;
  }
  if (check("ESP-NOW send", esp_now_send(payload.mac, reinterpret_cast<uint8_t *>(frame), length))) {
    Serial.printf("# Command queued for %c: %s\n", payload.suffix, frame);
  }
}

void routeCommand(char *line) {
  if (strncmp(line, "CMD,", 4) != 0) {
    Serial.println("# ERROR expected CMD,4039[, ...] or CMD,4039C/P[, ...]");
    return;
  }
  char *team = line + 4;
  char *command = strchr(team, ',');
  if (!command || !command[1]) {
    Serial.println("# ERROR missing command");
    return;
  }
  *command++ = '\0';
  if (strstr(command, ",,")) {
    Serial.println("# ERROR invalid command fields");
    return;
  }
  if (strcmp(team, "4039C") == 0) {
    sendCommand(kContainer, command);
  } else if (strcmp(team, "4039P") == 0) {
    sendCommand(kPocketQube, command);
  } else if (strcmp(team, kTeam) != 0) {
    Serial.println("# ERROR wrong team ID");
  } else {
    size_t verbLength = strcspn(command, ",");
    if (verbLength == 3 && strncmp(command, "MEC", verbLength) == 0) {
      sendCommand(kPocketQube, command);
    } else if ((verbLength == 3 && strncmp(command, "CAL", verbLength) == 0) ||
               (verbLength == 3 && strncmp(command, "ARM", verbLength) == 0)) {
      sendCommand(kContainer, command);
    } else {
      sendCommand(kContainer, command);
      sendCommand(kPocketQube, command);
    }
  }
}

void readUsbCommands() {
  static char line[kCommandCapacity + 1];
  static size_t used = 0;
  static bool invalid = false;
  for (size_t read = 0; read < sizeof(line) && Serial.available(); ++read) {
    int byte = Serial.read();
    if (byte == '\r' || byte == '\n') {
      if (invalid) {
        Serial.println("# ERROR invalid or oversized serial command");
      } else if (used) {
        line[used] = '\0';
        routeCommand(line);
      }
      used = 0;
      invalid = false;
    } else if (byte < ' ' || byte > '~' || used == sizeof(line) - 1) {
      invalid = true;
    } else if (!invalid) {
      line[used++] = char(byte);
    }
  }
}

void setup() {
  Serial.begin(kBaud);
  radioQueue = xQueueCreate(8, sizeof(RadioPacket));
  deliveryQueue = xQueueCreate(8, sizeof(Delivery));
  if (!radioQueue || !deliveryQueue || !WiFi.mode(WIFI_STA)) {
    Serial.println("# ERROR radio setup failed");
    return;
  }
  WiFi.setAutoReconnect(false);
  WiFi.disconnect();
  WiFi.setSleep(false);

  uint8_t actualMac[6]{};
  if (!check("read station MAC", esp_wifi_get_mac(WIFI_IF_STA, actualMac)) ||
      !check("set channel", esp_wifi_set_channel(kChannel, WIFI_SECOND_CHAN_NONE)) ||
      !check("ESP-NOW init", esp_now_init()) ||
      !addPeer(kContainer) || !addPeer(kPocketQube) ||
      !check("ESP-NOW send registration", esp_now_register_send_cb(reportDelivery)) ||
      !check("ESP-NOW receive registration", esp_now_register_recv_cb(receivePacket))) {
    return;
  }
  radioReady = true;
  Serial.printf("# ACRUX %s | MAC %s | channel %u\n", kTeam, WiFi.macAddress().c_str(), kChannel);
  if (memcmp(actualMac, kGroundMac, sizeof(actualMac)) != 0) {
    Serial.println("# WARNING ground MAC differs from 74:4D:BD:87:CE:34");
  }
}

void loop() {
  if (radioReady) {
    static RadioPacket packet;
    if (xQueueReceive(radioQueue, &packet, 0) == pdTRUE) forwardTelemetry(packet);
    Delivery delivery;
    if (xQueueReceive(deliveryQueue, &delivery, 0) == pdTRUE) {
      Serial.printf("# Radio %c: %s\n", delivery.suffix,
                    delivery.status == ESP_NOW_SEND_SUCCESS ? "ACK" : "NO ACK");
    }
    readUsbCommands();
  }
  delay(1);
}
