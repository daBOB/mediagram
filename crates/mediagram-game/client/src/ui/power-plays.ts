import type { PowerPlay } from "../protocol/PowerPlay";

/** Kopfnuss power-play names, as the phones and the TV show them. */
export const POWER_NAMES: Record<PowerPlay, string> = {
  eiszeit: "Eiszeit",
  glibber: "Glibber",
  verschnuert: "Verschnürt",
  lauffeuer: "Lauffeuer",
  lichtkegel: "Lichtkegel",
};

/** One small mark per power play, for a slot of the bag on the controller's grip. */
export const POWER_MARKS: Record<PowerPlay, string> = {
  eiszeit: "❄️",
  glibber: "🟢",
  verschnuert: "➰",
  lauffeuer: "🔥",
  lichtkegel: "🔦",
};
