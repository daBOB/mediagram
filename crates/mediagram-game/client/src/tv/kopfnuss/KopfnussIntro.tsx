import { useEffect, useRef, type CSSProperties } from "react";
import { useServerNow, type Connection } from "../../net";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { Token } from "../../ui/Token";
import { getSettings } from "../settings/tv-settings";
import { KopfnussBumper } from "./KopfnussBumper";
import { bumperVolume } from "./kopfnuss-bumper";
import { INTRO_FILM_MS, LATE_SOUND_MS, entranceUrl, introUrl, walkerAt, type IntroStage } from "./kopfnuss-intro";

/** The show's opening: the intro film over the arena, then the staircase, where the players walk in one by one
 *  while their name stands below them. */
type Props = { stage: IntroStage; players: PlayerInfo[]; conn: Connection; paused: boolean };

export function KopfnussIntro({ stage, players, conn, paused }: Props) {
  const now = useServerNow(conn);
  useEntranceSounds(stage, players, conn, paused);
  if (now < stage.walk_from) {
    const film = { src: introUrl(stage.film), title: "Kopfnuss", endsAt: stage.walk_from, length: INTRO_FILM_MS };
    return <KopfnussBumper film={film} conn={conn} paused={paused} />;
  }
  const walker = walkerAt(stage, now);
  const player = players.find((p) => p.id === walker?.id);
  if (!walker || !player) return null;
  return (
    // keyed by the player: each name comes on afresh
    <div key={player.id} className="kn-entrance" style={{ "--who": player.color } as CSSProperties}>
      <p className="kn-entrance-kicker">Und hier kommt …</p>
      <p className="kn-entrance-name">
        <Token player={player} />
        {player.name}
      </p>
    </div>
  );
}

/** Each walker's call, sting and cheer, started on their beat on the host's clock: a paused show calls nobody on
 *  and holds a call under way, and a page that comes in late leaves out a call it would only start in the middle of. */
function useEntranceSounds(stage: IntroStage, players: PlayerInfo[], conn: Connection, paused: boolean) {
  const playing = useRef<HTMLAudioElement[]>([]);
  useEffect(() => {
    const avatars = new Map(players.map((p) => [p.id, p.avatar]));
    const sounds = stage.order.map((id) => Object.assign(new Audio(entranceUrl(avatars.get(id) ?? null)), { preload: "auto" }));
    playing.current = sounds;
    const started = new Set<number>();
    const timer = setInterval(() => {
      const now = conn.serverNow();
      sounds.forEach((sound, i) => {
        const late = now - (stage.walk_from + i * stage.walk_ms);
        if (late < 0 || started.has(i)) return;
        started.add(i);
        const { muted, volume } = bumperVolume(getSettings());
        if (late > LATE_SOUND_MS || muted) return;
        sound.volume = volume;
        sound.play().catch(() => {}); // sound is extra: a page that may not play it shows the walk-in all the same
      });
    }, 40);
    return () => {
      clearInterval(timer);
      for (const sound of sounds) sound.pause();
    };
    // one set of sounds per intro: the players' avatars do not change while they walk in
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [stage.walk_from, conn]);
  useEffect(() => {
    for (const sound of playing.current) {
      if (paused) sound.pause();
      else if (sound.currentTime > 0 && !sound.ended) sound.play().catch(() => {});
    }
  }, [paused]);
}
