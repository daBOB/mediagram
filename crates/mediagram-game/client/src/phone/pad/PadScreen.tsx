import { useEffect, useState } from "react";
import type { Connection } from "../../net";
import type { PhoneScreen } from "../../protocol/PhoneScreen";
import { PadSender } from "./pad-sender";
import { AimCalibration } from "./AimCalibration";
import { AimPad } from "./AimPad";
import { currentMap } from "./aim-store";
import { StickPad } from "./StickPad";
import { ThrowPad } from "./ThrowPad";
import { WheelPad } from "./WheelPad";

/** The pad phone screen: picks the pad (or the aim calibration) the TV asked for. */
export function PadScreen({ screen, conn }: { screen: Extract<PhoneScreen, { kind: "pad" }>; conn: Connection }) {
  // built in an effect so a strict-mode remount gets a live sender, not the one its cleanup stopped
  const [sender, setSender] = useState<PadSender | null>(null);
  useEffect(() => {
    const s = new PadSender((m) => conn.send(m), () => performance.now(), () => conn.serverNow());
    setSender(s);
    return () => s.stop();
  }, [conn]);
  if (screen.calibrate) return <AimCalibration onDone={() => conn.send({ t: "action", action: { t: "pad_ready" } })} />;
  if (sender) {
    if (screen.pad === "stick") return <StickPad sender={sender} />;
    if (screen.pad === "aim") return <AimPad sender={sender} />;
    if (screen.pad === "throw") return <ThrowPad sender={sender} centreYaw={currentMap()?.yaw0 ?? null} />;
    if (screen.pad === "wheel") return <WheelPad sender={sender} />;
  }
  return (
    <section className="screen">
      <h1 className="screen-title">{screen.title}</h1>
    </section>
  );
}
