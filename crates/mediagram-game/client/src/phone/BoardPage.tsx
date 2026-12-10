import { useEffect, type CSSProperties } from "react";
import { useServerNow, type Connection } from "../net";
import type { BoardAct } from "../protocol/BoardAct";
import type { BoardScreen } from "../protocol/BoardScreen";
import { boardOnly, listenToBoard } from "./app-bridge";

type Props = { screen: BoardScreen | null; conn: Connection; forward: (act: BoardAct) => void; onLeave: () => void };
type Look = Extract<BoardScreen, { kind: "look" }>;

/** The page under the native board: it passes the board's acts to the box and draws the waits and the look itself. */
export function BoardPage({ screen, conn, forward, onLeave }: Props) {
  useEffect(() => listenToBoard(forward), [forward]);

  if (screen?.kind === "look") return <BoardLook look={screen} conn={conn} />;
  const wait = screen?.kind === "wait" ? screen : null;
  return (
    <section className="screen">
      <h1 className="screen-title">{wait ? wait.title : "Zeichenbrett"}</h1>
      {wait?.text && <p className="screen-text">{wait.text}</p>}
      {wait?.can_leave && !boardOnly() && (
        <button className="cta" onClick={onLeave}>
          Doch mitspielen
        </button>
      )}
    </section>
  );
}

/** The drawer alone with the word, until the clock ends and the app's paper takes over. */
function BoardLook({ look, conn }: { look: Look; conn: Connection }) {
  const now = useServerNow(conn);
  const { ends_at, left_ms } = look.clock;
  const left = ends_at === null ? left_ms : Math.max(0, ends_at - now);
  return (
    <section className="screen board-look">
      <p className="screen-text">Dein Wort</p>
      <h1 className="screen-title board-look-word" style={{ "--letters": look.word.length } as CSSProperties}>
        {look.word}
      </h1>
      <p className="board-look-count">{Math.ceil(left / 1000)}</p>
      <p className="screen-text">Gleich geht's los</p>
    </section>
  );
}
