import type { CSSProperties, ReactNode } from "react";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import type { PowerLoad } from "../protocol/PowerLoad";
import type { PowerPlay } from "../protocol/PowerPlay";
import { avatarHeadUrl } from "../ui/Token";
import { POWER_MARKS, POWER_NAMES } from "../ui/power-plays";
import { gripInk, points, slots } from "./phone-frame-parts";
import "./phone-frame.css";
import "./phone-frame-screens.css";
import "./phone-frame-keypad.css";
import "./phone-frame-tap-set.css";
import "./phone-frame-last-word.css";
import "./phone-frame-cards.css";
import "./phone-frame-pads.css";

/**
 * The controller's shell around every screen: on the left a grip in the player's colour with who is playing,
 * their points (`total` where the game keeps them apart from the running round's), the power plays working on
 * this phone right now and the three slots of their bag; beside it
 * the screen itself. Before anyone has joined the grip is empty.
 */
export function PhoneFrame({ me, total, bag, tricks, hidePoints, admin, children }: { me: PlayerInfo | null; total?: number | null; bag: PowerPlay[]; tricks: PowerLoad[]; hidePoints: boolean; admin?: ReactNode; children: ReactNode }) {
  const shell = me ? ({ "--player": me.color, "--grip-ink": gripInk(me.color) } as CSSProperties) : undefined;
  return (
    <div className="frame" style={shell}>
      <aside className="grip" aria-label={me ? `Du spielst als ${me.name}` : undefined}>
        {me && (
          <>
            <div className="grip-who">
              {me.avatar ? <img src={avatarHeadUrl(me.avatar)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} /> : me.name.slice(0, 1)}
            </div>
            <div className="grip-name">{me.name}</div>
            {/* a show's total where the game sends one: a guest round counts its own points from zero */}
            {!hidePoints && <div className="grip-points">{points(total ?? me.score)}</div>}
            {tricks.map((t) => (
              <div key={t.play} className="grip-play">
                {POWER_NAMES[t.play]}
                {t.count > 1 && ` ×${t.count}`}
              </div>
            ))}
            <ul className="grip-bag" aria-label={`Dein Beutel: ${bag.length ? bag.map((p) => POWER_NAMES[p]).join(", ") : "leer"}`}>
              {slots(bag).map((play, i) => (
                <li key={i} className={`grip-slot${play ? " grip-slot-full" : ""}`} aria-hidden="true">
                  {play && POWER_MARKS[play]}
                </li>
              ))}
            </ul>
            {/* the admin's key under the bag, while there is a question to correct */}
            {admin}
          </>
        )}
      </aside>
      <div className="frame-content">{children}</div>
    </div>
  );
}
