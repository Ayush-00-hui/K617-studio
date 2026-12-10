<script lang="ts">
  import { onMount } from 'svelte';
  import { RefreshCw, Play, Square, Activity } from '@lucide/svelte';
  import type { AudioConfig, AudioDeviceInfo, AudioLevels, Rgb, SwEffect } from '../api';
  import { PALETTES, SW } from '../swcatalog';
  import { tx } from '../i18n.svelte';
  import Button from './ui/Button.svelte';
  import Slider from './ui/Slider.svelte';
  import Tabs from './ui/Tabs.svelte';
  import Toggle from './ui/Toggle.svelte';

  interface Props {
    devices: AudioDeviceInfo[];
    config: AudioConfig;
    levels: AudioLevels;
    effect: SwEffect;
    live: boolean;
    connected: boolean;
    busy: boolean;
    message: string;
    failed: boolean;
    onRefreshDevices: () => void;
    onConfig: (next: AudioConfig) => void;
    onEffect: (next: SwEffect) => void;
    onStart: () => void;
    onStop: () => void;
  }

  let {
    devices, config, levels, effect, live, connected, busy, message, failed,
    onRefreshDevices, onConfig, onEffect, onStart, onStop,
  }: Props = $props();

  const AUDIO_EFFECTS = SW.filter((s) => s.group === 'audio');

  interface GenrePreset {
    id: string;
    name: string;
    kind: string;
    fft_size: number;
    bass_sensitivity: number;
    beat_sensitivity: number;
    attack: number;
    release: number;
    smoothing: number;
    colours: Rgb[];
  }

  const GENRES: GenrePreset[] = [
    { id: 'edm', name: 'EDM', kind: 'edm_pulse', fft_size: 1024, bass_sensitivity: 1.35, beat_sensitivity: 1.4, attack: 0.9, release: 0.28, smoothing: 0.15, colours: [[34, 211, 238], [168, 85, 247]] },
    { id: 'phonk', name: 'Phonk', kind: 'heavy_bass', fft_size: 2048, bass_sensitivity: 1.75, beat_sensitivity: 1.5, attack: 0.95, release: 0.22, smoothing: 0.12, colours: [[239, 68, 68], [168, 85, 247]] },
    { id: 'hiphop', name: 'Hip-Hop', kind: 'sub_bass_wave', fft_size: 4096, bass_sensitivity: 1.55, beat_sensitivity: 1.25, attack: 0.85, release: 0.24, smoothing: 0.25, colours: [[245, 158, 11], [236, 72, 153]] },
    { id: 'rock', name: 'Rock', kind: 'cyberpunk_beat', fft_size: 2048, bass_sensitivity: 1.15, beat_sensitivity: 1.35, attack: 0.85, release: 0.30, smoothing: 0.20, colours: [[239, 68, 68], [34, 211, 238]] },
    { id: 'lofi', name: 'Lo-Fi', kind: 'aurora_audio', fft_size: 4096, bass_sensitivity: 0.95, beat_sensitivity: 0.85, attack: 0.45, release: 0.12, smoothing: 0.65, colours: [[167, 139, 250], [56, 189, 248], [52, 211, 153]] },
    { id: 'cinematic', name: 'Cinematic', kind: 'galaxy_beat', fft_size: 4096, bass_sensitivity: 1.20, beat_sensitivity: 1.0, attack: 0.55, release: 0.14, smoothing: 0.55, colours: [[139, 92, 246], [34, 211, 238], [244, 63, 94]] },
  ];

  let activeGenre = $state('');
  let mode = $state<'basic' | 'advanced'>('basic');
  let specCanvas: HTMLCanvasElement;
  let waveCanvas: HTMLCanvasElement;

  const setCfg = (patch: Partial<AudioConfig>) => onConfig({ ...config, ...patch });
  const setFx = (patch: Partial<SwEffect>) => onEffect({ ...effect, ...patch });
  const hex = (c: Rgb) => '#' + c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');
  const swatch = (cols: Rgb[]) =>
    cols.length === 0
      ? 'linear-gradient(90deg,#ff3d6e,#ffe14d,#4dff91,#3dd6ff,#d24dff)'
      : `linear-gradient(90deg,${cols.map(hex).join(',')}${cols.length === 1 ? ',' + hex(cols[0]) : ''})`;

  const midsLevel = $derived(() => {
    const b = levels.bands;
    if (!b || b.length < 5) return 0;
    return Math.min(1, ((b[2] ?? 0) + (b[3] ?? 0) + (b[4] ?? 0)) / 3);
  });

  const trebleLevel = $derived(() => {
    const b = levels.bands;
    if (!b || b.length < 7) return 0;
    return Math.min(1, ((b[5] ?? 0) + (b[6] ?? 0)) / 2);
  });

  function applyGenre(g: GenrePreset) {
    activeGenre = g.id;
    onConfig({
      ...config,
      fft_size: g.fft_size,
      bass_sensitivity: g.bass_sensitivity,
      beat_sensitivity: g.beat_sensitivity,
      attack: g.attack,
      release: g.release,
      smoothing: g.smoothing,
    });
    onEffect({
      ...effect,
      kind: g.kind,
      colours: g.colours.map((c) => [...c] as Rgb),
    });
  }

  onMount(() => {
    let raf = 0;
    const draw = () => {
      raf = requestAnimationFrame(draw);
      const cs = getComputedStyle(document.documentElement);
      const barCol = cs.getPropertyValue('--text-secondary').trim() || '#92979F';
      const beatCol = cs.getPropertyValue('--ok').trim() || '#38A879';

      if (specCanvas) {
        const ctx = specCanvas.getContext('2d');
        if (ctx) {
          const w = specCanvas.width;
          const h = specCanvas.height;
          ctx.clearRect(0, 0, w, h);
          const n = levels.bands.length || 16;
          const bw = w / n;
          ctx.fillStyle = barCol;
          for (let i = 0; i < n; i++) {
            const v = Math.max(0.03, Math.min(1, levels.bands[i] ?? 0));
            const bh = v * (h - 6);
            ctx.fillRect(i * bw + 2, h - bh, Math.max(2, bw - 4), bh);
          }
        }
      }
      if (waveCanvas) {
        const ctx = waveCanvas.getContext('2d');
        if (ctx) {
          const w = waveCanvas.width;
          const h = waveCanvas.height;
          ctx.clearRect(0, 0, w, h);
          const wf = levels.waveform;
          ctx.strokeStyle = levels.beat ? beatCol : barCol;
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          if (wf && wf.length > 1) {
            for (let i = 0; i < wf.length; i++) {
              const x = (i / (wf.length - 1)) * w;
              const y = h / 2 - wf[i] * (h * 0.42);
              if (i === 0) ctx.moveTo(x, y);
              else ctx.lineTo(x, y);
            }
          } else {
            ctx.moveTo(0, h / 2);
            ctx.lineTo(w, h / 2);
          }
          ctx.stroke();
        }
      }
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  });
</script>

<aside class="panel">
  <header class="head">
    <h2>Music Studio</h2>
    <div class="bpm-pill num" class:beat={levels.beat}>
      <span class="dot"></span>
      <span>{levels.bpm > 1 ? `${Math.round(levels.bpm)} BPM` : '— BPM'}</span>
    </div>
  </header>

  <section class="sec">
    <div class="viz-grid">
      <canvas bind:this={specCanvas} width="300" height="56" aria-label="Audio spectrum"></canvas>
      <canvas bind:this={waveCanvas} width="300" height="38" aria-label="Audio waveform"></canvas>
    </div>
    <div class="meters num">
      <div class="meter">
        <span>Bass</span>
        <div class="bar"><i style:width={`${Math.round(Math.max(levels.sub_bass, levels.bass) * 100)}%`}></i></div>
      </div>
      <div class="meter">
        <span>Mids</span>
        <div class="bar"><i style:width={`${Math.round(midsLevel() * 100)}%`}></i></div>
      </div>
      <div class="meter">
        <span>Treble</span>
        <div class="bar"><i style:width={`${Math.round(trebleLevel() * 100)}%`}></i></div>
      </div>
      <div class="meter">
        <span>Kick</span>
        <div class="bar"><i class="kick" style:width={`${Math.round(levels.kick * 100)}%`}></i></div>
      </div>
    </div>
    {#if levels.silent}
      <p class="hint">Silence detected — below noise gate</p>
    {/if}
  </section>

  <Tabs
    items={[{ id: 'basic', label: 'Basic' }, { id: 'advanced', label: 'Advanced DSP' }]}
    value={mode}
    onchange={(id) => (mode = id as 'basic' | 'advanced')}
  />

  {#if mode === 'basic'}
    <section class="sec">
      <div class="row-between">
        <h3>Audio Source</h3>
        <button class="icon-btn" onclick={onRefreshDevices} title="Refresh audio devices">
          <RefreshCw size={12} strokeWidth={1.65} /> Refresh
        </button>
      </div>
      <select
        class="select"
        value={config.device_id ?? ''}
        onchange={(e) => {
          const v = (e.target as HTMLSelectElement).value;
          setCfg({ device_id: v ? v : null });
        }}
      >
        <option value="">Windows Default Output</option>
        {#each devices as d (d.id)}
          <option value={d.id}>{d.name}{d.is_default ? ' (Default)' : ''}</option>
        {/each}
      </select>
    </section>

    <section class="sec">
      <h3>Genre Presets</h3>
      <div class="genres">
        {#each GENRES as g (g.id)}
          <button class="chip" class:active={activeGenre === g.id} onclick={() => applyGenre(g)}>{g.name}</button>
        {/each}
      </div>
    </section>

    <section class="sec">
      <h3>Effect &amp; Palette</h3>
      <select
        class="select"
        value={effect.kind}
        onchange={(e) => setFx({ kind: (e.target as HTMLSelectElement).value })}
      >
        {#each AUDIO_EFFECTS as fx (fx.kind)}
          <option value={fx.kind}>{tx(fx.name)}</option>
        {/each}
      </select>
      <div class="palettes">
        {#each PALETTES as p}
          <button
            class="pal"
            class:active={JSON.stringify(p.colours) === JSON.stringify(effect.colours)}
            style:background={swatch(p.colours)}
            title={tx(p.name)}
            onclick={() => setFx({ colours: p.colours.map((c) => [...c] as Rgb) })}
          ></button>
        {/each}
      </div>
      <Slider
        label="Brightness"
        valueText={`${Math.round(effect.brightness * 100)}%`}
        min={0.05}
        max={1}
        step={0.05}
        value={effect.brightness}
        oninput={(v) => setFx({ brightness: v })}
      />
      <Slider
        label="Speed"
        valueText={`${effect.speed.toFixed(2)}×`}
        min={0.25}
        max={3}
        step={0.05}
        value={effect.speed}
        oninput={(v) => setFx({ speed: v })}
      />
      <Toggle
        label="Reduced-Flashing Mode"
        checked={config.reduced_flashing}
        onchange={(v) => setCfg({ reduced_flashing: v })}
      />
    </section>
  {:else}
    <section class="sec">
      <div class="row-between">
        <h3>FFT Window</h3>
        <div class="fft-row">
          {#each [1024, 2048, 4096] as n}
            <button class="chip num" class:active={config.fft_size === n} onclick={() => setCfg({ fft_size: n })}>{n}</button>
          {/each}
        </div>
      </div>
      <Slider label="Bass Sensitivity" valueText={`${config.bass_sensitivity.toFixed(2)}×`} min={0.2} max={2.5} step={0.05} value={config.bass_sensitivity} oninput={(v) => setCfg({ bass_sensitivity: v })} />
      <Slider label="Beat Sensitivity" valueText={`${config.beat_sensitivity.toFixed(2)}×`} min={0.2} max={2.5} step={0.05} value={config.beat_sensitivity} oninput={(v) => setCfg({ beat_sensitivity: v })} />
      <Slider label="Noise Gate" valueText={config.noise_gate.toFixed(3)} min={0.001} max={0.1} step={0.002} value={config.noise_gate} oninput={(v) => setCfg({ noise_gate: v })} />
      <Slider label="Attack" valueText={`${Math.round(config.attack * 100)}%`} min={0.1} max={1} step={0.05} value={config.attack} oninput={(v) => setCfg({ attack: v })} />
      <Slider label="Release" valueText={`${Math.round(config.release * 100)}%`} min={0.05} max={0.9} step={0.05} value={config.release} oninput={(v) => setCfg({ release: v })} />
      <Slider label="Smoothing" valueText={`${Math.round(config.smoothing * 100)}%`} min={0} max={0.9} step={0.05} value={config.smoothing} oninput={(v) => setCfg({ smoothing: v })} />
      <Slider label="Latency Comp" valueText={`${Math.round(config.latency_ms)} ms`} min={0} max={150} step={5} value={config.latency_ms} oninput={(v) => setCfg({ latency_ms: v })} />
    </section>
  {/if}

  <footer class="foot">
    {#if message}<p class="message" class:failed>{message}</p>{/if}
    <div class="actions">
      <Button variant="primary" disabled={!connected || busy} onclick={onStart}>
        {#if live}
          <Activity size={13} strokeWidth={1.65} />
          <span>Music Sync Active</span>
        {:else}
          <Play size={13} strokeWidth={1.65} />
          <span>Start Music Sync</span>
        {/if}
      </Button>
      {#if live}
        <Button variant="secondary" disabled={busy} onclick={onStop}>
          <Square size={12} strokeWidth={1.65} />
          <span>Stop</span>
        </Button>
      {/if}
    </div>
  </footer>
</aside>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px;
    background: var(--bg-panel);
    border-left: 1px solid var(--border);
    overflow-y: auto;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .head h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    color: var(--text);
  }
  .sec {
    display: grid;
    gap: 10px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--border);
  }
  h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  .row-between {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .bpm-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 8px;
    border-radius: var(--r-sm);
    background: var(--bg-main);
    border: 1px solid var(--border);
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-secondary);
  }
  .bpm-pill .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--text-muted);
    transition: background 80ms;
  }
  .bpm-pill.beat .dot {
    background: var(--ok);
  }
  .viz-grid {
    display: grid;
    gap: 6px;
  }
  canvas {
    width: 100%;
    border-radius: var(--r-md);
    background: var(--bg-main);
    border: 1px solid var(--border);
  }
  .meters {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px 12px;
  }
  .meter {
    display: grid;
    grid-template-columns: 42px 1fr;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-secondary);
  }
  .bar {
    height: 4px;
    border-radius: 4px;
    background: var(--bg-main);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--text-secondary);
    transition: width 40ms linear;
  }
  .bar i.kick {
    background: var(--ok);
  }
  .select {
    width: 100%;
    height: 30px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    background: var(--bg-main);
    color: var(--text);
    font-size: 12px;
  }
  .icon-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
  }
  .icon-btn:hover {
    color: var(--text);
  }
  .fft-row {
    display: flex;
    gap: 4px;
  }
  .genres {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .chip {
    height: 26px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-secondary);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    text-align: center;
  }
  .chip:hover {
    color: var(--text);
  }
  .chip.active {
    border-color: var(--accent);
    background: var(--bg-main);
    color: var(--text);
  }
  .palettes {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 6px;
  }
  .pal {
    height: 18px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    cursor: pointer;
  }
  .pal.active {
    border: 2px solid var(--text);
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--text-muted);
  }
  .foot {
    margin-top: auto;
    display: grid;
    gap: 8px;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
  .actions :global(.btn:first-child) {
    flex: 1;
  }
  .message {
    margin: 0;
    font-size: 11.5px;
    color: var(--ok);
  }
  .message.failed {
    color: var(--danger);
  }
</style>
