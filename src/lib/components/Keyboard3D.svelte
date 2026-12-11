<script lang="ts">
  import { onMount } from 'svelte';
  import gsap from 'gsap';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
  import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
  import { RoomEnvironment } from 'three/examples/jsm/environments/RoomEnvironment.js';
  import { EffectComposer } from 'three/examples/jsm/postprocessing/EffectComposer.js';
  import { RenderPass } from 'three/examples/jsm/postprocessing/RenderPass.js';
  import { UnrealBloomPass } from 'three/examples/jsm/postprocessing/UnrealBloomPass.js';
  import { OutputPass } from 'three/examples/jsm/postprocessing/OutputPass.js';
  import type { HwEffect, Rgb } from '../api';
  import { shade, simPresses, type KeyGeo } from '../preview';
  import {
    createBrandingTexture,
    createContactShadowTexture,
    createGlowTexture,
    createPbtGrainTexture,
    makeLegendTexture,
    resolveTheme,
    type BodyTheme,
  } from '../three/materials';
  import {
    CameraDirector,
    RgbTransitionEngine,
    computeCameraGoal,
    type CameraPreset,
    type RgbTransitionMode,
  } from '../motion/director';
  import { K617_ANSI_BY_ID } from '../layout/k617Ansi';
  import KeyboardStage from './KeyboardStage.svelte';

  export type GraphicsMode = 'eco' | 'balanced' | 'ultra' | 'cinematic';
  export type { CameraPreset };

  interface Props {
    keys: KeyGeo[];
    bounds: [number, number, number, number];
    fx: HwEffect;
    lock: boolean;
    pulse: number;
    colours?: Rgb[] | null;
    mask?: string[] | null;
    onpaint?: ((id: string, add: boolean) => void) | null;
    onkeyaction?: ((id: string, phase: 'down' | 'move' | 'up', ev: PointerEvent) => void) | null;
    graphics?: GraphicsMode;
    previewFps?: number;
    reducedMotion?: boolean;
    bodyTheme?: BodyTheme;
    customBodyColor?: string;
    glowIntensity?: number;
    exposure?: number;
    autoRotate?: boolean;
    chassisUnderglow?: boolean;
    uiTheme?: 'graphite' | 'midnight' | 'porcelain';
    parallax?: boolean;
    reactiveRipple?: boolean;
    rgbTransition?: RgbTransitionMode;
    rgbTransitionMs?: number;
    explode?: number;
    showExplodeLabels?: boolean;
    showcaseMode?: boolean;
    studioBg?: 'theme' | 'obsidian' | 'slate' | 'porcelain';
    startupSequence?: boolean;
    onThemeChange?: (t: BodyTheme) => void;
    onAutoRotateChange?: (v: boolean) => void;
    onShowcaseExit?: () => void;
    onExplodeChange?: (v: number) => void;
    onFpsReport?: (fps: number) => void;
  }

  let {
    keys,
    bounds,
    fx,
    lock,
    pulse,
    colours = null,
    mask = null,
    onpaint = null,
    onkeyaction = null,
    graphics = 'balanced',
    previewFps = 60,
    reducedMotion = false,
    bodyTheme = 'black',
    customBodyColor = '#2a2238',
    glowIntensity = 0.85,
    exposure = 1.12,
    autoRotate = false,
    chassisUnderglow = false,
    uiTheme = 'graphite',
    parallax = true,
    reactiveRipple = true,
    rgbTransition = 'crossfade',
    rgbTransitionMs = 360,
    explode = 0,
    showExplodeLabels = false,
    showcaseMode = false,
    studioBg = 'theme',
    startupSequence = false,
    onThemeChange,
    onAutoRotateChange,
    onShowcaseExit,
    onExplodeChange,
    onFpsReport,
  }: Props = $props();

  const ROW_TILTS = [0.115, 0.05, 0.0, -0.05, -0.075];

  let container = $state<HTMLDivElement | null>(null);
  let wrapEl = $state<HTMLDivElement | null>(null);
  let isFullscreen = $state(false);
  let cameraMode = $state<CameraPreset>('iso');
  let webglFailed = $state(false);
  let hoveredKeyId = $state<string | null>(null);
  let hoveredKeyLabel = $state<string>('');
  let fitFn: ((preset: CameraPreset, instant: boolean) => void) | null = null;
  let captureFn: (() => void) | null = null;
  let assemblyTriggerFn: (() => void) | null = null;

  function setCameraPreset(preset: CameraPreset) {
    cameraMode = preset;
    if (preset === 'exploded' && explode < 0.15) {
      onExplodeChange?.(0.85);
    } else if (preset !== 'exploded' && explode > 0.05) {
      onExplodeChange?.(0);
    }
    fitFn?.(preset, reducedMotion);
  }

  function toggleFullscreen() {
    if (!wrapEl) return;
    if (!document.fullscreenElement) {
      wrapEl.requestFullscreen?.().then(() => (isFullscreen = true)).catch(() => {});
    } else {
      document.exitFullscreen?.().then(() => (isFullscreen = false)).catch(() => {});
    }
  }

  function legendFor(k: KeyGeo): { primary: string; shifted?: string } {
    const canon = K617_ANSI_BY_ID[k.id];
    if (canon) return { primary: canon.primary, shifted: canon.shifted };
    return { primary: k.name.length > 5 ? k.name.slice(0, 4) : k.name };
  }

  function rowOfKey(k: KeyGeo, b: [number, number, number, number]): number {
    const [, y0, , y1] = b;
    const ny = (k.cy - y0) / Math.max(1, y1 - y0);
    return Math.max(0, Math.min(4, Math.floor(ny * 4.99)));
  }

  $effect(() => {
    if (startupSequence && !reducedMotion) {
      assemblyTriggerFn?.();
    }
  });

  onMount(() => {
    if (graphics === 'eco' || !container) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: true,
        powerPreference: 'high-performance',
        preserveDrawingBuffer: true,
        alpha: false,
      });
    } catch {
      webglFailed = true;
      return;
    }

    const dprCap = graphics === 'cinematic' ? 2.0 : graphics === 'ultra' ? 1.75 : 1.35;
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, dprCap));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = exposure;
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.domElement.style.display = 'block';
    renderer.domElement.style.width = '100%';
    renderer.domElement.style.height = '100%';
    container.appendChild(renderer.domElement);

    const onContextLost = (e: Event) => {
      e.preventDefault();
      webglFailed = true;
    };
    const onContextRestored = () => {
      webglFailed = false;
    };
    renderer.domElement.addEventListener('webglcontextlost', onContextLost);
    renderer.domElement.addEventListener('webglcontextrestored', onContextRestored);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color('#101112');

    const pmrem = new THREE.PMREMGenerator(renderer);
    const envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    scene.environment = envTex;
    scene.environmentIntensity = 0.28;

    const camera = new THREE.PerspectiveCamera(36, 1.6, 0.1, 140);
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controls.minDistance = 4.2;
    controls.maxDistance = 38;
    controls.minPolarAngle = 0.06;
    controls.maxPolarAngle = Math.PI * 0.48;
    controls.autoRotateSpeed = 0.65;

    const camDirector = new CameraDirector();
    let userOrbiting = false;
    controls.addEventListener('start', () => {
      userOrbiting = true;
      camDirector.cancel();
    });
    controls.addEventListener('end', () => {
      userOrbiting = false;
    });

    // 3-point product studio lighting (neutral, balanced, non-glossy)
    const hemi = new THREE.HemisphereLight('#f3f4f6', '#0c0d0e', 0.36);
    scene.add(hemi);

    const keyLight = new THREE.DirectionalLight('#ffffff', 1.28);
    keyLight.position.set(7.5, 13.5, 8.5);
    keyLight.castShadow = true;
    const shadowRes = graphics === 'cinematic' || graphics === 'ultra' ? 2048 : 1024;
    keyLight.shadow.mapSize.set(shadowRes, shadowRes);
    keyLight.shadow.camera.near = 2;
    keyLight.shadow.camera.far = 35;
    keyLight.shadow.camera.left = -10;
    keyLight.shadow.camera.right = 10;
    keyLight.shadow.camera.top = 7;
    keyLight.shadow.camera.bottom = -7;
    keyLight.shadow.bias = -0.0005;
    scene.add(keyLight);

    const rimLight = new THREE.DirectionalLight('#e5e7eb', 0.42);
    rimLight.position.set(-10, 6.5, -8.5);
    scene.add(rimLight);

    const fillLight = new THREE.DirectionalLight('#d1d5db', 0.26);
    fillLight.position.set(0, 4.0, 12.0);
    scene.add(fillLight);

    // Post-processing with restrained selective bloom
    const composer = new EffectComposer(renderer);
    composer.addPass(new RenderPass(scene, camera));
    const bloomPass = new UnrealBloomPass(new THREE.Vector2(800, 500), 0.16, 0.28, 0.86);
    composer.addPass(bloomPass);
    composer.addPass(new OutputPass());

    // Local procedural textures (zero network)
    const pbtGrain = createPbtGrainTexture();
    const glowTex = createGlowTexture();
    const shadowTex = createContactShadowTexture();
    const brandTex = createBrandingTexture();

    const rootGroup = new THREE.Group();
    scene.add(rootGroup);

    // Floating soft contact shadow + subtle optional chassis underglow
    const shadowGeo = new THREE.PlaneGeometry(17.8, 7.6);
    const shadowMat = new THREE.MeshBasicMaterial({ map: shadowTex, transparent: true, opacity: 0.78, depthWrite: false });
    const shadowPlane = new THREE.Mesh(shadowGeo, shadowMat);
    shadowPlane.rotation.x = -Math.PI / 2;
    shadowPlane.position.y = -0.44;
    rootGroup.add(shadowPlane);

    const underglowGeo = new THREE.PlaneGeometry(16.8, 6.6);
    const underglowMat = new THREE.MeshBasicMaterial({
      map: glowTex,
      color: new THREE.Color('#8b5cf6'),
      transparent: true,
      opacity: 0.0,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const underglowPlane = new THREE.Mesh(underglowGeo, underglowMat);
    underglowPlane.rotation.x = -Math.PI / 2;
    underglowPlane.position.y = -0.43;
    rootGroup.add(underglowPlane);

    // Subtle reflective studio floor in Cinematic mode
    const floorGeo = new THREE.CircleGeometry(14, 48);
    const floorMat = new THREE.MeshStandardMaterial({
      color: '#0e1017',
      roughness: 0.32,
      metalness: 0.15,
      transparent: true,
      opacity: 0.0,
    });
    const floorMesh = new THREE.Mesh(floorGeo, floorMat);
    floorMesh.rotation.x = -Math.PI / 2;
    floorMesh.position.y = -0.45;
    floorMesh.receiveShadow = true;
    rootGroup.add(floorMesh);

    const brandGeo = new THREE.PlaneGeometry(1.75, 0.32);
    const brandMat = new THREE.MeshBasicMaterial({ map: brandTex, transparent: true, opacity: 0.7, depthWrite: false });
    const brandPlane = new THREE.Mesh(brandGeo, brandMat);
    brandPlane.rotation.x = -Math.PI / 2;
    brandPlane.position.set(6.55, 0.13, 2.66);
    rootGroup.add(brandPlane);

    // Shared materials for chassis/PCB/plate
    const initTheme = resolveTheme(bodyTheme, customBodyColor);
    const chassisTopMat = new THREE.MeshPhysicalMaterial({
      color: initTheme.chassis,
      roughness: 0.68,
      metalness: 0.02,
      clearcoat: 0.0,
      bumpMap: pbtGrain,
      bumpScale: 0.01,
    });
    const chassisBotMat = new THREE.MeshPhysicalMaterial({
      color: initTheme.bottomCase,
      roughness: 0.72,
      metalness: 0.02,
      bumpMap: pbtGrain,
      bumpScale: 0.01,
    });
    const pcbMat = new THREE.MeshStandardMaterial({
      color: '#111a16',
      roughness: 0.58,
      metalness: 0.12,
    });
    const plateMat = new THREE.MeshStandardMaterial({
      color: initTheme.plate,
      roughness: 0.54,
      metalness: 0.14,
    });
    const stabMat = new THREE.MeshStandardMaterial({
      color: '#22252b',
      roughness: 0.48,
      metalness: 0.1,
    });
    const usbMat = new THREE.MeshStandardMaterial({
      color: '#8d94a3',
      roughness: 0.26,
      metalness: 0.85,
    });

    interface KeyNode {
      id: string;
      index: number;
      keyMesh: THREE.Mesh;
      swMesh: THREE.Mesh;
      diffMesh: THREE.Mesh;
      legendMesh: THREE.Mesh | null;
      capMat: THREE.MeshPhysicalMaterial;
      swMat: THREE.MeshPhysicalMaterial;
      glowMat: THREE.MeshBasicMaterial;
      legendMat: THREE.MeshBasicMaterial | null;
      ring: THREE.LineLoop;
      baseKeyY: number;
      baseSwY: number;
      baseDiffY: number;
      baseLegendY: number;
      baseRingY: number;
      pressOffset: number;
      assemblyYOffset: number;
    }

    const keyNodes: KeyNode[] = [];
    const pickMeshes: THREE.Object3D[] = [];
    const legendTexes: THREE.Texture[] = [];
    const extraGeos: THREE.BufferGeometry[] = [];
    const extraMats: THREE.Material[] = [];
    let glbScene: THREE.Group | null = null;
    let chassisTopMesh: THREE.Mesh | null = null;
    let chassisBotMesh: THREE.Mesh | null = null;
    let pcbMesh: THREE.Mesh | null = null;
    let plateMesh: THREE.Mesh | null = null;
    let usbMesh: THREE.Mesh | null = null;
    const stabMeshes: { mesh: THREE.Mesh; baseY: number }[] = [];
    let baseTopY = 0;
    let baseBotY = 0;
    let basePcbY = 0;
    let basePlateY = 0;
    let baseUsbY = 0;
    let disposed = false;

    // Preview-only interactive ripples (does not touch physical HID)
    interface PreviewRipple {
      cx: number;
      cy: number;
      startedAt: number;
    }
    const ripples: PreviewRipple[] = [];

    // Startup assembly state (Stage B-D)
    const assembly = {
      active: false,
      botOffset: 0,
      pcbOffset: 0,
      plateOffset: 0,
      swOffset: 0,
      topOffset: 0,
      keyOffset: 0,
      ignitionSweep: 1, // 0 -> 1 directional RGB ignition
    };
    let assemblyTl: gsap.core.Timeline | null = null;

    function runStartupAssembly() {
      if (reducedMotion || !glbScene) return;
      assemblyTl?.kill();
      assembly.active = true;
      assembly.botOffset = -0.6;
      assembly.pcbOffset = 0.85;
      assembly.plateOffset = 1.15;
      assembly.swOffset = 1.45;
      assembly.topOffset = 1.75;
      assembly.keyOffset = 2.25;
      assembly.ignitionSweep = 0;

      // Stage B: Soft moving rim light + low-angle emergence -> Stage C: Precision assembly -> Stage D: Ignition sweep
      const startGoal = computeCameraGoal('low', camera.aspect, camera.fov);
      const endGoal = computeCameraGoal(cameraMode, camera.aspect, camera.fov);
      camera.position.copy(startGoal.pos);
      controls.target.copy(startGoal.target);

      camDirector.animateTo(camera, controls.target, endGoal, 2.2);

      assemblyTl = gsap.timeline({
        onComplete: () => {
          assembly.active = false;
          assembly.botOffset = 0;
          assembly.pcbOffset = 0;
          assembly.plateOffset = 0;
          assembly.swOffset = 0;
          assembly.topOffset = 0;
          assembly.keyOffset = 0;
          assembly.ignitionSweep = 1;
        },
      });

      assemblyTl
        .fromTo(
          rimLight.position,
          { x: -16, y: 3.5, z: -12 },
          { x: -10, y: 6.5, z: -8.5, duration: 1.4, ease: 'power2.out' },
          0,
        )
        .to(assembly, { botOffset: 0, duration: 0.65, ease: 'power3.out' }, 0.35)
        .to(assembly, { pcbOffset: 0, duration: 0.6, ease: 'power3.out' }, 0.5)
        .to(assembly, { plateOffset: 0, duration: 0.6, ease: 'power3.out' }, 0.62)
        .to(assembly, { swOffset: 0, duration: 0.65, ease: 'power3.out' }, 0.74)
        .to(assembly, { topOffset: 0, duration: 0.65, ease: 'power3.out' }, 0.88)
        .to(assembly, { keyOffset: 0, duration: 0.75, ease: 'power3.out' }, 1.02)
        .to(assembly, { ignitionSweep: 1, duration: 0.85, ease: 'power2.inOut' }, 1.65);
    }
    assemblyTriggerFn = runStartupAssembly;

    const loader = new GLTFLoader();
    loader.load('/models/k617.glb', (gltf) => {
      if (disposed) return;
      glbScene = gltf.scene;
      const byName = new Map<string, THREE.Mesh>();

      glbScene.traverse((obj) => {
        if (!(obj instanceof THREE.Mesh)) return;
        obj.castShadow = true;
        obj.receiveShadow = true;
        byName.set(obj.name, obj);

        if (obj.name === 'Chassis_Top') {
          obj.material = chassisTopMat;
          chassisTopMesh = obj;
          baseTopY = obj.position.y;
        } else if (obj.name === 'Chassis_Bottom') {
          obj.material = chassisBotMat;
          chassisBotMesh = obj;
          baseBotY = obj.position.y;
        } else if (obj.name === 'PCB') {
          obj.material = pcbMat;
          obj.castShadow = false;
          pcbMesh = obj;
          basePcbY = obj.position.y;
        } else if (obj.name === 'Switch_Plate') {
          obj.material = plateMat;
          obj.castShadow = false;
          plateMesh = obj;
          basePlateY = obj.position.y;
        } else if (obj.name === 'USB_Port') {
          obj.material = usbMat;
          usbMesh = obj;
          baseUsbY = obj.position.y;
        } else if (obj.name.startsWith('Stab')) {
          obj.material = stabMat;
          obj.castShadow = false;
          stabMeshes.push({ mesh: obj, baseY: obj.position.y });
        }
      });

      for (const [idx, k] of keys.entries()) {
        const tag = String(idx).padStart(2, '0');
        const keyMesh = byName.get(`Key_${tag}`);
        const swMesh = byName.get(`Switch_${tag}`);
        const diffMesh = byName.get(`Diffuser_${tag}`);
        if (!keyMesh || !swMesh || !diffMesh) continue;

        const capMat = new THREE.MeshPhysicalMaterial({
          color: initTheme.cap,
          roughness: 0.74,
          metalness: 0.0,
          clearcoat: 0.0,
          bumpMap: pbtGrain,
          bumpScale: 0.012,
          emissive: new THREE.Color('#000000'),
          emissiveIntensity: 0.02,
        });
        keyMesh.material = capMat;
        keyMesh.userData.keyId = k.id;
        keyMesh.userData.keyIndex = idx;
        pickMeshes.push(keyMesh);

        const swMat = new THREE.MeshPhysicalMaterial({
          color: initTheme.switchBody,
          roughness: 0.22,
          metalness: 0.0,
          transmission: 0.28,
          emissive: new THREE.Color('#000000'),
          emissiveIntensity: 1.0,
        });
        swMesh.material = swMat;
        swMesh.castShadow = false;

        const glowMat = new THREE.MeshBasicMaterial({
          map: glowTex,
          color: new THREE.Color('#000000'),
          transparent: true,
          opacity: 0.62,
          blending: THREE.AdditiveBlending,
          depthWrite: false,
        });
        diffMesh.material = glowMat;
        diffMesh.castShadow = false;
        diffMesh.receiveShadow = false;

        const box = new THREE.Box3().setFromObject(keyMesh);
        const center = new THREE.Vector3();
        const size = new THREE.Vector3();
        box.getCenter(center);
        box.getSize(size);
        const r = rowOfKey(k, bounds);
        const tilt = ROW_TILTS[r];

        let legendMat: THREE.MeshBasicMaterial | null = null;
        let legendMesh: THREE.Mesh | null = null;
        const lg = legendFor(k);
        if (lg.primary) {
          const wide = size.x > 1.25;
          const lTex = makeLegendTexture(lg.primary, lg.shifted, wide);
          legendTexes.push(lTex);
          const lH = Math.min(0.56, size.z * 0.62);
          const lW = wide ? Math.min(size.x * 0.72, 1.05) : lH;
          const lGeo = new THREE.PlaneGeometry(lW, lH);
          extraGeos.push(lGeo);
          legendMat = new THREE.MeshBasicMaterial({
            map: lTex,
            transparent: true,
            toneMapped: false,
            depthWrite: false,
            polygonOffset: true,
            polygonOffsetFactor: -2,
          });
          extraMats.push(legendMat);
          legendMesh = new THREE.Mesh(lGeo, legendMat);
          legendMesh.position.set(center.x, box.max.y - 0.012, center.z - 0.015);
          legendMesh.rotation.x = -Math.PI / 2 - tilt * 0.45;
          rootGroup.add(legendMesh);
        }

        const rw = size.x * 0.50;
        const rd = size.z * 0.50;
        const pts = [
          new THREE.Vector3(-rw, 0, -rd),
          new THREE.Vector3(rw, 0, -rd),
          new THREE.Vector3(rw, 0, rd),
          new THREE.Vector3(-rw, 0, rd),
        ];
        const ringGeo = new THREE.BufferGeometry().setFromPoints(pts);
        const ringMat = new THREE.LineBasicMaterial({ color: '#38bdf8', transparent: true, opacity: 0.95 });
        extraGeos.push(ringGeo);
        extraMats.push(ringMat);
        const ring = new THREE.LineLoop(ringGeo, ringMat);
        ring.position.set(center.x, box.max.y + 0.015, center.z);
        ring.visible = false;
        rootGroup.add(ring);

        keyNodes.push({
          id: k.id,
          index: idx,
          keyMesh,
          swMesh,
          diffMesh,
          legendMesh,
          capMat,
          swMat,
          glowMat,
          legendMat,
          ring,
          baseKeyY: keyMesh.position.y,
          baseSwY: swMesh.position.y,
          baseDiffY: diffMesh.position.y,
          baseLegendY: legendMesh ? legendMesh.position.y : 0,
          baseRingY: ring.position.y,
          pressOffset: 0,
          assemblyYOffset: 0,
        });
      }

      rootGroup.add(glbScene);
      fitCamera(cameraMode, true);
      if (startupSequence && !reducedMotion) {
        runStartupAssembly();
      }
    });

    function fitCamera(preset: CameraPreset, instant: boolean) {
      const goal = computeCameraGoal(preset, camera.aspect, camera.fov);
      if (instant || reducedMotion) {
        camDirector.cancel();
        camera.position.copy(goal.pos);
        controls.target.copy(goal.target);
        controls.update();
      } else {
        camDirector.animateTo(camera, controls.target, goal, 0.55);
      }
    }
    fitFn = fitCamera;

    captureFn = () => {
      try {
        composer.render();
        const url = renderer.domElement.toDataURL('image/png');
        const a = document.createElement('a');
        a.href = url;
        a.download = `k617-studio-${Date.now()}.png`;
        a.click();
      } catch {
        // Ignore capture failure
      }
    };

    const resize = () => {
      if (!container) return;
      const w = Math.max(200, container.clientWidth);
      const h = Math.max(160, container.clientHeight);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h, false);
      composer.setSize(w, h);
      bloomPass.setSize(w, h);
      fitCamera(cameraMode, true);
    };
    const ro = new ResizeObserver(resize);
    ro.observe(container);
    resize();

    // Raycasting, virtual keypress travel, reactive ripple, and magnetic parallax
    const raycaster = new THREE.Raycaster();
    const pointer = new THREE.Vector2();
    let draggingPaint = false;
    let pointerInside = false;
    let parallaxTargetX = 0;
    let parallaxTargetY = 0;

    function triggerKeyPress(idx: number) {
      const node = keyNodes[idx];
      if (!node || reducedMotion) return;
      gsap.killTweensOf(node, 'pressOffset');
      gsap.timeline()
        .to(node, { pressOffset: -0.095, duration: 0.065, ease: 'power2.out' })
        .to(node, { pressOffset: 0, duration: 0.17, ease: 'back.out(1.6)' });

      if (reactiveRipple && keys[idx]) {
        ripples.push({ cx: keys[idx].cx, cy: keys[idx].cy, startedAt: performance.now() });
        if (ripples.length > 6) ripples.shift();
      }
    }

    function hitKey(ev: PointerEvent): { id: string; index: number } | null {
      const rect = renderer.domElement.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return null;
      pointer.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
      pointer.y = -((ev.clientY - rect.top) / rect.height) * 2 + 1;
      raycaster.setFromCamera(pointer, camera);
      const hits = raycaster.intersectObjects(pickMeshes, false);
      if (hits.length === 0) return null;
      const ud = hits[0].object.userData;
      return typeof ud.keyId === 'string' && typeof ud.keyIndex === 'number'
        ? { id: ud.keyId, index: ud.keyIndex }
        : null;
    }

    const onDown = (ev: PointerEvent) => {
      if (ev.button !== 0) return;
      const hit = hitKey(ev);
      if (!hit) return;
      triggerKeyPress(hit.index);
      if (!onpaint && !onkeyaction) return;
      draggingPaint = true;
      controls.enabled = false;
      onpaint?.(hit.id, ev.shiftKey || ev.ctrlKey);
      onkeyaction?.(hit.id, 'down', ev);
    };
    const onMove = (ev: PointerEvent) => {
      pointerInside = true;
      const rect = renderer.domElement.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        const nx = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
        const ny = ((ev.clientY - rect.top) / rect.height) * 2 - 1;
        // Restrained 2.8 deg max magnetic pointer tilt
        parallaxTargetY = nx * THREE.MathUtils.degToRad(2.8);
        parallaxTargetX = ny * THREE.MathUtils.degToRad(2.0);
      }
      const hit = hitKey(ev);
      hoveredKeyId = hit?.id ?? null;
      hoveredKeyLabel = hit ? (keys[hit.index]?.name ?? hit.id) : '';
      renderer.domElement.style.cursor = hit && (onpaint || onkeyaction) ? 'crosshair' : hit ? 'pointer' : 'grab';
      if (draggingPaint && hit) {
        onpaint?.(hit.id, true);
        onkeyaction?.(hit.id, 'move', ev);
      }
    };
    const onLeave = () => {
      pointerInside = false;
      hoveredKeyId = null;
      hoveredKeyLabel = '';
      parallaxTargetX = 0;
      parallaxTargetY = 0;
    };
    const onUp = (ev: PointerEvent) => {
      if (draggingPaint) {
        draggingPaint = false;
        controls.enabled = true;
        const hit = hitKey(ev);
        if (hit) onkeyaction?.(hit.id, 'up', ev);
      }
    };
    renderer.domElement.addEventListener('pointerdown', onDown);
    renderer.domElement.addEventListener('pointermove', onMove);
    renderer.domElement.addEventListener('pointerleave', onLeave);
    window.addEventListener('pointerup', onUp);

    // Preview-only RGB transition engine
    const transitionEngine = new RgbTransitionEngine();
    let prevEffectKey = `${fx.id}:${fx.colour?.join(',') ?? ''}:${fx.speed}`;
    let lastRenderedRgb: Rgb[] = keys.map(() => [0, 0, 0] as Rgb);
    let smoothExplode = explode;

    let raf = 0;
    let lastFrame = 0;
    let lastTick = performance.now();
    let lastThemeKey = '';
    let fpsAccum = 0;
    let fpsFrames = 0;
    let lastFpsSent = 0;

    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      if (document.hidden) return;
      const minDelta = 1000 / Math.max(15, previewFps);
      if (now - lastFrame < minDelta - 1) return;
      const dt = Math.min(0.05, Math.max(0.001, (now - lastTick) / 1000));
      lastTick = now;
      lastFrame = now;

      fpsAccum += dt;
      fpsFrames += 1;
      if (fpsAccum >= 0.6 && now - lastFpsSent > 600) {
        onFpsReport?.(Math.round(fpsFrames / fpsAccum));
        fpsAccum = 0;
        fpsFrames = 0;
        lastFpsSent = now;
      }

      const effKey = `${fx.id}:${fx.colour?.join(',') ?? ''}:${fx.speed}`;
      if (effKey !== prevEffectKey) {
        prevEffectKey = effKey;
        if (!reducedMotion && lastRenderedRgb.length === keys.length) {
          transitionEngine.trigger(lastRenderedRgb, rgbTransition, rgbTransitionMs, now);
        }
      }

      const themeKey = `${bodyTheme}:${customBodyColor}:${graphics}:${uiTheme}:${studioBg}`;
      if (themeKey !== lastThemeKey) {
        lastThemeKey = themeKey;
        const bgHex =
          studioBg === 'obsidian'
            ? '#060708'
            : studioBg === 'slate'
              ? '#171A1F'
              : studioBg === 'porcelain'
                ? '#E4E7EC'
                : uiTheme === 'porcelain'
                  ? '#E4E7EC'
                  : uiTheme === 'midnight'
                    ? '#050506'
                    : '#101112';
        scene.background = new THREE.Color(bgHex);
        const pal = resolveTheme(bodyTheme, customBodyColor);
        chassisTopMat.color.set(pal.chassis);
        chassisBotMat.color.set(pal.bottomCase);
        plateMat.color.set(pal.plate);
        for (const node of keyNodes) {
          node.capMat.color.set(pal.cap);
          node.swMat.color.set(pal.switchBody);
        }
        floorMat.opacity = graphics === 'cinematic' ? 0.28 : 0.0;
        scene.environmentIntensity = graphics === 'cinematic' ? 0.34 : graphics === 'ultra' ? 0.30 : 0.24;
      }

      const bloomBase = graphics === 'cinematic' ? 0.22 : graphics === 'ultra' ? 0.18 : 0.12;
      renderer.toneMappingExposure = exposure;
      bloomPass.strength = bloomBase * glowIntensity;
      controls.autoRotate = (autoRotate || showcaseMode) && !reducedMotion && !userOrbiting;
      underglowMat.opacity = chassisUnderglow ? 0.36 * glowIntensity : 0.0;

      // Magnetic pointer tilt (disabled during orbit, key editing, exploded view, or reduced motion)
      const allowParallax =
        parallax && !reducedMotion && !userOrbiting && !onpaint && explode < 0.04 && pointerInside;
      const goalRx = allowParallax ? parallaxTargetX : 0;
      const goalRy = allowParallax ? parallaxTargetY : 0;
      const lerpFactor = 1 - Math.exp(-8.5 * dt);
      rootGroup.rotation.x += (goalRx - rootGroup.rotation.x) * lerpFactor;
      rootGroup.rotation.y += (goalRy - rootGroup.rotation.y) * lerpFactor;

      // Smooth exploded assembly offsets + startup assembly offsets
      smoothExplode += (explode - smoothExplode) * (1 - Math.exp(-9.0 * dt));
      const ex = smoothExplode;
      const exBot = -1.15 * ex + assembly.botOffset;
      const exPcb = -0.52 * ex + assembly.pcbOffset;
      const exPlate = 0.08 * ex + assembly.plateOffset;
      const exSw = 0.68 * ex + assembly.swOffset;
      const exTop = 1.25 * ex + assembly.topOffset;
      const exKey = 1.95 * ex + assembly.keyOffset;

      if (chassisBotMesh) chassisBotMesh.position.y = baseBotY + exBot;
      if (pcbMesh) pcbMesh.position.y = basePcbY + exPcb;
      if (plateMesh) plateMesh.position.y = basePlateY + exPlate;
      for (const s of stabMeshes) s.mesh.position.y = s.baseY + exPlate;
      if (chassisTopMesh) chassisTopMesh.position.y = baseTopY + exTop;
      if (usbMesh) usbMesh.position.y = baseUsbY + exTop;
      brandPlane.position.y = 0.13 + exTop;

      const t = now / 1000;
      const live = colours;
      const presses = live ? [] : simPresses(keys, t);
      const masked = mask ? new Set(mask) : null;
      const gi = Math.max(0.15, glowIntensity);
      const isWhite = bodyTheme === 'white';
      let avgR = 0, avgG = 0, avgB = 0;

      // Build raw frame then run preview transition blender
      const rawFrame: Rgb[] = new Array(keyNodes.length);
      for (const node of keyNodes) {
        const k = keys[node.index];
        let c: Rgb = live && live[node.index] ? ([...live[node.index]] as Rgb) : shade(fx, k, t, presses);
        if (lock && k.name === 'Fn') c = [255, 255, 255];
        rawFrame[node.index] = c;
      }

      const blended = transitionEngine.blend(rawFrame, keys, bounds, now);
      if (lastRenderedRgb.length !== blended.length) {
        lastRenderedRgb = blended.map((c) => [c[0], c[1], c[2]] as Rgb);
      }

      // Prune finished ripples
      while (ripples.length > 0 && now - ripples[0].startedAt > 750) {
        ripples.shift();
      }

      const [bx0, , bx1] = bounds;
      const spanX = Math.max(1, bx1 - bx0);

      for (const node of keyNodes) {
        const k = keys[node.index];
        const c = blended[node.index] ?? [0, 0, 0];
        lastRenderedRgb[node.index][0] = c[0];
        lastRenderedRgb[node.index][1] = c[1];
        lastRenderedRgb[node.index][2] = c[2];

        let r = Math.max(0, Math.min(255, c[0])) / 255;
        let g = Math.max(0, Math.min(255, c[1])) / 255;
        let b = Math.max(0, Math.min(255, c[2])) / 255;

        // Stage D directional ignition sweep during startup
        if (assembly.active && k) {
          const nx = (k.cx - bx0) / spanX;
          const gate = Math.max(0, Math.min(1, (assembly.ignitionSweep * 1.35 - nx) * 4));
          const crest = Math.sin(gate * Math.PI) * 0.55;
          r = r * gate + 0.85 * crest;
          g = g * gate + 0.92 * crest;
          b = b * gate + 1.0 * crest;
        }

        // Preview-only click ripple
        if (ripples.length > 0 && k) {
          for (const rp of ripples) {
            const age = (now - rp.startedAt) / 750;
            const dist = Math.hypot(k.cx - rp.cx, k.cy - rp.cy);
            const ringR = age * 260;
            const band = Math.exp(-Math.pow((dist - ringR) / 28, 2)) * (1 - age);
            r = Math.min(1.4, r + band * 0.65);
            g = Math.min(1.4, g + band * 0.82);
            b = Math.min(1.4, b + band * 1.0);
          }
        }

        // Subtle localized illumination on hovered key
        if (hoveredKeyId === node.id) {
          r = Math.min(1.35, r + 0.16);
          g = Math.min(1.35, g + 0.18);
          b = Math.min(1.35, b + 0.22);
        }

        // Apply exploded + keypress Y offsets
        const keyY = exKey + node.pressOffset;
        node.keyMesh.position.y = node.baseKeyY + keyY;
        node.swMesh.position.y = node.baseSwY + exSw;
        node.diffMesh.position.y = node.baseDiffY + exPlate;
        if (node.legendMesh) node.legendMesh.position.y = node.baseLegendY + keyY;
        node.ring.position.y = node.baseRingY + keyY;

        avgR += r; avgG += g; avgB += b;

        node.swMat.emissive.setRGB(r, g, b);
        node.swMat.emissiveIntensity = 1.15 * gi;
        node.capMat.emissiveIntensity = 0;
        node.glowMat.color.setRGB(Math.min(1.35, r * gi * 1.25), Math.min(1.35, g * gi * 1.25), Math.min(1.35, b * gi * 1.25));
        if (node.legendMat) {
          const baseL = isWhite ? 0.20 : 0.36;
          node.legendMat.color.setRGB(baseL + r * 1.05, baseL + g * 1.05, baseL + b * 1.05);
        }
        node.ring.visible = (masked?.has(node.id) ?? false) || hoveredKeyId === node.id;
      }

      if (chassisUnderglow && keyNodes.length > 0) {
        underglowMat.color.setRGB(avgR / keyNodes.length, avgG / keyNodes.length, avgB / keyNodes.length);
      }

      controls.update();
      composer.render();
    };
    raf = requestAnimationFrame(loop);

    return () => {
      disposed = true;
      assemblyTl?.kill();
      camDirector.cancel();
      cancelAnimationFrame(raf);
      ro.disconnect();
      renderer.domElement.removeEventListener('webglcontextlost', onContextLost);
      renderer.domElement.removeEventListener('webglcontextrestored', onContextRestored);
      renderer.domElement.removeEventListener('pointerdown', onDown);
      renderer.domElement.removeEventListener('pointermove', onMove);
      renderer.domElement.removeEventListener('pointerleave', onLeave);
      window.removeEventListener('pointerup', onUp);
      controls.dispose();
      envTex.dispose();
      pmrem.dispose();
      legendTexes.forEach((t) => t.dispose());
      pbtGrain.dispose();
      glowTex.dispose();
      shadowTex.dispose();
      brandTex.dispose();
      if (glbScene) {
        glbScene.traverse((obj) => {
          if (obj instanceof THREE.Mesh) obj.geometry.dispose();
        });
      }
      extraGeos.forEach((g) => g.dispose());
      extraMats.forEach((m) => m.dispose());
      keyNodes.forEach((n) => {
        n.capMat.dispose();
        n.swMat.dispose();
        n.glowMat.dispose();
      });
      chassisTopMat.dispose();
      chassisBotMat.dispose();
      pcbMat.dispose();
      plateMat.dispose();
      stabMat.dispose();
      usbMat.dispose();
      shadowGeo.dispose();
      shadowMat.dispose();
      underglowGeo.dispose();
      underglowMat.dispose();
      floorGeo.dispose();
      floorMat.dispose();
      brandGeo.dispose();
      brandMat.dispose();
      composer.dispose();
      renderer.dispose();
      renderer.domElement.remove();
    };
  });
