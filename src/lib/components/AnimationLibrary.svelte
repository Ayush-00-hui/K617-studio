<script lang="ts">
  import type { EngineStats, Rgb, SwEffect } from '../api';
  import { DIRECTIONS, PALETTES, SW, makeEffect, type LibraryCategory } from '../swcatalog';
  import { tx } from '../i18n.svelte';

  interface Props {
    effect: SwEffect;
    favourites: string[];
    recent: string[];
    stats: EngineStats;
    live: boolean;
    connected: boolean;
    busy: boolean;
    message: string;
    failed: boolean;
    onEffect: (next: SwEffect) => void;
    onToggleFav: (kind: string) => void;
    onRandom: () => void;
    onReset: () => void;
    onStart: () => void;
    onStop: () => void;
  }

  let {
    effect, favourites, recent, stats, live, connected, busy, message, failed,
    onEffect, onToggleFav, onRandom, onReset, onStart, onStop,
  }: Props = $props();

  let info = $derived(SW.find((s) => s.kind === effect.kind) ?? SW[0]);
  let isFav = $derived(favourites.includes(effect.kind));

  const set = (patch: Partial<SwEffect>) => onEffect({ ...effect, ...patch });
  const hex = (c: Rgb) => '#' + c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');
  const swatch = (cols: Rgb[]) =>
    cols.length === 0
      ? 'linear-gradient(90deg,#ff3d6e,#ffe14d,#4dff91,#3dd6ff,#d24dff)'
      : `linear-gradient(90deg,${cols.map(hex).join(',')}${cols.length === 1 ? ',' + hex(cols[0]) : ''})`;
</script>

