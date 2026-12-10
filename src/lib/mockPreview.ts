import type {
  AudioConfig,
  AudioDeviceInfo,
  AudioLevels,
  CreatorProject,
  EffectInfo,
  EngineStats,
  HwEffect,
  Layout,
  MonitorInfo,
  PerKeyStore,
  Rgb,
  SavedScene,
  Scene,
  ScreenConfig,
  Status,
  SystemTelemetry,
} from './api';

export const isTauriEnv = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

let cachedKeys: { cx: number; cy: number; ansi: string }[] = [];
let activeScene: Scene | null = null;
let frameTimer: number | null = null;
const frameListeners = new Set<(keys: Rgb[]) => void>();
const audioListeners = new Set<(levels: AudioLevels) => void>();

function hsvToRgb(h: number, s: number, v: number): Rgb {
  const i = Math.floor(h * 6);
  const f = h * 6 - i;
  const p = v * (1 - s);
  const q = v * (1 - f * s);
  const t = v * (1 - (1 - f) * s);
  const m = i % 6;
  const [r, g, b] =
    m === 0 ? [v, t, p] :
    m === 1 ? [q, v, p] :
    m === 2 ? [p, v, t] :
    m === 3 ? [p, q, v] :
    m === 4 ? [t, p, v] : [v, p, q];
  return [Math.round(r * 255), Math.round(g * 255), Math.round(b * 255)];
}

function renderMockFrame(t: number): Rgb[] {
  const n = cachedKeys.length || 61;
  const fx = activeScene?.layers.find((l) => l.visible)?.effect;
  const kind = fx?.kind ?? 'galaxy';
  const br = fx?.brightness ?? 0.65;
  const spd = fx?.speed ?? 1.0;

  const out: Rgb[] = [];
  for (let i = 0; i < n; i++) {
    const k = cachedKeys[i] ?? { cx: (i % 15) / 15, cy: Math.floor(i / 15) / 5, ansi: '' };
    let rgb: Rgb;
    if (kind === 'perkey' && fx?.key_colors?.[k.ansi]) {
      const kc = fx.key_colors[k.ansi];
      rgb = [Math.round(kc[0] * (kc[3] / 255)), Math.round(kc[1] * (kc[3] / 255)), Math.round(kc[2] * (kc[3] / 255))];
    } else if (kind.includes('aurora')) {
      const wave = 0.5 + 0.5 * Math.sin(k.cx * 4.5 - t * spd * 1.6 + k.cy * 2.0);
      rgb = [Math.round(30 + 70 * wave), Math.round(185 + 65 * wave), Math.round(210 - 60 * wave)];
    } else if (kind.includes('fire') || kind.includes('lava')) {
      const heat = 0.45 + 0.55 * Math.sin(k.cx * 6.0 + t * spd * 3.0 + (1 - k.cy) * 3.5);
      rgb = [255, Math.round(90 * heat), Math.round(16 * heat)];
    } else {
      // Galaxy / spectrum swirl
      const hue = (k.cx * 0.65 + k.cy * 0.25 + t * 0.14 * spd) % 1;
      rgb = hsvToRgb((hue + 1) % 1, 0.85, 1.0);
    }
    out.push([
      Math.round(rgb[0] * br),
      Math.round(rgb[1] * br),
      Math.round(rgb[2] * br),
    ]);
  }
  return out;
}

function ensureMockLoop() {
  if (frameTimer !== null || typeof window === 'undefined') return;
  frameTimer = window.setInterval(() => {
    const t = performance.now() / 1000;
    if (frameListeners.size > 0 && activeScene) {
      const frame = renderMockFrame(t);
      frameListeners.forEach((cb) => cb(frame));
    }
    if (audioListeners.size > 0) {
      const beat = Math.sin(t * 4.2) > 0.82;
      const bands = Array.from({ length: 16 }, (_, i) =>
        Math.max(0.08, Math.min(0.98, 0.35 + 0.45 * Math.sin(t * (2.5 + i * 0.3) + i) ** 2 * (1 - i * 0.03))),
      );
      const waveform = Array.from({ length: 48 }, (_, i) =>
        0.55 * Math.sin(t * 8 + i * 0.35) * Math.cos(t * 2.2 + i * 0.1),
      );
      const lvl: AudioLevels = {
        bands,
        bands7: bands.slice(0, 7),
        sub_bass: bands[0],
        bass: bands[1],
        level: 0.62,
        kick: beat ? 0.92 : 0.24,
        snare: Math.sin(t * 2.1) > 0.7 ? 0.78 : 0.16,
        beat,
        beat_strength: beat ? 0.9 : 0.2,
        bpm: 124,
        silent: false,
        stereo_left: 0.64,
        stereo_right: 0.61,
        waveform,
      };
      audioListeners.forEach((cb) => cb(lvl));
    }
  }, 33);
}

