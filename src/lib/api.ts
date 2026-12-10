import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { addMockAudioListener, addMockFrameListener, isTauriEnv, mockApi } from './mockPreview';

export type Rgb = [number, number, number];

export interface EffectInfo {
  id: number;
  key: string;
  name: string;
  animated: boolean;
  colour: boolean;
}

export interface HwEffect {
  id: number;
  colour: Rgb | null;
  speed: number; // 1..5
  brightness: number; // 0..4
  reverse: boolean;
}

export interface Status {
  connected: boolean;
  lock: boolean | null;
  effect: HwEffect | null;
  /** settings the keyboard keeps for every effect; each effect remembers its own */
  stored: HwEffect[];
  engine: 'off' | 'preview' | 'live';
  error: string | null;
}

export type KeyColorMap = Record<string, [number, number, number, number]>;

export type Easing = 'linear' | 'ease_in' | 'ease_out' | 'ease_in_out' | 'step';

export interface Keyframe {
  id: string;
  time: number;
  color: Rgb;
  brightness: number;
  easing: Easing;
}

export interface TimelineTrack {
  id: string;
  name: string;
  keys: string[];
  blend: Blend;
  visible: boolean;
  generator: string | null;
  music_reactive: string | null;
  keyframes: Keyframe[];
}

export interface TimelineClip {
  duration: number;
  looping: boolean;
  speed: number;
  tracks: TimelineTrack[];
}

export interface CreatorProject {
  name: string;
  clip: TimelineClip;
}

export interface SwEffect {
  kind: string;
  speed: number; // 0.25..3
  brightness: number; // 0..1
  colours: Rgb[]; // empty = full spectrum
  direction: string;
  scale: number;
  key_colors?: KeyColorMap;
  intensity?: number;
  density?: number;
  trail?: number;
  randomness?: number;
  frequency?: number;
  smoothness?: number;
  fade?: number;
  seed?: number;
  loop_secs?: number;
  reduced_flashing?: boolean;
  timeline?: TimelineClip;
}

export interface SystemTelemetry {
  cpu_pct: number;
  ram_pct: number;
  battery_pct: number | null;
  ac_online: boolean | null;
  gpu_pct: number | null;
  gpu_temp_c: number | null;
  caps_lock: boolean;
  idle_secs: number;
  foreground_exe: string | null;
}

export interface MonitorInfo {
  index: number;
  name: string;
  width: number;
  height: number;
  left: number;
  top: number;
  primary: boolean;
}

export interface ScreenConfig {
  monitor_index: number;
  region: string;
  black_bar_detection: boolean;
  saturation: number;
  capture_fps: number;
  ambient_mode: string;
}

export interface EngineStats {
  fps: number;
  frame_ms: number;
  hid_ms: number;
  frames_sent: number;
  frames_skipped: number;
}

export interface CustomZone {
  id: string;
  name: string;
  keys: string[];
}

export interface PerKeyPreset {
  name: string;
  layout_id: string;
  key_colors: KeyColorMap;
  zones: CustomZone[];
}

export interface PerKeyStore {
  presets: PerKeyPreset[];
  zones: CustomZone[];
}

/** How a layer combines with the layers below it. */
export type Blend = 'normal' | 'add' | 'max' | 'multiply' | 'screen';

export interface Layer {
  effect: SwEffect;
  opacity: number; // 0..1
  blend: Blend;
  /** key ids (LayoutKey.ansi) the layer covers; empty = whole keyboard */
  keys: string[];
  visible: boolean;
}

/** Layers bottom first. */
export interface Scene {
  layers: Layer[];
}

export interface SavedScene {
  name: string;
  scene: Scene;
}

export interface AudioDeviceInfo {
  id: string;
  name: string;
  is_default: boolean;
}

export interface AudioConfig {
  device_id: string | null;
  fft_size: number;
  bass_sensitivity: number;
  beat_sensitivity: number;
  noise_gate: number;
  attack: number;
  release: number;
  smoothing: number;
  latency_ms: number;
  min_level: number;
  max_level: number;
  reduced_flashing: boolean;
}

export interface AudioLevels {
  bands: number[];
  bands7: number[];
  sub_bass: number;
  bass: number;
  level: number;
  kick: number;
  snare: number;
  beat: boolean;
  beat_strength: number;
  bpm: number;
  silent: boolean;
  stereo_left: number;
  stereo_right: number;
  waveform: number[];
}

export interface KbdEvent {
  kind: 'fn_down' | 'fn_up' | 'lock_toggle' | 'effect_key' | 'brightness_key' | 'speed_key' | 'other';
  raw: number[];
}

