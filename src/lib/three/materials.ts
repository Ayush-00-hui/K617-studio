import * as THREE from 'three';

export type BodyTheme = 'black' | 'white' | 'grey' | 'red_inner' | 'custom';

export interface ThemePalette {
  chassis: string;
  bottomCase: string;
  cap: string;
  plate: string;
  switchBody: string;
}

export const BODY_THEMES: Record<Exclude<BodyTheme, 'custom'>, ThemePalette> = {
  black: { chassis: '#111215', bottomCase: '#0B0C0E', cap: '#141619', plate: '#17191D', switchBody: '#24272D' },
  grey: { chassis: '#2C3036', bottomCase: '#1F2227', cap: '#3B4048', plate: '#1E2126', switchBody: '#32363E' },
  white: { chassis: '#E4E7EB', bottomCase: '#CFD4DA', cap: '#F1F3F5', plate: '#D8DCE2', switchBody: '#E2E5EA' },
  red_inner: { chassis: '#141518', bottomCase: '#0C0D0F', cap: '#A3A8B2', plate: '#C81E24', switchBody: '#2A2D34' },
};

export function resolveTheme(theme: BodyTheme, customHex = '#2a2238'): ThemePalette {
  if (theme !== 'custom') return BODY_THEMES[theme];
  const base = new THREE.Color(customHex);
  const cap = base.clone().offsetHSL(0, -0.04, 0.07);
  const bottom = base.clone().multiplyScalar(0.72);
  const plate = base.clone().multiplyScalar(0.58);
  return {
    chassis: '#' + base.getHexString(),
    bottomCase: '#' + bottom.getHexString(),
    cap: '#' + cap.getHexString(),
    plate: '#' + plate.getHexString(),
    switchBody: '#2a2c38',
  };
}

/** Procedural 128x128 subtle PBT plastic micro-grain bump texture (local, zero network). */
export function createPbtGrainTexture(): THREE.CanvasTexture {
  const c = document.createElement('canvas');
  c.width = 128;
  c.height = 128;
  const ctx = c.getContext('2d')!;
  const img = ctx.createImageData(128, 128);
  let seed = 1337;
  for (let i = 0; i < img.data.length; i += 4) {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    const v = 116 + ((seed >>> 24) & 35);
    img.data[i] = v;
    img.data[i + 1] = v;
    img.data[i + 2] = v;
    img.data[i + 3] = 255;
  }
  ctx.putImageData(img, 0, 0);
  const tex = new THREE.CanvasTexture(c);
  tex.wrapS = THREE.RepeatWrapping;
  tex.wrapT = THREE.RepeatWrapping;
  tex.repeat.set(2, 2);
  return tex;
}

/** Soft radial switch underglow texture spilling onto the switch plate. */
export function createGlowTexture(): THREE.CanvasTexture {
  const c = document.createElement('canvas');
  c.width = 128;
  c.height = 128;
  const ctx = c.getContext('2d')!;
  const g = ctx.createRadialGradient(64, 64, 8, 64, 64, 64);
  g.addColorStop(0, 'rgba(255,255,255,1)');
  g.addColorStop(0.38, 'rgba(255,255,255,0.72)');
  g.addColorStop(0.72, 'rgba(255,255,255,0.22)');
  g.addColorStop(1, 'rgba(255,255,255,0)');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 128, 128);
  return new THREE.CanvasTexture(c);
}

/** Soft radial contact shadow under the floating keyboard chassis (zero hard floor edges). */
export function createContactShadowTexture(): THREE.CanvasTexture {
  const c = document.createElement('canvas');
  c.width = 256;
  c.height = 128;
  const ctx = c.getContext('2d')!;
  ctx.clearRect(0, 0, 256, 128);
  const g = ctx.createRadialGradient(128, 64, 24, 128, 64, 124);
  g.addColorStop(0, 'rgba(0,0,0,0.72)');
  g.addColorStop(0.65, 'rgba(0,0,0,0.34)');
  g.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 256, 128);
  return new THREE.CanvasTexture(c);
}

/** High-DPI shine-through keycap legend texture (primary + optional shifted symbol or icon). */
export function makeLegendTexture(primary: string, shifted?: string, wide = false): THREE.CanvasTexture {
  const c = document.createElement('canvas');
  c.width = wide ? 384 : 256;
  c.height = 256;
  const ctx = c.getContext('2d')!;
  ctx.clearRect(0, 0, c.width, c.height);
  ctx.fillStyle = '#ffffff';
  const cx = c.width / 2;

  if (primary === 'Win') {
    const s = 26;
    const g = 6;
    ctx.fillRect(cx - s - g / 2, 128 - s - g / 2, s, s);
    ctx.fillRect(cx + g / 2, 128 - s - g / 2, s, s);
    ctx.fillRect(cx - s - g / 2, 128 + g / 2, s, s);
    ctx.fillRect(cx + g / 2, 128 + g / 2, s, s);
  } else if (primary === 'Menu') {
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 8;
    ctx.strokeRect(cx - 28, 96, 56, 64);
    ctx.fillRect(cx - 16, 114, 32, 6);
    ctx.fillRect(cx - 16, 128, 32, 6);
    ctx.fillRect(cx - 16, 142, 32, 6);
  } else if (shifted) {
    ctx.font = '600 62px "Inter Variable", Inter, "Segoe UI", sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(shifted, cx, 78);
    ctx.font = '600 68px "Inter Variable", Inter, "Segoe UI", sans-serif';
    ctx.fillText(primary, cx, 174);
  } else {
    const fontSize = primary.length > 4 ? 54 : primary.length > 2 ? 62 : 84;
    ctx.font = `600 ${fontSize}px "Inter Variable", Inter, "Segoe UI", sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(primary, cx, 128);
  }

  const tex = new THREE.CanvasTexture(c);
  tex.anisotropy = 4;
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

/** Subtle chassis badge texture ("K617 FIZZ"). */
export function createBrandingTexture(): THREE.CanvasTexture {
  const c = document.createElement('canvas');
  c.width = 256;
  c.height = 48;
  const ctx = c.getContext('2d')!;
  ctx.clearRect(0, 0, 256, 48);
  ctx.fillStyle = 'rgba(229, 231, 235, 0.55)';
  ctx.font = '700 20px Unbounded, Manrope, sans-serif';
  ctx.textAlign = 'right';
  ctx.textBaseline = 'middle';
  ctx.fillText('K617 FIZZ', 244, 24);
  const tex = new THREE.CanvasTexture(c);
  tex.anisotropy = 4;
  return tex;
}
