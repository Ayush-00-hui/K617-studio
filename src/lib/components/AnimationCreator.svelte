<script lang="ts">
  import type { Blend, CreatorProject, Easing, Keyframe, Rgb, TimelineClip, TimelineTrack } from '../api';
  import { BLENDS } from '../swcatalog';
  import { tx } from '../i18n.svelte';

  interface Props {
    clip: TimelineClip;
    masterBrightness: number;
    playing: boolean;
    scrubTime: number;
    selectedKeys: string[];
    projects: CreatorProject[];
    canUndo: boolean;
    canRedo: boolean;
    live: boolean;
    connected: boolean;
    busy: boolean;
    message: string;
    failed: boolean;
    onClip: (next: TimelineClip, pushHistory?: boolean) => void;
    onMasterBrightness: (b: number) => void;
    onPlayToggle: () => void;
    onStopScrub: () => void;
    onScrub: (t: number) => void;
    onUndo: () => void;
    onRedo: () => void;
    onSaveProject: (name: string) => void;
    onLoadProject: (p: CreatorProject) => void;
    onDeleteProject: (name: string) => void;
    onStartLive: () => void;
    onStopLive: () => void;
  }

  let {
    clip, masterBrightness, playing, scrubTime, selectedKeys, projects,
    canUndo, canRedo, live, connected, busy, message, failed,
    onClip, onMasterBrightness, onPlayToggle, onStopScrub, onScrub,
    onUndo, onRedo, onSaveProject, onLoadProject, onDeleteProject, onStartLive, onStopLive,
  }: Props = $props();

  let selTrackIdx = $state(0);
  let selKfId = $state('');
  let projName = $state('');
  let selProjName = $state('');
  let jsonNotice = $state('');

  let track = $derived(clip.tracks[selTrackIdx] ?? clip.tracks[0]);
  let keyframe = $derived(track?.keyframes.find((k) => k.id === selKfId) ?? track?.keyframes[0] ?? null);

  const uid = () => Math.random().toString(36).slice(2, 9);
  const toHex = (c: Rgb) => '#' + c.map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('');
  const fromHex = (h: string): Rgb | null => {
    const m = /^#?([0-9a-fA-F]{6})$/.exec(h.trim());
    if (!m) return null;
    const n = parseInt(m[1], 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  };

  function setClip(patch: Partial<TimelineClip>, push = true) {
    onClip({ ...clip, ...patch }, push);
  }

  function setTrack(i: number, patch: Partial<TimelineTrack>, push = true) {
    onClip({ ...clip, tracks: clip.tracks.map((t, j) => (j === i ? { ...t, ...patch } : t)) }, push);
  }

  function addTrack(useSelectedKeys: boolean) {
    const keys = useSelectedKeys && selectedKeys.length ? [...selectedKeys] : [];
    const name = keys.length ? (keys.length === 1 ? `Key: ${keys[0]}` : `Zone (${keys.length})`) : `Track ${clip.tracks.length + 1}`;
    const nt: TimelineTrack = {
      id: uid(),
      name,
      keys,
      blend: clip.tracks.length ? 'add' : 'normal',
      visible: true,
      generator: null,
      music_reactive: null,
      keyframes: [
        { id: uid(), time: 0, color: [139, 92, 246], brightness: 1, easing: 'ease_in_out' },
        { id: uid(), time: Math.max(0.5, clip.duration * 0.5), color: [34, 211, 238], brightness: 1, easing: 'ease_in_out' },
      ],
    };
    onClip({ ...clip, tracks: [...clip.tracks, nt] }, true);
    selTrackIdx = clip.tracks.length;
    selKfId = nt.keyframes[0].id;
  }

  function moveTrack(i: number, by: number) {
    const j = i + by;
    if (j < 0 || j >= clip.tracks.length) return;
    const tracks = [...clip.tracks];
    [tracks[i], tracks[j]] = [tracks[j], tracks[i]];
    onClip({ ...clip, tracks }, true);
    selTrackIdx = j;
  }

  function removeTrack(i: number) {
    if (clip.tracks.length <= 1) return;
    onClip({ ...clip, tracks: clip.tracks.filter((_, j) => j !== i) }, true);
    selTrackIdx = Math.max(0, Math.min(selTrackIdx, clip.tracks.length - 2));
  }

  function addKeyframe(time = scrubTime) {
    if (!track) return;
    const kf: Keyframe = {
      id: uid(),
      time: Math.max(0, Math.min(clip.duration, +time.toFixed(2))),
      color: keyframe ? [...keyframe.color] as Rgb : [34, 211, 238],
      brightness: keyframe ? keyframe.brightness : 1,
      easing: keyframe ? keyframe.easing : 'linear',
    };
    setTrack(selTrackIdx, { keyframes: [...track.keyframes, kf] }, true);
    selKfId = kf.id;
  }

  function updateKeyframe(patch: Partial<Keyframe>, push = true) {
    if (!track || !keyframe) return;
    setTrack(
      selTrackIdx,
      { keyframes: track.keyframes.map((k) => (k.id === keyframe.id ? { ...k, ...patch } : k)) },
      push,
    );
  }

  function deleteKeyframe() {
    if (!track || !keyframe || track.keyframes.length <= 1) return;
    const rest = track.keyframes.filter((k) => k.id !== keyframe.id);
    setTrack(selTrackIdx, { keyframes: rest }, true);
    selKfId = rest[0]?.id ?? '';
  }

  // Dragging keyframes horizontally on the timeline lane
  let dragging: { trackIdx: number; kfId: string; rect: DOMRect } | null = null;
  function startKfDrag(ev: PointerEvent, trackIdx: number, kfId: string) {
    ev.stopPropagation();
    const el = (ev.currentTarget as HTMLElement).parentElement;
    if (!el) return;
    selTrackIdx = trackIdx;
    selKfId = kfId;
    (ev.currentTarget as HTMLElement).setPointerCapture(ev.pointerId);
    dragging = { trackIdx, kfId, rect: el.getBoundingClientRect() };
  }
  function moveKfDrag(ev: PointerEvent) {
    if (!dragging) return;
    const u = Math.max(0, Math.min(1, (ev.clientX - dragging.rect.left) / dragging.rect.width));
    const time = +(u * clip.duration).toFixed(2);
    const t = clip.tracks[dragging.trackIdx];
    if (!t) return;
    onClip(
      {
        ...clip,
        tracks: clip.tracks.map((tr, j) =>
          j === dragging!.trackIdx
            ? { ...tr, keyframes: tr.keyframes.map((k) => (k.id === dragging!.kfId ? { ...k, time } : k)) }
            : tr,
        ),
      },
      false,
    );
  }
  function endKfDrag() {
    if (dragging) {
      dragging = null;
      onClip(clip, true);
    }
  }

  function exportJson() {
    const payload = JSON.stringify({ version: 1, clip }, null, 2);
    const blob = new Blob([payload], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${selProjName || 'prizma-animation'}.json`;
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
        const c = parsed?.clip ?? parsed;
        if (!c || typeof c.duration !== 'number' || !Array.isArray(c.tracks)) {
          jsonNotice = 'Invalid animation JSON';
          return;
        }
        onClip(
          {
            duration: Math.max(0.5, Math.min(60, Number(c.duration) || 4)),
            looping: Boolean(c.looping ?? true),
            speed: Math.max(0.25, Math.min(4, Number(c.speed) || 1)),
            tracks: c.tracks,
          },
          true,
        );
        jsonNotice = `Imported ${c.tracks.length} tracks`;
      } catch {
        jsonNotice = 'Could not parse JSON';
      }
    };
    reader.readAsText(file);
  }
</script>

<aside class="panel">
  <section class="block">
    <div class="row-between">
      <h3>Transport</h3>
      <div class="mini-row">
        <button class="chip" disabled={!canUndo} onclick={onUndo}>Undo</button>
        <button class="chip" disabled={!canRedo} onclick={onRedo}>Redo</button>
      </div>
    </div>
    <div class="mini-row">
      <button class="chip strong" onclick={onPlayToggle}>{playing ? 'Pause' : 'Play'}</button>
      <button class="chip" onclick={onStopScrub}>Reset 0s</button>
      <label class="check"><input type="checkbox" checked={clip.looping} onchange={(e) => setClip({ looping: (e.target as HTMLInputElement).checked })} /> Loop</label>
    </div>
    <label class="slider">
      <span>Scrub <b>{scrubTime.toFixed(2)}s / {clip.duration.toFixed(1)}s</b></span>
      <input type="range" min="0" max={clip.duration} step="0.05" value={scrubTime} oninput={(e) => onScrub(+(e.target as HTMLInputElement).value)} />
    </label>
    <div class="two-col">
      <label class="slider"><span>Duration <b>{clip.duration.toFixed(1)}s</b></span><input type="range" min="1" max="20" step="0.5" value={clip.duration} oninput={(e) => setClip({ duration: +(e.target as HTMLInputElement).value })} /></label>
      <label class="slider"><span>Speed <b>{clip.speed.toFixed(2)}×</b></span><input type="range" min="0.25" max="3" step="0.05" value={clip.speed} oninput={(e) => setClip({ speed: +(e.target as HTMLInputElement).value })} /></label>
    </div>
  </section>

  <section class="block">
    <div class="row-between">
      <h3>Tracks ({clip.tracks.length})</h3>
      <div class="mini-row">
        <button class="chip" onclick={() => addTrack(false)}>+ All Keys</button>
        <button class="chip" disabled={selectedKeys.length === 0} onclick={() => addTrack(true)}>+ Sel ({selectedKeys.length})</button>
      </div>
    </div>
    <div class="tracks">
      {#each clip.tracks as tr, i (tr.id)}
        <div class="track-row" class:sel={i === selTrackIdx}>
          <div class="track-head">
            <button class="tname" onclick={() => { selTrackIdx = i; selKfId = tr.keyframes[0]?.id ?? ''; }}>
              {tr.name} <small>({tr.keys.length ? `${tr.keys.length}k` : 'All'})</small>
            </button>
            <button class="icon" onclick={() => setTrack(i, { visible: !tr.visible })} title="Toggle visibility">{tr.visible ? '👁' : '🚫'}</button>
            <button class="icon" onclick={() => moveTrack(i, -1)} disabled={i === 0}>↑</button>
            <button class="icon" onclick={() => moveTrack(i, 1)} disabled={i === clip.tracks.length - 1}>↓</button>
            <button class="icon" onclick={() => removeTrack(i)} disabled={clip.tracks.length <= 1}>×</button>
          </div>
          <div
            class="lane"
            role="button"
            tabindex="0"
            ondblclick={(e) => {
              const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
              const u = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
              selTrackIdx = i;
              addKeyframe(u * clip.duration);
            }}
            onkeydown={() => {}}
          >
            <span class="playhead" style:left={`${(scrubTime / clip.duration) * 100}%`}></span>
            {#each tr.keyframes as kf (kf.id)}
              <button
                class="kf"
                class:active={kf.id === selKfId && i === selTrackIdx}
                style:left={`${(kf.time / clip.duration) * 100}%`}
                style:background={toHex(kf.color)}
                onpointerdown={(e) => startKfDrag(e, i, kf.id)}
                onpointermove={moveKfDrag}
                onpointerup={endKfDrag}
                title={`${kf.time.toFixed(2)}s`}
              ></button>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  </section>

  {#if track}
    <section class="block">
      <div class="row-between">
        <h3>Track & Keyframe</h3>
        <div class="mini-row">
          <button class="chip" onclick={() => addKeyframe()}>+ Keyframe</button>
          <button class="chip danger" disabled={track.keyframes.length <= 1} onclick={deleteKeyframe}>Del KF</button>
        </div>
      </div>
      <div class="two-col">
        <label class="field">
          <span>Blend</span>
          <select value={track.blend} onchange={(e) => setTrack(selTrackIdx, { blend: (e.target as HTMLSelectElement).value as Blend })}>
            {#each BLENDS as b}<option value={b.id}>{tx(b.name)}</option>{/each}
          </select>
        </label>
        <label class="field">
          <span>Generator</span>
          <select value={track.generator ?? ''} onchange={(e) => setTrack(selTrackIdx, { generator: (e.target as HTMLSelectElement).value || null })}>
            <option value="">Keyframes</option>
            <option value="wave">Wave</option>
            <option value="particle">Particles</option>
          </select>
        </label>
      </div>
      <div class="two-col">
        <label class="field">
          <span>Music Sync</span>
          <select value={track.music_reactive ?? ''} onchange={(e) => setTrack(selTrackIdx, { music_reactive: (e.target as HTMLSelectElement).value || null })}>
            <option value="">None</option>
            <option value="bass">Bass</option>
            <option value="sub_bass">Sub-Bass</option>
            <option value="kick">Kick</option>
            <option value="snare">Snare</option>
            <option value="level">Overall Level</option>
          </select>
        </label>
        <button class="chip" disabled={selectedKeys.length === 0} onclick={() => setTrack(selTrackIdx, { keys: [...selectedKeys] })}>
          Assign {selectedKeys.length} Keys
        </button>
      </div>
      {#if keyframe}
        <div class="kf-edit">
          <input type="color" value={toHex(keyframe.color)} oninput={(e) => { const c = fromHex((e.target as HTMLInputElement).value); if (c) updateKeyframe({ color: c }); }} />
          <label class="field">
            <span>Easing</span>
            <select value={keyframe.easing} onchange={(e) => updateKeyframe({ easing: (e.target as HTMLSelectElement).value as Easing })}>
              <option value="linear">Linear</option>
              <option value="ease_in">Ease In</option>
              <option value="ease_out">Ease Out</option>
              <option value="ease_in_out">Ease In-Out</option>
              <option value="step">Step</option>
            </select>
          </label>
          <label class="slider"><span>Bri <b>{Math.round(keyframe.brightness * 100)}%</b></span><input type="range" min="0" max="1" step="0.05" value={keyframe.brightness} oninput={(e) => updateKeyframe({ brightness: +(e.target as HTMLInputElement).value })} /></label>
        </div>
      {/if}
    </section>
  {/if}

  <section class="block">
    <h3>Projects & JSON</h3>
    <form class="mini-row" onsubmit={(e) => { e.preventDefault(); if (projName.trim()) { onSaveProject(projName.trim()); selProjName = projName.trim(); projName = ''; } }}>
      <input class="txt" placeholder="Project name…" bind:value={projName} maxlength="48" />
      <button class="chip strong" type="submit" disabled={!projName.trim()}>Save</button>
    </form>
    {#if projects.length > 0}
      <div class="mini-row">
        <select class="txt" value={selProjName} onchange={(e) => { selProjName = (e.target as HTMLSelectElement).value; const p = projects.find((x) => x.name === selProjName); if (p) onLoadProject(p); }}>
          <option value="">Load project…</option>
          {#each projects as p (p.name)}<option value={p.name}>{p.name}</option>{/each}
        </select>
        {#if selProjName}
          <button class="chip" onclick={() => onSaveProject(`${selProjName} Copy`)}>Dup</button>
          <button class="chip danger" onclick={() => { onDeleteProject(selProjName); selProjName = ''; }}>Del</button>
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
    <label class="slider"><span>Master Brightness <b>{Math.round(masterBrightness * 100)}%</b></span><input type="range" min="0.05" max="1" step="0.05" value={masterBrightness} oninput={(e) => onMasterBrightness(+(e.target as HTMLInputElement).value)} /></label>
    {#if message}<p class="message" class:failed>{message}</p>{/if}
    <div class="actions">
      <button class="primary" disabled={!connected || busy} onclick={onStartLive}>
        {live ? 'Live Active' : 'Stream Live (Volatile)'}
      </button>
      {#if live}
        <button class="ghost" disabled={busy} onclick={onStopLive}>Stop</button>
      {/if}
    </div>
  </footer>
</aside>

<style>
  .panel { display: flex; flex-direction: column; gap: 10px; padding: var(--s4); background: var(--surface); border-left: 1px solid var(--line); overflow-y: auto; }
  .block { display: grid; gap: 7px; padding-bottom: 9px; border-bottom: 1px solid var(--line); }
  h3 { margin: 0; font-size: 12px; font-weight: 700; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .row-between { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .mini-row { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; }
  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; align-items: end; }
  .chip { padding: 5px 9px; border-radius: var(--r-sm); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text); font-size: 11.5px; font-weight: 500; cursor: pointer; }
  .chip:disabled { opacity: 0.4; cursor: not-allowed; }
  .chip.strong { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
  .chip.danger { background: var(--danger-bg); border-color: rgba(217, 74, 74, 0.35); color: var(--danger); }
  .tracks { display: grid; gap: 6px; max-height: 170px; overflow-y: auto; }
  .track-row { padding: 6px; border-radius: var(--r-md); background: var(--bg-main); border: 1px solid var(--border); display: grid; gap: 5px; }
  .track-row.sel { border-color: var(--accent); }
  .track-head { display: flex; align-items: center; gap: 4px; }
  .tname { flex: 1; text-align: left; background: none; border: none; color: var(--text); font-size: 11.5px; font-weight: 600; cursor: pointer; padding: 0; }
  .tname small { color: var(--muted); }
  .icon { background: none; border: none; color: var(--muted); cursor: pointer; font-size: 12px; padding: 2px 4px; }
  .lane { position: relative; height: 22px; border-radius: var(--r-sm); background: var(--bg-main); border: 1px solid var(--border); cursor: crosshair; }
  .playhead { position: absolute; top: 0; bottom: 0; width: 2px; background: var(--danger); pointer-events: none; }
  .kf { position: absolute; top: 50%; transform: translate(-50%, -50%) rotate(45deg); width: 10px; height: 10px; border: 1.5px solid #fff; border-radius: 2px; cursor: ew-resize; padding: 0; }
  .kf.active { box-shadow: 0 0 0 2px var(--accent); }
  .kf-edit { display: grid; grid-template-columns: auto 1fr 1fr; gap: 8px; align-items: center; }
  .kf-edit input[type='color'] { width: 32px; height: 28px; border: none; background: none; padding: 0; cursor: pointer; }
  .field { display: grid; gap: 2px; font-size: 11px; color: var(--muted); }
  .field select, .txt { width: 100%; padding: 5px 7px; border-radius: 6px; border: 1px solid var(--line); background: var(--ink); color: var(--text); font-size: 11.5px; }
  .slider { display: grid; gap: 2px; font-size: 11.5px; color: var(--muted); }
  .slider span { display: flex; justify-content: space-between; }
  .slider b { color: var(--text); }
  .check { display: flex; align-items: center; gap: 5px; font-size: 11.5px; color: var(--text); cursor: pointer; }
  .upload { position: relative; overflow: hidden; }
  .upload input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .hint { margin: 0; font-size: 11px; color: var(--text-secondary); }
  .foot { margin-top: auto; display: grid; gap: 8px; }
  .actions { display: flex; gap: 8px; }
  .primary { flex: 1; height: 32px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--accent); background: var(--accent); color: var(--accent-fg); font-size: 12.5px; font-weight: 500; cursor: pointer; }
  .primary:disabled { opacity: 0.4; cursor: not-allowed; }
  .ghost { height: 32px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg-elevated); color: var(--text); font-size: 12.5px; font-weight: 500; cursor: pointer; }
  .message { margin: 0; font-size: 12px; color: var(--ok); }
  .message.failed { color: var(--danger); }
</style>
