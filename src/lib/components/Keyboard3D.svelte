<script lang="ts">
  import { onMount } from 'svelte';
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
  import KeyboardStage from './KeyboardStage.svelte';

  export type GraphicsMode = 'eco' | 'balanced' | 'ultra' | 'cinematic';
  export type CameraPreset = 'iso' | 'top' | 'front' | 'cinematic' | 'closeup';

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
    onThemeChange?: (t: BodyTheme) => void;
    onAutoRotateChange?: (v: boolean) => void;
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
    onThemeChange,
    onAutoRotateChange,
  }: Props = $props();

  const ROW_TILTS = [0.115, 0.05, 0.0, -0.05, -0.075];

  let container = $state<HTMLDivElement | null>(null);
  let wrapEl = $state<HTMLDivElement | null>(null);
  let isFullscreen = $state(false);
  let cameraMode = $state<CameraPreset>('iso');
  let webglFailed = $state(false);
  let hoveredKeyId = $state<string | null>(null);
  let fitFn: ((preset: CameraPreset, instant: boolean) => void) | null = null;

  function setCameraPreset(preset: CameraPreset) {
    cameraMode = preset;
    fitFn?.(preset, false);
  }

  function toggleFullscreen() {
    if (!wrapEl) return;
    if (!document.fullscreenElement) {
      wrapEl.requestFullscreen?.().then(() => (isFullscreen = true)).catch(() => {});
    } else {
      document.exitFullscreen?.().then(() => (isFullscreen = false)).catch(() => {});
    }
  }

  function displayLabel(k: KeyGeo): string {
    const map: Record<string, string> = {
      Backspace: 'BKSP',
      '\\': '\\',
      CapsLock: 'CAPS',
      LShift: 'SHIFT',
      RShift: 'SHIFT',
      LCtrl: 'CTRL',
      RCtrl: 'CTRL',
      LWin: 'WIN',
      LAlt: 'ALT',
      RAlt: 'ALT',
      Enter: 'ENTER',
      Tab: 'TAB',
      Esc: 'ESC',
      App: 'MENU',
      Fn: 'FN',
      Space: '',
    };
    return map[k.id] ?? (k.name.length > 5 ? k.name.slice(0, 4) : k.name);
  }

  function rowOfKey(k: KeyGeo, b: [number, number, number, number]): number {
    const [, y0, , y1] = b;
    const ny = (k.cy - y0) / Math.max(1, y1 - y0);
    return Math.max(0, Math.min(4, Math.floor(ny * 4.99)));
  }

  onMount(() => {
    if (graphics === 'eco' || !container) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: true,
        powerPreference: 'high-performance',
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
    renderer.domElement.addEventListener('webglcontextlost', onContextLost);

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
    controls.minDistance = 4.5;
    controls.maxDistance = 36;
    controls.minPolarAngle = 0.06;
    controls.maxPolarAngle = Math.PI * 0.48;
    controls.autoRotateSpeed = 0.75;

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

    // Shared materials for chassis/plate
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
    const plateMat = new THREE.MeshStandardMaterial({
      color: initTheme.plate,
      roughness: 0.54,
      metalness: 0.14,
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
      capMat: THREE.MeshPhysicalMaterial;
      swMat: THREE.MeshPhysicalMaterial;
      glowMat: THREE.MeshBasicMaterial;
      legendMat: THREE.MeshBasicMaterial | null;
      ring: THREE.LineLoop;
    }

    const keyNodes: KeyNode[] = [];
    const pickMeshes: THREE.Object3D[] = [];
    const legendTexes: THREE.Texture[] = [];
    const extraGeos: THREE.BufferGeometry[] = [];
    const extraMats: THREE.Material[] = [];
    let glbScene: THREE.Group | null = null;
    let disposed = false;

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
        } else if (obj.name === 'Chassis_Bottom') {
          obj.material = chassisBotMat;
        } else if (obj.name === 'Switch_Plate') {
          obj.material = plateMat;
          obj.castShadow = false;
        } else if (obj.name === 'USB_Port') {
          obj.material = usbMat;
        }
      });

      const keyIndexByAnsi = new Map<string, number>();
      keys.forEach((k, i) => keyIndexByAnsi.set(k.id, i));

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

        // Place crisp shine-through legend directly on the sculpted top face
        const box = new THREE.Box3().setFromObject(keyMesh);
        const center = new THREE.Vector3();
        const size = new THREE.Vector3();
        box.getCenter(center);
        box.getSize(size);
        const r = rowOfKey(k, bounds);
        const tilt = ROW_TILTS[r];

        let legendMat: THREE.MeshBasicMaterial | null = null;
        const lbl = displayLabel(k);
        if (lbl) {
          const lTex = makeLegendTexture(lbl);
          legendTexes.push(lTex);
          const lSize = Math.min(0.56, Math.min(size.x, size.z) * 0.62);
          const lGeo = new THREE.PlaneGeometry(lSize, lSize);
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
          const legendMesh = new THREE.Mesh(lGeo, legendMat);
          legendMesh.position.set(center.x, box.max.y - 0.012, center.z - 0.015);
          legendMesh.rotation.x = -Math.PI / 2 - tilt * 0.45;
          rootGroup.add(legendMesh);
        }

        // Hover / selection outline around keycap base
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

        keyNodes.push({ id: k.id, index: idx, keyMesh, capMat, swMat, glowMat, legendMat, ring });
      }

      rootGroup.add(glbScene);
      fitCamera(cameraMode, true);
    });

    // Camera framing from actual keyboard bounding box
    const kbSpanW = 15.6;
    const kbSpanD = 5.6;
    let camGoal: { pos: THREE.Vector3; target: THREE.Vector3 } | null = null;

    function computePreset(preset: CameraPreset) {
      const aspect = Math.max(0.4, camera.aspect);
      const fovRad = THREE.MathUtils.degToRad(camera.fov);
      const fitW = (kbSpanW * 0.56) / (Math.tan(fovRad / 2) * aspect);
      const fitD = (kbSpanD * 0.72) / Math.tan(fovRad / 2);
      const dist = Math.max(fitW, fitD, 11.5);

      const target = new THREE.Vector3(0, 0.15, 0.05);
      let dir = new THREE.Vector3(0.18, 0.76, 0.92).normalize();
      let mult = 1.04;
      if (preset === 'top') {
        dir = new THREE.Vector3(0, 1.0, 0.04).normalize();
        mult = 0.96;
      } else if (preset === 'front') {
        dir = new THREE.Vector3(0, 0.36, 0.96).normalize();
        mult = 0.98;
      } else if (preset === 'cinematic') {
        dir = new THREE.Vector3(-0.36, 0.52, 0.84).normalize();
        mult = 1.0;
      } else if (preset === 'closeup') {
        target.set(-2.4, 0.25, 0.25);
        dir = new THREE.Vector3(-0.22, 0.56, 0.85).normalize();
        mult = 0.54;
      }
      return { pos: target.clone().addScaledVector(dir, dist * mult), target };
    }

    function fitCamera(preset: CameraPreset, instant: boolean) {
      const goal = computePreset(preset);
      if (instant) {
        camera.position.copy(goal.pos);
        controls.target.copy(goal.target);
        controls.update();
        camGoal = null;
      } else {
        camGoal = goal;
      }
    }
    fitFn = fitCamera;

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

    // Raycasting for Per-Key selection & painting
    const raycaster = new THREE.Raycaster();
    const pointer = new THREE.Vector2();
    let draggingPaint = false;

    function hitKey(ev: PointerEvent): string | null {
      const rect = renderer.domElement.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return null;
      pointer.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
      pointer.y = -((ev.clientY - rect.top) / rect.height) * 2 + 1;
      raycaster.setFromCamera(pointer, camera);
      const hits = raycaster.intersectObjects(pickMeshes, false);
      return hits.length > 0 ? (hits[0].object.userData.keyId as string) ?? null : null;
    }

    const onDown = (ev: PointerEvent) => {
      if ((!onpaint && !onkeyaction) || ev.button !== 0) return;
      const id = hitKey(ev);
      if (!id) return;
      draggingPaint = true;
      controls.enabled = false;
      onpaint?.(id, ev.shiftKey || ev.ctrlKey);
      onkeyaction?.(id, 'down', ev);
    };
    const onMove = (ev: PointerEvent) => {
      const id = hitKey(ev);
      hoveredKeyId = id;
      renderer.domElement.style.cursor = id && (onpaint || onkeyaction) ? 'crosshair' : 'grab';
      if (draggingPaint && id) {
        onpaint?.(id, true);
        onkeyaction?.(id, 'move', ev);
      }
    };
    const onUp = (ev: PointerEvent) => {
      if (draggingPaint) {
        draggingPaint = false;
        controls.enabled = true;
        const id = hitKey(ev);
        if (id) onkeyaction?.(id, 'up', ev);
      }
    };
    renderer.domElement.addEventListener('pointerdown', onDown);
    renderer.domElement.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);

    let raf = 0;
    let lastFrame = 0;
    let lastThemeKey = '';

    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      if (document.hidden) return;
      const minDelta = 1000 / Math.max(15, previewFps);
      if (now - lastFrame < minDelta - 1) return;
      lastFrame = now;

      const themeKey = `${bodyTheme}:${customBodyColor}:${graphics}:${uiTheme}`;
      if (themeKey !== lastThemeKey) {
        lastThemeKey = themeKey;
        scene.background = new THREE.Color(
          uiTheme === 'porcelain' ? '#E4E7EC' : uiTheme === 'midnight' ? '#050506' : '#101112',
        );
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
      controls.autoRotate = autoRotate && !reducedMotion;
      underglowMat.opacity = chassisUnderglow ? 0.36 * glowIntensity : 0.0;

      if (camGoal) {
        camera.position.lerp(camGoal.pos, 0.16);
        controls.target.lerp(camGoal.target, 0.16);
        if (camera.position.distanceTo(camGoal.pos) < 0.03) {
          camera.position.copy(camGoal.pos);
          controls.target.copy(camGoal.target);
          camGoal = null;
        }
      }

      const t = now / 1000;
      const live = colours;
      const presses = live ? [] : simPresses(keys, t);
      const masked = mask ? new Set(mask) : null;
      const gi = Math.max(0.15, glowIntensity);
      const isWhite = bodyTheme === 'white';
      let avgR = 0, avgG = 0, avgB = 0;

      for (const node of keyNodes) {
        const k = keys[node.index];
        let c: Rgb = live && live[node.index] ? ([...live[node.index]] as Rgb) : shade(fx, k, t, presses);
        if (lock && k.name === 'Fn') c = [255, 255, 255];

        const r = Math.max(0, Math.min(255, c[0])) / 255;
        const g = Math.max(0, Math.min(255, c[1])) / 255;
        const b = Math.max(0, Math.min(255, c[2])) / 255;
        avgR += r; avgG += g; avgB += b;

        // 1. Translucent switch housing glow (localized around 1u switch)
        node.swMat.emissive.setRGB(r, g, b);
        node.swMat.emissiveIntensity = 1.15 * gi;
        // 2. Keep matte ABS keycap surface true to its base colour (never tint whole cap)
        node.capMat.emissiveIntensity = 0;
        // 3. Localized plate light spill between keycaps
        node.glowMat.color.setRGB(Math.min(1.35, r * gi * 1.25), Math.min(1.35, g * gi * 1.25), Math.min(1.35, b * gi * 1.25));
        // 4. Crisp shine-through legend (clearly readable even when LEDs are off)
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
      cancelAnimationFrame(raf);
      ro.disconnect();
      renderer.domElement.removeEventListener('webglcontextlost', onContextLost);
      renderer.domElement.removeEventListener('pointerdown', onDown);
      renderer.domElement.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      controls.dispose();
      envTex.dispose();
      pmrem.dispose();
      legendTexes.forEach((t) => t.dispose());
      pbtGrain.dispose();
      underglowTexCleanup();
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
      plateMat.dispose();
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

      function underglowTexCleanup() {
        glowTex.dispose();
        shadowTex.dispose();
        brandTex.dispose();
      }
    };
  });
