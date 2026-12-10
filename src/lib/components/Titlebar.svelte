<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Sun, Moon, Minus, Square, X } from '@lucide/svelte';
  import { isTauriEnv } from '../mockPreview';
  import { t } from '../i18n.svelte';

  interface Props {
    connected: boolean;
    lock: boolean | null;
    uiTheme?: 'dark' | 'light';
    onToggleUiTheme?: () => void;
  }

  let { connected, lock, uiTheme = 'dark', onToggleUiTheme }: Props = $props();
  const win = isTauriEnv() ? getCurrentWindow() : null;
</script>

<header class="bar" data-tauri-drag-region>
  <div class="left" data-tauri-drag-region>
    <span class="word" data-tauri-drag-region>K617 Studio</span>
    <span class="model" data-tauri-drag-region>Advanced RGB Control</span>
  </div>

  <div class="center" data-tauri-drag-region>
    <span class="status" class:off={!connected}>
      <span class="dot"></span>
      <span>{connected ? t('bar.connected') : t('bar.notFound')}</span>
    </span>
    {#if connected && lock !== null}
      <span class="fn-badge" class:on={lock} title={t('bar.lockHint')}>
        Fn {lock ? t('bar.lockOn') : t('bar.lockOff')}
      </span>
    {/if}
  </div>

  <div class="controls">
    {#if onToggleUiTheme}
      <button
        class="win-btn"
        title={uiTheme === 'dark' ? 'Switch to Light theme' : 'Switch to Dark theme'}
        aria-label="Toggle UI theme"
        onclick={onToggleUiTheme}
      >
        {#if uiTheme === 'dark'}
          <Sun size={14} strokeWidth={1.65} />
        {:else}
          <Moon size={14} strokeWidth={1.65} />
        {/if}
      </button>
    {/if}
    <button class="win-btn" aria-label={t('bar.minimize')} onclick={() => win?.minimize()}>
      <Minus size={14} strokeWidth={1.65} />
    </button>
    <button class="win-btn" aria-label={t('bar.maximize')} onclick={() => win?.toggleMaximize()}>
      <Square size={12} strokeWidth={1.65} />
    </button>
    <button class="win-btn close" aria-label={t('bar.toTray')} title={t('bar.toTrayHint')} onclick={() => win?.close()}>
      <X size={14} strokeWidth={1.65} />
    </button>
  </div>
</header>

<style>
  .bar {
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 8px 0 16px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  .left {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .word {
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--text);
  }
  .model {
    font-size: 11px;
    color: var(--text-muted);
  }
  .center {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border-radius: var(--r-sm);
    background: var(--bg-panel);
    border: 1px solid var(--border);
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--ok);
  }
  .status.off .dot {
    background: var(--text-muted);
  }
  .fn-badge {
    padding: 3px 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border);
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
  }
  .fn-badge.on {
    color: var(--text);
    background: var(--bg-elevated);
  }
  .controls {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .win-btn {
    width: 32px;
    height: 28px;
    display: grid;
    place-items: center;
    border: none;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    transition: background var(--ease), color var(--ease);
  }
  .win-btn:hover {
    background: var(--bg-elevated);
    color: var(--text);
  }
  .win-btn.close:hover {
    background: var(--danger);
    color: #fff;
  }
</style>
