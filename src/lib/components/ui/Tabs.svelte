<script lang="ts">
  interface TabItem {
    id: string;
    label: string;
  }

  interface Props {
    items: TabItem[];
    value: string;
    onchange: (id: string) => void;
  }

  let { items, value, onchange }: Props = $props();
</script>

<div class="tabs" role="tablist">
  {#each items as item (item.id)}
    <button
      type="button"
      role="tab"
      aria-selected={value === item.id}
      class="tab"
      class:on={value === item.id}
      onclick={() => onchange(item.id)}
    >
      {item.label}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: 1fr;
    gap: 2px;
    padding: 3px;
    border-radius: var(--r-md);
    background: var(--bg-main);
    border: 1px solid var(--border);
  }
  .tab {
    height: 26px;
    padding: 0 8px;
    border: none;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background var(--ease), color var(--ease);
  }
  .tab:hover {
    color: var(--text);
  }
  .tab.on {
    background: var(--bg-elevated);
    color: var(--text);
  }
</style>
