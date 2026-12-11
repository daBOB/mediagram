import { useEffect, useState } from "react";
import { deviceLine, setGuideOpen, useIphoneStatus, type Step } from "./iphone-setup";

const STEPS = [
  // the funstation's USB-C port gives power but no data (seen on funstation 1)
  "iPhone ans Kabel stecken (USB-A-Anschluss der Funstation), entsperren, „Vertrauen“ tippen",
  "Spieltisch wird installiert …",
  "Entwicklermodus einschalten (Einstellungen → Datenschutz & Sicherheit → Entwicklermodus; das iPhone startet neu, dann „Einschalten“ tippen)",
  // ticks once Spieltisch runs on the phone: iOS starts it only for a trusted developer
  "Entwickler vertrauen (Einstellungen → Allgemein → VPN & Geräteverwaltung), dann Spieltisch auf dem iPhone öffnen",
];
const SIGNED_OUT = "Apple-ID abgemeldet — am Rechner neu anmelden";

const mark = (s: Step | undefined, i: number) => (s === "done" ? "✓" : s === "working" ? "⟳" : String(i + 1));

/**
 * The iPhone-Controller guide, opened from the settings panel. While it is on screen funstation may
 * install on a phone it has never seen (that is the consent), so it says so on mount and unmount.
 * Back returns to the panel.
 */
export function IphoneSetupPage({ onClose }: { onClose: () => void }) {
  const status = useIphoneStatus();

  useEffect(() => {
    setGuideOpen(true);
    return () => setGuideOpen(false);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" || e.key === "Backspace") onClose();
      else if (!["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter"].includes(e.key)) return;
      // nothing to choose here; the page behind must not hear the remote either
      e.preventDefault();
      e.stopImmediatePropagation();
    };
    window.addEventListener("keydown", onKey, true);
    window.tvBack = () => (onClose(), true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      window.tvBack = () => false;
    };
  }, [onClose]);

  // sticky: once installed the iPad is no longer new, but the guide's last steps still speak of it
  const [ipad, setIpad] = useState(false);
  useEffect(() => {
    if (status?.new_ipad) setIpad(true);
  }, [status?.new_ipad]);

  const guide = status?.guide;
  const error = status && !status.signed_in ? SIGNED_OUT : guide?.error;
  return (
    <div className="tv-set tv-iph" role="dialog" aria-label={ipad ? "Zeichenbrett" : "iPhone-Controller"}>
      <h2 className="tv-set-title">{ipad ? "Zeichenbrett" : "iPhone-Controller"}</h2>
      <ol className="tv-iph-steps">
        {STEPS.map((step, i) => {
          // an iPad gets the Zeichenbrett app, an iPhone the Spieltisch app
          const text = ipad ? step.split("iPhone").join("iPad").split("Spieltisch").join("Zeichenbrett") : step;
          const s = guide?.steps[i];
          return (
            <li key={i} className={`tv-iph-step is-${s ?? "todo"}`}>
              <span className="tv-iph-mark">{mark(s, i)}</span>
              <span>{i === 0 && guide?.name ? `${text} – ${guide.name}` : text}</span>
            </li>
          );
        })}
      </ol>
      {error && <p className="tv-iph-error">{error}</p>}
      {status && status.devices.length > 0 && (
        <ul className="tv-iph-devices">
          {status.devices.map((d) => (
            <li key={d.name} className={d.plug_in ? "is-short" : ""}>
              <span>{d.name}</span>
              <span>{deviceLine(d)}</span>
            </li>
          ))}
        </ul>
      )}
      <p className="tv-set-hint">Zurück schließt</p>
    </div>
  );
}
