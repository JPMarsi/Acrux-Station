const radiansPerDegree = Math.PI / 180;
export const staleAfterMs = 1500;
export const identity = [0, 0, 0, 1];
export const attitudeView = { pitch: -23, yaw: 30 };
export const aeroclub = { latitude: -33.648272, longitude: -65.420338 };

/**
 * Applies the exact incremental rotation for a constant body-frame angular rate.
 * @param {number[]} rotation
 * @param {number[]} rates
 * @param {number} elapsedMs
 */
export function integrateRotation(rotation, rates, elapsedMs) {
  const [x, y, z, w] = rotation;
  const speed = Math.hypot(...rates);
  if (!Number.isFinite(speed) || speed === 0 || elapsedMs <= 0) return [x, y, z, w];

  const halfAngle = speed * radiansPerDegree * elapsedMs / 2000;
  const scale = Math.sin(halfAngle) / speed;
  const [a, b, c] = rates.map((rate) => rate * scale);
  const d = Math.cos(halfAngle);
  const result = [
    w * a + x * d + y * c - z * b,
    w * b - x * c + y * d + z * a,
    w * c + x * b - y * a + z * d,
    w * d - x * a - y * b - z * c
  ];
  const length = Math.hypot(...result);
  return result.map((value) => value / length);
}

/** @param {number[]} rotation */
export function cubeTransform(rotation) {
  const [x, y, z, w] = rotation;
  const magnitude = Math.hypot(x, y, z);
  if (magnitude === 0) return 'rotate3d(1,0,0,0rad)';
  const angle = 2 * Math.atan2(magnitude, w);
  // Screen coordinates use down as +Y, while the model uses up.
  return `rotate3d(${-x / magnitude},${y / magnitude},${-z / magnitude},${angle}rad)`;
}

/**
 * Projects the model's local axes using the same camera as the 3D view.
 * @param {number[]} rotation
 * @param {boolean} [zUp] Whether physical Z follows the model's long axis.
 */
export function projectAttitudeAxes([x, y, z, w], zUp = false) {
  const pitch = attitudeView.pitch * radiansPerDegree;
  const yaw = attitudeView.yaw * radiansPerDegree;
  const right = Math.cos(yaw);
  const forward = Math.sin(yaw);
  const up = Math.cos(pitch);
  const tilt = Math.sin(pitch);
  const axes = [
    [1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y)],
    [2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x)],
    [2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)]
  ];
  const [modelX, modelY, modelZ] = axes;
  const frameAxes = zUp ? [modelX, modelZ.map((component) => -component), modelY] : axes;
  return frameAxes.map(([east, north, depth]) => ({
    x: right * east + forward * depth,
    y: -up * north - tilt * (-forward * east + right * depth)
  }));
}

/**
 * Projects GNSS coordinates onto the bundled map, at four meters per SVG unit.
 * @param {number} latitude
 * @param {number} longitude
 * @param {number} satellites
 */
export function mapPosition(latitude, longitude, satellites) {
  if (!Number.isFinite(latitude) || !Number.isFinite(longitude)
    || Math.abs(latitude) > 90 || Math.abs(longitude) > 180
    || (latitude === 0 && longitude === 0) || !(satellites > 0)) return null;

  const north = (latitude - aeroclub.latitude) * 111195;
  const east = (longitude - aeroclub.longitude) * 111195 * Math.cos(aeroclub.latitude * radiansPerDegree);
  return {
    x: 500 + east / 4,
    y: 500 - north / 4,
    inside: Math.hypot(north, east) <= 2000
  };
}

/** Fit the square map to the panel without stretching and keep the live marker in view.
 * @param {number} width @param {number} height
 * @param {{ x: number, y: number, inside: boolean } | null} position
 */
export function groundTrackViewBox(width, height, position) {
  const size = Math.max(width, height);
  if (!(width > 0 && height > 0)) return '0 0 1000 1000';
  const mapWidth = 1000 * width / size;
  const mapHeight = 1000 * height / size;
  const margin = 36;
  /** @param {number} span @param {number} [value] */
  const offset = (span, value) => {
    const center = (1000 - span) / 2;
    if (value === undefined) return center;
    const padding = Math.min(margin, span / 3);
    const shifted = Math.min(value - padding, Math.max(center, value + padding - span));
    return Math.max(0, Math.min(1000 - span, shifted));
  };
  const marker = position?.inside ? position : null;
  return `${offset(mapWidth, marker?.x)} ${offset(mapHeight, marker?.y)} ${mapWidth} ${mapHeight}`;
}
