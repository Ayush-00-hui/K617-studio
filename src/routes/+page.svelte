<script lang="ts">
  import { onMount } from 'svelte';
  import {
    api,
    onAudioLevels,
    onConnection,
    onEngineError,
    onEngineFrame,
    onEngineMode,
    onKbdEvent,
    onLock,
    sameEffect,
    type AudioConfig,
    type AudioDeviceInfo,
    type AudioLevels,
    type CreatorProject,
    type CustomZone,
    type EffectInfo,
    type EngineStats,
    type HwEffect,
    type KeyColorMap,
    type Layout,
    type PerKeyPreset,
    type Rgb,
    type SavedScene,
    type Scene,
    type SwEffect,
    type TimelineClip,
  } from '$lib/api';
  import { REACTIVE, geometry, type KeyGeo } from '$lib/preview';
  import KeyPressIcon from '$lib/components/KeyPressIcon.svelte';
  import { GROUPS, KEY_GROUPS, LAYOUT_NAMES, LIBRARY_CATEGORIES, SW, defaultBlend, makeEffect, makeLayer, sceneOf, type LibraryCategory } from '$lib/swcatalog';
  import { BUILTIN_PRESETS } from '$lib/presets';
  import type { MonitorInfo, ScreenConfig, SystemTelemetry } from '$lib/api';
  import { enable as enableAutostart, disable as disableAutostart, isEnabled as autostartEnabled } from '@tauri-apps/plugin-autostart';
  import { errText, i18n, setLang, t, tx, type Lang } from '$lib/i18n.svelte';
  import Titlebar from '$lib/components/Titlebar.svelte';
  import Keyboard3D, { type GraphicsMode } from '$lib/components/Keyboard3D.svelte';
  import type { BodyTheme } from '$lib/three/materials';
  import OverviewPanel from '$lib/components/OverviewPanel.svelte';
  import SwPreviewThumb from '$lib/components/SwPreviewThumb.svelte';
  import ControlDock from '$lib/components/ControlDock.svelte';
  import EffectTile from '$lib/components/EffectTile.svelte';
  import Inspector from '$lib/components/Inspector.svelte';
  import LayerPanel from '$lib/components/LayerPanel.svelte';
  import AnimationLibrary from '$lib/components/AnimationLibrary.svelte';
  import AnimationCreator from '$lib/components/AnimationCreator.svelte';
  import MusicStudio from '$lib/components/MusicStudio.svelte';
  import PerKeyEditor, { type Tool } from '$lib/components/PerKeyEditor.svelte';
  import Toast from '$lib/components/ui/Toast.svelte';
  import StartupOverlay from '$lib/components/StartupOverlay.svelte';
  import type { RgbTransitionMode, StartupMode } from '$lib/motion/director';
  import { K617_ANSI_BY_ID } from '$lib/layout/k617Ansi';
  import { LayoutDashboard, Keyboard, Music, Grid3x3, Sliders, Monitor, Layers, Sparkles, Settings, Activity, PanelLeftClose, PanelLeftOpen } from '@lucide/svelte';

  const LABELS: Record<string, string> = {
    LShift: 'Shift', RShift: 'Shift', CapsLock: 'Caps', Backspace: '⌫', LCtrl: 'Ctrl', RCtrl: 'Ctrl',
    LWin: 'Win', LAlt: 'Alt', RAlt: 'AltGr', Space: '', Enter: 'Enter', Esc: 'Esc', Tab: 'Tab',
  };
  const LANGS: { id: Lang; name: string }[] = [
    { id: 'tr', name: 'Türkçe' },
    { id: 'en', name: 'English' },
  ];
  let autostart = $state(false);
  const load = <T,>(key: string, fallback: T): T => {
    try {
      const v = localStorage.getItem(key);
      return v ? (JSON.parse(v) as T) : fallback;
    } catch {
      return fallback;
    }
  };

  let layouts: Layout[] = $state([]);
  let layoutId = $state(load('prizma.layout', 'ansi'));
  let catalog: EffectInfo[] = $state([]);
  let connected = $state(false);
  let lock: boolean | null = $state(null);
  let applied: HwEffect | null = $state(null);
  /** what the keyboard has stored for each effect id (colour, speed, brightness, direction) */
  let stored: Record<number, HwEffect> = $state({});
  let draft: HwEffect = $state({ id: 0x03, colour: null, speed: 3, brightness: 4, reverse: false });
  // the Live view edits a scene: layers bottom first. Older versions kept one effect ('prizma.sw').
  const firstScene = (): Scene => {
    const old = load<SwEffect | null>('prizma.sw', null);
    return sceneOf(old ?? makeEffect(SW.find((s) => s.kind === 'wave') ?? SW[0]));
  };
  const storedScene = load<Scene | null>('prizma.scene', null);
  const initialScene = storedScene?.layers?.length ? storedScene : firstScene();
  let scene: Scene = $state(initialScene);
  let sel = $state(initialScene.layers.length - 1);
  let sceneName: string | null = $state(load<string | null>('prizma.sceneName', null));
  let saved: SavedScene[] = $state([]);
  let painting = $state(false);
  let engine: 'off' | 'preview' | 'live' = $state('off');
  let liveColours: Rgb[] | null = $state(null);
  let busy = $state(false);
  let message = $state('');
  let failed = $state(false);
  let pulse = $state(0);
  let view: 'overview' | 'light' | 'live' | 'library' | 'creator' | 'music' | 'perkey' | 'screen' | 'settings' | 'diagnostics' = $state('overview');
  let graphicsMode: GraphicsMode = $state(load<GraphicsMode>('prizma.graphics', 'balanced'));
  let bodyTheme: BodyTheme = $state(load<BodyTheme>('prizma.bodyTheme', 'black'));
  let customBodyColor = $state(load<string>('prizma.customBodyColor', '#2a2238'));
  let glowIntensity = $state(load<number>('prizma.glowIntensity', 1.0));
  let exposure = $state(load<number>('prizma.exposure', 1.1));
  let autoRotate = $state(false);
  let chassisUnderglow = $state(load<boolean>('prizma.chassisUnderglow', false));
  let sidebarCollapsed = $state(load<boolean>('prizma.sidebarCollapsed', false));
  let previewFps = $state(load<number>('prizma.previewFps', 60));
  let reducedMotion = $state(load<boolean>('prizma.reducedMotion', false));
  let startupMode: StartupMode = $state(load<StartupMode>('prizma.startupMode', 'cinematic'));
  let interfaceMotion = $state(load<boolean>('prizma.interfaceMotion', true));
  let parallax = $state(load<boolean>('prizma.parallax', true));
  let reactiveRipple = $state(load<boolean>('prizma.reactiveRipple', true));
  let rgbTransition: RgbTransitionMode = $state(load<RgbTransitionMode>('prizma.rgbTransition', 'crossfade'));
  let rgbTransitionMs = $state(load<number>('prizma.rgbTransitionMs', 360));
  let studioBg: 'theme' | 'obsidian' | 'slate' | 'porcelain' = $state(load<'theme' | 'obsidian' | 'slate' | 'porcelain'>('prizma.studioBg', 'theme'));
  let startupActive = $state(
    load<StartupMode>('prizma.startupMode', 'cinematic') !== 'off' &&
      !load<boolean>('prizma.reducedMotion', false),
  );
  let explode = $state(0);
  let showExplodeLabels = $state(true);
  let showcaseMode = $state(false);
  let settingsTab = $state<'general' | 'appearance' | 'device' | 'performance' | 'accessibility' | 'advanced' | 'about'>('general');
  let screenBri = $state(load<number>('prizma.screenBri', 0.6));
  let screenSpeed = $state(load<number>('prizma.screenSpeed', 1.0));

  function stepLibEffect(dir: -1 | 1) {
    const anims = SW.filter((s) => s.group === 'anim');
    const idx = Math.max(0, anims.findIndex((s) => s.kind === libEffect.kind));
    const next = anims[(idx + dir + anims.length) % anims.length];
    if (next) pickLibraryEffect(next.kind);
  }

  function screenScene(): Scene {
    return {
      layers: [{ effect: { kind: 'ambient', speed: screenSpeed, brightness: screenBri, colours: [], direction: 'right', scale: 1 }, opacity: 1, blend: 'normal', keys: [], visible: true }],
    };
  }

  // --- Phase 5: Animation Creator state ---
  const defaultClip = (): TimelineClip => ({
    duration: 4,
    looping: true,
    speed: 1,
    tracks: [
      {
        id: 'tr-base',
        name: 'Base Gradient',
        keys: [],
        blend: 'normal',
        visible: true,
        generator: 'wave',
        music_reactive: null,
        keyframes: [
          { id: 'kf1', time: 0, color: [139, 92, 246], brightness: 0.8, easing: 'ease_in_out' },
          { id: 'kf2', time: 2, color: [34, 211, 238], brightness: 1.0, easing: 'ease_in_out' },
          { id: 'kf3', time: 4, color: [139, 92, 246], brightness: 0.8, easing: 'linear' },
        ],
      },
      {
        id: 'tr-wasd',
        name: 'WASD Accent',
        keys: ['W', 'A', 'S', 'D'],
        blend: 'add',
        visible: true,
        generator: null,
        music_reactive: null,
        keyframes: [
          { id: 'kf4', time: 0, color: [244, 63, 94], brightness: 1.0, easing: 'ease_out' },
          { id: 'kf5', time: 2, color: [251, 146, 60], brightness: 0.4, easing: 'ease_in' },
        ],
      },
    ],
  });

  let creatorClip: TimelineClip = $state(load<TimelineClip>('prizma.creatorDraft', defaultClip()));
  let creatorMasterBri = $state(load<number>('prizma.creatorBri', 0.4));
  let creatorPlaying = $state(true);
  let creatorScrub = $state(0);
  let creatorSelected: string[] = $state([]);
  let creatorProjects: CreatorProject[] = $state([]);
  let creatorHistory: TimelineClip[] = $state([]);
  let creatorRedo: TimelineClip[] = $state([]);

  function creatorScene(): Scene {
    return {
      layers: [{
        effect: { kind: 'timeline', speed: 1, brightness: creatorMasterBri, colours: [], direction: 'right', scale: 1, timeline: $state.snapshot(creatorClip) },
        opacity: 1,
        blend: 'normal',
        keys: [],
        visible: true,
      }],
    };
  }

  function setCreatorClip(next: TimelineClip, push = true) {
    if (push) {
      creatorHistory = [...creatorHistory.slice(-39), structuredClone($state.snapshot(creatorClip))];
      creatorRedo = [];
    }
    creatorClip = next;
  }

  function undoCreator() {
    if (!creatorHistory.length) return;
    const prev = creatorHistory[creatorHistory.length - 1];
    creatorHistory = creatorHistory.slice(0, -1);
    creatorRedo = [...creatorRedo, structuredClone($state.snapshot(creatorClip))];
    creatorClip = prev;
  }

  function redoCreator() {
    if (!creatorRedo.length) return;
    const next = creatorRedo[creatorRedo.length - 1];
    creatorRedo = creatorRedo.slice(0, -1);
    creatorHistory = [...creatorHistory, structuredClone($state.snapshot(creatorClip))];
    creatorClip = next;
  }

  function handleCreatorStageKey(id: string, phase: 'down' | 'move' | 'up', ev: PointerEvent) {
    if (phase === 'up') return;
    if (!id) {
      if (phase === 'down' && !ev.ctrlKey && !ev.shiftKey) creatorSelected = [];
      return;
    }
    if (phase === 'down') {
      if (ev.ctrlKey || ev.shiftKey) {
        creatorSelected = creatorSelected.includes(id) ? creatorSelected.filter((k) => k !== id) : [...creatorSelected, id];
      } else {
        creatorSelected = [id];
      }
    } else if (!creatorSelected.includes(id)) {
      creatorSelected = [...creatorSelected, id];
    }
  }

  async function saveCreatorProject(name: string) {
    try {
      creatorProjects = await api.saveCreatorProject({ name, clip: $state.snapshot(creatorClip) });
      say(`Saved project "${name}".`);
    } catch (e) {
      say(errText(e), true);
    }
  }

  async function deleteCreatorProject(name: string) {
    try {
      creatorProjects = await api.deleteCreatorProject(name);
    } catch (e) {
      say(errText(e), true);
    }
  }

  async function startCreatorLive() {
    busy = true;
    say('');
    try {
      await api.engineStart(creatorScene());
      engine = 'live';
    } catch (e) {
      say(errText(e), true);
    } finally {
      busy = false;
    }
  }

  // --- Phase 4: Animation Library state ---
  let libSearch = $state('');
  let libCat: 'all' | 'fav' | LibraryCategory = $state('all');
  let libFavs: string[] = $state(load<string[]>('prizma.favs', []));
  let libRecent: string[] = $state(load<string[]>('prizma.recent', []));
  let libEffect: SwEffect = $state(load<SwEffect>('prizma.libEffect', {
    kind: 'galaxy', speed: 1, brightness: 0.5, colours: [], direction: 'right', scale: 1,
  }));
  let engineStats: EngineStats = $state({ fps: 0, frame_ms: 0, hid_ms: 0, frames_sent: 0, frames_skipped: 0 });

  let libFiltered = $derived.by(() => {
    const q = libSearch.trim().toLowerCase();
    return SW.filter((s) => {
      if (s.group !== 'anim') return false;
      if (libCat === 'fav' && !libFavs.includes(s.kind)) return false;
      if (libCat !== 'all' && libCat !== 'fav' && s.category !== libCat) return false;
      if (!q) return true;
      return tx(s.name).toLowerCase().includes(q) || tx(s.desc).toLowerCase().includes(q) || s.kind.includes(q);
    });
  });

  function libScene(): Scene {
    return {
      layers: [{ effect: $state.snapshot(libEffect), opacity: 1, blend: 'normal', keys: [], visible: true }],
    };
  }

  function pickLibraryEffect(kind: string) {
    const info = SW.find((s) => s.kind === kind);
    if (!info) return;
    libEffect = makeEffect(info, libEffect);
    libRecent = [kind, ...libRecent.filter((k) => k !== kind)].slice(0, 10);
    if (engine !== 'live' && connected && !busy) startLibraryLive();
  }

  function toggleLibFav(kind: string) {
    libFavs = libFavs.includes(kind) ? libFavs.filter((k) => k !== kind) : [...libFavs, kind];
  }

  function randomLibEffect() {
    const pool = libFiltered.length ? libFiltered : SW.filter((s) => s.group === 'anim');
    const pick = pool[Math.floor(Math.random() * pool.length)];
    if (pick) pickLibraryEffect(pick.kind);
  }

  function resetLibEffect() {
    const info = SW.find((s) => s.kind === libEffect.kind) ?? SW[0];
    libEffect = { ...makeEffect(info), brightness: libEffect.brightness };
  }

  async function startLibraryLive() {
    busy = true;
    say('');
    try {
      await api.engineStart(libScene());
      engine = 'live';
    } catch (e) {
      say(errText(e), true);
    } finally {
      busy = false;
    }
  }

  // --- Phase 2 & 3: Music Studio state ---
  let audioDevices: AudioDeviceInfo[] = $state([]);
  let audioConfig: AudioConfig = $state({
    device_id: null, fft_size: 2048, bass_sensitivity: 1.0, beat_sensitivity: 1.0,
    noise_gate: 0.012, attack: 0.78, release: 0.22, smoothing: 0.30,
    latency_ms: 0.0, min_level: 0.0, max_level: 1.0, reduced_flashing: false,
  });
  let audioLevels: AudioLevels = $state({
    bands: Array(16).fill(0), bands7: Array(7).fill(0), sub_bass: 0, bass: 0, level: 0,
    kick: 0, snare: 0, beat: false, beat_strength: 0, bpm: 0, silent: true,
    stereo_left: 0, stereo_right: 0, waveform: [],
  });
  let musicEffect: SwEffect = $state(load<SwEffect>('prizma.musicEffect', {
    kind: 'heavy_bass', speed: 1, brightness: 0.5, colours: [], direction: 'right', scale: 1,
  }));

  function musicScene(): Scene {
    return {
      layers: [{ effect: $state.snapshot(musicEffect), opacity: 1, blend: 'normal', keys: [], visible: true }],
    };
  }

  async function refreshAudioDevices() {
    audioDevices = await api.audioDevices().catch(() => []);
  }

  function updateAudioConfig(next: AudioConfig) {
    audioConfig = next;
    api.setAudioConfig(next).catch(() => {});
  }

  async function startMusicLive() {
    busy = true;
    say('');
    try {
      await api.engineStart(musicScene());
      engine = 'live';
    } catch (e) {
      say(errText(e), true);
    } finally {
      busy = false;
    }
  }

  // --- Phase 1: Per-Key Editor state ---
  let perkeyColors: KeyColorMap = $state(load<KeyColorMap>('prizma.perkey', {}));
  let perkeyMasterBri = $state(load<number>('prizma.perkeyBri', 0.25));
  let perkeySelected: string[] = $state([]);
  let perkeyTool: Tool = $state('brush');
  let brushRgb: Rgb = $state([139, 92, 246]);
  let brushBri = $state(100);
  let perkeyHistory: KeyColorMap[] = $state([]);
  let perkeyRedo: KeyColorMap[] = $state([]);
  let perkeyPresets: PerKeyPreset[] = $state([]);
  let perkeyZones: CustomZone[] = $state([]);
  let strokeSnapshot: KeyColorMap | null = null;
  let strokeDone = new Set<string>();

  function perkeyScene(): Scene {
    return {
      layers: [{
        effect: { kind: 'perkey', speed: 1, brightness: perkeyMasterBri, colours: [], direction: 'right', scale: 1, key_colors: $state.snapshot(perkeyColors) },
        opacity: 1,
        blend: 'normal',
        keys: [],
        visible: true,
      }],
    };
  }

  function setPerkeyColors(next: KeyColorMap, pushHistory = true) {
    if (pushHistory) {
      perkeyHistory = [...perkeyHistory.slice(-49), structuredClone($state.snapshot(perkeyColors))];
      perkeyRedo = [];
    }
    perkeyColors = next;
  }

  function undoPerkey() {
    if (perkeyHistory.length === 0) return;
    const prev = perkeyHistory[perkeyHistory.length - 1];
    perkeyHistory = perkeyHistory.slice(0, -1);
    perkeyRedo = [...perkeyRedo, structuredClone($state.snapshot(perkeyColors))];
    perkeyColors = prev;
  }

  function redoPerkey() {
    if (perkeyRedo.length === 0) return;
    const next = perkeyRedo[perkeyRedo.length - 1];
    perkeyRedo = perkeyRedo.slice(0, -1);
    perkeyHistory = [...perkeyHistory, structuredClone($state.snapshot(perkeyColors))];
    perkeyColors = next;
  }

  function handlePerkeyAction(id: string, phase: 'down' | 'move' | 'up', ev: PointerEvent) {
    if (phase === 'up') {
      if (strokeSnapshot && JSON.stringify(strokeSnapshot) !== JSON.stringify(perkeyColors)) {
        perkeyHistory = [...perkeyHistory.slice(-49), strokeSnapshot];
        perkeyRedo = [];
      }
      strokeSnapshot = null;
      strokeDone.clear();
      return;
    }
    if (!id) {
      if (phase === 'down' && perkeyTool === 'select' && !ev.ctrlKey && !ev.shiftKey) perkeySelected = [];
      return;
    }
    if (phase === 'down') {
      strokeSnapshot = structuredClone($state.snapshot(perkeyColors));
      strokeDone = new Set();
    }
    if (perkeyTool === 'select') {
      if (phase === 'down') {
        if (ev.ctrlKey || ev.shiftKey) {
          perkeySelected = perkeySelected.includes(id) ? perkeySelected.filter((k) => k !== id) : [...perkeySelected, id];
        } else {
          perkeySelected = [id];
        }
      } else if (!perkeySelected.includes(id)) {
        perkeySelected = [...perkeySelected, id];
      }
      return;
    }
    if (perkeyTool === 'eyedropper') {
      const c = perkeyColors[id];
      if (c) {
        brushRgb = [c[0], c[1], c[2]];
        brushBri = Math.round((c[3] / 255) * 100);
      }
      return;
    }
    if (strokeDone.has(id)) return;
    strokeDone.add(id);
    if (perkeyTool === 'brush') {
      const b255 = Math.max(0, Math.min(255, Math.round((brushBri / 100) * 255)));
      perkeyColors = { ...perkeyColors, [id]: [brushRgb[0], brushRgb[1], brushRgb[2], b255] };
    } else if (perkeyTool === 'eraser') {
      const next = { ...perkeyColors };
      delete next[id];
      perkeyColors = next;
    }
  }

  async function startPerkeyLive() {
    busy = true;
    say('');
    try {
      await api.engineStart(perkeyScene());
      engine = 'live';
    } catch (e) {
      say(errText(e), true);
    } finally {
      busy = false;
    }
  }

  async function savePerkeyPreset(name: string) {
    try {
      const st = await api.savePerkeyPreset({ name, layout_id: layoutId, key_colors: $state.snapshot(perkeyColors), zones: $state.snapshot(perkeyZones) });
      perkeyPresets = st.presets;
      perkeyZones = st.zones;
      say(`Saved preset "${name}".`);
    } catch (e) {
      say(errText(e), true);
    }
  }

  function loadPerkeyPreset(p: PerKeyPreset) {
    setPerkeyColors(structuredClone(p.key_colors), true);
    if (p.layout_id && layouts.some((l) => l.id === p.layout_id)) layoutId = p.layout_id;
  }

  async function deletePerkeyPreset(name: string) {
    try {
      const st = await api.deletePerkeyPreset(name);
      perkeyPresets = st.presets;
    } catch (e) {
      say(errText(e), true);
    }
  }

  async function savePerkeyZones(zones: CustomZone[]) {
    perkeyZones = zones;
    try {
      const st = await api.savePerkeyZones($state.snapshot(zones));
      perkeyZones = st.zones;
    } catch (e) {
      say(errText(e), true);
    }
  }

  let geo = $derived.by(() => {
    const l = layouts.find((x) => x.id === layoutId) ?? layouts[0];
    if (!l) return null;
    const g = geometry(l);
    const app = i18n.lang === 'tr' ? 'Menü' : 'Menu';
    g.keys = g.keys.map((k: KeyGeo) => ({ ...k, name: k.name === 'App' ? app : (LABELS[k.name] ?? k.name) }));
    return g;
  });
  let info = $derived(catalog.find((e) => e.id === draft.id) ?? catalog[0]);
  let layer = $derived(scene.layers[sel] ?? scene.layers[0]);
  let visibleGroups = $derived(new Set(scene.layers.filter((l) => l.visible).map((l) => SW.find((s) => s.kind === l.effect.kind)?.group)));

  const say = (text: string, bad = false) => {
    message = text;
    failed = bad;
  };

  async function refresh(adoptDraft: boolean) {
    const s = await api.status();
    connected = s.connected;
    lock = s.lock;
    engine = s.engine;
    if (s.stored.length) stored = Object.fromEntries(s.stored.map((e) => [e.id, e]));
    if (s.effect) {
      applied = s.effect;
      const known = catalog.some((e) => e.id === s.effect!.id);
      if (adoptDraft && known) draft = { ...s.effect };
      if (!known && s.engine !== 'live') say(t('light.hostMode'));
    }
  }

  async function apply() {
    busy = true;
    say('');
    try {
      applied = await api.applyEffect($state.snapshot(draft));
      stored[applied.id] = { ...applied };
      draft = { ...applied };
      if (engine === 'live') engine = 'off';
      pulse += 1;
      say(t('light.applied'));
    } catch (e) {
      say(t('light.writeFailed', { e: errText(e) }), true);
    } finally {
      busy = false;
    }
  }

  /** Switch the editor to another effect with the settings the keyboard keeps for it. */
  function pick(id: number) {
    if (id === draft.id) return;
    const own = stored[id];
    draft = own ? { ...own } : { ...draft, id };
  }

  async function startLive() {
    busy = true;
    say('');
    try {
      await api.engineStart($state.snapshot(scene));
      engine = 'live';
    } catch (e) {
      say(t('live.startFailed', { e: errText(e) }), true);
    } finally {
      busy = false;
    }
  }

  async function stopLive() {
    busy = true;
    say('');
    try {
      applied = await api.engineStop();
      stored[applied.id] = { ...applied };
      draft = { ...applied };
      engine = 'preview';
      say(t('live.stopped'));
    } catch (e) {
      say(t('live.stopFailed', { e: errText(e) }), true);
    } finally {
      busy = false;
    }
  }

  /** The catalogue below the stage puts an effect into the selected layer. */
  function pickEffect(kind: string) {
    const info = SW.find((s) => s.kind === kind);
    if (!info) return;
    const old = layer;
    const effect = makeEffect(info, old.effect);
    // keep a blend the user chose; follow the effect's natural blend otherwise
    const blend = old.blend === defaultBlend(old.effect.kind) ? defaultBlend(kind) : old.blend;
    setScene({ layers: scene.layers.map((l, i) => (i === sel ? { ...l, effect, blend } : l)) });
    // picking an effect starts it on the keyboard right away; while live, the scene update above
    // already reaches the keyboard
    if (engine !== 'live' && connected && !busy) startLive();
  }

  function setScene(next: Scene) {
    scene = next;
  }

  /** New layer above the selected one: red keys on WASD, ready for picking other keys. */
  function addLayer() {
    const solid = SW.find((s) => s.kind === 'solid')!;
    const wasd = KEY_GROUPS.find((g) => g.id === 'wasd')!.keys;
    const fresh = { ...makeLayer(solid), keys: [...wasd] };
    const layers = [...scene.layers];
    layers.splice(sel + 1, 0, fresh);
    scene = { layers };
    sel = sel + 1;
    painting = true;
  }

  function paintKey(id: string, add: boolean) {
    const keys = layer.keys.filter((k) => k !== id);
    if (add) keys.push(id);
    scene = { layers: scene.layers.map((l, i) => (i === sel ? { ...l, keys } : l)) };
  }

  async function saveScene(name: string) {
    try {
      saved = await api.saveScene(name, $state.snapshot(scene));
      sceneName = saved.find((s) => s.name.toLowerCase() === name.trim().toLowerCase())?.name ?? name.trim();
      say(t('live.saved', { name: sceneName }));
    } catch (e) {
      say(t('live.saveFailed', { e: errText(e) }), true);
    }
  }

  function loadScene(name: string) {
    const s = saved.find((x) => x.name === name);
    if (!s || !s.scene.layers.length) return;
    scene = structuredClone($state.snapshot(s.scene));
    sel = scene.layers.length - 1;
    sceneName = s.name;
    painting = false;
  }

  async function deleteScene(name: string) {
    try {
      saved = await api.deleteScene(name);
      if (sceneName === name) sceneName = null;
      say(t('live.deleted', { name }));
    } catch (e) {
      say(t('live.deleteFailed', { e: errText(e) }), true);
    }
  }

  function goto(next: typeof view) {
    say('');
    view = next;
    painting = false;
    api.setAudioMonitor(next === 'music').catch(() => {});
    api.setTimelineScrub(next === 'creator' && !creatorPlaying ? creatorScrub : null).catch(() => {});
    if (next === 'live') api.enginePreview($state.snapshot(scene));
    else if (next === 'library') api.enginePreview(libScene());
    else if (next === 'creator') api.enginePreview(creatorScene());
    else if (next === 'screen') api.enginePreview(screenScene());
    else if (next === 'music') {
      refreshAudioDevices();
      api.enginePreview(musicScene());
    } else if (next === 'perkey') api.enginePreview(perkeyScene());
    else if (engine !== 'live') api.enginePreview(null);
    if (next !== 'live' && next !== 'library' && next !== 'creator' && next !== 'music' && next !== 'perkey' && next !== 'screen' && engine !== 'live') liveColours = null;
  }

  onMount(() => {
    const un: Promise<() => void>[] = [];
    (async () => {
      layouts = (await api.layouts()).layouts;
      catalog = await api.catalog();
      // show the scene that is on the keyboard (or comes back when it is plugged in), before the
      // engine state arrives: a live engine takes the edited scene from this view
      const live = await api.liveScene().catch(() => null);
      if (live?.layers?.length) {
        scene = live;
        sel = live.layers.length - 1;
      }
      await refresh(true);
      saved = await api.scenes().catch(() => []);
      const pk = await api.perkeyStore().catch(() => ({ presets: [], zones: [] }));
      perkeyPresets = pk.presets;
      perkeyZones = pk.zones;
      audioDevices = await api.audioDevices().catch(() => []);
      audioConfig = await api.getAudioConfig().catch(() => audioConfig);
      creatorProjects = await api.creatorProjects().catch(() => []);
      autostart = await autostartEnabled().catch(() => false);
      if (sceneName && !saved.some((x) => x.name === sceneName)) sceneName = null;
    })();
    un.push(onLock((v) => (lock = v)));
    un.push(
      onConnection((c) => {
        connected = c;
        if (c) refresh(false);
      }),
    );
    un.push(
      onKbdEvent((ev) => {
        if (ev.kind === 'effect_key' || ev.kind === 'brightness_key' || ev.kind === 'speed_key') {
          const wasClean = sameEffect(draft, applied);
          setTimeout(() => refresh(wasClean), 1500);
        }
      }),
    );
    un.push(onEngineFrame((keys) => (liveColours = keys)));
    un.push(onAudioLevels((l) => (audioLevels = l)));
    un.push(
      onEngineMode((mode) => {
        engine = mode;
        if (mode === 'live' && failed) say('');
      }),
    );
    un.push(
      onEngineError((msg) => {
        engine = 'preview';
        say(errText(msg), true);
      }),
    );
    const vis = () => api.setVisible(!document.hidden);
    document.addEventListener('visibilitychange', vis);
    const statsTimer = setInterval(() => {
      if ((view === 'library' || view === 'overview') && !document.hidden) {
        api.engineStats().then((s) => (engineStats = s)).catch(() => {});
      }
    }, 1000);
    return () => {
      clearInterval(statsTimer);
      un.forEach((p) => p.then((f) => f()));
      document.removeEventListener('visibilitychange', vis);
    };
  });

  $effect(() => {
    localStorage.setItem('prizma.sceneName', JSON.stringify(sceneName));
  });
  $effect(() => {
    // the tray menu follows the interface language
    document.documentElement.lang = i18n.lang;
    api.setLanguage(i18n.lang).catch(() => {});
  });

  async function toggleAutostart() {
    const next = !autostart;
    try {
      if (next) await enableAutostart();
      else await disableAutostart();
      autostart = await autostartEnabled();
    } catch (e) {
      say(errText(e), true);
    }
  }
  $effect(() => {
    localStorage.setItem('prizma.layout', JSON.stringify(layoutId));
    api.setLayout(layoutId);
  });
  $effect(() => {
    const snap = $state.snapshot(scene);
    localStorage.setItem('prizma.scene', JSON.stringify(snap));
    if (view === 'live' || engine === 'live') api.enginePreview(snap);
  });
  $effect(() => {
    const snap = $state.snapshot(perkeyColors);
    localStorage.setItem('prizma.perkey', JSON.stringify(snap));
    localStorage.setItem('prizma.perkeyBri', JSON.stringify(perkeyMasterBri));
    if (view === 'perkey') api.enginePreview(perkeyScene());
  });
  $effect(() => {
    const snap = $state.snapshot(musicEffect);
    localStorage.setItem('prizma.musicEffect', JSON.stringify(snap));
    if (view === 'music') api.enginePreview(musicScene());
  });
  $effect(() => {
    localStorage.setItem('prizma.favs', JSON.stringify($state.snapshot(libFavs)));
    localStorage.setItem('prizma.recent', JSON.stringify($state.snapshot(libRecent)));
    const snap = $state.snapshot(libEffect);
    localStorage.setItem('prizma.libEffect', JSON.stringify(snap));
    if (view === 'library') api.enginePreview(libScene());
  });
  $effect(() => {
    const snap = $state.snapshot(creatorClip);
    localStorage.setItem('prizma.creatorDraft', JSON.stringify(snap));
    localStorage.setItem('prizma.creatorBri', JSON.stringify(creatorMasterBri));
    if (view === 'creator') api.enginePreview(creatorScene());
  });
  const rawUiTheme = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('prizma.uiTheme') || '"graphite"') : 'graphite';
  let uiTheme = $state<'graphite' | 'midnight' | 'porcelain'>(
    rawUiTheme === 'light' || rawUiTheme === 'porcelain' ? 'porcelain' :
    rawUiTheme === 'midnight' ? 'midnight' : 'graphite',
  );
  let inspectorCollapsed = $state(false);
  let libViewMode = $state<'grid' | 'list'>('grid');
  let libSort = $state<'default' | 'name' | 'category'>('default');
  let hoveredLibKind = $state<string | null>(null);
  let toastMsg = $state<string | null>(null);
  let toastKind = $state<'info' | 'ok' | 'error'>('info');
  let toastTimer: number | null = null;

  function showToast(msg: string, kind: 'info' | 'ok' | 'error' = 'info') {
    toastMsg = msg;
    toastKind = kind;
    if (toastTimer !== null) clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => { toastMsg = null; }, 2400);
  }

  function cycleUiTheme() {
    uiTheme = uiTheme === 'graphite' ? 'midnight' : uiTheme === 'midnight' ? 'porcelain' : 'graphite';
    showToast(`Theme: ${uiTheme[0].toUpperCase() + uiTheme.slice(1)}`);
  }

  const libSorted = $derived.by(() => {
    const list = [...libFiltered];
    if (libSort === 'name') list.sort((a, b) => tx(a.name).localeCompare(tx(b.name)));
    else if (libSort === 'category') list.sort((a, b) => (a.category ?? '').localeCompare(b.category ?? ''));
    return list;
  });
  let presetCat = $state<'All' | 'Gaming' | 'Productivity' | 'Music' | 'Ambient'>('All');
  let monitors = $state<MonitorInfo[]>([]);
  let screenCfg = $state<ScreenConfig>({ monitor_index: 0, region: 'full', black_bar_detection: true, saturation: 1.6, capture_fps: 30, ambient_mode: 'cinematic' });
  let sysTel = $state<SystemTelemetry | null>(null);

  async function refreshDiagnostics() {
    try {
      const [m, sc, st] = await Promise.all([api.screenMonitors(), api.getScreenConfig(), api.systemTelemetry()]);
      monitors = m;
      screenCfg = sc;
      sysTel = st;
    } catch { /* ignore */ }
  }

  function exportDiagnosticReport() {
    const report = {
      app: 'K617 Studio',
      tagline: 'Advanced RGB Control',
      version: '1.0.2',
      device: 'Redragon K617 Fizz (VID_258A&PID_0049)',
      layout: `${layoutId} (${geo?.keys.length ?? 61} keys)`,
      connected,
      engine_mode: engine,
      stats: engineStats,
      system: sysTel,
      audio_devices_count: audioDevices.length,
      monitors_count: monitors.length,
      generated_at: new Date().toISOString(),
    };
    const blob = new Blob([JSON.stringify(report, null, 2)], { type: 'application/json' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = `k617-studio-diagnostics-${Date.now()}.json`;
    a.click();
    URL.revokeObjectURL(a.href);
  }

  let musicSearch = $state('');
  let hoveredMusicKind = $state<string | null>(null);
  let seqTestActive = $state(false);
  let seqTestIndex = $state(0);
  let seqSavedColors: Record<string, [number, number, number, number]> | null = null;

  function applySeqKey(idx: number) {
    if (!geo || geo.keys.length === 0) return;
    const safeIdx = ((idx % geo.keys.length) + geo.keys.length) % geo.keys.length;
    seqTestIndex = safeIdx;
    const k = geo.keys[safeIdx];
    setPerkeyColors({ [k.id]: [220, 232, 255, 72] }, false);
  }

  function stopSeqTest(restore = true) {
    seqTestActive = false;
    if (restore && seqSavedColors) {
      setPerkeyColors(seqSavedColors, false);
    }
    seqSavedColors = null;
  }

  function startSeqTest() {
    if (!geo || geo.keys.length === 0) return;
    seqSavedColors = structuredClone($state.snapshot(perkeyColors));
    seqTestActive = true;
    applySeqKey(0);
  }

  const activeDockName = $derived.by(() => {
    if (view === 'music') return tx((SW.find((s) => s.kind === musicEffect.kind) ?? SW[0]).name);
    if (view === 'perkey') return seqTestActive && geo ? `Key Test: ${geo.keys[seqTestIndex]?.id ?? ''}` : 'Per-Key Studio';
    if (view === 'creator') return 'Creator Timeline';
    if (view === 'screen') return 'Screen Sync';
    return tx((SW.find((s) => s.kind === libEffect.kind) ?? SW[0]).name);
  });

  const activeDockSpeed = $derived.by(() => {
    if (view === 'music') return musicEffect.speed;
    if (view === 'creator') return creatorClip.speed;
    if (view === 'screen') return screenSpeed;
    return libEffect.speed;
  });

  const activeDockBrightness = $derived.by(() => {
    if (view === 'music') return musicEffect.brightness;
    if (view === 'perkey') return perkeyMasterBri;
    if (view === 'creator') return creatorMasterBri;
    if (view === 'screen') return screenBri;
    return libEffect.brightness;
  });

  function setDockSpeed(s: number) {
    if (view === 'music') musicEffect = { ...musicEffect, speed: s };
    else if (view === 'creator') creatorClip = { ...creatorClip, speed: s };
    else if (view === 'screen') screenSpeed = s;
    else libEffect = { ...libEffect, speed: s };
  }

  function setDockBrightness(b: number) {
    if (view === 'music') musicEffect = { ...musicEffect, brightness: b };
    else if (view === 'perkey') perkeyMasterBri = b;
    else if (view === 'creator') creatorMasterBri = b;
    else if (view === 'screen') screenBri = b;
    else libEffect = { ...libEffect, brightness: b };
  }

  function toggleDockPlayback() {
    if (engine === 'live') { stopLive(); return; }
    if (view === 'music') startMusicLive();
    else if (view === 'perkey') startPerkeyLive();
    else if (view === 'creator') startCreatorLive();
    else startLibraryLive();
  }

  $effect(() => {
    document.documentElement.dataset.theme = uiTheme;
    localStorage.setItem('prizma.uiTheme', JSON.stringify(uiTheme));
    localStorage.setItem('prizma.graphics', JSON.stringify(graphicsMode));
    localStorage.setItem('prizma.bodyTheme', JSON.stringify(bodyTheme));
    localStorage.setItem('prizma.customBodyColor', JSON.stringify(customBodyColor));
    localStorage.setItem('prizma.glowIntensity', JSON.stringify(glowIntensity));
    localStorage.setItem('prizma.exposure', JSON.stringify(exposure));
    localStorage.setItem('prizma.chassisUnderglow', JSON.stringify(chassisUnderglow));
    localStorage.setItem('prizma.sidebarCollapsed', JSON.stringify(sidebarCollapsed));
    localStorage.setItem('prizma.previewFps', JSON.stringify(previewFps));
    localStorage.setItem('prizma.reducedMotion', JSON.stringify(reducedMotion));
    localStorage.setItem('prizma.screenBri', JSON.stringify(screenBri));
    localStorage.setItem('prizma.screenSpeed', JSON.stringify(screenSpeed));
    localStorage.setItem('prizma.startupMode', JSON.stringify(startupMode));
    localStorage.setItem('prizma.interfaceMotion', JSON.stringify(interfaceMotion));
    localStorage.setItem('prizma.parallax', JSON.stringify(parallax));
    localStorage.setItem('prizma.reactiveRipple', JSON.stringify(reactiveRipple));
    localStorage.setItem('prizma.rgbTransition', JSON.stringify(rgbTransition));
    localStorage.setItem('prizma.rgbTransitionMs', JSON.stringify(rgbTransitionMs));
    localStorage.setItem('prizma.studioBg', JSON.stringify(studioBg));
    if (view === 'screen') api.enginePreview(screenScene());
  });

  function replayStartup() {
    goto('overview');
    startupActive = true;
  }
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && showcaseMode) showcaseMode = false; }} />

