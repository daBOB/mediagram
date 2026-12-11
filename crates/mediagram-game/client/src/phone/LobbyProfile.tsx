import { useState } from "react";
import type { Connection } from "../net";
import type { AvatarSlot } from "../protocol/AvatarSlot";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import { AndroidAppLink } from "./AndroidAppLink";
import { inApp } from "./app-bridge";
import { AvatarPicker } from "./AvatarPicker";
import { NAME_MAX, rename } from "./player-name";

type Props = { me: PlayerInfo; avatars: AvatarSlot[]; conn: Connection; onDone: () => void };

/**
 * What a player sets about themselves, a view of its own in the lobby: the name and the avatar. The 22
 * avatars crowded the lobby beside the game's settings (the user: "heavily overcrowded"); the tip and
 * the app link go with them, read once at joining. The name is here because a phone that joined before
 * never sees the join screen again.
 */
export function LobbyProfile({ me, avatars, conn, onDone }: Props) {
  const [name, setName] = useState(me.name);
  const done = () => {
    rename(name, me.name, conn);
    onDone();
  };
  return (
    <>
      <label className="field">
        <span>Dein Name</span>
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          maxLength={NAME_MAX}
          autoComplete="nickname"
          autoCapitalize="words"
          enterKeyHint="done"
          // the keyboard's own key takes the name without leaving the avatars
          onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          onBlur={() => rename(name, me.name, conn)}
        />
      </label>
      <AvatarPicker avatars={avatars} mine={me.avatar} conn={conn} />
      {/* A plain-HTTP page cannot keep the screen on (no Wake Lock outside HTTPS, and Chrome ignored a
          hidden looping video), so the player turns the phone's screen timeout off themselves. The
          controller apps keep the screen on, so they skip the hint. */}
      {!inApp() && (
        <p className="hint">Tipp: Schalte für den Spieleabend die automatische Bildschirmsperre deines Handys aus, sonst geht es mitten im Spiel aus.</p>
      )}
      <AndroidAppLink />
      <button className="cta" onClick={done}>
        Fertig
      </button>
    </>
  );
}
