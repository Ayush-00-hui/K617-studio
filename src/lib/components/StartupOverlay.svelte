<script lang="ts">
  import { onMount } from 'svelte';
  import gsap from 'gsap';
  import type { StartupMode } from '../motion/director';

  interface Props {
    active: boolean;
    mode: StartupMode;
    reducedMotion: boolean;
    connected: boolean;
    statusText: string;
    onSkip: () => void;
    onComplete: () => void;
  }

  let {
    active,
    mode,
    reducedMotion,
    connected,
    statusText,
    onSkip,
    onComplete,
  }: Props = $props();

  let rootEl = $state<HTMLDivElement | null>(null);
  let wordmarkEl = $state<HTMLDivElement | null>(null);
  let sweepEl = $state<HTMLDivElement | null>(null);
  let statusEl = $state<HTMLDivElement | null>(null);

  onMount(() => {
    if (!active || mode === 'off' || reducedMotion) {
      onComplete();
      return;
    }

    const quick = mode === 'quick';
    const ctx = gsap.context(() => {
      const tl = gsap.timeline({
        onComplete: () => onComplete(),
      });

      if (quick) {
        tl.fromTo(
          wordmarkEl,
          { opacity: 0, y: 6, letterSpacing: '0.24em' },
          { opacity: 1, y: 0, letterSpacing: '0.16em', duration: 0.35, ease: 'power2.out' },
        )
          .to(rootEl, { opacity: 0, duration: 0.38, ease: 'power2.inOut' }, '+=0.15');
        return;
      }

      // Stage A: Seamless near-black Brand Reveal with subtle light sweep (~0.95s)
      tl.fromTo(
        wordmarkEl,
        { opacity: 0, y: 8, letterSpacing: '0.28em' },
        { opacity: 1, y: 0, letterSpacing: '0.18em', duration: 0.65, ease: 'power3.out' },
      )
        .fromTo(
          sweepEl,
          { xPercent: -110, opacity: 0 },
          { xPercent: 120, opacity: 0.75, duration: 0.75, ease: 'power2.inOut' },
          '-=0.35',
        )
        .fromTo(
          statusEl,
          { opacity: 0, y: 4 },
          { opacity: 1, y: 0, duration: 0.35, ease: 'power2.out' },
          '-=0.45',
        )
        // Fade overlay smoothly into the live 3D Stage B/C/D sequence (never destroys WebGL)
        .to(
          [wordmarkEl, statusEl],
          { opacity: 0, y: -6, duration: 0.42, ease: 'power2.in' },
          '+=0.25',
        )
        .to(rootEl, { opacity: 0, duration: 0.55, ease: 'power2.inOut' }, '-=0.2');
    }, rootEl ?? undefined);

    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        ctx.revert();
        onSkip();
      }
    };
    window.addEventListener('keydown', onKey);

    return () => {
      window.removeEventListener('keydown', onKey);
      ctx.revert();
    };
  });
</script>

{#if active}
  <div class="startup-overlay" bind:this={rootEl} role="status" aria-live="polite">
    <div class="brand-lockup" bind:this={wordmarkEl}>
      <div class="wordmark">
        K617 STUDIO
        <div class="sweep" bind:this={sweepEl}></div>
      </div>
      <div class="tagline">ADVANCED RGB CONTROL</div>
    </div>

    <div class="init-status" bind:this={statusEl}>
      <span class="dot" class:on={connected}></span>
      <span>{statusText}</span>
    </div>

    <button class="skip-btn" onclick={onSkip} title="Skip intro (Esc)">
      Skip <kbd>Esc</kbd>
    </button>
  </div>
{/if}

<style>
  .startup-overlay {
    position: fixed;
    inset: 0;
    z-index: 90;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    background: #090a0b;
    pointer-events: auto;
    user-select: none;
  }

  .brand-lockup {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }

  .wordmark {
    position: relative;
    overflow: hidden;
    font-size: 26px;
    font-weight: 600;
    letter-spacing: 0.18em;
    color: #f0f1f2;
    padding: 4px 8px;
  }

  .sweep {
    position: absolute;
    inset: 0;
    width: 45%;
    background: linear-gradient(
      105deg,
      transparent 0%,
      rgba(255, 255, 255, 0.22) 50%,
      transparent 100%
    );
    pointer-events: none;
  }

  .tagline {
    font-size: 10px;
    font-weight: 500;
    letter-spacing: 0.34em;
    color: #7c828a;
  }

  .init-status {
    position: absolute;
    bottom: 44px;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: #92989f;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #62676e;
    transition: background 200ms ease;
  }
  .dot.on {
    background: #4daa82;
  }

  .skip-btn {
    position: absolute;
    top: 20px;
    right: 20px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    border-radius: 6px;
    border: 1px solid #2a2d31;
    background: #141517;
    color: #a1a7af;
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: color 140ms ease, border-color 140ms ease;
  }
  .skip-btn:hover {
    color: #f0f1f2;
    border-color: #3f444a;
  }
  .skip-btn kbd {
    font-family: inherit;
    font-size: 10px;
    padding: 1px 4px;
    border-radius: 4px;
    background: #1f2225;
    color: #8c929a;
  }
</style>
