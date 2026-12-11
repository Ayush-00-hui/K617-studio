<script lang="ts">
  interface Props {
    message: string | null;
    kind?: 'info' | 'ok' | 'error';
  }
  let { message, kind = 'info' }: Props = $props();
</script>

{#if message}
  <div class="toast {kind}" role="status" aria-live="polite">
    <span class="dot"></span>
    <span>{message}</span>
  </div>
{/if}

<style>
  .toast {
    position: fixed;
    top: 48px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 40;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border-radius: var(--r-md);
    background: var(--bg-panel);
    border: 1px solid var(--border-strong);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.28);
    pointer-events: none;
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }
  .toast.ok .dot {
    background: var(--ok);
  }
  .toast.error .dot {
    background: var(--danger);
  }
</style>
