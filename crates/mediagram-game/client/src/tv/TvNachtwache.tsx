import type { Connection } from "../net";
import type { NachtwacheScene } from "../protocol/NachtwacheScene";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import type { Ranking } from "../protocol/Ranking";
import { TvTableShell, type StageLoader } from "./table/TvTableShell";

const load: StageLoader<NachtwacheScene> = (el, live, now) =>
  import("./nachtwache/nachtwache-stage").then((m) => m.startNachtwache(el, live, now));

/** The Nachtwache 3D board & central Host portal. */
export function TvNachtwache({
  scene,
  players,
  ranking,
  conn,
}: {
  scene: NachtwacheScene;
  players: PlayerInfo[];
  ranking: Ranking | null;
  conn: Connection;
}) {
  return (
    <TvTableShell
      scene={scene}
      players={players}
      conn={conn}
      ranking={ranking}
      load={load}
      name="nachtwache board"
      className="tv-race"
      waiting="Die Gruft wird geöffnet …"
      failed="Das Nachtwache-Brett konnte nicht geladen werden."
    />
  );
}
