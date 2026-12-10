<script lang="ts">
  import { ChevronDown, ChevronRight, Music, OctagonAlert, Star } from '@lucide/svelte';
  import type { AudioDeviceInfo, EngineStats, HwEffect, Rgb, SwEffect } from '../api';
  import { PALETTES, SW } from '../swcatalog';
  import { tx } from '../i18n.svelte';
  import type { GraphicsMode } from './Keyboard3D.svelte';
  import Button from './ui/Button.svelte';
  import Slider from './ui/Slider.svelte';

  interface Props {
    connected: boolean;
    engineMode: 'off' | 'preview' | 'live';
    applied: HwEffect | null;
    stats: EngineStats;
    activeAudioDevice: AudioDeviceInfo | null;
    activeEffect: SwEffect;
    favourites: string[];
    recent: string[];
    graphics: GraphicsMode;
    busy: boolean;
    onEffectChange: (next: SwEffect) => void;
    onQuickMusic: () => void;
    onQuickEffect: (kind: string) => void;
    onEmergencyStop: () => void;
    onGraphics: (g: GraphicsMode) => void;
  }

  let {
    connected, engineMode, applied, stats, activeAudioDevice, activeEffect,
    favourites, recent, graphics, busy,
    onEffectChange, onQuickMusic, onQuickEffect, onEmergencyStop, onGraphics,
  }: Props = $props();

  let diagOpen = $state(false);
  let info = $derived(SW.find((s) => s.kind === activeEffect.kind) ?? SW[0]);
  const hex = (c: Rgb) => '#' + c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');
  const swatch = (cols: Rgb[]) =>
    cols.length === 0
      ? 'linear-gradient(90deg,#ff3d6e,#ffe14d,#4dff91,#3dd6ff,#d24dff)'
      : `linear-gradient(90deg,${cols.map(hex).join(',')}${cols.length === 1 ? ',' + hex(cols[0]) : ''})`;
</script>

<aside class="panel">
  <section class="sec">
    <div class="row-between">
      <span class="kicker">Active Effect</span>
      <span class="state" class:live={engineMode === 'live'} class:off={!connected}>
        {!connected ? 'Offline' : engineMode === 'live' ? 'Live' : 'Preview'}
      </span>
    </div>
    <h2 class="title">{tx(info.name)}</h2>
    <p class="desc">{tx(info.desc)}</p>
  </section>

  <section class="sec">
    <h3>Lighting</h3>
    <Slider
      label="Brightness"
      valueText={`${Math.round(activeEffect.brightness * 100)}%`}
      min={0.05}
      max={1}
      step={0.05}
      value={activeEffect.brightness}
      oninput={(v) => onEffectChange({ ...activeEffect, brightness: v })}
    />
    <Slider
      label="Speed"
      valueText={`${activeEffect.speed.toFixed(2)}×`}
      min={0.1}
      max={3.5}
      step={0.05}
      value={activeEffect.speed}
      oninput={(v) => onEffectChange({ ...activeEffect, speed: v })}
    />
    <div class="palettes">
      {#each PALETTES as p}
        <button
          class="pal"
          class:active={JSON.stringify(p.colours) === JSON.stringify(activeEffect.colours)}
          style:background={swatch(p.colours)}
          title={tx(p.name)}
          onclick={() => onEffectChange({ ...activeEffect, colours: p.colours.map((c) => [...c] as Rgb) })}
        ></button>
      {/each}
    </div>
  </section>

  <section class="sec">
    <div class="row-between">
      <h3>Quality</h3>
      <span class="kicker num">{stats.fps > 0 ? `${stats.fps.toFixed(0)} FPS` : 'Standby'}</span>
    </div>
    <div class="modes">
      {#each ['eco', 'balanced', 'ultra', 'cinematic'] as g}
        <button class="chip" class:active={graphics === g} onclick={() => onGraphics(g as GraphicsMode)}>
          {g[0].toUpperCase() + g.slice(1)}
        </button>
      {/each}
    </div>
  </section>

  {#if favourites.length > 0 || recent.length > 0}
    <section class="sec">
      <h3>Quick Access</h3>
      <div class="mini-row">
        {#each [...new Set([...favourites, ...recent])].slice(0, 6) as k}
          {@const fi = SW.find((s) => s.kind === k)}
          {#if fi}
            <button class="chip" onclick={() => onQuickEffect(k)}>
              {#if favourites.includes(k)}<Star size={11} strokeWidth={1.65} />{/if}
              <span>{tx(fi.name)}</span>
            </button>
          {/if}
        {/each}
      </div>
    </section>
  {/if}

  <section class="sec">
    <button class="diag-toggle" onclick={() => (diagOpen = !diagOpen)}>
      {#if diagOpen}<ChevronDown size={14} strokeWidth={1.65} />{:else}<ChevronRight size={14} strokeWidth={1.65} />{/if}
      <span>Diagnostics</span>
    </button>
    {#if diagOpen}
      <div class="diag-grid num">
        <div><span>Device</span><b>Redragon K617 Fizz</b></div>
        <div><span>Hardware</span><b>{applied ? `FX #${applied.id}` : 'Volatile'}</b></div>
        <div><span>Audio</span><b>{activeAudioDevice?.name ?? 'Default Output'}</b></div>
        <div><span>HID Frame</span><b>{stats.hid_ms.toFixed(1)} ms</b></div>
      </div>
    {/if}
  </section>

  <footer class="foot">
    <Button variant="secondary" disabled={!connected || busy} onclick={onQuickMusic}>
      <Music size={14} strokeWidth={1.65} />
      <span>Music Sync</span>
    </Button>
    <Button variant="danger" disabled={busy} onclick={onEmergencyStop}>
      <OctagonAlert size={14} strokeWidth={1.65} />
      <span>Emergency Stop &amp; Restore</span>
    </Button>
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
  .sec {
    display: grid;
    gap: 10px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--border);
  }
  .row-between {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .kicker {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
  }
  .title {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--text);
  }
  h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  .desc {
    margin: 0;
    font-size: 12px;
    color: var(--text-secondary);
    line-height: 1.45;
  }
  .state {
    font-size: 11px;
    font-weight: 500;
    padding: 2px 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    color: var(--text-secondary);
  }
  .state.live {
    color: var(--ok);
    border-color: rgba(56, 168, 121, 0.35);
  }
  .state.off {
    color: var(--text-muted);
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
  .modes {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
  }
  .mini-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 26px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-secondary);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    transition: border-color var(--ease), color var(--ease);
  }
  .chip:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .chip.active {
    color: var(--text);
    border-color: var(--accent);
    background: var(--bg-main);
  }
  .diag-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }
  .diag-toggle:hover {
    color: var(--text);
  }
  .diag-grid {
    display: grid;
    gap: 6px;
    padding-top: 4px;
    font-size: 11.5px;
  }
  .diag-grid div {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .diag-grid span {
    color: var(--text-muted);
  }
  .diag-grid b {
    color: var(--text);
    font-weight: 500;
    text-align: right;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 175px;
  }
  .foot {
    margin-top: auto;
    display: grid;
    gap: 8px;
  }
</style>
