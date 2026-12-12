import { useEffect, useState, type CSSProperties } from "react";
import type { Connection } from "../net";
import type { AdminChoice } from "../protocol/AdminChoice";
import type { LobbySettings } from "../protocol/LobbySettings";
import type { PhoneScreen } from "../protocol/PhoneScreen";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import { boardCapable, buzz } from "./app-bridge";
import { LobbyProfile } from "./LobbyProfile";
import { LENGTHS, QUIZ_MODES, SPEEDS } from "../ui/lobby";
import { StartCountdown } from "../ui/StartCountdown";
import { Token } from "../ui/Token";
import { HOW_TO } from "../ui/how-to";
import { andList } from "../ui/fluechtig-naming";

type Lobby = Extract<PhoneScreen, { kind: "lobby" }>;

type Props = { me: PlayerInfo; screen: Lobby; conn: Connection; onBecomeBoard: () => void; adminChoice?: AdminChoice | null };

type ChoiceProps<T> = { label: string; options: { mode: T; label: string }[]; value: T; pick: (mode: T) => void };

/** One named row of segment buttons for the chosen game: its questions, tempo or length. */
function Choice<T extends string>({ label, options, value, pick }: ChoiceProps<T>) {
  return (
    <div role="group" aria-label={label}>
      <p className="kicker choice-label" aria-hidden="true">
        {label}
      </p>
      <div className="seg">
        {options.map((m) => (
          <button
            key={m.mode}
            className={`seg-btn${value === m.mode ? " is-selected" : ""}`}
            aria-pressed={value === m.mode}
            onClick={() => pick(m.mode)}
          >
            {m.label}
          </button>
        ))}
      </div>
    </div>
  );
}

/** The chosen game's rules, step by step, read while everyone gets ready. */
function HowTo({ game }: { game: LobbySettings["game"] }) {
  return (
    <details className="lobby-how" open>
      <summary className="kicker">So geht's</summary>
      <ol>
        {HOW_TO[game].map((step) => (
          <li key={step}>{step}</li>
        ))}
      </ol>
    </details>
  );
}

/** The countdown to a started game; the phone shakes once so its player looks up. */
function Starting(props: { startsAt: number; game: string; conn: Connection }) {
  useEffect(() => buzz("turn"), []);
  return <StartCountdown {...props} />;
}

