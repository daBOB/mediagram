import type { Minigame } from "../../protocol/Minigame";
import type { Connection } from "../../net";
import { useServerNow } from "../../net";
import { minigameName, countdownText } from "./spielwiese-text";

export function SwPlay({ minigame, startsAt, conn }: { minigame: Minigame; startsAt: number; conn: Connection }) {
  const count = countdownText(startsAt, useServerNow(conn));
  return (
    <div className="tv-sw-play">
      <h1 className="tv-sw-title">{minigameName(minigame)}</h1>
      {count && <p className="tv-sw-count">{count}</p>}
    </div>
  );
}