<div class="app" class:showcase={showcaseMode} class:no-motion={!interfaceMotion || reducedMotion}>
  <StartupOverlay
    active={startupActive}
    mode={startupMode}
    {reducedMotion}
    {connected}
    statusText={connected ? 'Redragon K617 Fizz Connected' : 'Offline Preview Mode · Ready'}
    onSkip={() => (startupActive = false)}
    onComplete={() => (startupActive = false)}
  />
  <Titlebar
    {connected}
    {lock}
    {uiTheme}
    onCycleUiTheme={cycleUiTheme}
    {inspectorCollapsed}
    onToggleInspector={() => (inspectorCollapsed = !inspectorCollapsed)}
  />
  <div class="body" class:collapsed={sidebarCollapsed} class:no-inspector={inspectorCollapsed}>
    <nav class="rail" aria-label={t('nav.sections')}>
      <button class="collapse-btn" onclick={() => (sidebarCollapsed = !sidebarCollapsed)} title={sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}>
        {#if sidebarCollapsed}<PanelLeftOpen size={16} strokeWidth={1.65} />{:else}<PanelLeftClose size={16} strokeWidth={1.65} />{/if}
      </button>
      <button class:on={view === 'overview'} onclick={() => goto('overview')} title="Overview">
        <LayoutDashboard size={17} strokeWidth={1.65} />
        {#if !sidebarCollapsed}<span>Overview</span>{/if}
      </button>
      <button class:on={view === 'perkey' || view === 'light' || view === 'screen'} onclick={() => goto('perkey')} title="Lighting Studio">
        <Keyboard size={17} strokeWidth={1.65} />
        {#if !sidebarCollapsed}<span>Lighting</span>{/if}
      </button>
      <button class:on={view === 'music'} onclick={() => goto('music')} title="Music Studio">
        <Music size={17} strokeWidth={1.65} />
        {#if !sidebarCollapsed}<span>Music</span>{/if}
      </button>
      <button class:on={view === 'library' || view === 'creator'} onclick={() => goto('library')} title="Effects & Custom Creator">
        <Grid3x3 size={17} strokeWidth={1.65} />
        {#if !sidebarCollapsed}<span>Effects</span>{/if}
      </button>
      <button class:on={view === 'live'} onclick={() => goto('live')} title="Profiles">
        <Layers size={17} strokeWidth={1.65} />
        {#if !sidebarCollapsed}<span>Profiles</span>{/if}
        {#if engine === 'live'}<i class="livedot" aria-label={t('nav.liveRunning')}></i>{/if}
      </button>
      <div class="rail-sep"></div>
      <button class:on={view === 'settings' || view === 'diagnostics'} onclick={() => { goto('settings'); if (settingsTab === 'advanced') refreshDiagnostics(); }} title="Settings">
        <Settings size={17} strokeWidth={1.65} />
        {#if !sidebarCollapsed}<span>{t('nav.settings')}</span>{/if}
      </button>
    </nav>

    {#if view === 'overview'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D
              keys={geo.keys}
              bounds={geo.bounds}
              fx={draft}
              lock={!!lock}
              {pulse}
              colours={liveColours}
              graphics={graphicsMode}
              {previewFps}
              {reducedMotion}
              {bodyTheme}
              {customBodyColor}
              {glowIntensity}
              {exposure}
              {autoRotate}
              {chassisUnderglow}
              {uiTheme}
              {parallax}
              {reactiveRipple}
              {rgbTransition}
              {rgbTransitionMs}
              {explode}
              {showExplodeLabels}
              {showcaseMode}
              {studioBg}
              startupSequence={startupActive}
              onThemeChange={(t) => (bodyTheme = t)}
              onAutoRotateChange={(v) => (autoRotate = v)}
              onExplodeChange={(v) => (explode = v)}
              onShowcaseEnter={() => (showcaseMode = true)}
              onShowcaseExit={() => (showcaseMode = false)}
            />
          {/if}
        </div>
        <section class="strip">
          <div class="ov-foot">
            <div>
              <h2>K617 Studio · Redragon K617 Fizz ({geo ? `${geo.keys.length} keys` : '61 keys'})</h2>
              <p class="hint" style="margin:0;">
                {#if explode > 0.05}
                  <label style="display:inline-flex;align-items:center;gap:8px;">
                    <span>Explode {(explode * 100).toFixed(0)}%</span>
                    <input type="range" min="0" max="1" step="0.02" bind:value={explode} style="width:120px;" />
                    <button class="qbtn" onclick={() => (showExplodeLabels = !showExplodeLabels)}>{showExplodeLabels ? 'Hide Labels' : 'Labels'}</button>
                  </label>
                {:else if libRecent.length > 0}
                  Recent: {libRecent.slice(0, 3).map((k) => tx((SW.find((s) => s.kind === k) ?? SW[0]).name)).join(' · ')}
                {:else}
                  Interactive 3D preview synchronized with the Rust RGB engine.
                {/if}
              </p>
            </div>
            <div class="quick-nav">
              <button class="qbtn" onclick={() => (explode = explode > 0.05 ? 0 : 0.85)}>{explode > 0.05 ? 'Assemble' : 'Explode'}</button>
              <button class="qbtn" onclick={() => (showcaseMode = true)}>Showcase</button>
              <button class="qbtn" onclick={() => goto('perkey')}>Lighting</button>
              <button class="qbtn" onclick={() => goto('music')}>Music</button>
              <button class="qbtn" onclick={() => goto('library')}>Effects</button>
            </div>
          </div>
        </section>
      </main>
      <OverviewPanel
        {connected}
        engineMode={engine}
        {applied}
        stats={engineStats}
        activeAudioDevice={audioDevices.find((d) => d.id === audioConfig.device_id) ?? audioDevices.find((d) => d.is_default) ?? null}
        activeEffect={libEffect}
        favourites={libFavs}
        recent={libRecent}
        graphics={graphicsMode}
        {busy}
        onEffectChange={(next) => (libEffect = next)}
        onQuickMusic={() => { goto('music'); if (connected) startMusicLive(); }}
        onQuickEffect={(k) => { goto('library'); pickLibraryEffect(k); }}
        onEmergencyStop={stopLive}
        onGraphics={(g) => (graphicsMode = g)}
      />
    {:else if view === 'light'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D keys={geo.keys} bounds={geo.bounds} fx={draft} lock={!!lock} {pulse} graphics={graphicsMode} {previewFps} {reducedMotion} {bodyTheme} {glowIntensity} {exposure} {uiTheme} onThemeChange={(t) => (bodyTheme = t)} />
          {/if}
          {#if REACTIVE.has(draft.id)}
            <p class="pressnote"><KeyPressIcon />{t('light.pressNote')}</p>
          {/if}
          {#if !connected}
            <p class="empty">{t('light.plugIn')}</p>
          {:else if engine === 'live'}
            <p class="banner">{t('light.liveRunning')}</p>
          {/if}
        </div>
        <section class="strip" aria-label={t('light.stripAria')}>
          <div class="ov-foot" style="margin-bottom:10px;">
            <h2 style="margin:0;">{t('light.strip')}</h2>
            <div class="quick-nav">
              <button class="qbtn" onclick={() => goto('perkey')}>Per-Key</button>
              <button class="qbtn active" onclick={() => goto('light')}>Hardware</button>
              <button class="qbtn" onclick={() => goto('screen')}>Screen Sync</button>
            </div>
          </div>
          <div class="grid">
            {#each catalog as e (e.id)}
              <EffectTile info={e} effect={e.id === draft.id ? draft : (stored[e.id] ?? draft)} selected={e.id === draft.id} applied={applied?.id === e.id && engine !== 'live'} onpick={() => pick(e.id)} />
            {/each}
          </div>
        </section>
      </main>
      {#if info}
        <Inspector {info} {draft} {applied} {connected} {busy} {message} {failed} onchange={(e) => (draft = e)} onapply={apply} onrevert={() => applied && (draft = { ...applied })} />
      {/if}
    {:else if view === 'live'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D
              keys={geo.keys}
              bounds={geo.bounds}
              fx={draft}
              lock={!!lock}
              pulse={0}
              colours={liveColours}
              mask={painting || layer.keys.length ? layer.keys : null}
              onpaint={painting ? paintKey : null}
              graphics={graphicsMode}
              {previewFps}
              {reducedMotion}
              {bodyTheme}
              {glowIntensity}
              {exposure}
              {uiTheme}
              onThemeChange={(t) => (bodyTheme = t)}
            />
          {/if}
          {#if painting}
            <p class="banner">{t('live.paintBanner')} <button class="link" onclick={() => (painting = false)}>{t('live.done')}</button></p>
          {:else if visibleGroups.has('audio')}
            <p class="banner soft">{t('live.audioBanner')}</p>
          {:else if visibleGroups.has('react')}
            <p class="banner soft">{t('live.reactBanner')}</p>
          {/if}
        </div>
        <section class="strip" aria-label={t('live.stripAria')}>
          <div class="lib-head">
            <h2>Built-in Presets</h2>
            <div class="lib-cats" style="margin:0;">
              {#each ['All', 'Gaming', 'Productivity', 'Music', 'Ambient'] as cat}
                <button class="cat" class:on={presetCat === cat} onclick={() => (presetCat = cat as typeof presetCat)}>{cat}</button>
              {/each}
            </div>
          </div>
          <div class="quick-nav" style="margin-bottom:12px;">
            {#each BUILTIN_PRESETS.filter((p) => presetCat === 'All' || p.category === presetCat) as bp (bp.id)}
              <button class="qbtn" title={bp.description} onclick={() => setScene(structuredClone(bp.scene))}>{bp.name}</button>
            {/each}
          </div>
          <div class="groups">
            {#each GROUPS as g}
              <div class="group">
                <h2>{tx(g.name)}</h2>
                <div class="swgrid">
                  {#each SW.filter((s) => s.group === g.id) as s (s.kind)}
                    <button class="swtile" class:selected={s.kind === layer.effect.kind} aria-pressed={s.kind === layer.effect.kind} onclick={() => pickEffect(s.kind)}>
                      <span class="thumb" style:background={s.thumb}></span>
                      <span class="name">{tx(s.name)}</span>
                    </button>
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        </section>
      </main>
      <LayerPanel
        {scene}
        selected={sel}
        {sceneName}
        {saved}
        {painting}
        live={engine === 'live'}
        {connected}
        {busy}
        {message}
        {failed}
        onscene={setScene}
        onselect={(i) => (sel = i)}
        onpainting={(on) => (painting = on)}
        onadd={addLayer}
        onsave={saveScene}
        onload={loadScene}
        ondelete={deleteScene}
        onstart={startLive}
        onstop={stopLive}
      />
    {:else if view === 'library'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D
              keys={geo.keys}
              bounds={geo.bounds}
              fx={draft}
              lock={!!lock}
              pulse={0}
              colours={liveColours}
              graphics={graphicsMode}
              {previewFps}
              {reducedMotion}
              {bodyTheme}
              {glowIntensity}
              {exposure}
              {uiTheme}
              onThemeChange={(t) => (bodyTheme = t)}
            />
          {/if}
        </div>
        <section class="strip" aria-label="Animation Library">
          <div class="lib-head">
            <div style="display:flex;align-items:center;gap:12px;">
              <h2 style="margin:0;">Animation Library ({libSorted.length})</h2>
              <div class="quick-nav">
                <button class="qbtn active" onclick={() => goto('library')}>Library</button>
                <button class="qbtn" onclick={() => goto('creator')}>Custom Effects</button>
              </div>
            </div>
            <div class="quick-nav">
              <select class="lib-sort" bind:value={libSort} aria-label="Sort animations">
                <option value="default">Default Order</option>
                <option value="name">Name (A–Z)</option>
                <option value="category">Category</option>
              </select>
              <button class="qbtn" class:active={libViewMode === 'grid'} onclick={() => (libViewMode = 'grid')}>Grid</button>
              <button class="qbtn" class:active={libViewMode === 'list'} onclick={() => (libViewMode = 'list')}>List</button>
              <input class="lib-search" type="search" placeholder="Search 50+ effects…" bind:value={libSearch} />
            </div>
          </div>
          <div class="lib-cats">
            <button class="cat" class:on={libCat === 'all'} onclick={() => (libCat = 'all')}>All</button>
            <button class="cat" class:on={libCat === 'fav'} onclick={() => (libCat = 'fav')}>★ Favourites ({libFavs.length})</button>
            {#each LIBRARY_CATEGORIES as c (c.id)}
              <button class="cat" class:on={libCat === c.id} onclick={() => (libCat = c.id)}>{tx(c.name)}</button>
            {/each}
          </div>
          <div class="groups">
            <div class={libViewMode === 'grid' ? 'swgrid' : 'swlist'}>
              {#each libSorted as s (s.kind)}
                <button
                  class="swtile"
                  class:list={libViewMode === 'list'}
                  class:selected={s.kind === libEffect.kind}
                  onmouseenter={() => (hoveredLibKind = s.kind)}
                  onmouseleave={() => (hoveredLibKind = null)}
                  onclick={() => pickLibraryEffect(s.kind)}
                >
                  <SwPreviewThumb kind={s.kind} fallbackThumb={s.thumb} active={hoveredLibKind === s.kind || s.kind === libEffect.kind} />
                  <span class="name">{libFavs.includes(s.kind) ? '★ ' : ''}{tx(s.name)}</span>
                </button>
              {/each}
            </div>
          </div>
        </section>
      </main>
      <AnimationLibrary
        effect={libEffect}
        favourites={libFavs}
        recent={libRecent}
        stats={engineStats}
        live={engine === 'live'}
        {connected}
        {busy}
        {message}
        {failed}
        onEffect={(next) => (libEffect = next)}
        onToggleFav={toggleLibFav}
        onRandom={randomLibEffect}
        onReset={resetLibEffect}
        onStart={startLibraryLive}
        onStop={stopLive}
      />
    {:else if view === 'creator'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D
              keys={geo.keys}
              bounds={geo.bounds}
              fx={draft}
              lock={!!lock}
              pulse={0}
              colours={liveColours}
              mask={creatorSelected.length ? creatorSelected : null}
              onkeyaction={handleCreatorStageKey}
              graphics={graphicsMode}
              {previewFps}
              {reducedMotion}
              {bodyTheme}
              {glowIntensity}
              {exposure}
              {uiTheme}
              onThemeChange={(t) => (bodyTheme = t)}
            />
          {/if}
          <p class="banner soft">Click or drag keys to select targets for a track · Double-click any timeline lane to add a keyframe</p>
        </div>
        <section class="strip">
          <div class="ov-foot">
            <h2 style="margin:0;">Animation Creator · {creatorClip.tracks.length} tracks · {creatorClip.duration.toFixed(1)}s</h2>
            <div class="quick-nav">
              <button class="qbtn" onclick={() => goto('library')}>Library</button>
              <button class="qbtn active" onclick={() => goto('creator')}>Custom Effects</button>
            </div>
          </div>
        </section>
      </main>
      <AnimationCreator
        clip={creatorClip}
        masterBrightness={creatorMasterBri}
        playing={creatorPlaying}
        scrubTime={creatorScrub}
        selectedKeys={creatorSelected}
        projects={creatorProjects}
        canUndo={creatorHistory.length > 0}
        canRedo={creatorRedo.length > 0}
        live={engine === 'live'}
        {connected}
        {busy}
        {message}
        {failed}
        onClip={setCreatorClip}
        onMasterBrightness={(b) => (creatorMasterBri = b)}
        onPlayToggle={() => {
          creatorPlaying = !creatorPlaying;
          api.setTimelineScrub(creatorPlaying ? null : creatorScrub).catch(() => {});
        }}
        onStopScrub={() => {
          creatorPlaying = false;
          creatorScrub = 0;
          api.setTimelineScrub(0).catch(() => {});
        }}
        onScrub={(t) => {
          creatorPlaying = false;
          creatorScrub = t;
          api.setTimelineScrub(t).catch(() => {});
        }}
        onUndo={undoCreator}
        onRedo={redoCreator}
        onSaveProject={saveCreatorProject}
        onLoadProject={(p) => setCreatorClip(structuredClone(p.clip), true)}
        onDeleteProject={deleteCreatorProject}
        onStartLive={startCreatorLive}
        onStopLive={stopLive}
      />
    {:else if view === 'music'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D
              keys={geo.keys}
              bounds={geo.bounds}
              fx={draft}
              lock={!!lock}
              pulse={0}
              colours={liveColours}
              graphics={graphicsMode}
              {previewFps}
              {reducedMotion}
              {bodyTheme}
              {glowIntensity}
              {exposure}
              {uiTheme}
              onThemeChange={(t) => (bodyTheme = t)}
            />
          {/if}
          <p class="banner soft">{t('live.audioBanner')}</p>
        </div>
        <section class="strip" aria-label="Music effects">
          <div class="lib-head">
            <h2>Music Studio · {SW.filter((s) => s.group === 'audio').length} reactive effects</h2>
            <input class="lib-search" type="search" placeholder="Search music effects..." bind:value={musicSearch} />
          </div>
          <div class="groups">
            <div class="swgrid">
              {#each SW.filter((s) => s.group === 'audio' && (!musicSearch.trim() || tx(s.name).toLowerCase().includes(musicSearch.trim().toLowerCase()))) as s (s.kind)}
                <button
                  class="swtile"
                  class:selected={s.kind === musicEffect.kind}
                  onmouseenter={() => (hoveredMusicKind = s.kind)}
                  onmouseleave={() => (hoveredMusicKind = null)}
                  onclick={() => {
                    musicEffect = { ...musicEffect, kind: s.kind };
                    if (engine !== 'live' && connected && !busy) startMusicLive();
                  }}
                >
                  <SwPreviewThumb
                    kind={s.kind}
                    fallbackThumb={s.thumb}
                    active={hoveredMusicKind === s.kind || s.kind === musicEffect.kind}
                  />
                  <span class="name">{tx(s.name)}</span>
                </button>
              {/each}
            </div>
          </div>
        </section>
      </main>
      <MusicStudio
        devices={audioDevices}
        config={audioConfig}
        levels={audioLevels}
        effect={musicEffect}
        live={engine === 'live'}
        {connected}
        {busy}
        {message}
        {failed}
        onRefreshDevices={refreshAudioDevices}
        onConfig={updateAudioConfig}
        onEffect={(next) => (musicEffect = next)}
        onStart={startMusicLive}
        onStop={stopLive}
      />
    {:else if view === 'perkey'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D
              keys={geo.keys}
              bounds={geo.bounds}
              fx={draft}
              lock={!!lock}
              pulse={0}
              colours={liveColours}
              mask={seqTestActive && geo && geo.keys[seqTestIndex] ? [geo.keys[seqTestIndex].id] : perkeySelected.length ? perkeySelected : null}
              onkeyaction={handlePerkeyAction}
              graphics={graphicsMode}
              {previewFps}
              {reducedMotion}
              {bodyTheme}
              {glowIntensity}
              {exposure}
              {uiTheme}
              onThemeChange={(t) => (bodyTheme = t)}
            />
          {/if}
          <p class="banner soft">
            {perkeyTool === 'select' ? 'Click or drag keys to select (Ctrl+click to toggle)' : perkeyTool === 'brush' ? 'Click or drag keys to paint RGB' : perkeyTool === 'eraser' ? 'Click or drag keys to erase' : 'Click a lit key to pick its colour'}
          </p>
        </div>
        <section class="strip">
          <div class="ov-foot">
            <div style="display:flex;align-items:center;gap:12px;">
              <h2 style="margin:0;">Per-Key Studio · {geo ? `${geo.keys.length} keys (${layoutId.toUpperCase()})` : ''}</h2>
              <div class="quick-nav">
                <button class="qbtn active" onclick={() => goto('perkey')}>Per-Key</button>
                <button class="qbtn" onclick={() => goto('light')}>Hardware</button>
                <button class="qbtn" onclick={() => goto('screen')}>Screen Sync</button>
              </div>
            </div>
            <div class="quick-nav">
              {#if seqTestActive && geo}
                {@const curKey = geo.keys[seqTestIndex]}
                {@const ledIdx = curKey ? K617_ANSI_BY_ID[curKey.id]?.ledIndex : undefined}
                <span class="mono" style="font-size:11.5px;color:var(--text-secondary);align-self:center;margin-right:4px;">
                  {seqTestIndex + 1}/{geo.keys.length} · {curKey?.id ?? ''} (LED #{ledIdx ?? '—'})
                </span>
                <button class="qbtn" onclick={() => applySeqKey(seqTestIndex - 1)}>Prev</button>
                <button class="qbtn" onclick={() => applySeqKey(seqTestIndex + 1)}>Next</button>
                <button class="qbtn" onclick={() => { stopSeqTest(true); showToast('LED mapping confirmed', 'ok'); }}>Confirm</button>
                <button class="qbtn" onclick={() => stopSeqTest(true)}>Cancel</button>
              {:else}
                <button class="qbtn" onclick={startSeqTest}>Sequential LED Test</button>
              {/if}
            </div>
          </div>
        </section>
      </main>
      {#if geo}
        <PerKeyEditor
          keys={geo.keys}
          keyColors={perkeyColors}
          selectedKeys={perkeySelected}
          tool={perkeyTool}
          masterBrightness={perkeyMasterBri}
          live={engine === 'live'}
          {connected}
          {busy}
          {message}
          {failed}
          presets={perkeyPresets}
          zones={perkeyZones}
          canUndo={perkeyHistory.length > 0}
          canRedo={perkeyRedo.length > 0}
          {brushRgb}
          {brushBri}
          onTool={(t) => (perkeyTool = t)}
          onSelect={(ids) => (perkeySelected = ids)}
          onColors={setPerkeyColors}
          onMasterBrightness={(b) => (perkeyMasterBri = b)}
          onUndo={undoPerkey}
          onRedo={redoPerkey}
          onSavePreset={savePerkeyPreset}
          onLoadPreset={loadPerkeyPreset}
          onDeletePreset={deletePerkeyPreset}
          onSaveZones={savePerkeyZones}
          onStart={startPerkeyLive}
          onStop={stopLive}
          onBrushChange={(rgb, bri) => { brushRgb = rgb; brushBri = bri; }}
        />
      {/if}
    {:else if view === 'screen'}
      <main class="main">
        <div class="stage">
          {#if geo}
            <Keyboard3D keys={geo.keys} bounds={geo.bounds} fx={draft} lock={!!lock} pulse={0} colours={liveColours} graphics={graphicsMode} {previewFps} {reducedMotion} {bodyTheme} {glowIntensity} {exposure} {uiTheme} onThemeChange={(t) => (bodyTheme = t)} />
          {/if}
          <p class="banner soft">Screen Sync captures a 16×6 colour grid from your primary display only while active (never saved or uploaded).</p>
        </div>
        <section class="strip">
          <div class="ov-foot" style="margin-bottom:8px;">
            <h2 style="margin:0;">Screen Synchronization</h2>
            <div class="quick-nav">
              <button class="qbtn" onclick={() => goto('perkey')}>Per-Key</button>
              <button class="qbtn" onclick={() => goto('light')}>Hardware</button>
              <button class="qbtn active" onclick={() => goto('screen')}>Screen Sync</button>
            </div>
          </div>
          <p class="hint">Ambient lighting samples screen edges in real time and maps colours onto the 61-key layout.</p>
        </section>
      </main>
      <aside class="panel" style="display:flex;flex-direction:column;gap:14px;padding:16px;background:var(--bg-panel);border-left:1px solid var(--border);overflow-y:auto;">
        <h3 style="margin:0;font-size:12px;color:var(--text-secondary);font-weight:600;">Screen Sync Controls</h3>
        <label style="display:grid;gap:4px;font-size:12px;color:var(--text-secondary);">
          <span>Display Monitor</span>
          <select
            style="height:30px;padding:0 8px;border-radius:var(--r-sm);border:1px solid var(--border);background:var(--bg-main);color:var(--text);font-size:12px;"
            value={screenCfg.monitor_index}
            onchange={(e) => {
              screenCfg = { ...screenCfg, monitor_index: +(e.target as HTMLSelectElement).value };
              api.setScreenConfig(screenCfg);
            }}
          >
            {#if monitors.length === 0}
              <option value={0}>Primary Display</option>
            {:else}
              {#each monitors as m (m.index)}
                <option value={m.index}>{m.name} ({m.width}×{m.height}){m.primary ? ' · Primary' : ''}</option>
              {/each}
            {/if}
          </select>
        </label>
        <label style="display:grid;gap:4px;font-size:12px;color:var(--text-secondary);">
          <span>Capture Region</span>
          <select
            style="height:30px;padding:0 8px;border-radius:var(--r-sm);border:1px solid var(--border);background:var(--bg-main);color:var(--text);font-size:12px;"
            value={screenCfg.region}
            onchange={(e) => {
              screenCfg = { ...screenCfg, region: (e.target as HTMLSelectElement).value };
              api.setScreenConfig(screenCfg);
            }}
          >
            <option value="full">Full Screen</option>
            <option value="top">Top Half</option>
            <option value="bottom">Bottom Half</option>
            <option value="left">Left Half</option>
            <option value="right">Right Half</option>
            <option value="center">Center Focus</option>
          </select>
        </label>
        <label style="display:grid;gap:6px;font-size:12px;color:var(--text-secondary);">
          <span style="display:flex;justify-content:space-between;"><span>Brightness</span><b class="num" style="color:var(--text);">{Math.round(screenBri * 100)}%</b></span>
          <input type="range" min="0.05" max="1" step="0.05" bind:value={screenBri} />
        </label>
        <label style="display:grid;gap:6px;font-size:12px;color:var(--text-secondary);">
          <span style="display:flex;justify-content:space-between;"><span>Smoothing Speed</span><b class="num" style="color:var(--text);">{screenSpeed.toFixed(2)}×</b></span>
          <input type="range" min="0.2" max="3" step="0.1" bind:value={screenSpeed} />
        </label>
        <label style="display:grid;gap:6px;font-size:12px;color:var(--text-secondary);">
          <span style="display:flex;justify-content:space-between;"><span>Saturation</span><b class="num" style="color:var(--text);">{screenCfg.saturation.toFixed(1)}×</b></span>
          <input type="range" min="0.8" max="2.4" step="0.1" value={screenCfg.saturation} oninput={(e) => { screenCfg = { ...screenCfg, saturation: +(e.target as HTMLInputElement).value }; api.setScreenConfig(screenCfg); }} />
        </label>
        <label style="display:flex;align-items:center;gap:8px;font-size:12px;color:var(--text);cursor:pointer;">
          <input type="checkbox" checked={screenCfg.black_bar_detection} onchange={(e) => { screenCfg = { ...screenCfg, black_bar_detection: (e.target as HTMLInputElement).checked }; api.setScreenConfig(screenCfg); }} />
          <span>Black-Bar Detection</span>
        </label>
        <div style="display:flex;gap:4px;">
          {#each [15, 30, 60] as fps}
            <button class="qbtn" class:active={screenCfg.capture_fps === fps} onclick={() => { screenCfg = { ...screenCfg, capture_fps: fps }; api.setScreenConfig(screenCfg); }}>{fps} FPS</button>
          {/each}
        </div>
        <div style="margin-top:auto;display:flex;gap:8px;">
          <button
            style="flex:1;height:32px;padding:0 12px;border-radius:var(--r-md);border:1px solid var(--accent);background:var(--accent);color:var(--accent-fg);font-size:12.5px;font-weight:500;cursor:pointer;"
            disabled={!connected || busy}
            onclick={async () => {
              busy = true;
              try { await api.engineStart(screenScene()); engine = 'live'; }
              catch (e) { say(errText(e), true); }
              finally { busy = false; }
            }}
          >{engine === 'live' ? 'Screen Sync Active' : 'Enable Screen Sync'}</button>
          {#if engine === 'live'}
            <button style="height:32px;padding:0 12px;border-radius:var(--r-md);border:1px solid var(--border);background:var(--bg-elevated);color:var(--text);font-size:12.5px;font-weight:500;cursor:pointer;" onclick={stopLive}>Stop</button>
          {/if}
        </div>
      </aside>
    {:else if view === 'diagnostics'}
      <main class="settings">
        <h2>Diagnostics &amp; Hardware Telemetry</h2>
        <section>
          <h3>Connection &amp; Engine Counters</h3>
          <p class="hint">Measured local USB HID, WebGL preview, and Windows system telemetry. Zero keystrokes or screen pixels are logged.</p>
          <div class="choices" style="margin-bottom:12px;">
            <button onclick={() => { refreshDiagnostics(); showToast('Telemetry refreshed', 'ok'); }}>Refresh Telemetry</button>
            <button onclick={() => { exportDiagnosticReport(); showToast('Diagnostic JSON exported', 'ok'); }}>Export Diagnostic JSON</button>
            <button onclick={() => { goto('perkey'); if (geo) setPerkeyColors(Object.fromEntries(geo.keys.map((k) => [k.id, [255, 0, 0, 64]])), false); showToast('Red channel test (25%)'); }}>Test Red (25%)</button>
            <button onclick={() => { goto('perkey'); if (geo) setPerkeyColors(Object.fromEntries(geo.keys.map((k) => [k.id, [0, 255, 0, 64]])), false); showToast('Green channel test (25%)'); }}>Test Green (25%)</button>
            <button onclick={() => { goto('perkey'); if (geo) setPerkeyColors(Object.fromEntries(geo.keys.map((k) => [k.id, [0, 0, 255, 64]])), false); showToast('Blue channel test (25%)'); }}>Test Blue (25%)</button>
          </div>
          <div class="mono" style="display:grid;grid-template-columns:repeat(3,1fr);gap:10px;font-size:12px;padding:14px;border-radius:var(--r-md);background:var(--bg-panel);border:1px solid var(--border);">
            <div><span style="color:var(--text-muted);">Device</span><br><b>Redragon K617 Fizz ({geo?.keys.length ?? 61} keys)</b></div>
            <div><span style="color:var(--text-muted);">USB ID</span><br><b>VID_258A · PID_0049</b></div>
            <div><span style="color:var(--text-muted);">Engine State</span><br><b>{connected ? engine.toUpperCase() : 'OFFLINE'}</b></div>
            <div><span style="color:var(--text-muted);">Render / HID</span><br><b>{engineStats.fps.toFixed(0)} FPS · {engineStats.hid_ms.toFixed(1)} ms</b></div>
            <div><span style="color:var(--text-muted);">Frame Processing</span><br><b>{engineStats.frame_ms.toFixed(2)} ms</b></div>
            <div><span style="color:var(--text-muted);">Sent / Skipped</span><br><b>{engineStats.frames_sent} / {engineStats.frames_skipped}</b></div>
            <div><span style="color:var(--text-muted);">CPU / RAM</span><br><b>{sysTel ? `${sysTel.cpu_pct.toFixed(1)}% / ${sysTel.ram_pct.toFixed(0)}%` : 'Click Refresh'}</b></div>
            <div><span style="color:var(--text-muted);">GPU / Temp</span><br><b>{sysTel?.gpu_pct != null ? `${sysTel.gpu_pct.toFixed(0)}% · ${sysTel.gpu_temp_c?.toFixed(0) ?? '—'}°C` : 'Unavailable'}</b></div>
            <div><span style="color:var(--text-muted);">Battery / Caps</span><br><b>{sysTel?.battery_pct != null ? `${sysTel.battery_pct}%${sysTel.ac_online ? ' (AC)' : ''}` : 'N/A'} · {sysTel?.caps_lock ? 'CAPS' : 'caps'}</b></div>
          </div>
        </section>
      </main>
    {:else}
      <main class="settings">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;margin-bottom:16px;">
          <h2 style="margin:0;">{t('set.title')}</h2>
          <div class="choices">
            {#each [['general', 'General'], ['appearance', 'Appearance'], ['device', 'Device'], ['performance', 'Performance'], ['accessibility', 'Accessibility'], ['advanced', 'Advanced'], ['about', 'About']] as [tid, tlbl]}
              <button class:on={settingsTab === tid} onclick={() => { settingsTab = tid as typeof settingsTab; if (tid === 'advanced') refreshDiagnostics(); }}>{tlbl}</button>
            {/each}
          </div>
        </div>

        {#if settingsTab === 'general'}
          <section>
            <h3>{t('set.language')}</h3>
            <div class="choices">
              {#each LANGS as l (l.id)}
                <button class:on={i18n.lang === l.id} lang={l.id} onclick={() => setLang(l.id)}>{l.name}</button>
              {/each}
            </div>
          </section>
          <section>
            <h3>{t('set.startup')}</h3>
            <p class="hint">{t('set.autostartHint')}</p>
            <button class="toggle" class:on={autostart} role="switch" aria-checked={autostart} onclick={toggleAutostart}>
              <span class="track" aria-hidden="true"></span>{t('set.autostart')}
            </button>
          </section>
        {:else if settingsTab === 'appearance'}
          <section>
            <h3>Interface Theme</h3>
            <p class="hint">Choose Graphite (default), Midnight (OLED black), or Porcelain (warm-white light).</p>
            <div class="choices">
              <button class:on={uiTheme === 'graphite'} onclick={() => { uiTheme = 'graphite'; showToast('Theme: Graphite'); }}>Graphite</button>
              <button class:on={uiTheme === 'midnight'} onclick={() => { uiTheme = 'midnight'; showToast('Theme: Midnight'); }}>Midnight</button>
              <button class:on={uiTheme === 'porcelain'} onclick={() => { uiTheme = 'porcelain'; showToast('Theme: Porcelain'); }}>Porcelain</button>
            </div>
          </section>
          <section>
            <h3>Keyboard Body &amp; Material</h3>
            <p class="hint">Select the physical Redragon K617 Fizz finish and studio backdrop.</p>
            <div class="choices">
              {#each [['black', 'Black'], ['grey', 'Grey'], ['white', 'White'], ['red_inner', 'Red Inner'], ['custom', 'Custom']] as [th, lbl]}
                <button class:on={bodyTheme === th} onclick={() => (bodyTheme = th as BodyTheme)}>{lbl}</button>
              {/each}
              <input type="color" bind:value={customBodyColor} oninput={() => (bodyTheme = 'custom')} title="Custom body colour" />
            </div>
            <div class="choices" style="margin-top:10px;">
              {#each [['theme', 'Match Theme'], ['obsidian', 'Obsidian'], ['slate', 'Slate'], ['porcelain', 'Porcelain']] as [bg, lbl]}
                <button class:on={studioBg === bg} onclick={() => (studioBg = bg as 'theme' | 'obsidian' | 'slate' | 'porcelain')}>{lbl}</button>
              {/each}
            </div>
          </section>
        {:else if settingsTab === 'device'}
          <section>
            <h3>{t('set.layout')}</h3>
            <p class="hint">{t('set.layoutHint')}</p>
            <div class="choices">
              {#each layouts as l (l.id)}
                <button class:on={layoutId === l.id} onclick={() => (layoutId = l.id)}>{LAYOUT_NAMES[l.id] ? tx(LAYOUT_NAMES[l.id]) : l.name}</button>
              {/each}
            </div>
          </section>
          <section>
            <h3>Hardware Controls &amp; Safety</h3>
            <p class="hint">USB VID_258A · PID_0049 · Volatile RGB streaming only (never flashes firmware).</p>
            <div class="choices">
              <button onclick={() => goto('light')}>Open Hardware Presets</button>
              <button onclick={() => stopLive()}>Emergency Stop &amp; Restore</button>
            </div>
          </section>
        {:else if settingsTab === 'performance'}
          <section>
            <h3>Graphics &amp; Performance</h3>
            <p class="hint">Eco uses lightweight 2D rendering. Balanced, Ultra, and Cinematic use interactive Three.js 3D rendering.</p>
            <div class="choices">
              <button class:on={graphicsMode === 'eco'} onclick={() => (graphicsMode = 'eco')}>Eco (2D)</button>
              <button class:on={graphicsMode === 'balanced'} onclick={() => (graphicsMode = 'balanced')}>Balanced</button>
              <button class:on={graphicsMode === 'ultra'} onclick={() => (graphicsMode = 'ultra')}>Ultra</button>
              <button class:on={graphicsMode === 'cinematic'} onclick={() => (graphicsMode = 'cinematic')}>Cinematic</button>
            </div>
            <div class="choices" style="margin-top:10px;">
              <button class:on={previewFps === 30} onclick={() => (previewFps = 30)}>30 FPS Preview</button>
              <button class:on={previewFps === 60} onclick={() => (previewFps = 60)}>60 FPS Preview</button>
              <button class:on={previewFps === 120} onclick={() => (previewFps = 120)}>120 FPS Preview</button>
              <button class:on={chassisUnderglow} onclick={() => (chassisUnderglow = !chassisUnderglow)}>Preview Underglow</button>
            </div>
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:16px;margin-top:14px;align-items:end;">
              <label style="display:grid;gap:4px;font-size:12px;color:var(--muted);">
                <span>3D Glow Intensity <b>{glowIntensity.toFixed(2)}×</b></span>
                <input type="range" min="0.3" max="2" step="0.05" bind:value={glowIntensity} />
              </label>
              <label style="display:grid;gap:4px;font-size:12px;color:var(--muted);">
                <span>3D Exposure <b>{exposure.toFixed(2)}</b></span>
                <input type="range" min="0.6" max="1.6" step="0.05" bind:value={exposure} />
              </label>
            </div>
          </section>
        {:else if settingsTab === 'accessibility'}
          <section>
            <h3>Motion, Startup &amp; Transitions</h3>
            <p class="hint">Configure startup sequence, pointer parallax, click ripples, reduced motion, and preview-only RGB transitions.</p>
            <div class="choices">
              <button class:on={startupMode === 'cinematic'} onclick={() => (startupMode = 'cinematic')}>Cinematic Startup</button>
              <button class:on={startupMode === 'quick'} onclick={() => (startupMode = 'quick')}>Quick Startup</button>
              <button class:on={startupMode === 'off'} onclick={() => (startupMode = 'off')}>Skip Startup</button>
              <button onclick={replayStartup}>Replay Intro</button>
            </div>
            <div class="choices" style="margin-top:10px;">
              <button class:on={reducedMotion} onclick={() => (reducedMotion = !reducedMotion)}>Reduced Motion</button>
              <button class:on={interfaceMotion} onclick={() => (interfaceMotion = !interfaceMotion)}>Interface Motion</button>
              <button class:on={parallax} onclick={() => (parallax = !parallax)}>Pointer Parallax</button>
              <button class:on={reactiveRipple} onclick={() => (reactiveRipple = !reactiveRipple)}>Click Ripple</button>
            </div>
            <div class="choices" style="margin-top:10px;">
              {#each [['crossfade', 'Crossfade'], ['wipe', 'Wipe'], ['center', 'Centre-Out'], ['ignition', 'Ignition'], ['dissolve', 'Dissolve'], ['sequential', 'Sequential']] as [m, lbl]}
                <button class:on={rgbTransition === m} onclick={() => (rgbTransition = m as RgbTransitionMode)}>{lbl}</button>
              {/each}
            </div>
            <label style="display:grid;gap:4px;font-size:12px;color:var(--muted);margin-top:12px;max-width:320px;">
              <span>Transition Duration <b>{rgbTransitionMs} ms</b></span>
              <input type="range" min="120" max="600" step="20" bind:value={rgbTransitionMs} />
            </label>
          </section>
        {:else if settingsTab === 'advanced'}
          <section>
            <h3>Diagnostics &amp; Hardware Telemetry</h3>
            <p class="hint">Measured local USB HID, WebGL preview, and Windows system telemetry. Zero keystrokes or screen pixels are logged.</p>
            <div class="choices" style="margin-bottom:12px;">
              <button onclick={() => { refreshDiagnostics(); showToast('Telemetry refreshed', 'ok'); }}>Refresh Telemetry</button>
              <button onclick={() => { exportDiagnosticReport(); showToast('Diagnostic JSON exported', 'ok'); }}>Export Diagnostic JSON</button>
              <button onclick={() => { goto('perkey'); if (geo) setPerkeyColors(Object.fromEntries(geo.keys.map((k) => [k.id, [255, 0, 0, 64]])), false); showToast('Red channel test (25%)'); }}>Test Red (25%)</button>
              <button onclick={() => { goto('perkey'); if (geo) setPerkeyColors(Object.fromEntries(geo.keys.map((k) => [k.id, [0, 255, 0, 64]])), false); showToast('Green channel test (25%)'); }}>Test Green (25%)</button>
              <button onclick={() => { goto('perkey'); if (geo) setPerkeyColors(Object.fromEntries(geo.keys.map((k) => [k.id, [0, 0, 255, 64]])), false); showToast('Blue channel test (25%)'); }}>Test Blue (25%)</button>
            </div>
            <div class="mono" style="display:grid;grid-template-columns:repeat(3,1fr);gap:10px;font-size:12px;padding:14px;border-radius:var(--r-md);background:var(--bg-panel);border:1px solid var(--border);">
              <div><span style="color:var(--text-muted);">Device</span><br><b>Redragon K617 Fizz ({geo?.keys.length ?? 61} keys)</b></div>
              <div><span style="color:var(--text-muted);">USB ID</span><br><b>VID_258A · PID_0049</b></div>
              <div><span style="color:var(--text-muted);">Engine State</span><br><b>{connected ? engine.toUpperCase() : 'OFFLINE'}</b></div>
              <div><span style="color:var(--text-muted);">Render / HID</span><br><b>{engineStats.fps.toFixed(0)} FPS · {engineStats.hid_ms.toFixed(1)} ms</b></div>
              <div><span style="color:var(--text-muted);">Frame Processing</span><br><b>{engineStats.frame_ms.toFixed(2)} ms</b></div>
              <div><span style="color:var(--text-muted);">Sent / Skipped</span><br><b>{engineStats.frames_sent} / {engineStats.frames_skipped}</b></div>
              <div><span style="color:var(--text-muted);">CPU / RAM</span><br><b>{sysTel ? `${sysTel.cpu_pct.toFixed(1)}% / ${sysTel.ram_pct.toFixed(0)}%` : 'Click Refresh'}</b></div>
              <div><span style="color:var(--text-muted);">GPU / Temp</span><br><b>{sysTel?.gpu_pct != null ? `${sysTel.gpu_pct.toFixed(0)}% · ${sysTel.gpu_temp_c?.toFixed(0) ?? '—'}°C` : 'Unavailable'}</b></div>
              <div><span style="color:var(--text-muted);">Battery / Caps</span><br><b>{sysTel?.battery_pct != null ? `${sysTel.battery_pct}%${sysTel.ac_online ? ' (AC)' : ''}` : 'N/A'} · {sysTel?.caps_lock ? 'CAPS' : 'caps'}</b></div>
            </div>
          </section>
        {:else}
          <section>
            <h3>About &amp; Disclaimer</h3>
            <p class="hint" style="margin-bottom:6px;"><strong>K617 Studio</strong> — Advanced RGB Control (v1.0.2). Unofficial, independently developed RGB control application; not affiliated with or endorsed by Redragon.</p>
            <p class="hint" style="margin:0;">Open-source under GPL-3.0-or-later. Based on upstream Prizma by Mert Demirdöven (github.com/Guidin9/prizma).</p>
          </section>
        {/if}
      </main>
    {/if}
  </div>
  <Toast message={toastMsg} kind={toastKind} />
  <ControlDock
    {connected}
    live={engine === 'live'}
    effectName={activeDockName}
    speed={activeDockSpeed}
    brightness={activeDockBrightness}
    isFav={libFavs.includes(libEffect.kind)}
    {busy}
    onPlayPause={toggleDockPlayback}
    onPrev={() => stepLibEffect(-1)}
    onNext={() => stepLibEffect(1)}
    onSpeed={setDockSpeed}
    onBrightness={setDockBrightness}
    onMusicToggle={() => { goto('music'); if (connected && engine !== 'live') startMusicLive(); }}
    onFavToggle={() => toggleLibFav(libEffect.kind)}
  />
</div>

<style>
  .app { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; height: 100vh; overflow: hidden; }
  .app.no-motion * { transition-duration: 0ms !important; }
  .app.showcase .body { grid-template-columns: minmax(0, 1fr) !important; }
  .app.showcase .rail,
  .app.showcase .strip,
  .app.showcase :global(aside),
  .app.showcase :global(.dock) { display: none !important; }
  .body { display: grid; grid-template-columns: 78px minmax(0, 1fr) 340px; min-height: 0; overflow: hidden; transition: grid-template-columns var(--ease); }
  .body.collapsed { grid-template-columns: 52px minmax(0, 1fr) 340px; }
  .body.no-inspector { grid-template-columns: 78px minmax(0, 1fr); }
  .body.collapsed.no-inspector { grid-template-columns: 52px minmax(0, 1fr); }
  .body.no-inspector > :global(aside) { display: none; }
  .collapse-btn { padding: 6px 0 !important; color: var(--text-muted) !important; margin-bottom: 2px; }
  .rail-sep { height: 1px; background: var(--border); margin: 6px 8px; }
  .rail { display: flex; flex-direction: column; gap: 4px; padding: 8px 6px; border-right: 1px solid var(--border); overflow-y: auto; background: var(--bg-sidebar); z-index: 2; }
  .rail button { position: relative; display: grid; justify-items: center; gap: 3px; padding: 8px 0; border: none; border-radius: var(--r-md); background: transparent; color: var(--text-muted); font-size: 11px; font-weight: 500; cursor: pointer; transition: background var(--ease), color var(--ease); }
  .rail button:hover { color: var(--text); background: var(--bg-elevated); }
  .rail button.on { color: var(--text); background: var(--bg-elevated); box-shadow: inset 2px 0 0 var(--accent); }
  .livedot { position: absolute; top: 6px; right: 12px; width: 6px; height: 6px; border-radius: 50%; background: var(--ok); }
  .main { display: grid; grid-template-rows: minmax(0, 1fr) auto; min-height: 0; min-width: 0; overflow: hidden; }
  .stage { position: relative; min-height: 220px; min-width: 0; overflow: hidden; }
  .body > :global(aside) { min-height: 0; z-index: 2; position: relative; }
  .empty, .banner { position: absolute; left: 50%; transform: translateX(-50%); bottom: 16px; margin: 0; text-align: center; color: var(--text-secondary); }
  .banner { padding: 6px 12px; border-radius: var(--r-md); background: var(--bg-panel); border: 1px solid var(--border); color: var(--text); font-size: 12px; white-space: nowrap; }
  .pressnote { position: absolute; top: 12px; left: 16px; margin: 0; display: inline-flex; align-items: center; gap: 6px; padding: 5px 10px; border-radius: var(--r-md); background: var(--bg-panel); border: 1px solid var(--border); color: var(--text); font-size: 12px; font-weight: 500; }
  .banner .link { margin-left: 8px; padding: 0; border: none; background: none; color: var(--ok); font: inherit; font-weight: 600; cursor: pointer; }
  .banner.soft { background: transparent; border-color: transparent; color: var(--text-muted); }
  .strip { padding: 16px 24px; border-top: 1px solid var(--border); background: var(--bg-panel); }
  .strip h2, .settings h2 { margin: 0 0 12px; font-weight: 600; font-size: 15px; color: var(--text); }
  .settings h2 { font-size: 20px; margin-bottom: 16px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(136px, 1fr)); gap: 8px; max-height: 236px; overflow-y: auto; padding: 2px; }
  .groups { display: grid; gap: 16px; max-height: 260px; overflow-y: auto; padding: 2px; }
  .group h2 { font-size: 13px; margin-bottom: 8px; }
  .swgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 8px; }
  .swlist { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 6px; }
  .swtile { position: relative; display: grid; gap: 8px; padding: 10px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg-main); text-align: left; cursor: pointer; transition: border-color var(--ease), background var(--ease); }
  .swtile.list { grid-template-columns: 72px 1fr; align-items: center; padding: 6px 10px; }
  .swtile.list :global(canvas) { height: 22px !important; }
  .lib-sort { height: 28px; padding: 0 8px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-main); color: var(--text); font-size: 12px; }
  .swtile:hover { background: var(--bg-elevated); border-color: var(--border-strong); }
  .swtile.selected { background: var(--bg-elevated); border-color: var(--accent); }
  .thumb { height: 32px; border-radius: var(--r-sm); }
  .swtile .name { font-size: 12.5px; font-weight: 500; }
  .settings { grid-column: 2 / 4; padding: 24px 32px; max-width: 720px; overflow-y: auto; }
  .settings section { padding-bottom: 16px; border-bottom: 1px solid var(--border); margin-bottom: 16px; }
  .settings h3 { margin: 0 0 4px; font-size: 14px; font-weight: 600; }
  .hint { margin: 0 0 10px; font-size: 12px; color: var(--text-secondary); }
  .choices { display: flex; flex-wrap: wrap; gap: 8px; }
  .choices button { height: 32px; padding: 0 14px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg-panel); color: var(--text-secondary); cursor: pointer; font-size: 12.5px; font-weight: 500; transition: border-color var(--ease), color var(--ease); }
  .choices button:hover { color: var(--text); border-color: var(--border-strong); }
  .choices button.on { border-color: var(--accent); background: var(--accent); color: var(--accent-fg); }
  .toggle { display: flex; align-items: center; gap: 12px; padding: 0; border: none; background: none; color: var(--text); font: inherit; font-weight: 500; cursor: pointer; text-align: left; }
  .toggle .track { position: relative; width: 34px; height: 18px; flex: none; border-radius: 999px; background: var(--bg-main); border: 1px solid var(--border-strong); transition: background var(--ease); }
  .toggle .track::after { content: ''; position: absolute; top: 2px; left: 2px; width: 12px; height: 12px; border-radius: 50%; background: var(--text-secondary); transition: transform var(--ease), background var(--ease); }
  .toggle.on .track { background: var(--ok); border-color: var(--ok); }
  .toggle.on .track::after { transform: translateX(16px); background: #fff; }
  .lib-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 8px; }
  .lib-head h2 { margin: 0; }
  .lib-search { height: 30px; padding: 0 10px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-main); color: var(--text); font-size: 12px; width: 220px; }
  .lib-cats { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 10px; }
  .cat { height: 24px; padding: 0 10px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-main); color: var(--text-secondary); font-size: 11.5px; font-weight: 500; cursor: pointer; }
  .cat.on { border-color: var(--accent); background: var(--bg-elevated); color: var(--text); }
  .ov-foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .ov-foot h2 { margin-bottom: 4px; }
  .quick-nav { display: flex; flex-wrap: wrap; gap: 6px; }
  .qbtn { height: 28px; padding: 0 10px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text-secondary); font-size: 12px; font-weight: 500; cursor: pointer; transition: border-color var(--ease), color var(--ease); }
  .qbtn:hover { color: var(--text); border-color: var(--border-strong); }
  .qbtn.active { border-color: var(--ok); color: var(--ok); background: var(--bg-main); }
  @media (max-width: 1360px) {
    .body { grid-template-columns: 72px minmax(0, 1fr) 308px; }
    .body.collapsed { grid-template-columns: 52px minmax(0, 1fr) 308px; }
    .groups { max-height: 200px; }
  }
</style>
