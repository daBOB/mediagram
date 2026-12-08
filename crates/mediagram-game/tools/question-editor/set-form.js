// The form for one set of the tap rounds, shown and edited as one unit: Gleich und Gleich's two
// topics with their names, or Der Reihe nach's five items in order. Edits change `e` in place.

const el = (tag, props = {}) => Object.assign(document.createElement(tag), props);

function labelled(text, control) {
  const l = el("label", { textContent: text });
  l.append(control);
  return l;
}

// The form elements for a set, or null for any other entry.
export function setFields(e, changed) {
  if (Array.isArray(e.topics) && Array.isArray(e.names)) return [topics(e, changed), kids(e, changed)];
  if (Array.isArray(e.items) && (e.kind === "events" || e.kind === "sentence")) return [order(e, changed), kids(e, changed)];
  return null;
}

// Two columns, a topic and its names each; the line below counts them as the game's rule does.
function topics(e, changed) {
  const cols = el("div", { className: "set-cols" });
  const sum = el("p");
  const count = () => {
    const [a, b] = e.names.map((names) => names.length);
    const fits = a + b === 8 && [a, b].every((n) => n >= 3 && n <= 5);
    sum.textContent = `${a} + ${b} = ${a + b} Namen` + (fits ? "" : " (ein Satz braucht 8, je Thema 3 bis 5)");
    sum.className = fits ? "set-sum" : "set-sum warn";
  };
  ["Thema links", "Thema rechts"].forEach((label, side) => {
    const topic = el("input", { type: "text", value: e.topics[side] });
    topic.oninput = () => { e.topics[side] = topic.value; changed(); };
    const names = el("textarea", { rows: 5, value: e.names[side].join("\n") });
    names.oninput = () => {
      e.names[side] = names.value.split("\n").map((s) => s.trim()).filter(Boolean);
      count();
      changed();
    };
    const col = el("div");
    col.append(labelled(label, topic), labelled("Namen (einer pro Zeile)", names));
    cols.append(col);
  });
  count();
  const box = el("div");
  box.append(cols, sum);
  return box;
}

// The kind, then the five items in the right order; an event has its year beside it.
function order(e, changed) {
  const box = el("div", { className: "set-order" });
  const kind = el("select", { innerHTML: `<option value="events">Ereignisse, das früheste zuerst</option><option value="sentence">Satz, in der richtigen Reihenfolge</option>` });
  kind.value = e.kind;
  const rows = el("div", { className: "set-order" });
  const draw = () => rows.replaceChildren(...e.items.map((text, i) => {
    const row = el("div", { className: "set-row" });
    const item = el("input", { type: "text", value: text, ariaLabel: `Teil ${i + 1}` });
    item.oninput = () => { e.items[i] = item.value; changed(); };
    row.append(el("span", { textContent: `${i + 1}.` }), item);
    if (e.kind === "events") {
      const year = el("input", { type: "number", value: e.years?.[i] ?? 0, ariaLabel: `Jahr von Teil ${i + 1}`, title: "Jahr; vor Christus mit Minus" });
      // Whole years only, and a list to write into even if the set came without one: the game reads nothing else.
      year.oninput = () => { (e.years ??= [0, 0, 0, 0, 0])[i] = Math.trunc(Number(year.value)) || 0; changed(); };
      row.append(year);
    }
    return row;
  }));
  kind.onchange = () => {
    // Rebuilt in the file's key order (kind, items, years, then the rest), so a switch moves no other key.
    const { kind: _old, items, years, ...rest } = e;
    for (const key of Object.keys(e)) delete e[key];
    Object.assign(e, { kind: kind.value, items }, kind.value === "events" ? { years: years ?? [0, 0, 0, 0, 0] } : {}, rest);
    draw();
    changed();
  };
  draw();
  box.append(labelled("Art", kind), rows);
  return box;
}

function kids(e, changed) {
  const l = el("label", { className: "check" });
  const box = el("input", { type: "checkbox", checked: e.kids === true });
  box.onchange = () => { e.kids = box.checked; changed(); };
  l.append(box, " für Kinder lösbar (der Kindermodus spielt nur solche Sätze)");
  return l;
}