</script>

{#if graphics === 'eco' || webglFailed}
  <KeyboardStage {keys} {bounds} {fx} {lock} {pulse} {colours} {mask} {onpaint} {onkeyaction} />
{:else}
  <div class="wrap" bind:this={wrapEl}>
    <div class="canvas-host" bind:this={container}></div>

    {#if hoveredKeyLabel}
      <div class="hover-badge num">{hoveredKeyLabel}</div>
    {/if}

    {#if explode > 0.08 && showExplodeLabels}
      <div class="explode-labels" aria-label="Exploded keyboard layers">
        <span>Keycaps (OEM ABS)</span>
        <span>Top Chassis &amp; USB-C</span>
        <span>Mechanical Switches</span>
        <span>Switch Plate</span>
        <span>PCB</span>
        <span>Bottom Chassis</span>
      </div>
    {/if}

    {#if showcaseMode}
      <div class="showcase-hud">
        <button class="sc-btn" onclick={() => setCameraPreset('cinematic')}>Cine</button>
        <button class="sc-btn" onclick={() => setCameraPreset('low')}>Low</button>
        <button class="sc-btn" onclick={() => setCameraPreset('macro')}>Macro</button>
        <button class="sc-btn" onclick={() => setCameraPreset('side')}>Side</button>
        <button class="sc-btn" onclick={() => captureFn?.()} title="Export PNG screenshot">Snapshot</button>
        <button class="sc-btn" onclick={toggleFullscreen}>{isFullscreen ? 'Exit Full' : 'Fullscreen'}</button>
        {#if onShowcaseExit}
          <button class="sc-btn exit" onclick={onShowcaseExit}>Exit Showcase</button>
        {/if}
      </div>
    {:else}
      <div class="cam-hud">
        <button class:on={cameraMode === 'iso'} onclick={() => setCameraPreset('iso')}>Iso</button>
        <button class:on={cameraMode === 'top'} onclick={() => setCameraPreset('top')}>Top</button>
        <button class:on={cameraMode === 'front'} onclick={() => setCameraPreset('front')}>Front</button>
        <button class:on={cameraMode === 'low'} onclick={() => setCameraPreset('low')}>Low</button>
        <button class:on={cameraMode === 'side'} onclick={() => setCameraPreset('side')}>Side</button>
        <button class:on={cameraMode === 'macro'} onclick={() => setCameraPreset('macro')}>Macro</button>
        <button class:on={cameraMode === 'exploded'} onclick={() => setCameraPreset('exploded')}>Explode</button>
        <button class:on={cameraMode === 'cinematic'} onclick={() => setCameraPreset('cinematic')}>Cine</button>
        <button onclick={() => fitFn?.(cameraMode, reducedMotion)} title="Fit keyboard to viewport">Fit</button>
        <button onclick={() => captureFn?.()} title="Export PNG snapshot">Snap</button>
        <button class:on={isFullscreen} onclick={toggleFullscreen} title="Toggle fullscreen preview">{isFullscreen ? 'Exit' : 'Full'}</button>
        {#if onAutoRotateChange}
          <button class:on={autoRotate} onclick={() => onAutoRotateChange(!autoRotate)} title="Slow product rotation">Orbit</button>
        {/if}
        {#if onThemeChange}
          <span class="sep"></span>
          {#each [['black', 'Black'], ['grey', 'Grey'], ['white', 'White'], ['red_inner', 'Red Inner']] as [th, lbl]}
            <button class:on={bodyTheme === th} onclick={() => onThemeChange(th as BodyTheme)}>{lbl}</button>
          {/each}
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .wrap { position: relative; width: 100%; height: 100%; overflow: hidden; background: var(--bg-main); }
  .canvas-host { position: absolute; inset: 0; width: 100%; height: 100%; overflow: hidden; }
  .hover-badge {
    position: absolute;
    top: 12px;
    left: 12px;
    z-index: 3;
    padding: 4px 8px;
    border-radius: var(--r-sm);
    background: var(--bg-panel);
    border: 1px solid var(--border);
    color: var(--text);
    font-size: 11px;
    font-weight: 500;
    pointer-events: none;
  }
  .explode-labels {
    position: absolute;
    left: 14px;
    top: 50%;
    transform: translateY(-50%);
    z-index: 3;
    display: grid;
    gap: 6px;
    padding: 8px 10px;
    border-radius: var(--r-md);
    background: var(--bg-panel);
    border: 1px solid var(--border);
    color: var(--text-secondary);
    font-size: 11px;
    pointer-events: none;
  }
  .cam-hud,
  .showcase-hud {
    position: absolute;
    top: 12px;
    right: 12px;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px;
    padding: 3px;
    border-radius: var(--r-md);
    background: var(--bg-panel);
    border: 1px solid var(--border);
  }
  .showcase-hud {
    top: auto;
    bottom: 16px;
    right: 50%;
    transform: translateX(50%);
  }
  .cam-hud button,
  .sc-btn {
    padding: 4px 8px;
    border-radius: var(--r-sm);
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: background var(--ease), color var(--ease);
  }
  .cam-hud button:hover,
  .sc-btn:hover { color: var(--text); }
  .cam-hud button.on { background: var(--bg-elevated); color: var(--text); border-color: var(--border-strong); }
  .sc-btn.exit { color: var(--text); background: var(--bg-elevated); border-color: var(--border-strong); }
  .cam-hud .sep { width: 1px; height: 14px; background: var(--border); margin: 0 3px; }
</style>
