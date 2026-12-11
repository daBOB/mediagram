// A question in the quiz studio: its four answers lie on the floor as fields in the answer colours, in front
// of the players' rings. When the question is resolved every character steps onto the field of the answer its
// player gave, and the right field lights up.

import * as THREE from "three";
import { ANSWER_COLORS, ANSWER_MARKS } from "../../ui/answers";
import type { ArenaView } from "./arena-view";

/** The four fields: side by side like the studio's four podiums, each `w` wide and `d` deep around `z`. */
export const FIELD = { xs: [-4.8, -1.6, 1.6, 4.8], z: 6.5, w: 2.9, d: 3.2 };
/** Where the camera stands for a question: high enough to read the floor, with the rings and podiums behind. */
const FIELD_CAMERA = { at: [0, 12.5, 22.5], look: [0, 0.6, 2.4], fov: 26.5 } as const;

/** That camera, for the engine to steer its own to: `aim` writes its place and heading and returns its opening. */
export function fieldCamera(): { aim(pos: THREE.Vector3, quat: THREE.Quaternion): number } {
  const eye = new THREE.PerspectiveCamera();
  eye.position.set(...FIELD_CAMERA.at);
  eye.lookAt(...FIELD_CAMERA.look);
  return {
    aim(pos, quat) {
      pos.copy(eye.position);
      quat.copy(eye.quaternion);
      return FIELD_CAMERA.fov;
    },
  };
}
const FILL = { blue: "#2c6bed", orange: "#f2862e", yellow: "#f6c731", pink: "#e5487f" };
const INK = "#131a33";
/** The floor is seen at a slant, which squeezes what is written on it: the letters are drawn this much taller. */
const STRETCH = 1.55;
/** The studio's stage stands this far over the set's zero: the fields lie just on top of it. */
const FLOOR = 0.26;

/** Where on field `choice` the `peer`-th of the `peers` characters who chose it stands, as [x, z]. */
export function fieldPlace(choice: number, peer: number, peers: number): [number, number] {
  const reach = Math.min(FIELD.w - 0.9, (peers - 1) * 0.9);
  const x = FIELD.xs[choice] + (peers > 1 ? (peer / (peers - 1) - 0.5) * reach : 0);
  // they stand on the field's far half, the answer is written on its near half; neighbours stand a step apart
  // in depth, so a crowded field still shows every face
  return [x, FIELD.z - (peer % 2 ? 0.45 : 0.95)];
}

/** Where player `id` stands on a field, or null while they stand on their own ring: before the answers are
 *  resolved, and after it for a player who gave none. */
export function standOf(view: ArenaView, id: number): [number, number] | null {
  const answers = view.answers;
  const choice = answers?.choices.get(id);
  if (!answers || answers.correct === null || choice == null || choice >= FIELD.xs.length) return null;
  const peers = view.players.filter((p) => answers.choices.get(p.id) === choice).map((p) => p.id);
  return fieldPlace(choice, peers.indexOf(id), peers.length);
}

type Look = "open" | "right" | "wrong";

/** Breaks `label` into lines no wider than `width`, where its words allow. */
function wrap(ctx: CanvasRenderingContext2D, label: string, width: number): string[] {
  const out: string[] = [];
  for (const word of label.trim().split(/\s+/)) {
    const tried = out.length ? `${out[out.length - 1]} ${word}` : word;
    if (out.length && ctx.measureText(tried).width <= width) out[out.length - 1] = tried;
    else out.push(word);
  }
  return out;
}

function paintField(canvas: HTMLCanvasElement, index: number, label: string, look: Look, font: string) {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const [w, h] = [canvas.width, canvas.height];
  const color = ANSWER_COLORS[index % ANSWER_COLORS.length];
  ctx.clearRect(0, 0, w, h);
  ctx.globalAlpha = look === "wrong" ? 0.5 : 1;
  ctx.fillStyle = look === "right" ? "#ffffff" : "#0b0e1a";
  ctx.beginPath();
  ctx.roundRect(0, 0, w, h, 46);
  ctx.fill();
  ctx.fillStyle = FILL[color];
  ctx.beginPath();
  ctx.roundRect(16, 16, w - 32, h - 32, 34);
  ctx.fill();
  ctx.fillStyle = INK;
  ctx.textBaseline = "middle";
  ctx.save();
  ctx.scale(1, STRETCH);
  ctx.font = `800 54px ${font}`;
  ctx.textAlign = "left";
  ctx.fillText(ANSWER_MARKS[color], 40, 58 / STRETCH + 14);
  // a short answer is written large; a long one gets smaller letters until it fits in three lines
  // the answer keeps to the near half: the characters stand on the far one
  const [wide, high] = [w - 84, (h * 0.56) / STRETCH];
  let size = 150;
  let rows: string[] = [];
  for (; size > 30; size -= 6) {
    ctx.font = `800 ${size}px ${font}`;
    rows = wrap(ctx, label, wide);
    if (rows.length <= 3 && rows.length * size * 1.05 <= high && rows.every((row) => ctx.measureText(row).width <= wide)) break;
  }
  ctx.textAlign = "center";
  const middle = (h * 0.68) / STRETCH;
  rows.forEach((row, i) => ctx.fillText(row, w / 2, middle + (i - (rows.length - 1) / 2) * size * 1.05));
  ctx.restore();
  ctx.globalAlpha = 1;
}

/** The four fields on the studio's floor. `show` brings them in line with the view each frame. */
export function answerFields(scene: THREE.Scene) {
  const group = new THREE.Group();
  group.visible = false;
  scene.add(group);
  const font = getComputedStyle(document.documentElement).getPropertyValue("--display").trim() || "sans-serif";
  const fields = FIELD.xs.map((x) => {
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = [768, 820];
    const map = new THREE.CanvasTexture(canvas);
    map.colorSpace = THREE.SRGBColorSpace;
    map.anisotropy = 8;
    const mesh = new THREE.Mesh(new THREE.PlaneGeometry(FIELD.w, FIELD.d), new THREE.MeshBasicMaterial({ map, transparent: true, toneMapped: false }));
    // the fields lie in a fan, each turned to the camera, so what is written on the outer ones does not lean
    mesh.rotation.set(-Math.PI / 2, 0, 0.55 * Math.atan2(x, FIELD_CAMERA.at[2] - FIELD.z));
    mesh.position.set(x, FLOOR, FIELD.z);
    group.add(mesh);
    return { canvas, map, mesh, drawn: "" };
  });

  const show = (view: ArenaView, inStudio: boolean, seconds: number) => {
    const answers = inStudio ? view.answers : null;
    group.visible = answers !== null && answers.labels.length > 0;
    if (!answers) return;
    fields.forEach((field, i) => {
      const label = answers.labels[i] ?? "";
      field.mesh.visible = label !== "";
      const look: Look = answers.correct === null ? "open" : answers.correct === i ? "right" : "wrong";
      const key = `${label}|${look}`;
      if (key === field.drawn) return;
      field.drawn = key;
      paintField(field.canvas, i, label, look, font);
      field.map.needsUpdate = true;
    });
    // the right answer's field breathes
    fields.forEach((field, i) => field.mesh.scale.setScalar(answers.correct === i ? 1.03 + 0.03 * Math.sin(seconds * 6) : 1));
  };

  const dispose = () => {
    group.removeFromParent();
    for (const field of fields) {
      field.map.dispose();
      field.mesh.geometry.dispose();
      (field.mesh.material as THREE.Material).dispose();
    }
  };
  return { show, dispose };
}