</script>

{#if graphics === 'eco' || webglFailed}
  <KeyboardStage {keys} {bounds} {fx} {lock} {pulse} {colours} {mask} {onpaint} {onkeyaction} />
{:else}
  <div class="wrap" bind:this={wrapEl}>
    <div class="canvas-host" bind:this={container}></div>
    <div class="cam-hud">
      <button class:on={cameraMode === 'iso'} onclick={() => setCameraPreset('iso')}>Iso</button>
      <button class:on={cameraMode === 'top'} onclick={() => setCameraPreset('top')}>Top</button>
      <button class:on={cameraMode === 'front'} onclick={() => setCameraPreset('front')}>Front</button>
      <button class:on={cameraMode === 'cinematic'} onclick={() => setCameraPreset('cinematic')}>Cine</button>
      <button class:on={cameraMode === 'closeup'} onclick={() => setCameraPreset('closeup')}>Close</button>
      <button onclick={() => fitFn?.(cameraMode, false)} title="Fit keyboard to viewport">Fit</button>
      <button class:on={isFullscreen} onclick={toggleFullscreen} title="Toggle fullscreen preview">{isFullscreen ? 'Exit' : 'Full'}</button>
      {#if onAutoRotateChange}
        <button class:on={autoRotate} onclick={() => onAutoRotateChange(!autoRotate)} title="Slow product rotation">Orbit</button>
      {/if}
      {#if onThemeChange}
        <span class="sep"></span>
        {#each ['black', 'grey', 'white'] as th}
          <button class:on={bodyTheme === th} onclick={() => onThemeChange(th as BodyTheme)}>{th[0].toUpperCase() + th.slice(1)}</button>
        {/each}
      {/if}
    </div>
  </div>
{/if}

<style>
  .wrap { position: relative; width: 100%; height: 100%; overflow: hidden; background: var(--bg-main); }
  .canvas-host { position: absolute; inset: 0; width: 100%; height: 100%; overflow: hidden; }
  .cam-hud { position: absolute; top: 12px; right: 12px; z-index: 3; display: flex; flex-wrap: wrap; align-items: center; gap: 2px; padding: 3px; border-radius: var(--r-md); background: var(--bg-panel); border: 1px solid var(--border); }
  .cam-hud button { padding: 4px 8px; border-radius: var(--r-sm); border: 1px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 500; cursor: pointer; transition: background var(--ease), color var(--ease); }
  .cam-hud button:hover { color: var(--text); }
  .cam-hud button.on { background: var(--bg-elevated); color: var(--text); border-color: var(--border-strong); }
  .cam-hud .sep { width: 1px; height: 14px; background: var(--border); margin: 0 3px; }
</style>
