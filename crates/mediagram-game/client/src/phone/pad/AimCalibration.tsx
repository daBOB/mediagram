import { useRef, useState } from "react";
import { centred, cornersMap, pointing, type AimMap, type Angles } from "./aim-map";
import { loadCorners, rememberMap, saveCorners } from "./aim-store";
import { useMotion, type MotionSample } from "./motion";
import "./pad.css";

type Step = "tl" | "br" | "centre";
const PROMPT: Record<Step, string> = {
  tl: "Zeig auf die Ecke oben links und tippe",
  br: "Zeig auf die Ecke unten rechts und tippe",
  centre: "Zeig auf die Mitte und tippe",
};

/** Shows the phone where the screen is: two corners once per session, the middle every time. */
export function AimCalibration({ onDone }: { onDone: (map: AimMap) => void }) {
  const [corners, setCorners] = useState(loadCorners);
  const [step, setStep] = useState<Step>(corners ? "centre" : "tl");
  const [done, setDone] = useState(false);
  const latest = useRef<MotionSample | null>(null);
  const topLeft = useRef<Angles | null>(null);
  useMotion("portrait", 60, (s) => void (latest.current = s[s.length - 1]));

  const tap = () => {
    if (!latest.current) return;
    const at = pointing(latest.current.q);
    if (step === "tl") {
      topLeft.current = at;
      setStep("br");
    } else if (step === "br" && topLeft.current) {
      const c: [Angles, Angles] = [topLeft.current, at];
      saveCorners(c);
      setCorners(c);
      setStep("centre");
    } else if (corners) {
      const map = centred(cornersMap(corners[0], corners[1]), at);
      rememberMap(map);
      setDone(true);
      onDone(map);
    }
  };
  const restart = () => {
    saveCorners(null);
    setCorners(null);
    topLeft.current = null;
    setStep("tl");
  };

  if (done) return <section className="pad-calibration"><p className="pad-hint">Fertig – gleich geht's los</p></section>;
  return (
    <section className="pad-calibration" onPointerDown={tap}>
      <p className="pad-hint">{PROMPT[step]}</p>
      <button className="pad-reset" onPointerDown={(e) => e.stopPropagation()} onClick={restart}>Ecken neu</button>
    </section>
  );
}
