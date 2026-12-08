// The form for one pack entry: every field of its own shape (a tap set as one unit, see
// set-form.js), then the editorial note, the "geprüft" mark and delete. Edits change `e` in place.
import { setFields } from "/set-form.js";

// Fields the generic loop leaves to their own controls below.
export const EDITORIAL = ["note", "checked", "image", "image_source"];
// Removed from the entry when emptied, so they never stay behind as "".
const OPTIONAL = ["note", "image", "image_source"];

const LABELS = {
  category: "Kategorie", text: "Frage", q: "Frage", correct: "Richtige Antwort", wrong: "Falsche Antworten", answers: "Richtige Antworten",
  source: "Quelle", lang: "Sprache", tier: "Stufe", start: "Anfang", end: "Ende", type: "Typ", clues: "Hinweise", shown: "Gezeigt",
  answer: "Antwort", rule: "Regel", items: "Einträge", groups: "Gruppen",
  image: "Bild (Datei in client/public/fragen; zeigt nie die Antwort)", image_source: "Bildquelle", origin: "Herkunft",
  kind: "Art", also: "Auch richtig", unit: "Einheit",
};

// The local date as YYYY-MM-DD (sv-SE writes it so); toISOString would give UTC's, a day early after midnight.
const today = () => new Date().toLocaleDateString("sv-SE");

// `changed` runs after every edit, `remove` once the entry is confirmed deleted;
// `images` adds the picture fields for packs whose questions can show one.
export function entryForm(e, changed, remove, { images = false } = {}) {
  const f = document.createElement("form");
  f.onsubmit = (ev) => ev.preventDefault();
  const set = setFields(e, changed);
  if (set) f.append(...set);
  else for (const [k, v] of Object.entries(e)) if (!EDITORIAL.includes(k)) f.append(field(e, k, v, changed));
  if (images) f.append(picture(e, changed));
  f.append(field(e, "note", e.note ?? "", changed, "Notiz (für die Redaktion, kein Spiel zeigt sie)"));
  const actions = document.createElement("div");
  actions.className = "actions";
  actions.innerHTML = `<label class="check"><input type="checkbox"> geprüft</label><button type="button">Löschen</button>`;
  const box = actions.querySelector("input");
  box.checked = Boolean(e.checked);
  box.onchange = () => {
    if (box.checked) e.checked = today(); else delete e.checked;
    changed();
  };
  const del = actions.querySelector("button");
  del.onclick = () => {
    // A second click confirms, so one stray click deletes nothing.
    if (del.textContent !== "Wirklich löschen?") return void (del.textContent = "Wirklich löschen?");
    remove();
  };
  f.append(actions);
  return f;
}

// Strings and numbers edit as themselves, lists of strings one per line, anything nested as JSON.
function field(e, key, value, changed, label = LABELS[key] ?? key) {
  const l = document.createElement("label");
  l.textContent = label;
  const lines = Array.isArray(value) && value.every((x) => typeof x === "string");
  const nested = typeof value === "object" && !lines;
  const big = lines || nested || String(value).length > 60;
  const input = document.createElement(big ? "textarea" : "input");
  if (!big) input.type = typeof value === "number" ? "number" : "text";
  input.value = lines ? value.join("\n") : nested ? JSON.stringify(value, null, 1) : value;
  if (big) input.rows = Math.min(12, input.value.split("\n").length + (lines ? 0 : 1));
  if (lines) l.textContent += " (eine pro Zeile)";
  input.oninput = () => {
    let next = input.value;
    if (lines) next = next.split("\n").map((s) => s.trim()).filter(Boolean);
    else if (typeof value === "number") next = Number(next);
    else if (nested) {
      try { next = JSON.parse(next); input.classList.remove("bad"); } catch { return input.classList.add("bad"); }
    }
    if (OPTIONAL.includes(key) && !next.trim()) delete e[key]; else e[key] = next;
    changed();
  };
  l.append(input);
  if (key === "source") l.append(...sourceLink(value));
  return l;
}

// A link that opens the source: "youtube:<id>@mm:ss" at that moment of the video, a web address as itself.
// shortcut: built from the value at render time, so an edited source links anew only after a reload.
function sourceLink(source) {
  const yt = /^youtube:([\w-]{11})@(\d+):(\d\d)$/.exec(source);
  const href = yt ? `https://www.youtube.com/watch?v=${yt[1]}&t=${+yt[2] * 60 + +yt[3]}s` : /^https?:\/\//.test(source) ? source : "";
  if (!href) return [];
  const a = document.createElement("a");
  Object.assign(a, { href, target: "_blank", rel: "noopener", textContent: yt ? `Video ab ${yt[2]}:${yt[3]} öffnen` : "Quelle öffnen" });
  return [a];
}

// The picture with its preview, the file name and where it comes from.
function picture(e, changed) {
  const box = document.createElement("div");
  box.className = "picture";
  const img = document.createElement("img");
  img.alt = "";
  const show = () => {
    img.hidden = !e.image;
    if (e.image) img.src = `/fragen/${encodeURIComponent(e.image)}`;
  };
  box.append(img, field(e, "image", e.image ?? "", () => { show(); changed(); }), field(e, "image_source", e.image_source ?? "", changed));
  show();
  return box;
}
