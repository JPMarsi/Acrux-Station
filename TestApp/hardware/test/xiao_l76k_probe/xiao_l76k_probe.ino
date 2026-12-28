#include <Arduino.h>
#include <driver/uart.h>
#include <stdlib.h>
#include <string.h>

constexpr uart_port_t kGnssUart = UART_NUM_1;
constexpr int kGnssRx = 44;  // XIAO D7, same RX as the Zephyr acquisition firmware.
constexpr int kGnssBaud = 9600;
constexpr unsigned long kUsbBaud = 115200;
constexpr unsigned long kReportIntervalMs = 5000;

bool uartReady;
char sentence[160];
size_t sentenceLength;
bool discardSentence;
unsigned long bytesReceived, validSentences;
unsigned long lastReport, lastFixReport;
enum class Fix { Unknown, Invalid, Valid };
Fix lastFix = Fix::Unknown;

bool check(esp_err_t result, const char *operation) {
  if (result == ESP_OK) return true;
  Serial.printf("# ERROR %s: %s\n", operation, esp_err_to_name(result));
  return false;
}

bool startGnssUart() {
  uart_config_t config{};
  config.baud_rate = kGnssBaud;
  config.data_bits = UART_DATA_8_BITS;
  config.parity = UART_PARITY_DISABLE;
  config.stop_bits = UART_STOP_BITS_1;
  config.flow_ctrl = UART_HW_FLOWCTRL_DISABLE;
  config.source_clk = UART_SCLK_DEFAULT;
  return check(uart_param_config(kGnssUart, &config), "UART configuration") &&
         check(uart_set_pin(kGnssUart, UART_PIN_NO_CHANGE, kGnssRx,
                            UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE), "UART RX pin") &&
         check(uart_driver_install(kGnssUart, 1024, 0, 0, nullptr, 0), "UART driver");
}

bool validChecksum(char *line) {
  char *end = strrchr(line, '*');
  if (line[0] != '$' || !end || strlen(end) != 3) return false;
  if (!isxdigit(static_cast<unsigned char>(end[1])) ||
      !isxdigit(static_cast<unsigned char>(end[2]))) return false;

  uint8_t checksum = 0;
  for (char *cursor = line + 1; cursor < end; ++cursor) checksum ^= *cursor;
  if (checksum != strtoul(end + 1, nullptr, 16)) return false;
  *end = '\0';
  return true;
}

void reportSentence(char *line) {
  Serial.println(line);
  if (!validChecksum(line)) return;
  ++validSentences;

  // Split in place while preserving empty fields in sentences without a fix.
  char *fields[8] = {line};
  size_t count = 1;
  for (char *cursor = line; *cursor && count < 8; ++cursor) {
    if (*cursor == ',') {
      *cursor = '\0';
      fields[count++] = cursor + 1;
    }
  }
  if (strlen(fields[0]) != 6) return;
  if (count >= 7 && strcmp(fields[0] + 3, "GGA") == 0) {
    const char quality = fields[6][0];
    if (quality >= '0' && quality <= '9') {
      lastFix = quality == '0' || quality == '6' ? Fix::Invalid : Fix::Valid;
      lastFixReport = millis();
    }
  } else if (count >= 4 && strcmp(fields[0] + 3, "RMC") == 0) {
    const char status = fields[2][0];
    if (status == 'A' || status == 'V') {
      lastFix = status == 'A' ? Fix::Valid : Fix::Invalid;
      lastFixReport = millis();
    }
  }
}

void consumeByte(uint8_t byte) {
  ++bytesReceived;
  if (byte == '\r' || byte == '\n') {
    if (sentenceLength && !discardSentence) {
      sentence[sentenceLength] = '\0';
      reportSentence(sentence);
    }
    sentenceLength = 0;
    discardSentence = false;
  } else if (byte < ' ' || byte > '~' || sentenceLength == sizeof(sentence) - 1) {
    discardSentence = true;
  } else if (!discardSentence) {
    sentence[sentenceLength++] = static_cast<char>(byte);
  }
}

void setup() {
  Serial.begin(kUsbBaud);
  uartReady = startGnssUart();
  Serial.printf("# XIAO L76K UART probe | RX GPIO%d | GNSS %d 8N1 | USB %lu\n",
                kGnssRx, kGnssBaud, kUsbBaud);
}

void loop() {
  if (!uartReady) {
    delay(1000);
    return;
  }

  uint8_t buffer[128];
  const int count = uart_read_bytes(kGnssUart, buffer, sizeof(buffer), pdMS_TO_TICKS(20));
  for (int i = 0; i < count; ++i) consumeByte(buffer[i]);

  const unsigned long now = millis();
  if (now - lastReport < kReportIntervalMs) return;
  lastReport = now;
  const char *status = "NO UART BYTES";
  if (bytesReceived && !validSentences) status = "BYTES RECEIVED, NO VALID NMEA";
  if (validSentences) {
    status = "VALID NMEA, NO RECENT GGA/RMC";
    if (lastFix != Fix::Unknown && now - lastFixReport < kReportIntervalMs)
      status = lastFix == Fix::Valid ? "FIX REPORTED" : "NO FIX";
  }
  Serial.printf("# %s | bytes=%lu | valid NMEA=%lu\n", status, bytesReceived, validSentences);
}
