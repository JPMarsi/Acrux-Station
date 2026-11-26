const radiansPerDegree = Math.PI / 180;
export const staleAfterMs = 1500;
export const identity = [0, 0, 0, 1];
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
