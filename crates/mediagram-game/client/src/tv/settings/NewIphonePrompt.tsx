import { useEffect, useState } from "react";
import { IphoneSetupPage } from "./IphoneSetupPage";
import { asksForNewIphone, type IphoneStatus } from "./iphone-setup";

const ARROWS = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"];

/**
 * In the lobby only (never over a running game): a phone funstation has never installed on is on its
 * cable, so the TV asks. OK opens the guide, and the open guide is what lets funstation install; a phone
 * that is only charging stays untouched when nobody presses OK. Zurück, or closing the guide, keeps it
 * quiet until the phone is unplugged. [blocked] hides it while another panel has the remote.
 */
export function NewIphonePrompt({ status, blocked }: { status: IphoneStatus | null; blocked: boolean }) {
  const [dismissed, setDismissed] = useState(false);
  const [guide, setGuide] = useState(false);
  const plugged = !!status?.new_device;

  useEffect(() => {
    if (!plugged) setDismissed(false); // unplugged: the next plug-in asks again
  }, [plugged]);

  if (guide) {
    return (
      <IphoneSetupPage
        onClose={() => {
          setGuide(false);
          setDismissed(true);
        }}
      />
    );
  }
  if (blocked || !asksForNewIphone(status, dismissed)) return null;
  return <Ask ipad={status!.new_ipad} onYes={() => setGuide(true)} onNo={() => setDismissed(true)} />;
}

function Ask({ ipad, onYes, onNo }: { ipad: boolean; onYes: () => void; onNo: () => void }) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Enter") {
        if (!e.repeat) onYes(); // a held OK from the shelf must not answer for the person
      } else if (e.key === "Escape" || e.key === "Backspace") onNo();
      else if (!ARROWS.includes(e.key)) return;
      // the shelf behind must not move or start a game while the TV asks
      e.preventDefault();
      e.stopImmediatePropagation();
    };
    window.addEventListener("keydown", onKey, true);
    window.tvBack = () => (onNo(), true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      window.tvBack = () => false;
    };
  }, [onYes, onNo]);

  return (
    <div className="tv-set tv-iph-ask" role="alertdialog" aria-label={ipad ? "Neues iPad erkannt" : "Neues iPhone erkannt"}>
      <h2 className="tv-set-title">{ipad ? "Neues iPad erkannt" : "Neues iPhone erkannt"}</h2>
      <p className="tv-iph-ask-text">{ipad ? "Als Zeichenbrett einrichten?" : "Spieltisch installieren?"}</p>
      <p className="tv-iph-ask-keys">
        <span className="tv-set-pill">OK</span>
        <span>Zurück = nein</span>
      </p>
    </div>
  );
}
