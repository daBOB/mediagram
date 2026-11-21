import { useMemo } from "react";
import type { Connection } from "../../net";
import type { PhoneScreen } from "../../protocol/PhoneScreen";
import { PadSender } from "./pad-sender";
import { StickPad } from "./StickPad";

/** The pad phone screen; only the stick exists so far, other pads fall back to a plain wait. */
export function PadScreen({ screen, conn }: { screen: Extract<PhoneScreen, { kind: "pad" }>; conn: Connection }) {
  const sender = useMemo(
    () => new PadSender((m) => conn.send(m), () => performance.now(), () => conn.serverNow()),
    [conn],
  );
  if (screen.pad === "stick") return <StickPad sender={sender} />;
  return (
    <section className="screen">
      <h1 className="screen-title">{screen.title}</h1>
    </section>
  );
}
