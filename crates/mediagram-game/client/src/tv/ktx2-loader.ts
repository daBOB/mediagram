import type * as THREE from "three";
import { KTX2Loader } from "three/addons/loaders/KTX2Loader.js";

/** three's KTX2 loader (its Basis transcoder copied to /basis/) set for this GPU. three transcodes to ASTC whenever
 *  the GPU lists it, but a desktop GPU lists ASTC only as Mesa's software fallback: the funstation's Radeon has no
 *  ASTC decoder and unpacks every such texture to full-size RGBA on upload, four times the memory. A GPU that lists
 *  BC7 has it in hardware, so BC7 goes first there; Mali (the TV box) has no BC7 and keeps ASTC. */
export function ktx2Loader(renderer: THREE.WebGLRenderer) {
  const ktx = new KTX2Loader().setTranscoderPath("/basis/").detectSupport(renderer);
  if (ktx.workerConfig.bptcSupported) ktx.workerConfig.astcSupported = false;
  return ktx;
}
