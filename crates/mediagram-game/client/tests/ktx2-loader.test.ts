// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import type * as THREE from "three";
import { ktx2Loader } from "../src/tv/ktx2-loader";

const gpu = (...extensions: string[]) =>
  ({
    extensions: {
      has: (name: string) => extensions.includes(name),
      get: () => ({ getSupportedProfiles: () => ["ldr"] }),
    },
  }) as unknown as THREE.WebGLRenderer;

test("a GPU with BC7 gets BC7, even when it also lists ASTC (Mesa's software fallback on the funstation)", () => {
  const { workerConfig } = ktx2Loader(gpu("WEBGL_compressed_texture_astc", "EXT_texture_compression_bptc", "WEBGL_compressed_texture_s3tc"));
  expect(workerConfig.bptcSupported).toBe(true);
  expect(workerConfig.astcSupported).toBe(false);
});

test("a GPU without BC7 keeps ASTC (Mali on the TV box)", () => {
  const { workerConfig } = ktx2Loader(gpu("WEBGL_compressed_texture_astc", "WEBGL_compressed_texture_etc"));
  expect(workerConfig.astcSupported).toBe(true);
  expect(workerConfig.bptcSupported).toBe(false);
});
