import type { Minigame } from "../../protocol/Minigame";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { minigameName, places, resultLine } from "./spielwiese-text";

type Props = { minigame: Minigame; order: number[][]; gained: [number, number][]; players: PlayerInfo[] };

/** Places for one minigame; `order` groups players that tied, best first. */
export function SwResult({ minigame, order, gained, players }: Props) {
  const points = new Map(gained);
  const place = places(order);
  return (
    <div className="tv-sw-result">
      <h1 className="tv-sw-title">{minigameName(minigame)}</h1>
      <ol className="tv-sw-places">
        {order.map((group, i) =>
          group.map((id) => {
            const p = players.find((x) => x.id === id);
            return (
              <li key={id} style={{ color: p?.color }}>
                <span className="tv-sw-place">{place[i]}.</span> {p?.name ?? "?"}
                <span className="tv-sw-points">{resultLine(points.get(id) ?? 0)}</span>
              </li>
            );
          }),
        )}
      </ol>
    </div>
  );
}
