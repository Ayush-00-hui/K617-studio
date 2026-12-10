<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md';
    disabled?: boolean;
    active?: boolean;
    title?: string;
    type?: 'button' | 'submit';
    onclick?: (e: MouseEvent) => void;
    children: Snippet;
  }

  let {
    variant = 'secondary',
    size = 'md',
    disabled = false,
    active = false,
    title = undefined,
    type = 'button',
    onclick,
    children,
  }: Props = $props();
</script>

<button
  {type}
  {disabled}
  {title}
  class="btn {variant} {size}"
  class:active
  {onclick}
>
  {@render children()}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--r-md);
    font-weight: 500;
    cursor: pointer;
    border: 1px solid transparent;
    transition: background var(--ease), border-color var(--ease), color var(--ease), opacity var(--ease);
    white-space: nowrap;
  }
  .btn.sm {
    height: 28px;
    padding: 0 10px;
    font-size: 12px;
  }
  .btn.md {
    height: 32px;
    padding: 0 12px;
    font-size: 13px;
  }
  .btn.primary {
    background: var(--accent);
    color: var(--accent-fg);
    border-color: var(--accent);
  }
  .btn.primary:hover:not(:disabled) {
    opacity: 0.9;
  }
  .btn.secondary {
    background: var(--bg-elevated);
    color: var(--text);
    border-color: var(--border);
  }
  .btn.secondary:hover:not(:disabled) {
    border-color: var(--border-strong);
  }
  .btn.secondary.active {
    border-color: var(--accent);
    background: var(--bg-panel);
  }
  .btn.ghost {
    background: transparent;
    color: var(--text-secondary);
    border-color: transparent;
  }
  .btn.ghost:hover:not(:disabled) {
    background: var(--bg-elevated);
    color: var(--text);
  }
  .btn.ghost.active {
    background: var(--bg-elevated);
    color: var(--text);
    border-color: var(--border);
  }
  .btn.danger {
    background: var(--danger-bg);
    color: var(--danger);
    border-color: rgba(217, 74, 74, 0.32);
  }
  .btn.danger:hover:not(:disabled) {
    background: var(--danger);
    color: #fff;
    border-color: var(--danger);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
</style>
