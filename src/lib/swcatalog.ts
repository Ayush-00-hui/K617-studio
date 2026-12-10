import type { Blend, Layer, Rgb, SwEffect } from './api';
import { tx, type L } from './i18n.svelte';

export type Group = 'anim' | 'react' | 'audio' | 'system' | 'screen';
export type LibraryCategory = 'space' | 'natural' | 'fire' | 'cyberpunk' | 'motion' | 'abstract';

export interface SwInfo {
  kind: string;
  name: L;
  group: Group;
  category?: LibraryCategory;
  desc: L;
  /** controls this effect uses */
  uses: {
    colours?: boolean;
    direction?: string[];
    scale?: boolean;
    intensity?: boolean;
    density?: boolean;
    trail?: boolean;
    frequency?: boolean;
    randomness?: boolean;
  };
  defaults: Partial<SwEffect>;
  /** static thumbnail */
  thumb: string;
}

export const LIBRARY_CATEGORIES: { id: LibraryCategory; name: L }[] = [
  { id: 'space', name: { tr: 'Uzay ve Kozmik', en: 'Space & Cosmic' } },
  { id: 'natural', name: { tr: 'Doğa', en: 'Natural' } },
  { id: 'fire', name: { tr: 'Ateş ve Enerji', en: 'Fire & Energy' } },
  { id: 'cyberpunk', name: { tr: 'Cyberpunk', en: 'Cyberpunk' } },
  { id: 'motion', name: { tr: 'Hareket', en: 'Motion' } },
  { id: 'abstract', name: { tr: 'Parçacık ve Soyut', en: 'Particle & Abstract' } },
];

export const GROUPS: { id: Group; name: L }[] = [
  { id: 'anim', name: { tr: 'Animasyonlar', en: 'Animations' } },
  { id: 'react', name: { tr: 'Tuşa basınca', en: 'On key press' } },
  { id: 'audio', name: { tr: 'Müzik', en: 'Music' } },
  { id: 'system', name: { tr: 'Sistem', en: 'System' } },
  { id: 'screen', name: { tr: 'Ekran', en: 'Screen' } },
];

const SPECTRUM = 'linear-gradient(90deg,#ff3d6e,#ff9d2e,#ffe14d,#4dff91,#3dd6ff,#6b5cff,#d24dff)';

