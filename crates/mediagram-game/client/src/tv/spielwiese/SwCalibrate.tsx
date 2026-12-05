import type { PlayerInfo } from "../../protocol/PlayerInfo";

/** Two bright corner targets for the phones to aim at, and who has already done it. */
export function SwCalibrate({ ready, players }: { ready: number[]; players: PlayerInfo[] }) {
  return (
    <div className="tv-sw-calibrate">
      <span className="tv-sw-corner tv-sw-corner-tl" />
      <span className="tv-sw-corner tv-sw-corner-br" />
      <h1 className="tv-sw-title">Zielt auf die Ecken, dann auf die Mitte</h1>
      <ul className="tv-sw-ready">
        {players.map((p) => (
          <li key={p.id} style={{ color: p.color }}>
            {ready.includes(p.id) ? "✓ " : "… "}
            {p.name}
          </li>
        ))}
      </ul>
    </div>
  );
}
