import { useState } from "react";
import type { Connection } from "../net";
import type { AdminSheet } from "../protocol/AdminSheet";
import "./admin-panel.css";

/**
 * The admin's key on the grip and, behind it, the newest questions. Each can be corrected once: one player's
 * points taken away or given to someone else, or a right answer's points granted to a player who did not get
 * them. Every correction shows on the TV.
 */
export function AdminKey({ sheet, conn }: { sheet: AdminSheet; conn: Connection }) {
  const [open, setOpen] = useState(false);
  const name = (id: number) => sheet.players.find((p) => p.id === id)?.name ?? "Jemand";
  const fix = (entry: number, from: number | null, to: number | null) => conn.send({ t: "action", action: { t: "fix_points", entry, from, to } });

  return (
    <>
      <button className="grip-admin" onClick={() => setOpen(true)}>
        Punkte prüfen
      </button>
      {open && (
        <div className="admin-panel" role="dialog" aria-label="Punkte korrigieren">
          <header className="admin-head">
            <h2>Punkte korrigieren</h2>
            <button className="admin-done" onClick={() => setOpen(false)}>
              Fertig
            </button>
          </header>
          <ul className="admin-list">
            {sheet.entries.map((e) => (
              <li key={e.id} className="admin-entry">
                <p className="admin-label">{e.label}</p>
                {e.fixed ? (
                  <p className="admin-fixed">{e.fixed}</p>
                ) : (
                  <>
                    {e.awards.map((a) => (
                      <div key={a.player} className="admin-row">
                        <span className="admin-who">
                          {name(a.player)} <b>{a.points}</b>
                        </span>
                        <button onClick={() => fix(e.id, a.player, null)}>Streichen</button>
                        <PlayerPick label="Geben an …" ids={sheet.players.map((p) => p.id).filter((id) => id !== a.player)} name={name} onPick={(to) => fix(e.id, a.player, to)} />
                      </div>
                    ))}
                    {e.can_give.length > 0 && (
                      <div className="admin-row">
                        <span className="admin-who">Richtig gewesen?</span>
                        <PlayerPick label="Punkte für …" ids={e.can_give} name={name} onPick={(to) => fix(e.id, null, to)} />
                      </div>
                    )}
                  </>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
    </>
  );
}

/** A player chooser that acts as soon as one is picked. */
function PlayerPick({ label, ids, name, onPick }: { label: string; ids: number[]; name: (id: number) => string; onPick: (id: number) => void }) {
  return (
    <select className="admin-pick" value="" aria-label={label} onChange={(e) => e.target.value !== "" && onPick(Number(e.target.value))}>
      <option value="" disabled>
        {label}
      </option>
      {ids.map((id) => (
        <option key={id} value={id}>
          {name(id)}
        </option>
      ))}
    </select>
  );
}
