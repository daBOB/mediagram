// The packs the editor offers. `key` is how the host's question history names
// an entry (`src/question_history.rs`): prefix + field; packs no game tracks have none.
// Country outlines (laender.json) are geodata, not text, and stay out.
import { join } from "node:path";

export const QUESTIONS_DIR = join(import.meta.dir, "../../questions");

export const PACKS = [
  { file: "allgemein.json", label: "Allgemein (Quiz, Kopfnuss, Dreifelder)", key: { field: "text", prefix: "" } },
  { file: "matratzensport.json", label: "Matratzensport (ab 18)", key: { field: "text", prefix: "" } },
  { file: "letztes-wort.json", label: "Letztes Wort", key: { field: "q", prefix: "lw:" } },
  { file: "sprichwoerter.json", label: "Spruchreif (Sprichwörter)", key: { field: "start", prefix: "spruch:" }, blankBetween: ["lang", "tier"] },
  { file: "fakten.json", label: "Fakten (Kopfnuss-Gewinner)", blankBetween: ["category"] },
  { file: "sags-doch-einfach.json", label: "Sag's doch einfach (noch in keinem Spiel)" },
];

export const packPath = (pack) => join(QUESTIONS_DIR, pack.file);
