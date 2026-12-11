// A world of the Kopfnuss arena as three.js holds it: loaded from its file, dressed with its effects, with its
// stage groups and its one move found once, and given back to the graphics card when the show moves on.

import * as THREE from "three";
import type { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { disposeTree } from "./arena-cast";
import { dressStage } from "./arena-fx";
import type { ArenaSet } from "./arena-view";
import { worldUrl } from "./arena-worlds";

export type World = THREE.Group & {
  userData: { set: ArenaSet; groups: THREE.Object3D[]; mixer: THREE.AnimationMixer; beat: THREE.AnimationAction | null };
};

export async function loadWorld(loader: GLTFLoader, set: ArenaSet, anisotropy: number): Promise<World> {
  const gltf = await loader.loadAsync(worldUrl(set));
  const root = gltf.scene as World;
  dressStage(root, anisotropy);
  const mixer = new THREE.AnimationMixer(root);
  const clip = gltf.animations.find((c) => c.name === `Beat_${set}`);
  // the move ends where it began, so the prop simply rests again once it is through
  const beat = clip ? mixer.clipAction(clip).setLoop(THREE.LoopOnce, 1) : null;
  const groups: THREE.Object3D[] = [];
  root.traverse((o) => {
    if (o.name.endsWith("_Stage")) groups.push(o);
    // the door hall was baked with four fixed bows in front of its doors; the real throws are drawn live
    if (o.name.includes("TrickArc")) o.visible = false;
  });
  Object.assign(root.userData, { set, groups, mixer, beat });
  return root;
}

/** The world's prop makes its one move, from the start. */
export function playBeat(world: World) {
  world.userData.beat?.reset().play();
}

/** Its geometry and pictures leave the graphics card. */
export function releaseWorld(world: World) {
  world.userData.mixer.stopAllAction();
  world.removeFromParent();
  disposeTree(world, true);
}
