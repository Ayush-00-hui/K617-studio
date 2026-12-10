<script lang="ts">
  import { Play, Square, SkipBack, SkipForward, Music, Star } from '@lucide/svelte';

  interface Props {
    connected: boolean;
    live: boolean;
    effectName: string;
    speed: number;
    brightness: number;
    isFav: boolean;
    busy: boolean;
    onPlayPause: () => void;
    onPrev: () => void;
    onNext: () => void;
    onSpeed: (s: number) => void;
    onBrightness: (b: number) => void;
    onMusicToggle: () => void;
    onFavToggle: () => void;
  }

  let {
    connected, live, effectName, speed, brightness, isFav, busy,
    onPlayPause, onPrev, onNext, onSpeed, onBrightness, onMusicToggle, onFavToggle,
  }: Props = $props();
</script>

<footer class="dock">
  <div class="group">
    <button class="icon-btn" onclick={onPrev} title="Previous effect" aria-label="Previous effect">
      <SkipBack size={14} strokeWidth={1.65} />
    </button>
    <button class="play-btn" class:live disabled={!connected || busy} onclick={onPlayPause}>
      {#if live}
        <Square size={12} strokeWidth={1.75} />
        <span>Stop</span>
      {:else}
        <Play size={12} strokeWidth={1.75} />
        <span>Stream</span>
      {/if}
    </button>
    <button class="icon-btn" onclick={onNext} title="Next effect" aria-label="Next effect">
      <SkipForward size={14} strokeWidth={1.65} />
    </button>
    <span class="fx-label" title={effectName}>{effectName}</span>
    <button class="icon-btn" class:fav={isFav} onclick={onFavToggle} title="Toggle favourite" aria-label="Toggle favourite">
      <Star size={14} strokeWidth={1.65} />
    </button>
  </div>

  <div class="sliders">
    <label class="ctrl">
      <span>Speed</span>
      <input type="range" min="0.2" max="3" step="0.05" value={speed} oninput={(e) => onSpeed(+(e.target as HTMLInputElement).value)} />
      <b class="num">{speed.toFixed(1)}×</b>
    </label>
    <label class="ctrl">
      <span>Brightness</span>
      <input type="range" min="0.05" max="1" step="0.05" value={brightness} oninput={(e) => onBrightness(+(e.target as HTMLInputElement).value)} />
      <b class="num">{Math.round(brightness * 100)}%</b>
    </label>
  </div>

  <div class="group">
    <button class="music-btn" disabled={!connected || busy} onclick={onMusicToggle}>
      <Music size={13} strokeWidth={1.65} />
      <span>Music Sync</span>
    </button>
  </div>
</footer>

<style>
  .dock {
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 0 16px;
    background: var(--bg-panel);
    border-top: 1px solid var(--border);
    z-index: 3;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .icon-btn {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-secondary);
    cursor: pointer;
    transition: border-color var(--ease), color var(--ease);
  }
  .icon-btn:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .icon-btn.fav {
    color: var(--text);
    border-color: var(--accent);
  }
  .play-btn {
    height: 28px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    border-radius: var(--r-sm);
    border: 1px solid var(--accent);
    background: var(--accent);
    color: var(--accent-fg);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: opacity var(--ease);
  }
  .play-btn.live {
    background: var(--danger-bg);
    color: var(--danger);
    border-color: rgba(217, 74, 74, 0.35);
  }
  .play-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .fx-label {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 170px;
    margin-left: 4px;
  }
  .sliders {
    display: flex;
    align-items: center;
    gap: 20px;
  }
  .ctrl {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--text-secondary);
  }
  .ctrl input {
    width: 96px;
  }
  .ctrl b {
    min-width: 36px;
    text-align: right;
    font-weight: 500;
    color: var(--text);
  }
  .music-btn {
    height: 28px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }
  .music-btn:hover:not(:disabled) {
    border-color: var(--border-strong);
  }
  .music-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
</style>
