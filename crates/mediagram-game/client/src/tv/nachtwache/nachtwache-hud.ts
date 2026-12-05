// Pure WebGL orthographic CanvasTexture HUD for Nachtwache (zero HTML over the 3D canvas).
// Draws the ominous countdown clock (MM:SS), active turn & Host phase strip, Host dialogue
// banner, card/duel/fear-draw banner, and ChooseEdition title card.

import * as THREE from "three";
import type { NachtwacheScene } from "../../protocol/NachtwacheScene";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { HUD_FONT } from "../table/hud-font";
import { REALM_HEX } from "./nachtwache-board-coords";

const W = 1920;
const H = 1080;

const PHASE_LABELS: Record<number, string> = {
  1: "Phase I · Im Mantel",
  2: "Phase II · Der Mantel fällt",
  3: "Phase III · Der Zorn",
  4: "Phase IV · Ohne Mantel",
};

function fmtClock(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

function wrapLines(ctx: CanvasRenderingContext2D, text: string, maxW: number): string[] {
  const words = text.split(/\s+/);
  const lines: string[] = [];
  let cur = "";
  for (const word of words) {
    const test = cur ? `${cur} ${word}` : word;
    if (ctx.measureText(test).width > maxW && cur) {
      lines.push(cur);
      cur = word;
    } else {
      cur = test;
    }
  }
  if (cur) lines.push(cur);
  return lines;
}

export class NachtwacheHud {
  private readonly renderer: THREE.WebGLRenderer;
  private readonly scene = new THREE.Scene();
  private readonly cam = new THREE.OrthographicCamera(-W / 2, W / 2, H / 2, -H / 2, 0.1, 10);
  private readonly canvas = document.createElement("canvas");
  private readonly ctx: CanvasRenderingContext2D;
  private readonly tex: THREE.CanvasTexture;
  private readonly quad: THREE.Mesh;
  private lastKey = "";

  constructor(renderer: THREE.WebGLRenderer) {
    this.renderer = renderer;
    this.canvas.width = W;
    this.canvas.height = H;
    this.ctx = this.canvas.getContext("2d")!;
    this.tex = new THREE.CanvasTexture(this.canvas);
    this.tex.colorSpace = THREE.SRGBColorSpace;
    this.tex.minFilter = THREE.LinearFilter;
    this.cam.position.z = 5;
    this.quad = new THREE.Mesh(
      new THREE.PlaneGeometry(W, H),
      new THREE.MeshBasicMaterial({ map: this.tex, transparent: true, depthTest: false, depthWrite: false }),
    );
    this.scene.add(this.quad);
  }

  compile() {
    this.renderer.compile(this.scene, this.cam);
  }

  update(sc: NachtwacheScene, players: PlayerInfo[]) {
    const key = JSON.stringify([
      sc.edition,
      sc.stage,
      sc.remaining_secs,
      sc.host_phase,
      sc.active_player,
      sc.chosen_one,
      sc.host_event?.line ?? "",
      sc.host_event?.requires_obedience ?? false,
      sc.banner?.title ?? "",
      sc.banner?.text ?? "",
      sc.dice?.rolled_at ?? 0,
      sc.outcome,
      sc.seats.map((s) => [s.player, s.in_black_hole, s.at_gate_ready, s.plague]),
    ]);
    if (key === this.lastKey) return;
    this.lastKey = key;

    const ctx = this.ctx;
    ctx.clearRect(0, 0, W, H);
    const adult = sc.edition === "adult";
    const accent = adult ? "#ef4444" : "#a78bfa";
    const panelBg = adult ? "rgba(18, 6, 8, 0.84)" : "rgba(12, 14, 26, 0.82)";

    // 1. Top-Right: Huge Ominous Countdown Clock
    const clockUrgent = sc.remaining_secs <= 300 || sc.host_phase === 4;
    const clockW = 330;
    const clockH = 128;
    const clockX = W - clockW - 44;
    const clockY = 34;
    roundRect(ctx, clockX, clockY, clockW, clockH, 20);
    ctx.fillStyle = panelBg;
    ctx.fill();
    ctx.lineWidth = 3;
    ctx.strokeStyle = clockUrgent ? "#ef4444" : accent;
    ctx.stroke();

    ctx.textAlign = "center";
    ctx.font = `700 18px ${HUD_FONT}`;
    ctx.fillStyle = clockUrgent ? "#fca5a5" : "#cbd5e1";
    ctx.fillText(adult ? "BLUTNACHT · COUNTDOWN" : "SPUKNACHT · COUNTDOWN", clockX + clockW / 2, clockY + 32);

    ctx.font = `800 70px ${HUD_FONT}`;
    ctx.fillStyle = clockUrgent ? "#f87171" : "#f8fafc";
    ctx.fillText(fmtClock(sc.remaining_secs), clockX + clockW / 2, clockY + 104);

    // 2. Top-Left: Active Player & Host Phase Panel
    const activeSeat = sc.seats.find((s) => s.player === sc.active_player);
    const activePlayer = players.find((p) => p.id === sc.active_player);
    const chosenPlayer = players.find((p) => p.id === sc.chosen_one);
    const leftW = 540;
    const leftH = 128;
    roundRect(ctx, 44, 34, leftW, leftH, 20);
    ctx.fillStyle = panelBg;
    ctx.fill();
    ctx.lineWidth = 3;
    ctx.strokeStyle = activeSeat ? REALM_HEX[activeSeat.realm] : accent;
    ctx.stroke();

    ctx.textAlign = "left";
    ctx.font = `700 18px ${HUD_FONT}`;
    ctx.fillStyle = accent;
    ctx.fillText(`DER NACHTWÄCHTER · ${PHASE_LABELS[sc.host_phase] ?? "Phase I"}`, 70, 68);

    ctx.font = `800 34px ${HUD_FONT}`;
    ctx.fillStyle = "#f8fafc";
    const turnLine =
      sc.stage === "choose_edition"
        ? "Edition wird gewählt …"
        : `${activePlayer?.name ?? "Spieler"} (#${activeSeat?.number ?? 1}) ist am Zug`;
    ctx.fillText(turnLine, 70, 110);

    ctx.font = `600 19px ${HUD_FONT}`;
    ctx.fillStyle = "#cbd5e1";
    const subLine = activeSeat
      ? `${activeSeat.character} · Auserwählter: ${chosenPlayer?.name ?? "—"}`
      : "Wähle Spuknacht (12+) oder Blutnacht (18+) auf dem Handy";
    ctx.fillText(subLine, 70, 142);

    // 3. Left Rail: Compact Seat Badges (number, realm color, status icons — keys strictly hidden!)
    let sy = 186;
    for (const seat of sc.seats) {
      const p = players.find((pl) => pl.id === seat.player);
      const isActive = seat.player === sc.active_player;
      const bw = 270;
      const bh = 54;
      roundRect(ctx, 44, sy, bw, bh, 14);
      ctx.fillStyle = isActive ? "rgba(32, 24, 48, 0.90)" : "rgba(12, 12, 20, 0.72)";
      ctx.fill();
      ctx.lineWidth = isActive ? 3 : 1.5;
      ctx.strokeStyle = REALM_HEX[seat.realm];
      ctx.stroke();

      // Number medallion
      ctx.beginPath();
      ctx.arc(74, sy + bh / 2, 17, 0, Math.PI * 2);
      ctx.fillStyle = REALM_HEX[seat.realm];
      ctx.fill();
      ctx.textAlign = "center";
      ctx.font = `800 19px ${HUD_FONT}`;
      ctx.fillStyle = "#0b0b10";
      ctx.fillText(String(seat.number), 74, sy + bh / 2 + 7);

      ctx.textAlign = "left";
      ctx.font = `700 20px ${HUD_FONT}`;
      ctx.fillStyle = "#f8fafc";
      ctx.fillText((p?.name ?? seat.character).slice(0, 14), 102, sy + 27);

      const flags: string[] = [];
      if (seat.player === sc.chosen_one) flags.push("★ Auserw.");
      if (seat.in_black_hole) flags.push("● Loch");
      if (seat.at_gate_ready) flags.push("◆ Pforte!");
      if (seat.plague) flags.push("☣ Seuche");
      ctx.font = `600 15px ${HUD_FONT}`;
      ctx.fillStyle = seat.in_black_hole ? "#fca5a5" : "#94a3b8";
      ctx.fillText(flags.join(" · ") || seat.realm_name, 102, sy + 46);
      sy += bh + 10;
    }

    // 4. Center-Bottom Banner: Host Dialogue / Obedience Callout OR Card/Duel/Fear Event
    if (sc.host_event) {
      const bw = 1140;
      const bh = sc.host_event.requires_obedience ? 186 : 148;
      const bx = (W - bw) / 2;
      const by = H - bh - 44;
      roundRect(ctx, bx, by, bw, bh, 22);
      ctx.fillStyle = adult ? "rgba(38, 6, 10, 0.94)" : "rgba(22, 12, 42, 0.94)";
      ctx.fill();
      ctx.lineWidth = 4;
      ctx.strokeStyle = sc.host_event.requires_obedience ? "#f59e0b" : accent;
      ctx.stroke();

      ctx.textAlign = "center";
      ctx.font = `800 22px ${HUD_FONT}`;
      ctx.fillStyle = sc.host_event.requires_obedience ? "#fbbf24" : accent;
      ctx.fillText("DER NACHTWÄCHTER SPRICHT", W / 2, by + 38);

      ctx.font = `700 28px ${HUD_FONT}`;
      ctx.fillStyle = "#f8fafc";
      const lines = wrapLines(ctx, `„${sc.host_event.line}“`, bw - 80).slice(0, 2);
      lines.forEach((ln, idx) => ctx.fillText(ln, W / 2, by + 80 + idx * 36));

      if (sc.host_event.requires_obedience) {
        ctx.font = `800 24px ${HUD_FONT}`;
        ctx.fillStyle = "#fde047";
        ctx.fillText("ALLE JETZT AM HANDY TIPPEN: „JA, MEIN WÄCHTER!“", W / 2, by + 160);
      }
    } else if (sc.banner) {
      const bw = 1040;
      const bh = 132;
      const bx = (W - bw) / 2;
      const by = H - bh - 44;
      roundRect(ctx, bx, by, bw, bh, 20);
      ctx.fillStyle = panelBg;
      ctx.fill();
      ctx.lineWidth = 3;
      ctx.strokeStyle = sc.banner.accent || accent;
      ctx.stroke();

      ctx.textAlign = "center";
      ctx.font = `800 26px ${HUD_FONT}`;
      ctx.fillStyle = sc.banner.accent || accent;
      ctx.fillText(sc.banner.title, W / 2, by + 44);

      ctx.font = `600 24px ${HUD_FONT}`;
      ctx.fillStyle = "#f1f5f9";
      const lines = wrapLines(ctx, sc.banner.text, bw - 70).slice(0, 2);
      lines.forEach((ln, idx) => ctx.fillText(ln, W / 2, by + 84 + idx * 32));
    }

    this.tex.needsUpdate = true;
  }

  render() {
    this.renderer.autoClear = false;
    this.renderer.clearDepth();
    this.renderer.render(this.scene, this.cam);
    this.renderer.autoClear = true;
  }

  dispose() {
    this.tex.dispose();
    (this.quad.material as THREE.Material).dispose();
    this.quad.geometry.dispose();
  }
}
