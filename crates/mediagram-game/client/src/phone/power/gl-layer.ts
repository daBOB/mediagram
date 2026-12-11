// One WebGL layer that turns the flat drawing of the answer area into the power plays' looks. The buttons
// come in as a picture (the 2D scene canvas), the frost and slime as their wipe masks; one shader lays fire,
// slime, frost and the dark over them, bottom to top. It draws on its own offscreen canvas, which the visible
// one copies, so a phone without WebGL, a shader that will not compile or a lost context keeps the flat drawing.

import { DARK } from "./shaders/dark";
import { FIRE } from "./shaders/fire";
import { FROST } from "./shaders/frost";
import { NOISE } from "./shaders/noise";
import { SLIME } from "./shaders/slime";

const VERTEX = /* glsl */ `
attribute vec2 aPos;
varying vec2 vUv;
void main() {
  vUv = vec2(aPos.x * 0.5 + 0.5, 0.5 - aPos.y * 0.5);
  gl_Position = vec4(aPos, 0.0, 1.0);
}
`;

// High precision where the chip has it: phone chips that run mediump in 16 bits turn the noise to 0 or NaN.
export const FRAGMENT = /* glsl */ `
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uFrost;
uniform sampler2D uSlime;
uniform float uHasFrost;
uniform float uHasSlime;
uniform float uFire;
uniform float uDark;
uniform vec3 uLight;
uniform float uAspect;
uniform float uTime;
${NOISE}${FIRE}${SLIME}${FROST}${DARK}
void main() {
  vec4 col = texture2D(uScene, vUv);
  if (uFire >= 0.0) col = fire(vUv, col);
  if (uHasSlime > 0.5) col = slime(vUv, col, texture2D(uSlime, vUv).r);
  if (uHasFrost > 0.5) col = frost(vUv, col, texture2D(uFrost, vUv).r);
  if (uDark > 0.5) col = dark(vUv, col);
  gl_FragColor = vec4(col.rgb * col.a, col.a);
}
`;

export type Mask = { cols: number; rows: number; bytes: Uint8Array };
export type Looks = {
  frost: Mask | null;
  slime: Mask | null;
  /** How far the fire has grown, 0..1, or -1 without Lauffeuer. */
  fire: number;
  dark: boolean;
  /** The finger's light: x and y in answer-area units, radius in units of the height; null while no finger. */
  light: [number, number, number] | null;
  /** Seconds since the answers opened: small, so the animation keeps moving at any precision. */
  time: number;
};

function compile(gl: WebGLRenderingContext, type: number, source: string): WebGLShader | null {
  const shader = gl.createShader(type);
  if (!shader) return null;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (gl.getShaderParameter(shader, gl.COMPILE_STATUS)) return shader;
  console.warn("power-play shader:", gl.getShaderInfoLog(shader));
  return null;
}

function texture(gl: WebGLRenderingContext, unit: number): WebGLTexture | null {
  const t = gl.createTexture();
  gl.activeTexture(gl.TEXTURE0 + unit);
  gl.bindTexture(gl.TEXTURE_2D, t);
  for (const [k, v] of [
    [gl.TEXTURE_MIN_FILTER, gl.LINEAR],
    [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
    [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE],
    [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
  ]) {
    gl.texParameteri(gl.TEXTURE_2D, k, v);
  }
  return t;
}

export class GlLayer {
  /** The browser took the context away (the app went to the background): the flat drawing takes over. */
  lost = false;

  private constructor(
    private gl: WebGLRenderingContext,
    private uniform: (name: string) => WebGLUniformLocation | null,
    private textures: (WebGLTexture | null)[],
  ) {}

  /** The layer on `canvas`, or null where WebGL or the shader is not to be had. */
  static create(canvas: HTMLCanvasElement): GlLayer | null {
    const gl = canvas.getContext("webgl", { premultipliedAlpha: true, alpha: true, antialias: false, preserveDrawingBuffer: true });
    if (!gl) return null;
    const [vs, fs] = [compile(gl, gl.VERTEX_SHADER, VERTEX), compile(gl, gl.FRAGMENT_SHADER, FRAGMENT)];
    const program = gl.createProgram();
    if (!vs || !fs || !program) return null;
    gl.attachShader(program, vs);
    gl.attachShader(program, fs);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null;
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    const pos = gl.getAttribLocation(program, "aPos");
    gl.enableVertexAttribArray(pos);
    gl.vertexAttribPointer(pos, 2, gl.FLOAT, false, 0, 0);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    const uniform = (name: string) => gl.getUniformLocation(program, name);
    ["uScene", "uFrost", "uSlime"].forEach((name, unit) => gl.uniform1i(uniform(name), unit));
    const layer = new GlLayer(gl, uniform, [0, 1, 2].map((unit) => texture(gl, unit)));
    canvas.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      layer.lost = true;
    });
    return layer;
  }

  /** Gives the context back when the screen goes. */
  dispose(): void {
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }

  draw(scene: HTMLCanvasElement, looks: Looks): void {
    const { gl } = this;
    if (this.lost) return;
    gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.textures[0]);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, scene);
    [looks.frost, looks.slime].forEach((mask, i) => {
      if (!mask) return;
      gl.activeTexture(gl.TEXTURE1 + i);
      gl.bindTexture(gl.TEXTURE_2D, this.textures[1 + i]);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.LUMINANCE, mask.cols, mask.rows, 0, gl.LUMINANCE, gl.UNSIGNED_BYTE, mask.bytes);
    });
    const u = this.uniform;
    gl.uniform1f(u("uHasFrost"), looks.frost ? 1 : 0);
    gl.uniform1f(u("uHasSlime"), looks.slime ? 1 : 0);
    gl.uniform1f(u("uFire"), looks.fire);
    gl.uniform1f(u("uDark"), looks.dark ? 1 : 0);
    gl.uniform3fv(u("uLight"), looks.light ?? [0, 0, 0]);
    gl.uniform1f(u("uAspect"), gl.drawingBufferWidth / Math.max(1, gl.drawingBufferHeight));
    gl.uniform1f(u("uTime"), looks.time);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }
}
