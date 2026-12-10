<script lang="ts">
  import { onMount } from 'svelte';
  import { hsv } from '../preview';

  interface Props {
    kind: string;
    fallbackThumb: string;
    active?: boolean;
  }
  let { kind, fallbackThumb, active = true }: Props = $props();

  let canvas: HTMLCanvasElement;
  let visible = false;
  let drawnOnce = false;

  onMount(() => {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const io = new IntersectionObserver((entries) => {
      visible = entries[0]?.isIntersecting ?? false;
    });
    io.observe(canvas);

    let raf = 0;
    let last = 0;
    const draw = (now: number) => {
      raf = requestAnimationFrame(draw);
      if (!visible || document.hidden) return;
      if (!active && drawnOnce) return;
      if (now - last < 66) return;
      last = now;
      drawnOnce = true;
      const t = now / 1000;
      const w = canvas.width;
      const h = canvas.height;
      const cols = 10;
      const rows = 4;
      const cw = w / cols;
      const ch = h / rows;
      ctx.clearRect(0, 0, w, h);

      // Lightweight procedural miniature preview keyed off effect name
      let seed = 0;
      for (let i = 0; i < kind.length; i++) seed = (seed * 31 + kind.charCodeAt(i)) | 0;
      const baseHue = ((seed >>> 0) % 360) / 360;

      for (let r = 0; r < rows; r++) {
        for (let c = 0; c < cols; c++) {
          const nx = c / (cols - 1);
          const ny = r / (rows - 1);
          const wave = 0.5 + 0.5 * Math.sin(nx * 5 - t * 2.6 + ny * 2 + (seed % 7));
          const [rr, gg, bb] = hsv((baseHue + nx * 0.45 + t * 0.14) % 1, 0.9, 0.25 + wave * 0.75);
          ctx.fillStyle = `rgb(${rr | 0},${gg | 0},${bb | 0})`;
          ctx.fillRect(c * cw + 1, r * ch + 1, cw - 2, ch - 2);
        }
      }
    };
    raf = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(raf);
      io.disconnect();
    };
  });
</script>

<canvas bind:this={canvas} width="140" height="36" style:background={fallbackThumb} aria-hidden="true"></canvas>

<style>
  canvas { width: 100%; height: 36px; border-radius: 6px; display: block; }
</style>