export function PhoneLobby({ me, screen, conn, onBecomeBoard, adminChoice }: Props) {
  const { settings } = screen;
  const style = { "--player": me.color } as CSSProperties;
  // Name and avatar get a view of their own (LobbyProfile).
  const [picking, setPicking] = useState(false);
  if (screen.starts_at != null) {
    const name = screen.games.find((g) => g.kind === settings.game)?.name ?? "";
    return (
      <section className="screen lobby" style={style}>
        <Starting startsAt={screen.starts_at} game={name} conn={conn} />
      </section>
    );
  }
  if (picking) {
    return (
      <section className="screen lobby lobby-avatars" style={style}>
        <LobbyProfile me={me} avatars={screen.avatars} conn={conn} onDone={() => setPicking(false)} />
      </section>
    );
  }
  const picker = (
    <>
      <div className="seg">
        <button className="seg-btn" onClick={() => setPicking(true)}>
          Name und Avatar
        </button>
      </div>
      {boardCapable() && settings.game === "kritzelei" && (
        <button className="cta" onClick={onBecomeBoard}>
          Als Zeichenbrett verwenden
        </button>
      )}
    </>
  );

  if (!screen.is_leader) {
    const name = screen.games.find((g) => g.kind === settings.game)?.name ?? "";
    const setReady = (ready: boolean) => conn.send({ t: "action", action: { t: "set_ready", ready } });
    return (
      <section className="screen lobby" style={style}>
        <Token player={me} size="lg" />
        <h1 className="screen-title">{me.name}</h1>
        <p className="screen-text">
          {me.ready
            ? screen.leader_name
              ? `Bereit für ${name}. ${screen.leader_name} startet …`
              : `Bereit für ${name}.`
            : `Als Nächstes: ${name}. Lies kurz, wie es geht, und tipp „Bereit“.`}
        </p>
        <button className={`cta lobby-ready${me.ready ? " is-ready" : ""}`} aria-pressed={me.ready} onClick={() => setReady(!me.ready)}>
          {me.ready ? "Bereit ✓" : "Bereit"}
        </button>
        <HowTo game={settings.game} />
        <p className="hint">
          {screen.players === 1 ? "Du bist allein am Tisch." : `Ihr seid zu ${screen.players}.`}
        </p>
        {picker}
      </section>
    );
  }

  // Every tap sends the whole choice, so the host never merges partial updates.
  const configure = (patch: Partial<LobbySettings>) => {
    const next = { ...settings, ...patch };
    conn.send({
      t: "action",
      action: {
        t: "configure",
        game: next.game,
        quiz_mode: next.quiz_mode,
        speed: next.speed,
        length: next.length,
        kids_only: next.kids_only,
        show_hideouts: next.show_hideouts,
      },
    });
  };
  const picked = screen.games.find((g) => g.kind === settings.game);

  // The game is picked on the TV with the remote; the quiz's questions, a game's tempo, length and Flüchtig's hideouts have no place there, so they stay here.
  return (
    <section className="screen lobby lobby-leader" style={style}>
      <header className="lobby-head">
        <p className="kicker">Du startest</p>
        <h1 className="lobby-title">{picked?.name}</h1>
        <p className="hint">Gewählt wird am Fernseher.</p>
      </header>

      {settings.game === "quiz" && (
        <Choice label="Fragen" options={QUIZ_MODES} value={settings.quiz_mode} pick={(quiz_mode) => configure({ quiz_mode })} />
      )}
      {picked?.timed && (
        <Choice label="Tempo" options={SPEEDS} value={settings.speed} pick={(speed) => configure({ speed })} />
      )}
      {picked?.sized && (
        <Choice label="Dauer" options={LENGTHS} value={settings.length} pick={(length) => configure({ length })} />
      )}

      {settings.game === "fluechtig" && (
        <div className="toggle-row">
          <div>
            <span id="hideouts-label">Mögliche Verstecke zeigen</span>
            <p className="toggle-hint">Orange Kreise am Fernseher</p>
          </div>
          <button
            className="switch"
            role="switch"
            aria-checked={settings.show_hideouts}
            aria-labelledby="hideouts-label"
            onClick={() => configure({ show_hideouts: !settings.show_hideouts })}
          />
        </div>
      )}

      <div className="toggle-row">
        <div>
          <span id="kids-label">Nur für Kinder</span>
          {settings.kids_locked && <p className="toggle-hint">Auf diesem Profil immer an</p>}
        </div>
        <button
          className="switch"
          role="switch"
          aria-checked={settings.kids_only}
          aria-labelledby="kids-label"
          disabled={settings.kids_locked}
          onClick={() => configure({ kids_only: !settings.kids_only })}
        />
      </div>

      {/* who may correct points in the game; the leader unless they name someone else */}
      {adminChoice && adminChoice.players.length > 1 && (
        <div className="toggle-row">
          <span id="admin-label">Schiedsrichter</span>
          <select
            className="admin-pick"
            aria-labelledby="admin-label"
            value={adminChoice.admin}
            onChange={(e) => conn.send({ t: "action", action: { t: "set_admin", player: Number(e.target.value) } })}
          >
            {adminChoice.players.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </div>
      )}

      {picker}

      <HowTo game={settings.game} />

      {screen.blocked && <p className="lobby-blocked">{screen.blocked}</p>}
      {!screen.blocked && screen.unready.length > 0 && (
        <p className="lobby-blocked">Noch nicht bereit: {andList(screen.unready)}</p>
      )}
      <button
        className="cta"
        disabled={!screen.can_start}
        onClick={() => conn.send({ t: "action", action: { t: "start_game" } })}
      >
        Los geht's
      </button>
      {!screen.blocked && screen.unready.length > 0 && (
        <button className="cta lobby-anyway" onClick={() => conn.send({ t: "action", action: { t: "start_anyway" } })}>
          Ohne {andList(screen.unready)} starten
        </button>
      )}
    </section>
  );
}
