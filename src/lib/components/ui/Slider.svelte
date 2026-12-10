<script lang="ts">
  interface Props {
    label: string;
    valueText?: string;
    min: number;
    max: number;
    step?: number;
    value: number;
    disabled?: boolean;
    oninput: (val: number) => void;
  }

  let { label, valueText, min, max, step = 1, value, disabled = false, oninput }: Props = $props();
</script>

<label class="slider">
  <span class="row">
    <span class="lbl">{label}</span>
    <span class="val num">{valueText ?? value}</span>
  </span>
  <input
    type="range"
    {min}
    {max}
    {step}
    {value}
    {disabled}
    oninput={(e) => oninput(+(e.target as HTMLInputElement).value)}
  />
</label>

<style>
  .slider {
    display: grid;
    gap: 6px;
    font-size: 12px;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .lbl {
    color: var(--text-secondary);
  }
  .val {
    color: var(--text);
    font-weight: 500;
  }
</style>
