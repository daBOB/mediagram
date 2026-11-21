import type { Connection } from "../net";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import type { SpielwieseScene } from "../protocol/SpielwieseScene";

type Props = { scene: SpielwieseScene; players: PlayerInfo[]; conn: Connection };

const STAGE_NAME: Record<SpielwieseScene["stage"], string> = { probe: "Probe" };

/** Spielwiese on the TV: for now only the stage's name. */
export function TvSpielwiese({ scene }: Props) {
  return (
    <section className="tv-sw">
      <h1>Spielwiese</h1>
      <p>{STAGE_NAME[scene.stage]}</p>
    </section>
  );
}
