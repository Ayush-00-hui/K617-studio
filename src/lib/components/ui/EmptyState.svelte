<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    description?: string;
    action?: Snippet;
  }

  let { title, description, action }: Props = $props();
</script>

<div class="empty">
  <p class="title">{title}</p>
  {#if description}
    <p class="desc">{description}</p>
  {/if}
  {#if action}
    <div class="act">{@render action()}</div>
  {/if}
</div>

<style>
  .empty {
    display: grid;
    place-items: center;
    text-align: center;
    gap: 6px;
    padding: 24px 16px;
    border: 1px dashed var(--border);
    border-radius: var(--r-lg);
    background: var(--bg-panel);
  }
  .title {
    margin: 0;
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
  }
  .desc {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
    max-width: 280px;
  }
  .act {
    margin-top: 6px;
  }
</style>