<aside class="panel">
  <section class="block">
    <div class="row-between">
      <div>
        <h2>{tx(info.name)}</h2>
        <p class="desc">{tx(info.desc)}</p>
      </div>
      <button class="star" class:on={isFav} onclick={() => onToggleFav(effect.kind)} title="Toggle Favourite">
        {isFav ? '★' : '☆'}
      </button>
    </div>
    <div class="mini-row">
      <button class="chip" onclick={onRandom}>Random</button>
      <button class="chip" onclick={onReset}>Reset Defaults</button>
      <span class="fps">{stats.fps > 0 ? `${stats.fps.toFixed(0)} FPS · ${stats.frame_ms.toFixed(1)} ms` : 'Preview'}</span>
    </div>
  </section>

  {#if info.uses.colours}
    <section class="block">
      <h3>Colour Palette</h3>
      <div class="palettes">
        {#each PALETTES as p}
          <button
            class="pal"
            class:active={JSON.stringify(p.colours) === JSON.stringify(effect.colours)}
            style:background={swatch(p.colours)}
            title={tx(p.name)}
            onclick={() => set({ colours: p.colours.map((c) => [...c] as Rgb) })}
          ></button>
        {/each}
      </div>
    </section>
  {/if}

  <section class="block">
    <h3>Parameters</h3>
    <label class="slider"><span>Speed <b>{effect.speed.toFixed(2)}×</b></span><input type="range" min="0.1" max="3.5" step="0.05" value={effect.speed} oninput={(e) => set({ speed: +(e.target as HTMLInputElement).value })} /></label>
    <label class="slider"><span>Brightness <b>{Math.round(effect.brightness * 100)}%</b></span><input type="range" min="0.05" max="1" step="0.05" value={effect.brightness} oninput={(e) => set({ brightness: +(e.target as HTMLInputElement).value })} /></label>

    {#if info.uses.direction}
      <div class="row-between">
        <span class="lbl">Direction</span>
        <div class="mini-row">
          {#each info.uses.direction as d}
            <button class="chip" class:active={effect.direction === d} onclick={() => set({ direction: d })}>{DIRECTIONS[d] ? tx(DIRECTIONS[d]) : d}</button>
          {/each}
        </div>
      </div>
    {/if}

    {#if info.uses.scale}
      <label class="slider"><span>Spatial Scale <b>{(effect.scale ?? 1).toFixed(2)}×</b></span><input type="range" min="0.25" max="3" step="0.05" value={effect.scale ?? 1} oninput={(e) => set({ scale: +(e.target as HTMLInputElement).value })} /></label>
    {/if}
    {#if info.uses.intensity}
      <label class="slider"><span>Intensity <b>{(effect.intensity ?? 1).toFixed(2)}×</b></span><input type="range" min="0.2" max="2" step="0.05" value={effect.intensity ?? 1} oninput={(e) => set({ intensity: +(e.target as HTMLInputElement).value })} /></label>
    {/if}
    {#if info.uses.density}
      <label class="slider"><span>Particle Density <b>{(effect.density ?? 1).toFixed(2)}×</b></span><input type="range" min="0.2" max="2.5" step="0.1" value={effect.density ?? 1} oninput={(e) => set({ density: +(e.target as HTMLInputElement).value })} /></label>
    {/if}
    {#if info.uses.trail}
      <label class="slider"><span>Trail Length <b>{(effect.trail ?? 1).toFixed(2)}×</b></span><input type="range" min="0.25" max="2.5" step="0.05" value={effect.trail ?? 1} oninput={(e) => set({ trail: +(e.target as HTMLInputElement).value })} /></label>
    {/if}
    {#if info.uses.frequency}
      <label class="slider"><span>Wave Frequency <b>{(effect.frequency ?? 1).toFixed(2)}×</b></span><input type="range" min="0.25" max="3" step="0.05" value={effect.frequency ?? 1} oninput={(e) => set({ frequency: +(e.target as HTMLInputElement).value })} /></label>
    {/if}
    {#if info.uses.randomness}
      <label class="slider"><span>Randomness <b>{Math.round((effect.randomness ?? 0.5) * 100)}%</b></span><input type="range" min="0" max="1" step="0.05" value={effect.randomness ?? 0.5} oninput={(e) => set({ randomness: +(e.target as HTMLInputElement).value })} /></label>
    {/if}

    <label class="slider"><span>Loop Duration <b>{(effect.loop_secs ?? 0) === 0 ? 'Continuous' : `${effect.loop_secs}s`}</b></span><input type="range" min="0" max="16" step="1" value={effect.loop_secs ?? 0} oninput={(e) => set({ loop_secs: +(e.target as HTMLInputElement).value })} /></label>
    <label class="slider"><span>Seed <b>#{effect.seed ?? 1}</b></span><input type="range" min="1" max="50" step="1" value={effect.seed ?? 1} oninput={(e) => set({ seed: +(e.target as HTMLInputElement).value })} /></label>

    <label class="check">
      <input type="checkbox" checked={!!effect.reduced_flashing} onchange={(e) => set({ reduced_flashing: (e.target as HTMLInputElement).checked })} />
      <span>Reduced-Flashing Mode</span>
    </label>
  </section>

  {#if recent.length > 0}
    <section class="block">
      <h3>Recently Used</h3>
      <div class="mini-row">
        {#each recent.slice(0, 6) as rk}
          {@const ri = SW.find((x) => x.kind === rk)}
          {#if ri}
            <button class="chip" onclick={() => onEffect(makeEffect(ri, effect))}>{tx(ri.name)}</button>
          {/if}
        {/each}
      </div>
    </section>
  {/if}

  <footer class="foot">
    {#if message}<p class="message" class:failed>{message}</p>{/if}
    <div class="actions">
      <button class="primary" disabled={!connected || busy} onclick={onStart}>
        {live ? 'Live Active' : 'Quick Apply (Volatile)'}
      </button>
      {#if live}
        <button class="ghost" disabled={busy} onclick={onStop}>Stop</button>
      {/if}
    </div>
  </footer>
</aside>

<style>
  .panel { display: flex; flex-direction: column; gap: var(--s3); padding: var(--s4); background: var(--surface); border-left: 1px solid var(--line); overflow-y: auto; }
  .block { display: grid; gap: 8px; padding-bottom: 10px; border-bottom: 1px solid var(--line); }
  h2 { margin: 0; font-size: 18px; font-weight: 600; }
  h3 { margin: 0; font-size: 12px; font-weight: 700; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .desc { margin: 2px 0 0; font-size: 12px; color: var(--muted); }
  .row-between { display: flex; align-items: flex-start; justify-content: space-between; gap: 8px; }
  .mini-row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .star { width: 32px; height: 32px; border-radius: 8px; border: 1px solid var(--line); background: var(--raised); color: var(--muted); font-size: 17px; cursor: pointer; flex: none; }
  .star.on { color: #facc15; border-color: #facc1566; }
  .fps { margin-left: auto; font-size: 11px; color: var(--text-secondary); font-weight: 500; font-variant-numeric: tabular-nums; }
  .chip { padding: 5px 9px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text-secondary); font-size: 11.5px; font-weight: 500; cursor: pointer; }
  .chip.active { border-color: var(--accent); background: var(--bg-main); color: var(--text); }
  .lbl { font-size: 12px; color: var(--muted); }
  .palettes { display: grid; grid-template-columns: repeat(7, 1fr); gap: 5px; }
  .pal { height: 20px; border-radius: 6px; border: 2px solid transparent; cursor: pointer; }
  .pal.active { border-color: #fff; }
  .slider { display: grid; gap: 2px; font-size: 11.5px; color: var(--muted); }
  .slider span { display: flex; justify-content: space-between; }
  .slider b { color: var(--text); }
  .check { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--text); cursor: pointer; margin-top: 4px; }
  .foot { margin-top: auto; display: grid; gap: 8px; }
  .actions { display: flex; gap: 8px; }
  .primary { flex: 1; height: 32px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--accent); background: var(--accent); color: var(--accent-fg); font-size: 12.5px; font-weight: 500; cursor: pointer; }
  .primary:disabled { opacity: 0.4; cursor: not-allowed; }
  .ghost { height: 32px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text); font-size: 12.5px; font-weight: 500; cursor: pointer; }
  .message { margin: 0; font-size: 12px; color: var(--ok); }
  .message.failed { color: var(--danger); }
</style>
