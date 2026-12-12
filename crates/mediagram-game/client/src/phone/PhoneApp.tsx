import { useEffect, useRef, useState, type FormEvent } from "react";
import { useConnection } from "../net";
import type { PhoneScreen } from "../protocol/PhoneScreen";
import type { PhoneView } from "../protocol/PhoneView";
import type { ServerMsg } from "../protocol/ServerMsg";
import { BoardPage } from "./BoardPage";
import { AdminKey } from "./AdminPanel";
import { PhoneFrame } from "./PhoneFrame";
import { Centered, Screen } from "./PhoneScreens";
import { AndroidAppLink } from "./AndroidAppLink";
import { buzz, memory as store } from "./app-bridge";
import { motionSupport } from "./pad/motion";
import { rememberAvatar, rememberedAvatar } from "./avatar-memory";
import { buzzForView } from "./buzz-moments";
import { NAME_KEY, NAME_MAX } from "./player-name";
import { goFullscreen } from "./phone-fullscreen";
import { padHold, useLandscape } from "./landscape";
import { useBoardMode } from "./use-board-mode";
import { GamePause } from "../ui/GamePause";

const TOKEN_KEY = "spieltisch.token";

export function PhoneApp() {
  const [name, setName] = useState(() => store.get(NAME_KEY) ?? "");
  // A stored token means we had a seat: rejoin without asking again.
  const [joined, setJoined] = useState(() => !!store.get(NAME_KEY) && !!store.get(TOKEN_KEY));
  const [view, setView] = useState<PhoneView | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const joinedRef = useRef(joined);
  joinedRef.current = joined;
  const lastScreen = useRef<PhoneScreen | null>(null);
  // a phone rejoining its seat by itself goes fullscreen too: without a tap this only arms it, the first tap enters
  useEffect(() => {
    if (joined) goFullscreen();
  }, [joined]);

  const onMessage = (msg: ServerMsg) => {
    if (mode.onMessage(msg)) return;
    switch (msg.t) {
      case "welcome":
        if (msg.token) store.set(TOKEN_KEY, msg.token);
        break;
      case "phone":
        // the first avatar a phone gets is its choice until its player picks one themselves
        if (msg.view.me.avatar) rememberAvatar(msg.view.me.avatar, true);
        {
          const kind = buzzForView(lastScreen.current, msg.view.screen, msg.view.buzz);
          lastScreen.current = msg.view.screen;
          if (kind) buzz(kind);
        }
        setView(msg.view);
        break;
      case "rumble":
        buzz(msg.kind);
        break;
      case "error":
        if (msg.code === "name_required" || msg.code === "room_full") {
          store.set(TOKEN_KEY, null);
          // the name may have been changed in the lobby since this screen last showed
          setName(store.get(NAME_KEY) ?? "");
          setJoined(false);
          setView(null);
        }
        setToast(msg.message);
        break;
    }
  };

  const { conn, status } = useConnection(
    () =>
      mode.hello() ??
      (joinedRef.current
        ? {
            t: "hello",
            role: "phone",
            name: store.get(NAME_KEY),
            token: store.get(TOKEN_KEY),
            avatar: rememberedAvatar(),
            pad: motionSupport() ?? undefined,
          }
        : null),
    onMessage,
  );
  const mode = useBoardMode(conn, status);

  useEffect(() => {
    if (!toast) return;
    const t = window.setTimeout(() => setToast(null), 3500);
    return () => clearTimeout(t);
  }, [toast]);

  const join = (e: FormEvent) => {
    e.preventDefault();
    const clean = name.trim();
    if (!clean) {
      setToast("Bitte gib einen Namen ein.");
      return;
    }
    goFullscreen();
    store.set(NAME_KEY, clean);
    joinedRef.current = true;
    setJoined(true);
    conn.rehello();
  };

  // The frame goes round every screen but two kinds: the iPad as drawing board, and the motion pads held upright.
  const seated = joined && view ? view : null;
  const pad = padHold(seated?.screen ?? null);
  const framed = !mode.asBoard && pad !== "upright";
  const sideways = useLandscape(mode.asBoard ? "sideways" : pad);
  const body = !joined ? (
    <JoinScreen name={name} setName={setName} onJoin={join} disabled={status !== "open"} />
  ) : view ? (
    <Screen view={view} conn={conn} onBecomeBoard={mode.become} />
  ) : (
    <Centered title="Einen Moment" text="Du wirst an den Tisch gesetzt." />
  );

  return (
    <main className={`phone${framed ? " framed" : ""}${framed && sideways ? " sideways" : ""}`}>
      {mode.asBoard ? (
        <BoardPage screen={mode.screen} conn={conn} forward={mode.forward} onLeave={mode.leave} />
      ) : framed ? (
        <PhoneFrame me={seated?.me ?? null} total={seated?.points} bag={seated?.bag ?? []} tricks={seated?.screen.kind === "choice" ? seated.screen.tricks : []} hidePoints={seated?.hide_points ?? false} admin={seated?.admin ? <AdminKey sheet={seated.admin} conn={conn} /> : null}>
          {body}
        </PhoneFrame>
      ) : (
        body
      )}
      {seated?.pause && <GamePause pause={seated.pause} canPlayOn={seated.me.leader} conn={conn} />}
      {status !== "open" && (joined || mode.asBoard) && <p className="banner">Verbindung zum Fernseher wird wiederhergestellt …</p>}
      {toast && (
        <p className="toast" role="alert">
          {toast}
        </p>
      )}
    </main>
  );
}

function JoinScreen(props: {
  name: string;
  setName: (n: string) => void;
  onJoin: (e: FormEvent) => void;
  disabled: boolean;
}) {
  return (
    <form className="join" onSubmit={props.onJoin}>
      <h1 className="wordmark">Spieltisch</h1>
      <label className="field">
        <span>Wie heißt du?</span>
        <input
          value={props.name}
          onChange={(e) => props.setName(e.target.value)}
          maxLength={NAME_MAX}
          autoComplete="nickname"
          autoCapitalize="words"
          enterKeyHint="go"
          placeholder="Dein Name"
        />
      </label>
      <button className="cta" type="submit" disabled={props.disabled}>
        {props.disabled ? "Suche den Fernseher …" : "Mitspielen"}
      </button>
      <AndroidAppLink />
    </form>
  );
}
