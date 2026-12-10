<script lang="ts">
  import type { CustomZone, KeyColorMap, PerKeyPreset, Rgb } from '../api';
  import type { KeyGeo } from '../preview';
  import { KEY_GROUPS } from '../swcatalog';
  import { tx } from '../i18n.svelte';

  export type Tool = 'select' | 'brush' | 'eraser' | 'eyedropper';

  interface Props {
    keys: KeyGeo[];
    keyColors: KeyColorMap;
    selectedKeys: string[];
    tool: Tool;
    masterBrightness: number;
    live: boolean;
    connected: boolean;
    busy: boolean;
    message: string;
    failed: boolean;
    presets: PerKeyPreset[];
    zones: CustomZone[];
    canUndo: boolean;
    canRedo: boolean;
    onTool: (t: Tool) => void;
    onSelect: (ids: string[]) => void;
    onColors: (next: KeyColorMap, pushHistory?: boolean) => void;
    onMasterBrightness: (b: number) => void;
    onUndo: () => void;
    onRedo: () => void;
    onSavePreset: (name: string) => void;
    onLoadPreset: (preset: PerKeyPreset) => void;
    onDeletePreset: (name: string) => void;
    onSaveZones: (zones: CustomZone[]) => void;
    onStart: () => void;
    onStop: () => void;
    /** Active brush color & brightness exported for stage pointer actions */
    brushRgb: Rgb;
    brushBri: number;
    onBrushChange: (rgb: Rgb, bri: number) => void;
  }

  let {
    keys, keyColors, selectedKeys, tool, masterBrightness, live, connected, busy, message, failed,
    presets, zones, canUndo, canRedo, brushRgb, brushBri,
    onTool, onSelect, onColors, onMasterBrightness, onUndo, onRedo,
    onSavePreset, onLoadPreset, onDeletePreset, onSaveZones, onStart, onStop, onBrushChange,
  }: Props = $props();

  const SWATCHES: Rgb[] = [
    [255, 61, 110], [255, 157, 46], [255, 225, 77], [77, 255, 145],
    [61, 214, 255], [107, 92, 255], [210, 77, 255], [255, 255, 255],
  ];

  // --- Colour conversions (RGB <-> HEX <-> HSV) ---
  const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
  const toHex = (c: Rgb) => '#' + c.map((v) => clamp(Math.round(v), 0, 255).toString(16).padStart(2, '0')).join('');
  const fromHex = (h: string): Rgb | null => {
    const m = /^#?([0-9a-fA-F]{6})$/.exec(h.trim());
    if (!m) return null;
    const n = parseInt(m[1], 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  };

  function rgbToHsv([r, g, b]: Rgb): [number, number, number] {
    r /= 255; g /= 255; b /= 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
    let h = 0;
    if (d !== 0) {
      if (max === r) h = ((g - b) / d) % 6;
      else if (max === g) h = (b - r) / d + 2;
      else h = (r - g) / d + 4;
      h = Math.round(h * 60);
      if (h < 0) h += 360;
    }
    const s = max === 0 ? 0 : Math.round((d / max) * 100);
    const v = Math.round(max * 100);
    return [h, s, v];
  }

  function hsvToRgb(h: number, s: number, v: number): Rgb {
    s /= 100; v /= 100;
    const c = v * s;
    const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
    const m = v - c;
    let [r, g, b] = [0, 0, 0];
    if (h < 60) [r, g, b] = [c, x, 0];
    else if (h < 120) [r, g, b] = [x, c, 0];
    else if (h < 180) [r, g, b] = [0, c, x];
    else if (h < 240) [r, g, b] = [0, x, c];
    else if (h < 300) [r, g, b] = [x, 0, c];
    else [r, g, b] = [c, 0, x];
    return [Math.round((r + m) * 255), Math.round((g + m) * 255), Math.round((b + m) * 255)];
  }

  let hexDraft = $state('');
  let hsv = $derived(rgbToHsv(brushRgb));
  $effect(() => {
    hexDraft = toHex(brushRgb);
  });

  function setRgb(next: Rgb, bri = brushBri) {
    onBrushChange([clamp(Math.round(next[0]), 0, 255), clamp(Math.round(next[1]), 0, 255), clamp(Math.round(next[2]), 0, 255)], bri);
    if (selectedKeys.length > 0 && tool === 'select') {
      applyToKeys(selectedKeys, next, bri);
    }
  }

  function applyToKeys(targets: string[], rgb: Rgb, bri: number) {
    const next = { ...keyColors };
    const b255 = clamp(Math.round((bri / 100) * 255), 0, 255);
    for (const id of targets) {
      next[id] = [rgb[0], rgb[1], rgb[2], b255];
    }
    onColors(next, true);
  }

  function fillKeys(all: boolean) {
    const targets = all || selectedKeys.length === 0 ? keys.map((k) => k.id) : selectedKeys;
    applyToKeys(targets, brushRgb, brushBri);
  }

  function clearKeys(all: boolean) {
    const targets = all || selectedKeys.length === 0 ? keys.map((k) => k.id) : selectedKeys;
    const next = { ...keyColors };
    for (const id of targets) delete next[id];
    onColors(next, true);
  }

  // --- Gradient Paint ---
  let gradA: Rgb = $state([139, 92, 246]);
  let gradB: Rgb = $state([34, 211, 238]);
  function applyGradient() {
    const targetIds = selectedKeys.length > 1 ? new Set(selectedKeys) : new Set(keys.map((k) => k.id));
    const subset = keys.filter((k) => targetIds.has(k.id));
    if (subset.length === 0) return;
    const minX = Math.min(...subset.map((k) => k.cx));
    const maxX = Math.max(...subset.map((k) => k.cx));
    const span = Math.max(0.001, maxX - minX);
    const b255 = clamp(Math.round((brushBri / 100) * 255), 0, 255);
    const next = { ...keyColors };
    for (const k of subset) {
      const u = (k.cx - minX) / span;
      next[k.id] = [
        Math.round(gradA[0] + (gradB[0] - gradA[0]) * u),
        Math.round(gradA[1] + (gradB[1] - gradA[1]) * u),
        Math.round(gradA[2] + (gradB[2] - gradA[2]) * u),
        b255,
      ];
    }
    onColors(next, true);
  }

  // --- Copy / Paste ---
  let clipboardMap: KeyColorMap | null = $state(null);
  let clipboardSingle: [number, number, number, number] | null = $state(null);
  function copyColors() {
    if (selectedKeys.length === 1) {
      clipboardSingle = keyColors[selectedKeys[0]] ?? [0, 0, 0, 0];
      clipboardMap = null;
    } else if (selectedKeys.length > 1) {
      const m: KeyColorMap = {};
      for (const id of selectedKeys) if (keyColors[id]) m[id] = [...keyColors[id]];
      clipboardMap = m;
      clipboardSingle = null;
    } else {
      clipboardMap = structuredClone(keyColors);
      clipboardSingle = null;
    }
  }
  function pasteColors() {
    if (clipboardSingle) {
      const targets = selectedKeys.length ? selectedKeys : keys.map((k) => k.id);
      const next = { ...keyColors };
      for (const id of targets) next[id] = [...clipboardSingle];
      onColors(next, true);
    } else if (clipboardMap) {
      const next = { ...keyColors };
      const targets = selectedKeys.length ? selectedKeys : Object.keys(clipboardMap);
      for (const id of targets) {
        if (clipboardMap[id]) next[id] = [...clipboardMap[id]];
      }
      onColors(next, true);
    }
  }

  // --- Custom Zones ---
  let zoneName = $state('');
  function addCustomZone() {
    const name = zoneName.trim();
    if (!name || selectedKeys.length === 0) return;
    const id = 'zone-' + Date.now().toString(36);
    onSaveZones([...zones, { id, name, keys: [...selectedKeys] }]);
    zoneName = '';
  }
  function removeZone(id: string) {
    onSaveZones(zones.filter((z) => z.id !== id));
  }

  // --- Presets & JSON Export/Import ---
  let presetName = $state('');
  let selectedPreset = $state('');
  let jsonNotice = $state('');
  function submitPreset(ev: SubmitEvent) {
    ev.preventDefault();
    if (!presetName.trim()) return;
    onSavePreset(presetName.trim());
    selectedPreset = presetName.trim();
    presetName = '';
  }

  function exportJson() {
    const payload = JSON.stringify({ version: 1, key_colors: keyColors, zones }, null, 2);
    const blob = new Blob([payload], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${selectedPreset || 'prizma-perkey'}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  function importJson(ev: Event) {
    const file = (ev.target as HTMLInputElement).files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result));
        if (!parsed || typeof parsed !== 'object' || typeof parsed.key_colors !== 'object') {
          jsonNotice = 'Invalid preset JSON';
          return;
        }
        const validIds = new Set(keys.map((k) => k.id));
        const clean: KeyColorMap = {};
        for (const [k, v] of Object.entries(parsed.key_colors)) {
          if (!validIds.has(k) || !Array.isArray(v) || v.length < 3) continue;
          const r = clamp(Number(v[0]) || 0, 0, 255);
          const g = clamp(Number(v[1]) || 0, 0, 255);
          const b = clamp(Number(v[2]) || 0, 0, 255);
          const bri = v.length >= 4 ? clamp(Number(v[3]) || 0, 0, 255) : 255;
          clean[k] = [r, g, b, bri];
        }
        onColors(clean, true);
        jsonNotice = `Imported ${Object.keys(clean).length} keys`;
      } catch {
        jsonNotice = 'Could not parse JSON file';
      }
    };
    reader.readAsText(file);
  }