const DEFAULT_FX: HwEffect = { id: 1, colour: [139, 92, 246], speed: 3, brightness: 3, reverse: false };

export const mockApi = {
  status: async (): Promise<Status> => ({
    connected: true,
    lock: false,
    effect: DEFAULT_FX,
    stored: [DEFAULT_FX],
    engine: 'preview',
    error: null,
  }),
  catalog: async (): Promise<EffectInfo[]> => [
    { id: 1, key: 'wave', name: 'Wave', animated: true, colour: true },
    { id: 2, key: 'static', name: 'Static', animated: false, colour: true },
    { id: 3, key: 'breathing', name: 'Breathing', animated: true, colour: true },
  ],
  layouts: async (): Promise<{ layouts: Layout[] }> => {
    const res = await fetch('/models/k617-layout.json');
    const json = (await res.json()) as { layouts: Layout[] };
    const ansi = json.layouts.find((l) => l.id === 'ansi') ?? json.layouts[0];
    if (ansi) {
      cachedKeys = ansi.keys.map((k) => {
        const r = k.rects[0];
        return {
          ansi: k.ansi,
          cx: ((r[0] + r[2]) / 2 - 12) / 535,
          cy: ((r[1] + r[3]) / 2 - 14) / 174,
        };
      });
    }
    return json;
  },
  applyEffect: async (effect: HwEffect) => effect,
  setLayout: async () => {},
  setVisible: async () => {},
  enginePreview: async (scene: Scene | null) => {
    activeScene = scene;
    ensureMockLoop();
  },
  engineStart: async (scene: Scene) => {
    activeScene = scene;
    ensureMockLoop();
  },
  engineStop: async () => DEFAULT_FX,
  scenes: async (): Promise<SavedScene[]> => [],
  setLanguage: async () => {},
  saveScene: async () => [],
  deleteScene: async () => [],
  perkeyStore: async (): Promise<PerKeyStore> => ({ presets: [], zones: [] }),
  savePerkeyPreset: async () => ({ presets: [], zones: [] }),
  deletePerkeyPreset: async () => ({ presets: [], zones: [] }),
  savePerkeyZones: async (zones: PerKeyStore['zones']) => ({ presets: [], zones }),
  audioDevices: async (): Promise<AudioDeviceInfo[]> => [
    { id: 'mock-speakers', name: 'Realtek High Definition Audio (Preview)', is_default: true },
    { id: 'mock-headphones', name: 'USB Gaming Headset (Preview)', is_default: false },
  ],
  getAudioConfig: async (): Promise<AudioConfig> => ({
    device_id: null,
    fft_size: 2048,
    bass_sensitivity: 1.25,
    beat_sensitivity: 1.2,
    noise_gate: 0.01,
    attack: 0.85,
    release: 0.25,
    smoothing: 0.25,
    latency_ms: 15,
    min_level: 0.04,
    max_level: 1.0,
    reduced_flashing: false,
  }),
  setAudioConfig: async () => {},
  setAudioMonitor: async () => {},
  engineStats: async (): Promise<EngineStats> => ({
    fps: 60,
    frame_ms: 1.2,
    hid_ms: 2.1,
    frames_sent: 1800,
    frames_skipped: 12,
  }),
  systemTelemetry: async (): Promise<SystemTelemetry> => ({
    cpu_pct: 14.2,
    ram_pct: 48.0,
    battery_pct: 92,
    ac_online: true,
    gpu_pct: 6.0,
    gpu_temp_c: 46.0,
    caps_lock: false,
    idle_secs: 0,
    foreground_exe: 'K617.exe',
  }),
  screenMonitors: async (): Promise<MonitorInfo[]> => [
    { index: 0, name: 'DISPLAY1 (Preview)', width: 2560, height: 1600, left: 0, top: 0, primary: true },
  ],
  getScreenConfig: async (): Promise<ScreenConfig> => ({
    monitor_index: 0,
    region: 'full',
    black_bar_detection: true,
    saturation: 1.6,
    capture_fps: 30,
    ambient_mode: 'cinematic',
  }),
  setScreenConfig: async () => {},
  creatorProjects: async (): Promise<CreatorProject[]> => [],
  saveCreatorProject: async () => [],
  deleteCreatorProject: async () => [],
  setTimelineScrub: async () => {},
  liveScene: async () => null,
};

export function addMockFrameListener(cb: (keys: Rgb[]) => void) {
  frameListeners.add(cb);
  ensureMockLoop();
  return () => frameListeners.delete(cb);
}

export function addMockAudioListener(cb: (levels: AudioLevels) => void) {
  audioListeners.add(cb);
  ensureMockLoop();
  return () => audioListeners.delete(cb);
}