const tauriApi = {
  status: () => invoke<Status>('status'),
  catalog: () => invoke<EffectInfo[]>('effect_catalog'),
  layouts: async () => JSON.parse(await invoke<string>('layouts')) as { layouts: Layout[] },
  applyEffect: (effect: HwEffect) => invoke<HwEffect>('apply_effect', { effect }),
  setLayout: (id: string) => invoke<void>('set_layout', { id }),
  setVisible: (visible: boolean) => invoke<void>('set_visible', { visible }),
  enginePreview: (scene: Scene | null) => invoke<void>('engine_preview', { scene }),
  engineStart: (scene: Scene) => invoke<void>('engine_start', { scene }),
  engineStop: () => invoke<HwEffect>('engine_stop'),
  scenes: () => invoke<SavedScene[]>('scenes_list'),
  setLanguage: (lang: 'tr' | 'en') => invoke<void>('set_language', { lang }),
  saveScene: (name: string, scene: Scene) => invoke<SavedScene[]>('scene_save', { name, scene }),
  deleteScene: (name: string) => invoke<SavedScene[]>('scene_delete', { name }),
  perkeyStore: () => invoke<PerKeyStore>('perkey_store_load'),
  savePerkeyPreset: (preset: PerKeyPreset) => invoke<PerKeyStore>('perkey_preset_save', { preset }),
  deletePerkeyPreset: (name: string) => invoke<PerKeyStore>('perkey_preset_delete', { name }),
  savePerkeyZones: (zones: CustomZone[]) => invoke<PerKeyStore>('perkey_zones_save', { zones }),
  audioDevices: () => invoke<AudioDeviceInfo[]>('audio_devices'),
  getAudioConfig: () => invoke<AudioConfig>('get_audio_config'),
  setAudioConfig: (config: AudioConfig) => invoke<void>('set_audio_config', { config }),
  setAudioMonitor: (on: boolean) => invoke<void>('set_audio_monitor', { on }),
  engineStats: () => invoke<EngineStats>('engine_stats'),
  systemTelemetry: () => invoke<SystemTelemetry>('system_telemetry'),
  screenMonitors: () => invoke<MonitorInfo[]>('screen_monitors'),
  getScreenConfig: () => invoke<ScreenConfig>('get_screen_config'),
  setScreenConfig: (config: ScreenConfig) => invoke<void>('set_screen_config', { config }),
  creatorProjects: () => invoke<CreatorProject[]>('creator_projects_list'),
  saveCreatorProject: (project: CreatorProject) => invoke<CreatorProject[]>('creator_project_save', { project }),
  deleteCreatorProject: (name: string) => invoke<CreatorProject[]>('creator_project_delete', { name }),
  setTimelineScrub: (time: number | null) => invoke<void>('set_timeline_scrub', { time }),
  /** the scene left running (kept across restarts and replugs), null when live mode was stopped */
  liveScene: () => invoke<Scene | null>('live_scene'),
};

export const api: typeof tauriApi = isTauriEnv() ? tauriApi : mockApi;

const noopUnlisten: UnlistenFn = () => {};

/** The core started the live scene again by itself (Prizma started, keyboard plugged back in). */
export function onEngineMode(cb: (mode: Status['engine']) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(noopUnlisten);
  return listen<Status['engine']>('engine-mode', (e) => cb(e.payload));
}

export function onEngineFrame(cb: (keys: Rgb[]) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(addMockFrameListener(cb));
  return listen<Rgb[]>('engine-frame', (e) => cb(e.payload));
}

export function onEngineError(cb: (msg: string) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(noopUnlisten);
  return listen<string>('engine-error', (e) => cb(e.payload));
}

export function onLock(cb: (lock: boolean | null) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(noopUnlisten);
  return listen<boolean | null>('kbd-lock', (e) => cb(e.payload));
}

export function onConnection(cb: (connected: boolean) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(noopUnlisten);
  return listen<boolean>('kbd-connection', (e) => cb(e.payload));
}

export function onKbdEvent(cb: (ev: KbdEvent) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(noopUnlisten);
  return listen<KbdEvent>('kbd-event', (e) => cb(e.payload));
}

export function onAudioLevels(cb: (levels: AudioLevels) => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return Promise.resolve(addMockAudioListener(cb));
  return listen<AudioLevels>('audio-levels', (e) => cb(e.payload));
}

export interface LayoutKey {
  name: string;
  ansi: string;
  leds: number[];
  rects: [number, number, number, number][];
}

export interface Layout {
  id: string;
  name: string;
  keys: LayoutKey[];
}

export const sameEffect = (a: HwEffect | null, b: HwEffect | null) =>
  !!a &&
  !!b &&
  a.id === b.id &&
  a.speed === b.speed &&
  a.brightness === b.brightness &&
  a.reverse === b.reverse &&
  JSON.stringify(a.colour) === JSON.stringify(b.colour);
