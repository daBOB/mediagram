import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { bakeStudioLook } from "../ceremony/ceremony-studio-look";
import { renderScale } from "../render-scale";
import { answerFields, fieldCamera } from "./arena-answers";
import { BeatPlayer } from "./arena-beat";
import { arenaCast, disposeTree } from "./arena-cast";
import { portalGlow } from "./arena-entrance";
import { clock, confetti, pixelRatio, skyTexture } from "./arena-fx";
import { loadWorld, playBeat, releaseWorld, type World } from "./arena-stage";
import type { ArenaSet, ArenaView } from "./arena-view";
import { MOOD, PRETTY, WorldCache, placeHost } from "./arena-worlds";
import { hostSpeaking } from "./host-voice";

/** Blender supplies the stage and fixed seats; React keeps all timing and game text authoritative. */
export function startKopfnussArena(
  canvas: HTMLCanvasElement,
  getView: () => ArenaView,
  onReady: (ready: boolean) => void,
): () => void {
  let renderer: THREE.WebGLRenderer;
  try {
    renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  } catch {
    canvas.style.display = "none";
    onReady(false);
    return () => {};
  }
  const sharpness = renderScale(renderer);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.NoToneMapping;
  const scene = new THREE.Scene();
  const skies = Object.fromEntries(Object.entries(MOOD).map(([set, mood]) => [set, skyTexture(mood.sky)]));
  const ambient = new THREE.HemisphereLight("#b8c6ff", "#16091e", 1.25);
  scene.add(ambient);
  const sun = new THREE.DirectionalLight("#fff1d4", 3.0);
  sun.position.set(5, 12, 9);
  scene.add(sun);
  const cyan = new THREE.PointLight("#12aaff", 28, 22, 2);
  cyan.position.set(9, 5, 4);
  scene.add(cyan);
  const pink = new THREE.PointLight("#ff3c97", 28, 22, 2);
  pink.position.set(-9, 5, 3);
  scene.add(pink);
  const camera = new THREE.PerspectiveCamera(36, 16 / 9, 0.1, 150); // as far as the stage cameras see: the cloud sea lies past 100
  camera.position.set(0, 10, 19);
  camera.lookAt(0, 2, 0);
  const look = bakeStudioLook(renderer, camera);
  const loader = new GLTFLoader();
  const worlds = new WorldCache<World>(
    (set) => loadWorld(loader, set as ArenaSet, renderer.capabilities.getMaxAnisotropy()),
    releaseWorld,
  );
  const beats = new BeatPlayer();
  const cast = arenaCast(scene, renderer, look.dress);
  const fields = answerFields(scene);
  const portal = portalGlow(scene);
  const overFields = fieldCamera();
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const targetPos = camera.position.clone();
  const targetQuat = camera.quaternion.clone();
  let targetFov = 36;
  let currentFov = 36;
  let stage: World | null = null;
  let host: THREE.Group | null = null;
  let jaw: THREE.Object3D | null = null;
  const flakes = confetti();
  flakes.visible = false;
  scene.add(flakes);
  let alive = true;
  let announced = false;
  let raf = 0;

  const fail = () => {
    if (!alive) return;
    alive = false; // the 2D show takes over: nothing more is drawn behind it
    cancelAnimationFrame(raf);
    canvas.dataset.ready = "false";
    canvas.style.display = "none";
    onReady(false);
  };
  canvas.addEventListener("webglcontextlost", fail);
  void loader.loadAsync("/kopfnuss/showmaster.glb").then((walnut) => {
    if (!alive) return;
    host = walnut.scene;
    scene.add(host);
    jaw = host.getObjectByName("WalnutJaw") ?? null;
  }).catch(fail);

  const resize = () => {
    const w = canvas.clientWidth || 1600;
    const h = canvas.clientHeight || 900;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
  };
  const observer = new ResizeObserver(resize);
  observer.observe(canvas);
  resize();
  let last = performance.now();
  const started = last; // the effects' clock counts from here: a page open for days would wear its precision thin
  let talked = 0;
  let counted = 0;
  let countedFrom = last;

  const frame = (now: number) => {
    if (!alive) return;
    raf = requestAnimationFrame(frame);
    sharpness.frame(now);
    pixelRatio.value = sharpness.value; // the confetti keeps its size on screen whatever the scale
    const dt = Math.min((now - last) / 1000, 0.06);
    last = now;
    const view = getView();
    // a world still on its way leaves the last one standing
    worlds.want(view.hold);
    const world = worlds.shown(view.set);
    if (world && world !== stage) {
      stage?.removeFromParent();
      stage = world;
      scene.add(stage);
    }
    if (stage && host && !announced) {
      announced = true;
      canvas.dataset.ready = "true";
      onReady(true);
    }
    const set = stage?.userData.set ?? view.set;
    const mood = MOOD[set];
    scene.background = skies[set];
    ambient.intensity = mood.fill;
    cyan.intensity = pink.intensity = mood.rim;
    flakes.visible = view.kind === "fact" && !reduced.matches; // frozen confetti would only hang in the air
    if (!reduced.matches) clock.value = (now - started) / 1000;
    void cast.sync(view);
    const moved = beats.next(view.beat);
    let asking = false;
    if (stage) {
      // one move per question, in the world the question plays in; never for a viewer who asked for stillness
      if (moved && !reduced.matches && stage.userData.set === view.set) playBeat(stage);
      stage.userData.mixer.update(dt);
      for (const group of stage.userData.groups) group.visible = group.name.endsWith(`${PRETTY[view.kind]}_Stage`);
      const source = stage.getObjectByName(view.camera) as THREE.PerspectiveCamera | undefined;
      if (source) {
        source.getWorldPosition(targetPos);
        source.getWorldQuaternion(targetQuat);
        targetFov = source.fov || 36;
        // a slow sway: the set is a real room, and a camera that breathes shows it
        if (!reduced.matches) {
          targetPos.x += Math.sin(now * 0.00023) * 0.35;
          targetPos.y += Math.sin(now * 0.00017 + 1) * 0.15;
        }
      }
      // a question's answers lie on the studio floor, read by a camera that stands higher than the set's own
      asking = set === "Quiz" && view.set === "Quiz" && view.answers !== null;
      fields.show(view, asking, now / 1000);
      canvas.dataset.answers = asking ? "floor" : ""; // the page drops its answer cards only once the fields lie there
      if (asking) targetFov = overFields.aim(targetPos, targetQuat);
      cast.place(set, view, stage, camera, reduced.matches ? 0 : dt, now / 1000);
      const threshold = set === "Entrance" ? (stage.getObjectByName("EntrancePortal") ?? null) : null;
      portal.update(threshold, view.entrance, new Map(view.players.map((p) => [p.id, p.color])));
    }
    const side = stage && view.kind === "guest" ? cast.beside(stage.userData.set ?? view.set, stage, view.players.length) : null;
    if (host) placeHost(host, view.kind, asking, reduced.matches ? 0 : Math.sin(now * 0.0014) * 0.12, side);
    // his jaw moves while one of his lines plays, and rests otherwise
    if (jaw) jaw.rotation.x = reduced.matches || now >= hostSpeaking.until ? 0.08 : 0.08 + Math.abs(Math.sin(talked * 8)) * 0.48;
    talked += dt;
    const k = reduced.matches ? 1 : 1 - Math.exp(-dt * 5);
    camera.position.lerp(targetPos, k);
    camera.quaternion.slerp(targetQuat, k);
    currentFov = THREE.MathUtils.lerp(currentFov, targetFov, k);
    const portraitBoost = Math.max(1, (16 / 9) / camera.aspect);
    camera.fov = THREE.MathUtils.radToDeg(2 * Math.atan(Math.tan(THREE.MathUtils.degToRad(currentFov) / 2) * portraitBoost));
    camera.updateProjectionMatrix();
    renderer.render(scene, camera);
    canvas.dataset.kind = view.kind;
    canvas.dataset.set = set;
    counted += 1;
    if (now - countedFrom >= 1000) { // frames drawn in the last whole second, for measuring a world on a real TV
      canvas.dataset.fps = String(Math.round((counted * 1000) / (now - countedFrom)));
      counted = 0;
      countedFrom = now;
    }
  };
  raf = requestAnimationFrame(frame);

  return () => {
    alive = false;
    cancelAnimationFrame(raf);
    observer.disconnect();
    canvas.removeEventListener("webglcontextlost", fail);
    // everything this game put on the GPU goes with it: a world's picture alone is some 20 MB there
    cast.dispose();
    fields.dispose();
    portal.dispose();
    worlds.dispose();
    if (host) disposeTree(host);
    flakes.geometry.dispose();
    (flakes.material as THREE.Material).dispose();
    for (const sky of Object.values(skies)) sky.dispose();
    look.dispose();
    renderer.dispose();
  };
}
