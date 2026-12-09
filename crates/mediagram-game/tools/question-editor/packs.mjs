// The packs the editor offers. `key` is how the host's question history names
// an entry (`src/question_history.rs`): prefix + field; packs no game tracks have none.
// A field that is a list (a set's topics or items) is joined with "|", as the tap set games do.
// Country outlines (laender.json) are geodata, not text, and stay out.
import { join } from "node:path";

export const QUESTIONS_DIR = join(import.meta.dir, "../../questions");
// Pictures shown with general questions; the app embeds this folder.
export const IMAGE_DIR = join(import.meta.dir, "../../client/public/fragen");

export const PACKS = [
  { file: "allgemein.json", label: "Allgemein (Quiz, Kopfnuss, Dreifelder; Matratzensport ab 18 als Kategorie)", key: { field: "text", prefix: "" }, images: true },
  { file: "letztes-wort.json", label: "Letztes Wort", key: { field: "q", prefix: "lw:" } },
  { file: "sprichwoerter.json", label: "Spruchreif (Sprichwörter)", key: { field: "start", prefix: "spruch:" }, blankBetween: ["lang", "tier"] },
  { file: "gleich-und-gleich.json", label: "Gleich und Gleich (Sätze)", key: { field: "topics", prefix: "gug:" } },
  { file: "der-reihe-nach.json", label: "Der Reihe nach (Sätze)", key: { field: "items", prefix: "drn:" }, blankBetween: ["kind"] },
  { file: "sags-doch-einfach.json", label: "Sag's doch einfach (noch in keinem Spiel)" },
  { file: "outquizzed.json", label: "Outquizzed (die Bilder spielt Im Bilde)", key: { field: "image", prefix: "bild:" }, blankBetween: ["kind", "category"], images: true },
  { file: "eulenspiegel.json", label: "Eulenspiegel (Bilderrätsel)", key: { field: "id", prefix: "eul:" }, images: true },
  { file: "nerd-quiz.json", label: "Nerd Quiz (noch in keinem Spiel)", blankBetween: ["kind", "category"] },
];

export const packPath = (pack) => join(QUESTIONS_DIR, pack.file);
