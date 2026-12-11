import gsap from 'gsap';
import * as THREE from 'three';
import type { Rgb } from '../api';
import type { KeyGeo } from '../preview';

export type StartupMode = 'cinematic' | 'quick' | 'off';

export type CameraPreset =
  | 'iso'
  | 'top'
  | 'front'
  | 'low'
  | 'side'
  | 'macro'
  | 'exploded'
  | 'cinematic'
  | 'closeup';

export type RgbTransitionMode =
  | 'crossfade'
  | 'wipe'
  | 'center'
  | 'ignition'
  | 'dissolve'
  | 'sequential';

export interface MotionPreferences {
  startupMode: StartupMode;
  interfaceMotion: boolean;
  parallax: boolean;
  dofEnabled: boolean;
  rgbTransition: RgbTransitionMode;
  rgbTransitionMs: number;
}

export const DEFAULT_MOTION_PREFS: MotionPreferences = {
  startupMode: 'cinematic',
  interfaceMotion: true,
  parallax: true,
  dofEnabled: false,
  rgbTransition: 'crossfade',
  rgbTransitionMs: 360,
};

export interface CameraGoal {
  pos: THREE.Vector3;
  target: THREE.Vector3;
}

export function computeCameraGoal(
  preset: CameraPreset,
  aspect: number,
  fovDeg: number,
): CameraGoal {
  const safeAspect = Math.max(0.4, aspect);
  const fovRad = THREE.MathUtils.degToRad(fovDeg);
  const kbSpanW = 15.6;
  const kbSpanD = 5.6;
  const fitW = (kbSpanW * 0.56) / (Math.tan(fovRad / 2) * safeAspect);
  const fitD = (kbSpanD * 0.72) / Math.tan(fovRad / 2);
  const dist = Math.max(fitW, fitD, 11.5);

  const target = new THREE.Vector3(0, 0.15, 0.05);
  let dir = new THREE.Vector3(0.18, 0.76, 0.92).normalize();
  let mult = 1.04;

  switch (preset) {
    case 'top':
      dir = new THREE.Vector3(0, 1.0, 0.04).normalize();
      mult = 0.96;
      break;
    case 'front':
      dir = new THREE.Vector3(0, 0.32, 0.95).normalize();
      mult = 0.98;
      break;
    case 'low':
      target.set(0, 0.18, 0.0);
      dir = new THREE.Vector3(0.24, 0.18, 0.95).normalize();
      mult = 0.92;
      break;
    case 'side':
      target.set(0, 0.15, 0.0);
      dir = new THREE.Vector3(-0.94, 0.28, 0.22).normalize();
      mult = 0.88;
      break;
    case 'macro':
      target.set(-3.4, 0.22, -0.35);
      dir = new THREE.Vector3(-0.28, 0.42, 0.86).normalize();
      mult = 0.42;
      break;
    case 'closeup':
      target.set(-2.4, 0.25, 0.25);
      dir = new THREE.Vector3(-0.22, 0.56, 0.85).normalize();
      mult = 0.54;
      break;
    case 'exploded':
      target.set(0, 0.85, 0.05);
      dir = new THREE.Vector3(0.32, 0.52, 0.79).normalize();
      mult = 1.18;
      break;
    case 'cinematic':
      dir = new THREE.Vector3(-0.36, 0.52, 0.84).normalize();
      mult = 1.0;
      break;
    case 'iso':
    default:
      break;
  }

  return { pos: target.clone().addScaledVector(dir, dist * mult), target };
}

/**
 * Smooth GSAP-backed camera director that can be cancelled immediately
 * when the user starts orbiting or dragging.
 */
export class CameraDirector {
  private tween: gsap.core.Tween | null = null;
  private state = { px: 0, py: 0, pz: 0, tx: 0, ty: 0, tz: 0 };

  animateTo(
    camera: THREE.PerspectiveCamera,
    targetVec: THREE.Vector3,
    goal: CameraGoal,
    durationSec: number,
    onDone?: () => void,
  ) {
    this.cancel();
    if (durationSec <= 0.01) {
      camera.position.copy(goal.pos);
      targetVec.copy(goal.target);
      onDone?.();
      return;
    }

    this.state.px = camera.position.x;
    this.state.py = camera.position.y;
    this.state.pz = camera.position.z;
    this.state.tx = targetVec.x;
    this.state.ty = targetVec.y;
    this.state.tz = targetVec.z;

    this.tween = gsap.to(this.state, {
      px: goal.pos.x,
      py: goal.pos.y,
      pz: goal.pos.z,
      tx: goal.target.x,
      ty: goal.target.y,
      tz: goal.target.z,
      duration: durationSec,
      ease: 'power3.inOut',
      onUpdate: () => {
        camera.position.set(this.state.px, this.state.py, this.state.pz);
        targetVec.set(this.state.tx, this.state.ty, this.state.tz);
      },
      onComplete: () => {
        this.tween = null;
        onDone?.();
      },
    });
  }

