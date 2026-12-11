<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Sun, Moon, Contrast, PanelRightClose, PanelRightOpen, Minus, Square, X } from '@lucide/svelte';
  import { isTauriEnv } from '../mockPreview';
  import { t } from '../i18n.svelte';

  export type UiTheme = 'graphite' | 'midnight' | 'porcelain';

  interface Props {
    connected: boolean;
    lock: boolean | null;
    uiTheme?: UiTheme;
    onCycleUiTheme?: () => void;
    inspectorCollapsed?: boolean;
    onToggleInspector?: () => void;
  }

  let {
    connected,
    lock,
    uiTheme = 'graphite',
    onCycleUiTheme,
    inspectorCollapsed = false,
    onToggleInspector,
  }: Props = $props();
  const win = isTauriEnv() ? getCurrentWindow() : null;

  const themeLabel = $derived(
    uiTheme === 'graphite' ? 'Graphite' : uiTheme === 'midnight' ? 'Midnight' : 'Porcelain',
  );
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
    {#if onToggleInspector}
      <button
        class="win-btn"
        title={inspectorCollapsed ? 'Show Inspector' : 'Hide Inspector'}
        aria-label="Toggle right inspector"
        onclick={onToggleInspector}
      >
        {#if inspectorCollapsed}
          <PanelRightOpen size={14} strokeWidth={1.65} />
        {:else}
          <PanelRightClose size={14} strokeWidth={1.65} />
        {/if}
      </button>
    {/if}
    {#if onCycleUiTheme}
      <button
        class="win-btn theme-pill"
        title={`Theme: ${themeLabel} (click to cycle)`}
        aria-label="Cycle UI theme"
        onclick={onCycleUiTheme}
      >
        {#if uiTheme === 'porcelain'}
          <Sun size={13} strokeWidth={1.65} />
        {:else if uiTheme === 'midnight'}
          <Moon size={13} strokeWidth={1.65} />
        {:else}
          <Contrast size={13} strokeWidth={1.65} />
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
    height: 40px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 6px 0 16px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  .left {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .word {
    font-size: 13.5px;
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
    padding: 2px 10px;
    border-radius: var(--r-sm);
    background: var(--bg-panel);
    border: 1px solid var(--border);
    font-size: 11.5px;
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
    padding: 2px 8px;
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
    width: 30px;
    height: 26px;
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
