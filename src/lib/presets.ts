import type { Scene } from './api';
import { makeEffect } from './swcatalog';

export interface BuiltinPreset {
  id: string;
  name: string;
  category: 'Gaming' | 'Productivity' | 'Music' | 'Ambient';
  description: string;
  scene: Scene;
}

const fx = (kind: string, colours: [number, number, number][], brightness = 0.65, speed = 1.0) => ({
  ...makeEffect({ kind, uses: { colours: true }, defaults: {} } as never),
  colours,
  brightness,
  speed,
});

export const BUILTIN_PRESETS: BuiltinPreset[] = [
  // Gaming
  {
    id: 'fps-wasd',
    name: 'FPS WASD',
    category: 'Gaming',
    description: 'High-contrast WASD cluster over subtle dark ambient base.',
    scene: {
      layers: [
        { effect: fx('solid', [[24, 28, 36]], 0.35), opacity: 1, blend: 'normal', keys: [], visible: true },
        { effect: fx('solid', [[239, 68, 68]], 0.85), opacity: 1, blend: 'normal', keys: ['W', 'A', 'S', 'D'], visible: true },
      ],
    },
  },
  {
    id: 'competitive-gaming',
    name: 'Competitive Gaming',
    category: 'Gaming',
    description: 'Zero-distraction static cyan WASD + number row.',
    scene: {
      layers: [
        { effect: fx('solid', [[15, 23, 42]], 0.25), opacity: 1, blend: 'normal', keys: [], visible: true },
        { effect: fx('solid', [[56, 189, 248]], 0.8), opacity: 1, blend: 'normal', keys: ['W', 'A', 'S', 'D', '1', '2', '3', '4', 'Space'], visible: true },
      ],
    },
  },
  {
    id: 'cyberpunk',
    name: 'Cyberpunk',
    category: 'Gaming',
    description: 'Opposing neon streams across the 60% keybed.',
    scene: { layers: [{ effect: fx('cyberpunk_flow', [[34, 211, 238], [236, 72, 153]], 0.7, 1.15), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'red-alert',
    name: 'Red Alert',
    category: 'Gaming',
    description: 'Tactical crimson scanner sweep.',
    scene: { layers: [{ effect: fx('scanner', [[220, 38, 38]], 0.75, 1.2), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'tactical-green',
    name: 'Tactical Green',
    category: 'Gaming',
    description: 'Night-vision phosphor radar sweep.',
    scene: { layers: [{ effect: fx('radar_sweep', [[34, 197, 94], [16, 185, 129]], 0.65, 1.0), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'stealth-gaming',
    name: 'Stealth Gaming',
    category: 'Gaming',
    description: 'Low-brightness reactive keypress glow only.',
    scene: { layers: [{ effect: fx('keypress_glow', [[212, 212, 216]], 0.45, 1.1), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  // Productivity
  {
    id: 'coding-focus',
    name: 'Coding Focus',
    category: 'Productivity',
    description: 'Calm cool-white illumination with subtle typing trail.',
    scene: {
      layers: [
        { effect: fx('solid', [[148, 163, 184]], 0.3), opacity: 1, blend: 'normal', keys: [], visible: true },
        { effect: fx('trail', [[244, 244, 245]], 0.65, 1.0), opacity: 0.75, blend: 'add', keys: [], visible: true },
      ],
    },
  },
  {
    id: 'midnight-coding',
    name: 'Midnight Coding',
    category: 'Productivity',
    description: 'Low-glare slate blue static backlight.',
    scene: { layers: [{ effect: fx('solid', [[59, 130, 246]], 0.28), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'warm-study',
    name: 'Warm Study',
    category: 'Productivity',
    description: 'Eye-friendly warm amber desk glow.',
    scene: { layers: [{ effect: fx('solid', [[245, 158, 11]], 0.35), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'minimal-white',
    name: 'Minimal White',
    category: 'Productivity',
    description: 'Clean neutral white backlight.',
    scene: { layers: [{ effect: fx('solid', [[244, 244, 245]], 0.45), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'deep-focus',
    name: 'Deep Focus',
    category: 'Productivity',
    description: 'Slow breathing monochrome silver.',
    scene: { layers: [{ effect: fx('breathing_gradient', [[161, 161, 170], [82, 82, 91]], 0.35, 0.5), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'exam-mode',
    name: 'Exam Mode',
    category: 'Productivity',
    description: 'Static low-brightness typing feedback only.',
    scene: { layers: [{ effect: fx('solid', [[212, 212, 216]], 0.2), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  // Music
  {
    id: 'heavy-bass',
    name: 'Heavy Bass',
    category: 'Music',
    description: 'Bass & kick transient radial pulse.',
    scene: { layers: [{ effect: fx('heavy_bass', [[239, 68, 68], [168, 85, 247]], 0.75, 1.1), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'phonk-preset',
    name: 'Phonk',
    category: 'Music',
    description: 'Aggressive bass shockwave for phonk tracks.',
    scene: { layers: [{ effect: fx('bass_shockwave', [[244, 63, 94], [56, 189, 248]], 0.8, 1.25), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'hip-hop',
    name: 'Hip-Hop',
    category: 'Music',
    description: '20–60 Hz sub-bass wave.',
    scene: { layers: [{ effect: fx('sub_bass_wave', [[245, 158, 11], [236, 72, 153]], 0.7, 1.0), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'edm-festival',
    name: 'EDM Festival',
    category: 'Music',
    description: 'BPM-locked beat tunnel.',
    scene: { layers: [{ effect: fx('beat_tunnel', [[34, 211, 238], [168, 85, 247]], 0.8, 1.2), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'lofi-night',
    name: 'Lo-Fi Night',
    category: 'Music',
    description: 'Gentle aurora curtains synced to mids.',
    scene: { layers: [{ effect: fx('aurora_audio', [[56, 189, 248], [52, 211, 153]], 0.55, 0.75), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'cinematic-audio',
    name: 'Cinematic Audio',
    category: 'Music',
    description: 'Harmonic interference waves for scores.',
    scene: { layers: [{ effect: fx('harmonic_waves', [[99, 102, 241], [56, 189, 248]], 0.65, 0.9), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  // Ambient
  {
    id: 'northern-lights',
    name: 'Northern Lights',
    category: 'Ambient',
    description: 'Flowing aurora borealis curtains.',
    scene: { layers: [{ effect: fx('aurora', [[20, 255, 160], [40, 120, 255]], 0.6, 0.85), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'ocean',
    name: 'Ocean',
    category: 'Ambient',
    description: 'Rolling deep-sea cyan swells.',
    scene: { layers: [{ effect: fx('ocean_waves', [[14, 165, 233], [30, 58, 138]], 0.6, 0.8), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'sunset',
    name: 'Sunset',
    category: 'Ambient',
    description: 'Warm shifting horizon gradient.',
    scene: { layers: [{ effect: fx('sunset', [[249, 115, 22], [244, 63, 94]], 0.6, 0.7), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'deep-space',
    name: 'Deep Space',
    category: 'Ambient',
    description: 'Slow cosmic nebula drift.',
    scene: { layers: [{ effect: fx('nebula', [[99, 102, 241], [56, 189, 248]], 0.55, 0.75), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'volcanic',
    name: 'Volcanic',
    category: 'Ambient',
    description: 'Glowing molten crust diffusion.',
    scene: { layers: [{ effect: fx('lava_flow', [[220, 38, 38], [251, 146, 60]], 0.65, 0.8), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'ice-blue',
    name: 'Ice Blue',
    category: 'Ambient',
    description: 'Crisp winter snowfall.',
    scene: { layers: [{ effect: fx('snowfall', [[186, 230, 253], [224, 242, 254]], 0.55, 0.85), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'monochrome',
    name: 'Monochrome',
    category: 'Ambient',
    description: 'Minimalist silver-white shimmer.',
    scene: { layers: [{ effect: fx('stars', [[228, 228, 231]], 0.45, 0.7), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
  {
    id: 'forest',
    name: 'Forest',
    category: 'Ambient',
    description: 'Canopy light with firefly pulses.',
    scene: { layers: [{ effect: fx('forest_glow', [[22, 163, 74], [250, 204, 21]], 0.55, 0.8), opacity: 1, blend: 'normal', keys: [], visible: true }] },
  },
];