  cancel() {
    if (this.tween) {
      this.tween.kill();
      this.tween = null;
    }
  }

  get active() {
    return this.tween !== null;
  }
}

/**
 * Preview-only RGB frame transition blender (zero extra USB HID traffic).
 * Supports crossfade, directional wipe, centre-out reveal, soft ignition,
 * dissolve, and sequential illumination.
 */
export class RgbTransitionEngine {
  private from: Rgb[] = [];
  private active = false;
  private startedAt = 0;
  private durationMs = 360;
  private mode: RgbTransitionMode = 'crossfade';
  private out: Rgb[] = [];

  trigger(
    previousFrame: Rgb[],
    mode: RgbTransitionMode,
    durationMs: number,
    nowMs: number,
  ) {
    if (durationMs <= 10 || previousFrame.length === 0) {
      this.active = false;
      return;
    }
    this.from = previousFrame.map((c) => [c[0], c[1], c[2]] as Rgb);
    this.mode = mode;
    this.durationMs = Math.max(80, Math.min(1200, durationMs));
    this.startedAt = nowMs;
    this.active = true;
  }

  isActive() {
    return this.active;
  }

  blend(
    target: Rgb[],
    keys: KeyGeo[],
    bounds: [number, number, number, number],
    nowMs: number,
  ): Rgb[] {
    if (!this.active || this.from.length !== target.length) {
      return target;
    }

    const rawT = (nowMs - this.startedAt) / this.durationMs;
    if (rawT >= 1) {
      this.active = false;
      return target;
    }

    const t = Math.max(0, Math.min(1, rawT));
    const [x0, y0, x1, y1] = bounds;
    const spanX = Math.max(1, x1 - x0);
    const spanY = Math.max(1, y1 - y0);
    const cx = (x0 + x1) * 0.5;
    const cy = (y0 + y1) * 0.5;
    const maxR = Math.hypot(spanX * 0.5, spanY * 0.5);

    if (this.out.length !== target.length) {
      this.out = target.map((c) => [c[0], c[1], c[2]] as Rgb);
    }

    for (let i = 0; i < target.length; i++) {
      const a = this.from[i];
      const b = target[i];
      const k = keys[i];
      let w = t;

      if (this.mode === 'wipe' && k) {
        const nx = (k.cx - x0) / spanX;
        w = smoothstep(nx * 0.65, nx * 0.65 + 0.35, t);
      } else if (this.mode === 'center' && k) {
        const nr = Math.hypot(k.cx - cx, k.cy - cy) / Math.max(1, maxR);
        w = smoothstep(nr * 0.65, nr * 0.65 + 0.35, t);
      } else if (this.mode === 'ignition' && k) {
        const nx = (k.cx - x0) / spanX;
        const local = smoothstep(nx * 0.55, nx * 0.55 + 0.45, t);
        // Brief cool-white ignition crest on the wavefront
        const crest = Math.sin(local * Math.PI) * 0.45;
        const r = Math.min(255, Math.round(a[0] + (b[0] - a[0]) * local + 215 * crest));
        const g = Math.min(255, Math.round(a[1] + (b[1] - a[1]) * local + 230 * crest));
        const bl = Math.min(255, Math.round(a[2] + (b[2] - a[2]) * local + 255 * crest));
        this.out[i][0] = r;
        this.out[i][1] = g;
        this.out[i][2] = bl;
        continue;
      } else if (this.mode === 'dissolve') {
        const hash = ((i * 2654435761) >>> 0) / 4294967295;
        w = smoothstep(hash * 0.6, hash * 0.6 + 0.4, t);
      } else if (this.mode === 'sequential') {
        const idxNorm = i / Math.max(1, target.length - 1);
        w = smoothstep(idxNorm * 0.72, idxNorm * 0.72 + 0.28, t);
      } else {
        // smooth crossfade
        w = t * t * (3 - 2 * t);
      }

      this.out[i][0] = Math.round(a[0] + (b[0] - a[0]) * w);
      this.out[i][1] = Math.round(a[1] + (b[1] - a[1]) * w);
      this.out[i][2] = Math.round(a[2] + (b[2] - a[2]) * w);
    }

    return this.out;
  }
}

function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = Math.max(0, Math.min(1, (x - edge0) / Math.max(0.0001, edge1 - edge0)));
  return t * t * (3 - 2 * t);
}
