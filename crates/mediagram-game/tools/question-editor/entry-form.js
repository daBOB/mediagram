// The form for one pack entry: every field of its own shape, then the editorial
// note, the "geprüft" mark and delete. Edits change `e` in place.

// Fields the editor adds to entries; the games ignore them.
export const EDITORIAL = ["note", "checked"];

const LABELS = {
  category: "Kategorie", text: "Frage", q: "Frage", correct: "Richtige Antwort", wrong: "Falsche Antworten", answers: "Richtige Antworten",
  source: "Quelle", lang: "Sprache", tier: "Stufe", start: "Anfang", end: "Ende", type: "Typ", clues: "Hinweise", shown: "Gezeigt",
  answer: "Antwort", rule: "Regel", items: "Einträge", groups: "Gruppen",
};

// The local date as YYYY-MM-DD (sv-SE writes it so); toISOString would give UTC's, a day early after midnight.
const today = () => new Date().toLocaleDateString("sv-SE");

// `changed` runs after every edit, `remove` once the entry is confirmed deleted;
// `labels` overrides field names for one pack.
export function entryForm(e, changed, remove, labels = {}) {
  const f = document.createElement("form");
  f.onsubmit = (ev) => ev.preventDefault();
  for (const [k, v] of Object.entries(e)) if (!EDITORIAL.includes(k)) f.append(field(e, k, v, changed, labels[k]));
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
  // An undefined override falls back to the default above.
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
    if (key === "note" && !next.trim()) delete e.note; else e[key] = next;
    changed();
  };
  l.append(input);
  return l;
}