export const SW: SwInfo[] = [
  { kind: 'solid', name: { tr: 'Düz renk', en: 'Solid colour' }, group: 'anim', category: 'abstract', desc: { tr: 'Seçtiğin tuşlar tek renkte sabit yanar. WASD gibi vurgular için.', en: 'The keys you pick glow in one steady colour. Made for highlights like WASD.' }, uses: { colours: true }, defaults: { colours: [[255, 40, 60]] }, thumb: 'linear-gradient(90deg,#ff2840,#ff2840)' },
  { kind: 'wave', name: { tr: 'Gökkuşağı dalgası', en: 'Rainbow wave' }, group: 'anim', category: 'motion', desc: { tr: 'Renkler seçtiğin yönde akar.', en: 'Colours flow in the direction you pick.' }, uses: { colours: true, direction: ['right', 'left', 'up', 'down', 'diag', 'out', 'in'], scale: true }, defaults: { direction: 'right' }, thumb: SPECTRUM },
  { kind: 'spiral', name: { tr: 'Sarmal', en: 'Spiral' }, group: 'anim', category: 'motion', desc: { tr: 'Renkler ortadan sarmal çizerek döner.', en: 'Colours spin out from the middle in a spiral.' }, uses: { colours: true, direction: ['right', 'left'], scale: true }, defaults: {}, thumb: 'conic-gradient(from 90deg,#ff3d6e,#ffe14d,#4dff91,#3dd6ff,#d24dff,#ff3d6e)' },
  { kind: 'aurora', name: { tr: 'Aurora', en: 'Aurora' }, group: 'anim', category: 'natural', desc: { tr: 'Kuzey ışıkları gibi yumuşak renk perdeleri.', en: 'Soft curtains of colour, like the northern lights.' }, uses: { colours: true, scale: true }, defaults: { speed: 0.8 }, thumb: 'linear-gradient(120deg,#0b3,#14ffa0 30%,#2878ff 60%,#aa3cff)' },
  { kind: 'plasma', name: { tr: 'Plazma', en: 'Plasma' }, group: 'anim', category: 'fire', desc: { tr: 'Kıvrılan, iç içe geçen renk dalgaları.', en: 'Swirling, interlocking waves of colour.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'radial-gradient(circle at 30% 40%,#ff3dcb,transparent 45%),radial-gradient(circle at 70% 60%,#3dd6ff,transparent 45%),#2a1a5a' },
  { kind: 'breathe', name: { tr: 'Nefes gradyanı', en: 'Breathing gradient' }, group: 'anim', category: 'abstract', desc: { tr: 'Renkler arasında nefes alır gibi geçiş yapar.', en: 'Breathes slowly from one colour to the next.' }, uses: { colours: true }, defaults: { colours: [[255, 61, 110], [61, 214, 255]] }, thumb: 'linear-gradient(90deg,#ff3d6e,#1a1630 50%,#3dd6ff)' },
  { kind: 'stars', name: { tr: 'Yıldız tozu', en: 'Stardust' }, group: 'anim', category: 'abstract', desc: { tr: 'Tuşlar rastgele yıldız gibi parlar.', en: 'Keys sparkle at random, like stars.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle at 20% 30%,#fff 0 2px,transparent 3px),radial-gradient(circle at 70% 60%,#ffe14d 0 2px,transparent 3px),radial-gradient(circle at 45% 80%,#3dd6ff 0 2px,transparent 3px),#120f20' },
  { kind: 'matrix', name: { tr: 'Matrix yağmuru', en: 'Matrix rain' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Yeşil karakter yağmuru gibi düşen ışık.', en: 'Light falling like green code rain.' }, uses: { colours: true }, defaults: {}, thumb: 'repeating-linear-gradient(90deg,#062,#062 6px,#28ff5a 7px,#062 9px)' },
  { kind: 'fire', name: { tr: 'Ateş', en: 'Fire' }, group: 'anim', category: 'fire', desc: { tr: 'Alt sıradan yükselen alevler.', en: 'Flames rising from the bottom row.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(0deg,#ffd23c,#ff2800 45%,#300)' },
  // --- Space & Cosmic ---
  { kind: 'galaxy', name: { tr: 'Galaksi', en: 'Galaxy' }, group: 'anim', category: 'space', desc: { tr: 'Dönen spiral kollar ve parlak çekirdek.', en: 'Rotating spiral arms with glowing galactic core.' }, uses: { colours: true, direction: ['right', 'left'], scale: true, intensity: true }, defaults: {}, thumb: 'conic-gradient(#8b5cf6,#22d3ee,#ec4899,#8b5cf6)' },
  { kind: 'nebula', name: { tr: 'Nebula', en: 'Nebula' }, group: 'anim', category: 'space', desc: { tr: 'Çok katmanlı kozmik gaz bulutları.', en: 'Layered procedural cosmic gas clouds.' }, uses: { colours: true, scale: true, intensity: true }, defaults: {}, thumb: 'radial-gradient(circle at 30% 40%,#db2777,transparent 50%),radial-gradient(circle at 70% 60%,#06b6d4,transparent 50%),#1e1b4b' },
  { kind: 'black_hole', name: { tr: 'Kara Delik', en: 'Black Hole' }, group: 'anim', category: 'space', desc: { tr: 'Olay ufku etrafında dönen yığılma halkası.', en: 'Swirling accretion ring around a dark event horizon.' }, uses: { colours: true, direction: ['right', 'left'], scale: true, intensity: true }, defaults: {}, thumb: 'radial-gradient(circle,#000 22%,#f97316 34%,#a855f7 52%,#09090b 75%)' },
  { kind: 'meteor_shower', name: { tr: 'Meteor Yağmuru', en: 'Meteor Shower' }, group: 'anim', category: 'space', desc: { tr: 'Çapraz düşen parlak meteor izleri.', en: 'Angled glowing meteor streaks across the keys.' }, uses: { colours: true, direction: ['right', 'left'], density: true, trail: true }, defaults: {}, thumb: 'linear-gradient(135deg,#0f172a,#38bdf8 48%,#fff 52%,#0f172a)' },
  { kind: 'shooting_stars', name: { tr: 'Kayan Yıldızlar', en: 'Shooting Stars' }, group: 'anim', category: 'space', desc: { tr: 'Satırlar boyunca hızla kayan yıldızlar.', en: 'Sporadic high-velocity star trails across rows.' }, uses: { colours: true, direction: ['right', 'left'], trail: true }, defaults: {}, thumb: 'linear-gradient(90deg,#0f172a,#7dd3fc 70%,#fff 80%,#0f172a)' },
  { kind: 'comet_trails', name: { tr: 'Kuyruklu Yıldız', en: 'Comet Trails' }, group: 'anim', category: 'space', desc: { tr: 'Yörüngede dönen parlak kuyruklu yıldızlar.', en: 'Orbiting bright comet heads with smooth tails.' }, uses: { colours: true, direction: ['right', 'left'], density: true, trail: true }, defaults: {}, thumb: 'radial-gradient(circle at 70% 35%,#fff,#22d3ee 25%,#1e1b4b 65%)' },
  { kind: 'supernova', name: { tr: 'Süpernova', en: 'Supernova' }, group: 'anim', category: 'space', desc: { tr: 'Çöken çekirdek ve patlayan şok dalgası.', en: 'Core collapse followed by an expanding shockwave.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#fff,#fb923c 35%,#a855f7 65%,#09090b)' },
  { kind: 'cosmic_dust', name: { tr: 'Kozmik Toz', en: 'Cosmic Dust' }, group: 'anim', category: 'space', desc: { tr: 'Yavaşça süzülen parıltılı yıldız tozu.', en: 'Slowly drifting micro-particles with depth.' }, uses: { colours: true, direction: ['right', 'left'], scale: true, intensity: true }, defaults: {}, thumb: 'linear-gradient(120deg,#1e1b4b,#c084fc,#38bdf8,#1e1b4b)' },
  // --- Natural ---
  { kind: 'ocean_waves', name: { tr: 'Okyanus Dalgaları', en: 'Ocean Waves' }, group: 'anim', category: 'natural', desc: { tr: 'Katmanlı deniz dalgaları ve köpük parıltısı.', en: 'Layered ocean swells and shimmering crests.' }, uses: { colours: true, direction: ['right', 'left'], frequency: true, intensity: true }, defaults: {}, thumb: 'linear-gradient(90deg,#0e7490,#06b6d4,#e0f2fe,#0e7490)' },
  { kind: 'water_ripples', name: { tr: 'Su Halkaları', en: 'Water Ripples' }, group: 'anim', category: 'natural', desc: { tr: 'Su yüzeyine düşen damlaların kesişen halkaları.', en: 'Interfering concentric droplet ripples.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#e0f2fe,transparent 25%,#06b6d4 45%,#0f172a 75%)' },
  { kind: 'rainfall', name: { tr: 'Yağmur', en: 'Rainfall' }, group: 'anim', category: 'natural', desc: { tr: 'Dikey yağmur damlaları.', en: 'Vertical rain streaks falling down the keyboard.' }, uses: { colours: true, trail: true, randomness: true }, defaults: {}, thumb: 'repeating-linear-gradient(90deg,#0f172a,#38bdf8 3px,#0f172a 11px)' },
  { kind: 'snowfall', name: { tr: 'Kar Yağışı', en: 'Snowfall' }, group: 'anim', category: 'natural', desc: { tr: 'Rüzgarda süzülen yumuşak kar taneleri.', en: 'Gentle wind-swayed drifting snowflakes.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(180deg,#0f172a,#bae6fd,#e0f2fe)' },
  { kind: 'sunset', name: { tr: 'Gün Batımı', en: 'Sunset' }, group: 'anim', category: 'natural', desc: { tr: 'Sıcak ufuk çizgisi gradyanı.', en: 'Warm shifting horizon sunset gradient.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(180deg,#7e22ce,#f43f5e,#fb923c)' },
  { kind: 'forest_glow', name: { tr: 'Orman Işıltısı', en: 'Forest Glow' }, group: 'anim', category: 'natural', desc: { tr: 'Yaprak gölgeleri ve ateş böcekleri.', en: 'Dappled canopy light with firefly pulses.' }, uses: { colours: true, scale: true, density: true }, defaults: {}, thumb: 'linear-gradient(135deg,#14532d,#16a34a,#facc15)' },
  { kind: 'thunderstorm', name: { tr: 'Fırtına', en: 'Thunderstorm' }, group: 'anim', category: 'natural', desc: { tr: 'Karanlık bulutlar ve şimşek çakmaları.', en: 'Storm clouds illuminated by lightning flashes.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(135deg,#0f172a,#1e3a8a 60%,#fff)' },
  // --- Fire & Energy ---
  { kind: 'lava_flow', name: { tr: 'Lav Akışı', en: 'Lava Flow' }, group: 'anim', category: 'fire', desc: { tr: 'Soğuyan kabuklar arasında parlayan erimiş lav.', en: 'Molten lava glowing between dark crust cracks.' }, uses: { colours: true, direction: ['right', 'left'], scale: true, intensity: true }, defaults: {}, thumb: 'linear-gradient(120deg,#450a0a,#dc2626,#fb923c,#fef08a)' },
  { kind: 'heat_diffusion', name: { tr: 'Isı Yayılımı', en: 'Heat Diffusion' }, group: 'anim', category: 'fire', desc: { tr: 'Tuşlar arasında yayılan termal ısı dalgası.', en: 'Cellular thermal heat propagation across keys.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#2563eb,#22c55e,#eab308,#ef4444)' },
  { kind: 'electric_arc', name: { tr: 'Elektrik Arkı', en: 'Electric Arc' }, group: 'anim', category: 'fire', desc: { tr: 'Kutup noktaları arasında atlayan yüksek voltaj.', en: 'Jagged high-voltage arcs across the board.' }, uses: { colours: true, frequency: true }, defaults: {}, thumb: 'linear-gradient(90deg,#0f172a,#38bdf8,#fff,#a855f7,#0f172a)' },
  { kind: 'lightning_storm', name: { tr: 'Yıldırım Fırtınası', en: 'Lightning Storm' }, group: 'anim', category: 'fire', desc: { tr: 'Hızlı çoklu elektrik boşalmaları.', en: 'Multi-bolt electrical discharges across cells.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(135deg,#1e1b4b,#9333ea,#22d3ee,#fff)' },
  { kind: 'energy_pulse', name: { tr: 'Enerji Nabzı', en: 'Energy Pulse' }, group: 'anim', category: 'fire', desc: { tr: 'Merkezden dışa doğru ritmik enerji halkası.', en: 'Rhythmic radial energy capacitor wave.' }, uses: { colours: true, intensity: true }, defaults: {}, thumb: 'radial-gradient(circle,#22d3ee,#10b981,#0f172a)' },
  { kind: 'fusion_reactor', name: { tr: 'Füzyon Reaktörü', en: 'Fusion Reactor' }, group: 'anim', category: 'fire', desc: { tr: 'Yüksek hızlı manyetik plazma halkası.', en: 'High-speed spinning magnetic torus ring.' }, uses: { colours: true, direction: ['right', 'left'], scale: true }, defaults: {}, thumb: 'radial-gradient(circle,#fff 10%,#22d3ee 35%,#1d4ed8 60%,#09090b)' },
  // --- Cyberpunk ---
  { kind: 'digital_rain', name: { tr: 'Dijital Yağmur', en: 'Digital Rain' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Camgöbeği ve mor veri sütunları.', en: 'Multi-speed cyan & magenta hex columns.' }, uses: { colours: true, trail: true }, defaults: {}, thumb: 'repeating-linear-gradient(90deg,#0f172a,#06b6d4 4px,#d946ef 6px,#0f172a 12px)' },
  { kind: 'neon_grid', name: { tr: 'Neon Izgara', en: 'Neon Grid' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Synthwave tarzı kayan neon ızgara.', en: 'Perspective scrolling synthwave grid lines.' }, uses: { colours: true, direction: ['right', 'left'], frequency: true }, defaults: {}, thumb: 'repeating-linear-gradient(0deg,#d946ef 0 2px,transparent 2px 10px),repeating-linear-gradient(90deg,#22d3ee 0 2px,#0f172a 2px 12px)' },
  { kind: 'cyberpunk_flow', name: { tr: 'Cyberpunk Akışı', en: 'Cyberpunk Flow' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Zıt yönlü neon şeritler.', en: 'Opposing upper and lower neon light streams.' }, uses: { colours: true, direction: ['right', 'left'], scale: true }, defaults: {}, thumb: 'linear-gradient(180deg,#ec4899,#8b5cf6 50%,#22d3ee)' },
  { kind: 'digital_glitch', name: { tr: 'Dijital Hata', en: 'Digital Glitch' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Satır bazlı siber bozulma efektleri.', en: 'Row and block scanline glitch tears.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#22d3ee 20%,#0f172a 20% 45%,#f43f5e 45% 70%,#a855f7 70%)' },
  { kind: 'circuit_flow', name: { tr: 'Devre Akışı', en: 'Circuit Flow' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'PCB hatları boyunca ilerleyen sinyaller.', en: 'Signals pulsing along orthogonal PCB traces.' }, uses: { colours: true, direction: ['right', 'left'] }, defaults: {}, thumb: 'linear-gradient(90deg,#064e3b,#10b981,#22d3ee,#064e3b)' },
  { kind: 'data_stream', name: { tr: 'Veri Akışı', en: 'Data Stream' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Farklı hızlarda yatay veri paketleri.', en: 'Horizontal data packet bursts per row.' }, uses: { colours: true, direction: ['right', 'left'], trail: true }, defaults: {}, thumb: 'linear-gradient(90deg,#0f172a,#3b82f6,#22d3ee,#fff,#0f172a)' },
  { kind: 'holographic_wave', name: { tr: 'Holografik Dalga', en: 'Holographic Wave' }, group: 'anim', category: 'cyberpunk', desc: { tr: 'Yanardöner ince film holografik parlaklık.', en: 'Iridescent thin-film holographic sheen.' }, uses: { direction: ['right', 'left'] }, defaults: {}, thumb: 'linear-gradient(135deg,#a5f3fc,#f0abfc,#fde68a,#a5f3fc)' },
  // --- Motion ---
  { kind: 'vortex', name: { tr: 'Girdap', en: 'Vortex' }, group: 'anim', category: 'motion', desc: { tr: 'İçe doğru kıvrılan renk girdabı.', en: 'Twisted inward-pulling colour whirlpool.' }, uses: { colours: true, direction: ['right', 'left'], scale: true }, defaults: {}, thumb: 'conic-gradient(#3dd6ff,#8b5cf6,#ec4899,#3dd6ff)' },
  { kind: 'radar_sweep', name: { tr: 'Radar Taraması', en: 'Radar Sweep' }, group: 'anim', category: 'motion', desc: { tr: 'Fosfor izli dönen radar ışını.', en: 'Rotating radar beam with phosphor persistence.' }, uses: { colours: true, direction: ['right', 'left'], trail: true }, defaults: {}, thumb: 'conic-gradient(#10b981,#064e3b 90deg,#0f172a 240deg,#10b981)' },
  { kind: 'scanner', name: { tr: 'Tarayıcı', en: 'Scanner' }, group: 'anim', category: 'motion', desc: { tr: 'İleri geri tarayan parlak ışık çizgisi.', en: 'Smooth Cylon/KITT sweeping beam.' }, uses: { colours: true, trail: true }, defaults: {}, thumb: 'linear-gradient(90deg,#0f172a,#ef4444,#fff,#ef4444,#0f172a)' },
  { kind: 'rgb_snake', name: { tr: 'RGB Yılan', en: 'RGB Snake' }, group: 'anim', category: 'motion', desc: { tr: 'Tüm satırları yılan gibi gezen ışık.', en: 'Serpentine path traversing all 5 key rows.' }, uses: { colours: true, direction: ['right', 'left'], trail: true }, defaults: {}, thumb: 'linear-gradient(90deg,#0f172a,#22d3ee,#a855f7,#0f172a)' },
  { kind: 'colour_chase', name: { tr: 'Renk Takibi', en: 'Colour Chase' }, group: 'anim', category: 'motion', desc: { tr: 'Sıralı bloklar halinde akan renkler.', en: 'Segmented marquee blocks chasing across board.' }, uses: { colours: true, direction: ['right', 'left'], frequency: true }, defaults: {}, thumb: 'repeating-linear-gradient(90deg,#ff3d6e 0 12px,#3dd6ff 12px 24px,#ffe14d 24px 36px)' },
  { kind: 'dna_helix', name: { tr: 'DNA Sarmalı', en: 'DNA Helix' }, group: 'anim', category: 'motion', desc: { tr: 'Çift fazlı kesişen sinüs sarmalı.', en: 'Dual counter-phase sine wave strands.' }, uses: { colours: true, direction: ['right', 'left'], frequency: true }, defaults: {}, thumb: 'linear-gradient(90deg,#22d3ee,#ec4899,#22d3ee,#ec4899)' },
  // --- Particle & Abstract ---
  { kind: 'particle_explosion', name: { tr: 'Parçacık Patlaması', en: 'Particle Explosion' }, group: 'anim', category: 'abstract', desc: { tr: 'Merkezden dağılan parçacık patlamaları.', en: 'Radial ballistic particle bursts.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#fde047,#f97316 40%,#0f172a 75%)' },
  { kind: 'confetti', name: { tr: 'Konfeti', en: 'Confetti' }, group: 'anim', category: 'abstract', desc: { tr: 'Düşen çok renkli konfeti parçacıkları.', en: 'Tumbling multi-hue confetti particles.' }, uses: { density: true }, defaults: {}, thumb: 'radial-gradient(circle at 20% 30%,#f43f5e 3px,transparent 4px),radial-gradient(circle at 60% 70%,#22d3ee 3px,transparent 4px),radial-gradient(circle at 80% 25%,#facc15 3px,transparent 4px),#120f20' },
  { kind: 'pixel_rain', name: { tr: 'Piksel Yağmuru', en: 'Pixel Rain' }, group: 'anim', category: 'abstract', desc: { tr: 'Retro piksel blok yağmuru.', en: 'Quantized retro pixel drops.' }, uses: { colours: true, density: true }, defaults: {}, thumb: 'repeating-linear-gradient(0deg,#22d3ee 0 6px,#0f172a 6px 14px)' },
  { kind: 'colour_diffusion', name: { tr: 'Renk Difüzyonu', en: 'Colour Diffusion' }, group: 'anim', category: 'abstract', desc: { tr: 'Yumuşakça birbirine karışan renk lekeleri.', en: 'Smoothly blending organic colour blobs.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'radial-gradient(circle at 30% 50%,#a855f7,#06b6d4)' },
  { kind: 'gradient_flow', name: { tr: 'Gradyan Akışı', en: 'Gradient Flow' }, group: 'anim', category: 'abstract', desc: { tr: 'İpek gibi akan çok duraklı gradyan.', en: 'Silky multi-stop flowing colour gradient.' }, uses: { colours: true, direction: ['right', 'left'], scale: true }, defaults: {}, thumb: 'linear-gradient(90deg,#8b5cf6,#22d3ee,#ec4899)' },
  { kind: 'liquid_rgb', name: { tr: 'Sıvı RGB', en: 'Liquid RGB' }, group: 'anim', category: 'abstract', desc: { tr: 'Akışkan türbülanslı sıvı renkler.', en: 'Domain-warped fluid RGB turbulence.' }, uses: {}, defaults: {}, thumb: 'linear-gradient(120deg,#f43f5e,#8b5cf6,#22d3ee,#4ade80)' },
  { kind: 'heartbeat', name: { tr: 'Kalp Atışı', en: 'Heartbeat' }, group: 'anim', category: 'abstract', desc: { tr: 'Çift vurgulu organik kalp atışı.', en: 'Organic lub-dub double-pulse curve.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#f43f5e,#881337 60%,#0f172a)' },
  { kind: 'kaleidoscope', name: { tr: 'Kaleydoskop', en: 'Kaleidoscope' }, group: 'anim', category: 'abstract', desc: { tr: 'Dört yönlü simetrik renk desenleri.', en: '4-way mirrored angular symmetry.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'conic-gradient(#f43f5e,#facc15,#22d3ee,#f43f5e,#facc15,#22d3ee,#f43f5e)' },
  { kind: 'ripple', name: { tr: 'Dalga', en: 'Ripple' }, group: 'react', desc: { tr: 'Bastığın tuştan halka yayılır.', en: 'A ring spreads out from every key you press.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'radial-gradient(circle,transparent 30%,#3dd6ff 36%,transparent 42%,transparent 60%,#d24dff 66%,transparent 72%),#120f20' },
  { kind: 'trail', name: { tr: 'İz', en: 'Trail' }, group: 'react', desc: { tr: 'Bastığın tuş yanar, yavaşça söner.', en: 'Pressed keys light up and slowly fade.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#120f20,#6b5cff,#fff)' },
  { kind: 'heatmap', name: { tr: 'Isı haritası', en: 'Heatmap' }, group: 'react', desc: { tr: 'En çok bastığın tuşlar kırmızıya döner.', en: 'The keys you use most turn red.' }, uses: {}, defaults: {}, thumb: 'linear-gradient(90deg,#001e,#2878ff,#4dff91,#ffe14d,#ff2800)' },
  { kind: 'keypress_glow', name: { tr: 'Tuş Parıltısı', en: 'Keypress Glow' }, group: 'react', desc: { tr: 'Her tuş basışında yumuşak parlama ve sönme.', en: 'Individual key illumination with configurable fade.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#fff,#3dd6ff 55%,#120f20)' },
  { kind: 'shockwave_circle', name: { tr: 'Dairesel Şok Dalgası', en: 'Circular Shockwave' }, group: 'react', desc: { tr: 'Tuştan yayılan yüksek hızlı dairesel şok dalgası.', en: 'High-velocity circular shockwave from pressed key.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'radial-gradient(circle,#38bdf8,#120f20)' },
  { kind: 'shockwave_h', name: { tr: 'Yatay Şok Dalgası', en: 'Horizontal Shockwave' }, group: 'react', desc: { tr: 'Tuştan sağa ve sola yayılan ışık dalgası.', en: 'Horizontal shockwave sweeping left and right.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(90deg,#120f20,#38bdf8,#fff,#38bdf8,#120f20)' },
  { kind: 'shockwave_v', name: { tr: 'Dikey Şok Dalgası', en: 'Vertical Shockwave' }, group: 'react', desc: { tr: 'Tuştan yukarı ve aşağı yayılan dalga.', en: 'Vertical shockwave across keyboard rows.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(0deg,#120f20,#38bdf8,#fff,#38bdf8,#120f20)' },
  { kind: 'reactive_fire', name: { tr: 'Tepkili Ateş', en: 'Reactive Fire' }, group: 'react', desc: { tr: 'Yazdıkça alevlenen prosedürel ateş.', en: 'Embers ignite and flicker around typed keys.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(0deg,#dc2626,#fb923c,#fef08a)' },
  { kind: 'reactive_lightning', name: { tr: 'Tepkili Şimşek', en: 'Reactive Lightning' }, group: 'react', desc: { tr: 'Her tuşta sütun ve satır boyunca elektrik arkı.', en: 'Jagged electrical arcs snapping from pressed keys.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(135deg,#0f172a,#7dd3fc,#fff,#0f172a)' },
  { kind: 'reactive_particles', name: { tr: 'Tepkili Parçacık', en: 'Reactive Particles' }, group: 'react', desc: { tr: 'Tuş basışlarından saçılan kıvılcımlar.', en: 'Spark particles dispersing from each keypress.' }, uses: { colours: true, density: true }, defaults: {}, thumb: 'radial-gradient(circle,#facc15,#f43f5e 45%,#120f20)' },
  { kind: 'rainbow_typing', name: { tr: 'Gökkuşağı Yazım', en: 'Rainbow Typing' }, group: 'react', desc: { tr: 'Her tuş basışında farklı gökkuşağı tonu.', en: 'Assigns a distinct spectrum hue per keypress.' }, uses: {}, defaults: {}, thumb: SPECTRUM },
  { kind: 'keypress_explosion', name: { tr: 'Tuş Patlaması', en: 'Keypress Explosion' }, group: 'react', desc: { tr: 'Hızlı radyal patlama dalgası.', en: 'Fast radial burst on every key actuation.' }, uses: { colours: true, density: true }, defaults: {}, thumb: 'radial-gradient(circle,#fff,#f97316 40%,#120f20)' },
  { kind: 'water_ripple', name: { tr: 'Su Dalgası', en: 'Water Ripple' }, group: 'react', desc: { tr: 'Çift halkalı sakin su dalgalanması.', en: 'Double-ringed fluid water ripple on keypress.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'radial-gradient(circle,#38bdf8,#0369a1 60%,#0c0d0e)' },
  { kind: 'neighbour_glow', name: { tr: 'Komşu Tuş Işığı', en: 'Neighbour Glow' }, group: 'react', desc: { tr: 'Basılan tuşu ve yakın komşularını aydınlatır.', en: 'Illuminates pressed key and immediate neighbours.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'radial-gradient(circle,#e4e4e7,#52525b 60%,#120f20)' },
  { kind: 'reactive_heat', name: { tr: 'Tepkili Isı Yayılımı', en: 'Reactive Heat Diffusion' }, group: 'react', desc: { tr: 'Isı enerjisi komşu tuşlara yayılır ve soğur.', en: 'Thermal energy diffuses across neighbouring keys.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#1d4ed8,#f97316,#ef4444)' },
  { kind: 'typing_comet', name: { tr: 'Yazım Kuyruklu Yıldızı', en: 'Typing Comet' }, group: 'react', desc: { tr: 'Basılan tuştan sağa doğru kayan kuyruklu yıldız.', en: 'Launches a glowing comet trail from typed keys.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#120f20,#38bdf8,#fff)' },
  { kind: 'energy_burst', name: { tr: 'Enerji Patlaması', en: 'Energy Burst' }, group: 'react', desc: { tr: 'Yumuşak çekirdekli enerji parlaması.', en: 'Concentrated Gaussian energy bloom on press.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#a7f3d0,#10b981 50%,#120f20)' },
  { kind: 'spectrum', name: { tr: 'Spektrum', en: 'Spectrum' }, group: 'audio', desc: { tr: 'Her sütun bir frekansı, yükseklik sesi gösterir.', en: 'Each column is a frequency band; its height is the loudness.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(0deg,#4dff91 0 30%,transparent 30%) 0 0/12% 100% no-repeat,linear-gradient(0deg,#ffe14d 0 70%,transparent 70%) 20% 0/12% 100% no-repeat,linear-gradient(0deg,#ff3d6e 0 50%,transparent 50%) 40% 0/12% 100% no-repeat,linear-gradient(0deg,#3dd6ff 0 85%,transparent 85%) 60% 0/12% 100% no-repeat,linear-gradient(0deg,#d24dff 0 40%,transparent 40%) 80% 0/12% 100% no-repeat,#120f20' },
  { kind: 'bass', name: { tr: 'Bas vuruşu', en: 'Bass pulse' }, group: 'audio', desc: { tr: 'Bas vurdukça klavye ortadan patlar.', en: 'The keyboard bursts from the middle on every bass hit.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#ff3d6e,#6b5cff 50%,#120f20 75%)' },
  { kind: 'vu', name: { tr: 'Ses seviyesi', en: 'VU meter' }, group: 'audio', desc: { tr: 'Ses yükseldikçe ışık ortadan yanlara uzar.', en: 'Light grows from the middle outwards as the sound gets louder.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#ff2800,#ffe14d 25%,#4dff91 45%,#4dff91 55%,#ffe14d 75%,#ff2800)' },
  { kind: 'heavy_bass', name: { tr: 'Güçlü Bas', en: 'Heavy Bass Pulse' }, group: 'audio', desc: { tr: 'Bas ve kick darbelerinde merkezden güçlü patlama.', en: 'Radial shockwave driven by bass and kick transients.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#ef4444,#8b5cf6 55%,#120f20 80%)' },
  { kind: 'sub_bass_wave', name: { tr: 'Sub-Bas Dalgası', en: 'Sub-Bass Wave' }, group: 'audio', desc: { tr: '20–60 Hz sub-bas enerjisiyle akan derin dalga.', en: 'Deep wave modulated by 20–60 Hz sub-bass energy.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(90deg,#1e1b4b,#7c3aed,#06b6d4,#1e1b4b)' },
  { kind: 'beat_explosion', name: { tr: 'Vuruş Patlaması', en: 'Beat Explosion' }, group: 'audio', desc: { tr: 'Her ritim vuruşunda merkezden yayılan halka.', en: 'Spawns an expanding burst ring on every detected beat.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#f43f5e,transparent 40%,#22d3ee 60%,#120f20 80%)' },
  { kind: 'neon_eq', name: { tr: 'Neon Ekolayzır', en: 'Neon Equalizer' }, group: 'audio', desc: { tr: 'Tepe tutuculu 16 bantlı neon spektrum.', en: '16-band neon equalizer with peak-hold caps.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(0deg,#ec4899 0 40%,#8b5cf6 40% 75%,#22d3ee 75%)' },
  { kind: 'freq_heatmap', name: { tr: 'Frekans Isı Haritası', en: 'Frequency Heatmap' }, group: 'audio', desc: { tr: '7 frekans bandının yoğunluğuna göre ısınan tuşlar.', en: 'Maps 7 frequency bands across keys from cool to hot.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#2563eb,#22c55e,#eab308,#ef4444)' },
  { kind: 'centre_ripple', name: { tr: 'Merkez Halkası', en: 'Centre-Out Ripple' }, group: 'audio', desc: { tr: 'Kick vuruşlarıyla merkezden yayılan halkalar.', en: 'Concentric rings triggered by kick drum transients.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#22d3ee 15%,transparent 30%,#8b5cf6 50%,#120f20 75%)' },
  { kind: 'stereo_wave', name: { tr: 'Stereo Dalga', en: 'Stereo Wave' }, group: 'audio', desc: { tr: 'Sol ve sağ ses kanallarına göre simetrik tepki.', en: 'Left and right keyboard halves react to stereo channels.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#ec4899,#120f20 50%,#22d3ee)' },
  { kind: 'cyberpunk_beat', name: { tr: 'Cyberpunk Ritim', en: 'Cyberpunk Beat' }, group: 'audio', desc: { tr: 'Kick ve trampet vurgulu neon tarama çizgisi.', en: 'Neon scanlines accented by kick and snare transients.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(135deg,#06b6d4,#d946ef)' },
  { kind: 'edm_pulse', name: { tr: 'EDM Nabız', en: 'EDM Pulse' }, group: 'audio', desc: { tr: 'BPM temposuyla senkronize yüksek enerjili nabız.', en: 'BPM-synchronized high-energy beat pulse.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#22d3ee,#a855f7,#0f172a)' },
  { kind: 'music_fire', name: { tr: 'Müzik Ateşi', en: 'Music Fire' }, group: 'audio', desc: { tr: 'Bas seviyesiyle yükselen prosedürel alevler.', en: 'Procedural flames whose height follows bass energy.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(0deg,#fbbf24,#ef4444 55%,#450a0a)' },
  { kind: 'rainbow_spectrum', name: { tr: 'Gökkuşağı Spektrum', en: 'Rainbow Spectrum' }, group: 'audio', desc: { tr: 'Akan gökkuşağı renkleriyle 16 bant spektrum.', en: '16-band FFT spectrum with flowing rainbow hues.' }, uses: {}, defaults: {}, thumb: SPECTRUM },
  { kind: 'beat_chase', name: { tr: 'Ritim Takibi', en: 'Beat Chase' }, group: 'audio', desc: { tr: 'Her vuruşta ileri sıçrayan ışık kuyruğu.', en: 'Comet trail that leaps forward on every beat.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#120f20,#22d3ee,#fff,#120f20)' },
  { kind: 'aurora_audio', name: { tr: 'Ses Aurorası', en: 'Aurora Audio' }, group: 'audio', desc: { tr: 'Orta frekanslarla parlayan kuzey ışıkları.', en: 'Aurora curtains modulated by vocal and mid frequencies.' }, uses: { colours: true, scale: true }, defaults: {}, thumb: 'linear-gradient(120deg,#14ffa0,#2878ff,#aa3cff)' },
  { kind: 'freq_rain', name: { tr: 'Frekans Yağmuru', en: 'Frequency Rain' }, group: 'audio', desc: { tr: 'Frekans bantlarının hızlandırdığı dijital yağmur.', en: 'Digital rain columns accelerated by each frequency band.' }, uses: { colours: true }, defaults: {}, thumb: 'repeating-linear-gradient(90deg,#0f172a,#22d3ee 4px,#0f172a 10px)' },
  { kind: 'galaxy_beat', name: { tr: 'Galaksi Ritmi', en: 'Galaxy Beat' }, group: 'audio', desc: { tr: 'Sub-bas ile dönen spiral galaksi çekirdeği.', en: 'Swirling spiral galaxy pulsing with sub-bass & beats.' }, uses: { colours: true }, defaults: {}, thumb: 'conic-gradient(#8b5cf6,#22d3ee,#ec4899,#8b5cf6)' },
  { kind: 'bass_shockwave', name: { tr: 'Bas Şok Dalgası', en: 'Bass Shockwave' }, group: 'audio', desc: { tr: 'Kick ve bas vuruşlarıyla genişleyen halka.', en: 'Expanding radial shockwave triggered by heavy bass.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#ef4444,#101112)' },
  { kind: 'subwoofer_pulse', name: { tr: 'Subwoofer Nabzı', en: 'Subwoofer Pulse' }, group: 'audio', desc: { tr: 'Derin sub-bas yoğunluğuna göre tüm gövde nabzı.', en: 'Deep 20–60 Hz sub-bass pressure pulse.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(180deg,#1e1b4b,#f43f5e,#1e1b4b)' },
  { kind: 'beat_tunnel', name: { tr: 'Ritim Tüneli', en: 'Beat Tunnel' }, group: 'audio', desc: { tr: 'BPM hızıyla eşzamanlı içe/dışa tünel halkaları.', en: 'BPM-locked concentric tunnel rings.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#38bdf8,#101112)' },
  { kind: 'stereo_split', name: { tr: 'Stereo Bölünme', en: 'Stereo Split' }, group: 'audio', desc: { tr: 'Sol ve sağ kanalları ayrı yarımlarda gösterir.', en: 'Left and right audio channels split symmetrically.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#f472b6,#101112,#38bdf8)' },
  { kind: 'frequency_matrix', name: { tr: 'Frekans Matrisi', en: 'Frequency Matrix' }, group: 'audio', desc: { tr: 'Frekans bantlarıyla hızlanan yağmur sütunları.', en: 'Matrix rain columns driven by 16-band FFT energy.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(180deg,#10b981,#101112)' },
  { kind: 'audio_lightning', name: { tr: 'Ses Şimşeği', en: 'Audio Lightning' }, group: 'audio', desc: { tr: 'Trampet ve vuruşlarda satır boyunca şimşek çakması.', en: 'Row lightning flashes triggered by snare and beats.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#101112,#bae6fd,#fff,#101112)' },
  { kind: 'rhythm_comet', name: { tr: 'Ritim Kuyruklu Yıldızı', en: 'Rhythm Comet' }, group: 'audio', desc: { tr: 'Bas enerjisiyle parlayan kayan yıldız izi.', en: 'Sweeping comet modulated by live bass energy.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#101112,#22d3ee,#fff)' },
  { kind: 'bass_avalanche', name: { tr: 'Bas Çığı', en: 'Bass Avalanche' }, group: 'audio', desc: { tr: 'Bas seviyesi yükseldikçe satırları doldurur.', en: 'Rows fill bottom-to-top with sub-bass & bass level.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(0deg,#ef4444,#f59e0b,#101112)' },
  { kind: 'harmonic_waves', name: { tr: 'Harmonik Dalgalar', en: 'Harmonic Waves' }, group: 'audio', desc: { tr: 'Bas, orta ve tiz bantların girişim dalgaları.', en: 'Interference waves blending bass, mids, and highs.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#38bdf8,#a855f7,#34d399)' },
  { kind: 'audio_particles', name: { tr: 'Ses Parçacıkları', en: 'Audio Particles' }, group: 'audio', desc: { tr: 'Ses şiddetine göre kıvılcımlanan tuşlar.', en: 'Sparkling key particles spawned by audio peaks.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#fbbf24,#101112)' },
  { kind: 'beat_reactor', name: { tr: 'Ritim Reaktörü', en: 'Beat Reactor' }, group: 'audio', desc: { tr: 'Merkez çekirdekten dışa vuruş reaktörü.', en: 'Central reactor core flashing on detected beats.' }, uses: { colours: true }, defaults: {}, thumb: 'radial-gradient(circle,#fff,#22d3ee 45%,#101112)' },
  { kind: 'frequency_cascade', name: { tr: 'Frekans Şelalesi', en: 'Frequency Cascade' }, group: 'audio', desc: { tr: '5 satırda 5 frekans bandı şelalesi.', en: 'Five keyboard rows driven by distinct frequency bands.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(180deg,#38bdf8,#8b5cf6,#f43f5e)' },
  { kind: 'sys_cpu', name: { tr: 'CPU Kullanımı', en: 'System CPU Meter' }, group: 'system', desc: { tr: 'Gerçek zamanlı CPU yükünü klavyede gösterir.', en: 'Real-time Windows CPU utilization bar.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#38a879,#eab308,#ef4444)' },
  { kind: 'sys_gpu', name: { tr: 'GPU Yük & Sıcaklık', en: 'System GPU Meter' }, group: 'system', desc: { tr: 'NVIDIA GPU yükü ve sıcaklığı (destekleniyorsa).', en: 'GPU utilization & temperature gradient.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#38bdf8,#ef4444)' },
  { kind: 'sys_ram', name: { tr: 'RAM Kullanımı', en: 'System RAM Meter' }, group: 'system', desc: { tr: 'Bellek doluluk oranını gösterir.', en: 'Windows physical memory utilization meter.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#60a5fa,#101112)' },
  { kind: 'sys_battery', name: { tr: 'Pil & Şarj Durumu', en: 'Battery & Charging' }, group: 'system', desc: { tr: 'Pil yüzdesi ve şarj durumunu gösterir.', en: 'Displays battery percentage and AC charging state.' }, uses: {}, defaults: {}, thumb: 'linear-gradient(90deg,#38a879,#101112)' },
  { kind: 'sys_caps', name: { tr: 'Caps Lock Göstergesi', en: 'Caps Lock Indicator' }, group: 'system', desc: { tr: 'Caps Lock açıkken Caps tuşunu vurgular.', en: 'Highlights Caps Lock key when active.' }, uses: { colours: true }, defaults: {}, thumb: 'linear-gradient(90deg,#fff,#3f3f46)' },
  { kind: 'ambient', name: { tr: 'Ekran rengi', en: 'Screen colour' }, group: 'screen', desc: { tr: 'Ekranın her bölgesinin rengi altındaki tuşlara geçer.', en: 'Each part of the screen lends its colour to the keys below it.' }, uses: {}, defaults: { speed: 1 }, thumb: 'linear-gradient(90deg,#1e3a8a,#be185d,#f59e0b)' },
];

export const PALETTES: { name: L; colours: Rgb[] }[] = [
  { name: { tr: 'Spektrum', en: 'Spectrum' }, colours: [] },
  { name: { tr: 'Neon', en: 'Neon' }, colours: [[255, 61, 200], [61, 214, 255]] },
  { name: { tr: 'Okyanus', en: 'Ocean' }, colours: [[20, 60, 255], [0, 220, 220], [120, 255, 220]] },
  { name: { tr: 'Gün batımı', en: 'Sunset' }, colours: [[255, 120, 40], [255, 50, 110], [140, 40, 255]] },
  { name: { tr: 'Orman', en: 'Forest' }, colours: [[30, 255, 90], [160, 255, 40], [0, 140, 60]] },
  { name: { tr: 'Ateş', en: 'Fire' }, colours: [[255, 30, 0], [255, 140, 0], [255, 230, 80]] },
  { name: { tr: 'Buz', en: 'Ice' }, colours: [[255, 255, 255], [120, 230, 255], [40, 100, 255]] },
];

export const DIRECTIONS: Record<string, L> = {
  right: { tr: 'Sağa', en: 'Right' },
  left: { tr: 'Sola', en: 'Left' },
  up: { tr: 'Yukarı', en: 'Up' },
  down: { tr: 'Aşağı', en: 'Down' },
  diag: { tr: 'Çapraz', en: 'Diagonal' },
  out: { tr: 'Dışa', en: 'Outwards' },
  in: { tr: 'İçe', en: 'Inwards' },
};

export function makeEffect(info: SwInfo, prev?: SwEffect): SwEffect {
  return {
    kind: info.kind,
    speed: info.defaults.speed ?? prev?.speed ?? 1,
    brightness: prev?.brightness ?? 1,
    colours: info.defaults.colours ?? (info.uses.colours ? prev?.colours ?? [] : []),
    direction: info.defaults.direction ?? (info.uses.direction?.includes(prev?.direction ?? '') ? prev!.direction : info.uses.direction?.[0] ?? 'right'),
    scale: prev?.scale ?? 1,
  };
}

/** Reactive and music layers usually sit on top and only add light. */
export function defaultBlend(kind: string): Blend {
  const g = SW.find((s) => s.kind === kind)?.group;
  return g === 'react' || g === 'audio' ? 'add' : 'normal';
}

export const BLENDS: { id: Blend; name: L; hint: L }[] = [
  { id: 'normal', name: { tr: 'Üstüne', en: 'Cover' }, hint: { tr: 'Alttaki katmanları örter.', en: 'Covers the layers below.' } },
  { id: 'add', name: { tr: 'Parlat', en: 'Add' }, hint: { tr: 'Işığını alttakinin üstüne ekler; karanlık yerleri alttakini göstermeye devam eder.', en: 'Adds its light on top; where it is dark, the layer below still shows.' } },
  { id: 'max', name: { tr: 'Aydınlat', en: 'Lighten' }, hint: { tr: 'Her tuşta hangisi daha parlaksa o görünür.', en: 'On each key, whichever is brighter wins.' } },
  { id: 'multiply', name: { tr: 'Çarp', en: 'Multiply' }, hint: { tr: 'Renkleri çarparak koyulaştırır.', en: 'Multiplies channels to darken/tint layers below.' } },
  { id: 'screen', name: { tr: 'Perde', en: 'Screen' }, hint: { tr: 'Yumuşak fotoğrafik aydınlatma uygular.', en: 'Soft photographic brightening blend.' } },
];

export function makeLayer(info: SwInfo, prev?: SwEffect): Layer {
  return { effect: makeEffect(info, prev), opacity: 1, blend: defaultBlend(info.kind), keys: [], visible: true };
}

/** Quick key groups, by layout key id (LayoutKey.ansi; Turkish letters sit on the same ids). */
export const KEY_GROUPS: { id: string; name: L; keys: string[] }[] = [
  { id: 'wasd', name: { tr: 'WASD', en: 'WASD' }, keys: ['W', 'A', 'S', 'D'] },
  { id: 'num', name: { tr: 'Rakamlar', en: 'Numbers' }, keys: ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='] },
  {
    id: 'letters',
    name: { tr: 'Harfler', en: 'Letters' },
    keys: ['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '[', ']', 'A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ';', "'", 'ISO#', 'ISO\\', 'Z', 'X', 'C', 'V', 'B', 'N', 'M', ',', '.', '/', '\\'],
  },
  { id: 'mods', name: { tr: 'Kenar tuşları', en: 'Modifiers' }, keys: ['Esc', 'Backspace', 'Tab', 'CapsLock', 'Enter', 'LShift', 'RShift', 'LCtrl', 'LWin', 'LAlt', 'RAlt', 'Fn', 'App', 'RCtrl'] },
  { id: 'space', name: { tr: 'Boşluk', en: 'Space bar' }, keys: ['Space'] },
];

/** One layer holding a single effect: what the Live view used before layers existed. */
export function sceneOf(effect: SwEffect): { layers: Layer[] } {
  return { layers: [{ effect, opacity: 1, blend: 'normal', keys: [], visible: true }] };
}

/** Names of the keyboard's own (firmware) effects, by catalogue key. */
export const HW_NAMES: Record<string, L> = {
  fixed: { tr: 'Sabit', en: 'Static' },
  respire: { tr: 'Nefes', en: 'Breathing' },
  rainbow: { tr: 'Gökkuşağı', en: 'Rainbow' },
  flash_away: { tr: 'Uçup giden', en: 'Flash away' },
  raindrops: { tr: 'Yağmur damlaları', en: 'Raindrops' },
  rainbow_wheel: { tr: 'Gökkuşağı çarkı', en: 'Rainbow wheel' },
  ripples: { tr: 'Parlayan halkalar', en: 'Shining ripples' },
  stars: { tr: 'Yıldız pırıltısı', en: 'Twinkling stars' },
  shadow: { tr: 'Kaybolan gölge', en: 'Fading shadow' },
  snake: { tr: 'Retro yılan', en: 'Retro snake' },
  neon: { tr: 'Neon akış', en: 'Neon stream' },
  reaction: { tr: 'Tepki', en: 'Reaction' },
  sine: { tr: 'Sinüs dalgası', en: 'Sine wave' },
  scan: { tr: 'Tarama', en: 'Scanning' },
  windmill: { tr: 'Yel değirmeni', en: 'Windmill' },
  waterfall: { tr: 'Renkli şelale', en: 'Colour waterfall' },
  blossom: { tr: 'Çiçek açma', en: 'Blossom' },
  storm: { tr: 'Dönen fırtına', en: 'Rotating storm' },
  collision: { tr: 'Çarpışma', en: 'Collision' },
  perfect: { tr: 'Mükemmel', en: 'Perfect' },
  off: { tr: 'Kapalı', en: 'Off' },
};

/** Display name of a firmware effect (the core's catalogue names are Turkish). */
export const hwName = (e: { key: string; name: string }) => (HW_NAMES[e.key] ? tx(HW_NAMES[e.key]) : e.name);

/** Layout names, by layout id. */
export const LAYOUT_NAMES: Record<string, L> = {
  tr_iso: { tr: 'Türkçe Q (ISO)', en: 'Turkish Q (ISO)' },
  ansi: { tr: 'ABD (ANSI)', en: 'US (ANSI)' },
};
