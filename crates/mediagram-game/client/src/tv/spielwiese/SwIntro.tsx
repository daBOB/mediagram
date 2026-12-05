import { MINIGAMES, minigameName } from "./spielwiese-text";

export function SwIntro() {
  return (
    <div className="tv-sw-intro">
      <h1 className="tv-sw-title">Spielwiese</h1>
      <ol className="tv-sw-games">
        {MINIGAMES.map((m) => (
          <li key={m}>{minigameName(m)}</li>
        ))}
      </ol>
      <p className="tv-sw-sub">Gleich geht's los</p>
    </div>
  );
}
