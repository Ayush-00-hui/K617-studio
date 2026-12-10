import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';

const ROW_HEIGHTS = [0.47, 0.41, 0.37, 0.39, 0.42];
const ROW_TILTS = [0.11, 0.045, 0.0, -0.055, -0.075];

/**
 * Builds a sculpted OEM row-profile keycap geometry (1x1 unit footprint):
 * - Smooth RoundedBoxGeometry bevels
 * - Tapered walls (top face ~76% of base)
 * - Row-specific height and ergonomic top-surface tilt
 * - Concave cylindrical finger dish (or convex profile for Spacebar)
 */
export function createRowKeycapGeo(row: number, isSpacebar = false): THREE.BufferGeometry {
  const r = Math.max(0, Math.min(4, row));
  const h = ROW_HEIGHTS[r];
  const tilt = ROW_TILTS[r];
  const geo = new RoundedBoxGeometry(1, h, 1, 4, 0.085);
  const pos = geo.attributes.position;

  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i);
    const y = pos.getY(i);
    const z = pos.getZ(i);
    if (y > 0) {
      const tx = x * (isSpacebar ? 0.92 : 0.77);
      const tz = z * 0.75 - 0.025;
      pos.setX(i, tx);
      pos.setZ(i, tz);
      // Apply row tilt + finger dish
      let ny = y - z * Math.sin(tilt) * 0.55;
      if (y > h * 0.3) {
        if (isSpacebar) {
          // Gentle convex crown for thumb comfort
          ny += 0.024 * (1.0 - Math.min(1.0, (tz * 1.9) ** 2));
        } else {
          // Concave cylindrical dish
          ny -= 0.028 * (1.0 - Math.min(1.0, (tx * 2.1) ** 2));
        }
      }
      pos.setY(i, ny);
    }
  }
  geo.computeVertexNormals();
  return geo;
}

/** Rounded mechanical keyboard chassis geometry. */
export function createChassisGeo(width: number, depth: number, height = 0.42): THREE.BufferGeometry {
  return new RoundedBoxGeometry(width, height, depth, 4, 0.14);
}

/** Translucent mechanical switch housing visible beneath keycap gaps. */
export function createSwitchHousingGeo(): THREE.BufferGeometry {
  return new RoundedBoxGeometry(0.46, 0.12, 0.46, 2, 0.03);
}