</script>

<aside class="panel">
  <section class="block">
    <div class="row-between">
      <h3>Tools</h3>
      <div class="mini-row">
        <button class="chip" disabled={!canUndo} onclick={onUndo} title="Undo (Ctrl+Z)">Undo</button>
        <button class="chip" disabled={!canRedo} onclick={onRedo} title="Redo (Ctrl+Y)">Redo</button>
      </div>
    </div>
    <div class="tools">
      <button class:on={tool === 'select'} onclick={() => onTool('select')}>Select</button>
      <button class:on={tool === 'brush'} onclick={() => onTool('brush')}>Brush</button>
      <button class:on={tool === 'eraser'} onclick={() => onTool('eraser')}>Eraser</button>
      <button class:on={tool === 'eyedropper'} onclick={() => onTool('eyedropper')}>Picker</button>
    </div>
    <div class="mini-row">
      <button class="chip" onclick={() => fillKeys(false)}>{selectedKeys.length ? `Fill (${selectedKeys.length})` : 'Fill All'}</button>
      <button class="chip" onclick={() => clearKeys(false)}>{selectedKeys.length ? 'Clear Sel' : 'Clear All'}</button>
      <button class="chip" onclick={copyColors}>Copy</button>
      <button class="chip" disabled={!clipboardMap && !clipboardSingle} onclick={pasteColors}>Paste</button>
    </div>
  </section>

  <section class="block">
    <div class="row-between">
      <h3>Colour</h3>
      <span class="badge">{selectedKeys.length ? `${selectedKeys.length} selected` : 'Brush'}</span>
    </div>
    <div class="swatches">
      {#each SWATCHES as c}
        <button class="sw" style:--c={toHex(c)} class:on={toHex(c) === toHex(brushRgb)} onclick={() => setRgb(c)} aria-label={toHex(c)}></button>
      {/each}
      <label class="sw custom" title="Custom colour">
        <input type="color" value={toHex(brushRgb)} oninput={(e) => { const c = fromHex((e.target as HTMLInputElement).value); if (c) setRgb(c); }} />
      </label>
    </div>

    <div class="inputs">
      <label class="hex-box">
        <span>HEX</span>
        <input
          type="text"
          value={hexDraft}
          maxlength="7"
          oninput={(e) => {
            hexDraft = (e.target as HTMLInputElement).value;
            const c = fromHex(hexDraft);
            if (c) setRgb(c);
          }}
        />
      </label>
      <div class="rgb-row">
        <label>R <input type="number" min="0" max="255" value={brushRgb[0]} oninput={(e) => setRgb([+(e.target as HTMLInputElement).value, brushRgb[1], brushRgb[2]])} /></label>
        <label>G <input type="number" min="0" max="255" value={brushRgb[1]} oninput={(e) => setRgb([brushRgb[0], +(e.target as HTMLInputElement).value, brushRgb[2]])} /></label>
        <label>B <input type="number" min="0" max="255" value={brushRgb[2]} oninput={(e) => setRgb([brushRgb[0], brushRgb[1], +(e.target as HTMLInputElement).value])} /></label>
      </div>
      <div class="rgb-row">
        <label>H <input type="number" min="0" max="360" value={hsv[0]} oninput={(e) => setRgb(hsvToRgb(clamp(+(e.target as HTMLInputElement).value, 0, 360), hsv[1], hsv[2]))} /></label>
        <label>S <input type="number" min="0" max="100" value={hsv[1]} oninput={(e) => setRgb(hsvToRgb(hsv[0], clamp(+(e.target as HTMLInputElement).value, 0, 100), hsv[2]))} /></label>
        <label>V <input type="number" min="0" max="100" value={hsv[2]} oninput={(e) => setRgb(hsvToRgb(hsv[0], hsv[1], clamp(+(e.target as HTMLInputElement).value, 0, 100)))} /></label>
      </div>
    </div>

    <label class="slider">
      <span>Key Brightness <b>{Math.round(brushBri)}%</b></span>
      <input type="range" min="0" max="100" step="1" value={brushBri} oninput={(e) => setRgb(brushRgb, +(e.target as HTMLInputElement).value)} />
    </label>
  </section>

  <section class="block">
    <h3>Gradient Paint</h3>
    <div class="grad-row">
      <input type="color" value={toHex(gradA)} oninput={(e) => { const c = fromHex((e.target as HTMLInputElement).value); if (c) gradA = c; }} aria-label="Gradient start" />
      <span class="grad-bar" style:background={`linear-gradient(90deg, ${toHex(gradA)}, ${toHex(gradB)})`}></span>
      <input type="color" value={toHex(gradB)} oninput={(e) => { const c = fromHex((e.target as HTMLInputElement).value); if (c) gradB = c; }} aria-label="Gradient end" />
      <button class="chip" onclick={applyGradient}>{selectedKeys.length > 1 ? 'Apply Sel' : 'Apply All'}</button>
    </div>
  </section>

  <section class="block">
    <div class="row-between">
      <h3>Zones & Selection</h3>
      <div class="mini-row">
        <button class="chip" onclick={() => onSelect(keys.map((k) => k.id))}>All</button>
        <button class="chip" onclick={() => onSelect([])}>None</button>
      </div>
    </div>
    <div class="zones">
      {#each KEY_GROUPS as g}
        <button class="chip" onclick={() => onSelect([...g.keys])}>{tx(g.name)}</button>
      {/each}
      {#each zones as z (z.id)}
        <span class="zone-pill">
          <button class="chip" onclick={() => onSelect([...z.keys])}>{z.name}</button>
          <button class="del" onclick={() => removeZone(z.id)} aria-label="Delete zone">×</button>
        </span>
      {/each}
    </div>
    <div class="mini-row">
      <input class="txt" placeholder="New group name…" bind:value={zoneName} maxlength="24" />
      <button class="chip" disabled={!zoneName.trim() || selectedKeys.length === 0} onclick={addCustomZone}>Save Group</button>
    </div>
  </section>

  <section class="block">
    <h3>Presets & JSON</h3>
    <form class="mini-row" onsubmit={submitPreset}>
      <input class="txt" placeholder="Preset name…" bind:value={presetName} maxlength="48" />
      <button class="chip strong" type="submit" disabled={!presetName.trim()}>Save</button>
    </form>
    {#if presets.length > 0}
      <div class="mini-row">
        <select
          class="txt"
          value={selectedPreset}
          onchange={(e) => {
            const name = (e.target as HTMLSelectElement).value;
            selectedPreset = name;
            const p = presets.find((x) => x.name === name);
            if (p) onLoadPreset(p);
          }}
        >
          <option value="">Load preset…</option>
          {#each presets as p (p.name)}
            <option value={p.name}>{p.name} ({p.layout_id})</option>
          {/each}
        </select>
        {#if selectedPreset}
          <button class="chip danger" onclick={() => { onDeletePreset(selectedPreset); selectedPreset = ''; }}>Delete</button>
        {/if}
      </div>
    {/if}
    <div class="mini-row">
      <button class="chip" onclick={exportJson}>Export JSON</button>
      <label class="chip upload">Import JSON <input type="file" accept=".json" onchange={importJson} /></label>
    </div>
    {#if jsonNotice}<p class="hint">{jsonNotice}</p>{/if}
  </section>

  <footer class="foot">
    <label class="slider">
      <span>Master Brightness <b>{Math.round(masterBrightness * 100)}%</b></span>
      <input type="range" min="0.05" max="1" step="0.05" value={masterBrightness} oninput={(e) => onMasterBrightness(+(e.target as HTMLInputElement).value)} />
    </label>
    {#if message}<p class="message" class:failed>{message}</p>{/if}
    <div class="actions">
      <button class="primary" disabled={!connected || busy} onclick={onStart}>
        {live ? 'Update Live' : 'Start Live (Volatile)'}
      </button>
      {#if live}
        <button class="ghost" disabled={busy} onclick={onStop}>Stop</button>
      {/if}
    </div>
  </footer>
</aside>

<style>
  .panel { display: flex; flex-direction: column; gap: var(--s4); padding: var(--s4); background: var(--surface); border-left: 1px solid var(--line); overflow-y: auto; }
  .block { display: grid; gap: var(--s2); padding-bottom: var(--s3); border-bottom: 1px solid var(--line); }
  h3 { margin: 0; font-size: 12.5px; font-weight: 700; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .row-between { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); }
  .mini-row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .tools { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
  .tools button { padding: 7px 4px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text-secondary); font-size: 12px; font-weight: 500; cursor: pointer; }
  .tools button.on { border-color: var(--accent); background: var(--accent); color: var(--accent-fg); }
  .chip { padding: 5px 10px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text); font-size: 12px; font-weight: 500; cursor: pointer; }
  .chip:disabled { opacity: 0.4; cursor: not-allowed; }
  .chip.strong { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
  .chip.danger { background: var(--danger-bg); border-color: rgba(217, 74, 74, 0.35); color: var(--danger); }
  .badge { font-size: 11px; color: var(--text-secondary); font-weight: 500; }
  .swatches { display: flex; flex-wrap: wrap; gap: 6px; }
  .sw { width: 22px; height: 22px; border-radius: 6px; border: 2px solid transparent; background: var(--c); cursor: pointer; padding: 0; }
  .sw.on { border-color: #fff; transform: scale(1.08); }
  .sw.custom { background: conic-gradient(#f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); overflow: hidden; }
  .sw.custom input { opacity: 0; width: 100%; height: 100%; cursor: pointer; }
  .inputs { display: grid; gap: 6px; }
  .hex-box, .rgb-row label { display: flex; align-items: center; gap: 6px; font-size: 11.5px; color: var(--muted); }
  .hex-box input, .rgb-row input, .txt { width: 100%; padding: 5px 8px; border-radius: 6px; border: 1px solid var(--line); background: var(--ink); color: var(--text); font-size: 12px; }
  .rgb-row { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .slider { display: grid; gap: 4px; font-size: 12px; color: var(--muted); }
  .slider span { display: flex; justify-content: space-between; }
  .slider b { color: var(--text); }
  .grad-row { display: flex; align-items: center; gap: 8px; }
  .grad-row input[type='color'] { width: 28px; height: 24px; border: none; background: none; padding: 0; cursor: pointer; }
  .grad-bar { flex: 1; height: 14px; border-radius: 999px; border: 1px solid var(--line); }
  .zones { display: flex; flex-wrap: wrap; gap: 5px; }
  .zone-pill { display: inline-flex; align-items: center; }
  .zone-pill .del { margin-left: -4px; padding: 4px 6px; border: 1px solid var(--line); border-left: none; border-radius: 0 7px 7px 0; background: var(--ink); color: var(--muted); cursor: pointer; }
  .upload { position: relative; overflow: hidden; }
  .upload input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .hint { margin: 0; font-size: 11.5px; color: var(--text-secondary); }
  .foot { margin-top: auto; display: grid; gap: var(--s3); }
  .actions { display: flex; gap: var(--s2); }
  .primary { flex: 1; height: 32px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--accent); background: var(--accent); color: var(--accent-fg); font-size: 12.5px; font-weight: 500; cursor: pointer; }
  .primary:disabled { opacity: 0.4; cursor: not-allowed; }
  .ghost { height: 32px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text); font-size: 12.5px; font-weight: 500; cursor: pointer; }
  .message { margin: 0; font-size: 12px; color: var(--ok); }
  .message.failed { color: var(--danger); }
</style>
