<script lang="ts">
  interface Props {
    label: string;
    description?: string;
    checked: boolean;
    disabled?: boolean;
    onchange: (checked: boolean) => void;
  }

  let { label, description, checked, disabled = false, onchange }: Props = $props();
</script>

<label class="toggle" class:disabled>
  <span class="copy">
    <span class="lbl">{label}</span>
    {#if description}
      <span class="desc">{description}</span>
    {/if}
  </span>
  <button
    type="button"
    role="switch"
    aria-label={label}
    aria-checked={checked}
    {disabled}
    class="track"
    class:on={checked}
    onclick={() => !disabled && onchange(!checked)}
  >
    <span class="thumb"></span>
  </button>
</label>

<style>
  .toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    cursor: pointer;
  }
  .toggle.disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .copy {
    display: grid;
    gap: 2px;
  }
  .lbl {
    font-size: 13px;
    color: var(--text);
  }
  .desc {
    font-size: 11px;
    color: var(--text-muted);
  }
  .track {
    position: relative;
    flex-shrink: 0;
    width: 34px;
    height: 18px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--bg-main);
    padding: 0;
    cursor: inherit;
    transition: background var(--ease), border-color var(--ease);
  }
  .track.on {
    background: var(--ok);
    border-color: var(--ok);
  }
  .thumb {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #fff;
    transition: transform var(--ease);
  }
  .track.on .thumb {
    transform: translateX(16px);
  }
</style>
