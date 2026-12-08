// The editor page: one pack at a time, edits kept in memory until "Speichern"
// writes every changed pack back through serve.mjs.
import { EDITORIAL, entryForm } from "/entry-form.js";
import { renderPreview } from "/preview.js";

const $ = (id) => document.getElementById(id);
let packs = [];
let current = 0;
let history = {};

const pack = () => packs[current];
const date = (ms) => new Date(ms).toLocaleDateString("de-DE");
// The two kinds of a Der Reihe nach set, as the group list names them.
const SET_KINDS = { events: "Ereignisse", sentence: "Satz" };
const groupOf = (e) => e.type ?? e.category ?? (e.lang ? `${e.lang} · Stufe ${e.tier}` : SET_KINDS[e.kind] ?? "");
const titleOf = (e) =>
  // A picture question's text is the same for its whole category, so its answer tells the cards apart.
  [e.id, e.text ?? e.q ?? (e.start ? `${e.start} … ${e.end}` : null) ?? e.answer ?? e.correct ?? e.category ?? e.groups?.map((g) => g.link).join(" · ") ?? e.topics?.join(" / ") ?? (SET_KINDS[e.kind] ? e.items?.join(" › ") : null), e.kind === "bild" ? e.correct : null]
    .filter(Boolean).join(" · ") || "(leer)";
// Usage is known only for packs a game tracks, and only while the host's history could be read.
const tracked = () => Boolean(pack().key && history.byKey);
// How often the host asked this entry, looked up by the key its game marks; `null` when unknown.
// A set's key field is a list, joined with "|" as its game does.
const keyOf = (e) => pack().key.prefix + [e[pack().key.field]].flat().join("|");
const usageOf = (e) => (tracked() ? history.byKey[keyOf(e)] ?? { count: 0, last: 0 } : null);

function setStatus(html) {
  $("status").innerHTML = html;
}

function markDirty() {
  pack().dirty = true;
  $("save").disabled = false;
  renderPackSelect();
  renderStatus(visible().length);
}

function renderPackSelect() {
  $("pack").innerHTML = packs.map((p, i) => `<option value="${i}">${p.dirty ? "• " : ""}${p.label} (${p.entries.length})</option>`).join("");
  $("pack").value = current;
}

function renderGroups() {
  const groups = [...new Set(pack().entries.map(groupOf).filter(Boolean))];
  $("group").innerHTML = `<option value="">Alle Kategorien</option>` + groups.map((g) => `<option>${escape(g)}</option>`).join("");
  $("group").hidden = groups.length === 0;
}

function visible() {
  const q = $("q").value.trim().toLowerCase();
  const group = $("group").value;
  const filter = $("filter").value;
  const shown = pack().entries.filter((e) => {
    if (q && !JSON.stringify(e).toLowerCase().includes(q)) return false;
    if (group && groupOf(e) !== group) return false;
    const used = usageOf(e);
    return ({
      unchecked: !e.checked, checked: Boolean(e.checked), note: Boolean(e.note), image: Boolean(e.image),
      never: used?.count === 0, asked: used?.count > 0,
    })[filter] ?? true;
  });
  return filter === "asked" ? shown.sort((a, b) => usageOf(b).count - usageOf(a).count) : shown;
}

function metaOf(e) {
  const used = usageOf(e);
  const usage = !used ? "" : used.count ? `${used.count}× verwendet · zuletzt ${date(used.last)}` : "nie verwendet";
  return [escape(groupOf(e)), usage, e.checked ? `<span class="ok">✓ geprüft ${escape(e.checked.split("-").reverse().join("."))}</span>` : "", e.note ? `<span class="warn">Notiz: ${escape(e.note)}</span>` : "", e.image ? "🖼 mit Bild" : "", e.kids === true ? "für Kinder" : ""]
    .filter(Boolean).map((m) => `<span>${m}</span>`).join("");
}

function render() {
  const shown = visible();
  renderStatus(shown.length);
  $("list").replaceChildren(...shown.map(card));
}

function renderStatus(shown) {
  const all = pack().entries;
  const checked = all.filter((e) => e.checked).length;
  const usage = !pack().key ? "kein Spiel zählt diese Einträge"
    : history.error ? `<span class="warn">Verlauf von ${escape(history.host)} nicht erreichbar: ${escape(history.error)}</span>`
    : !tracked() ? "Verlauf wird geladen …"
    : `${all.filter((e) => usageOf(e).count === 0).length} nie verwendet (Verlauf von ${escape(history.host)})`;
  setStatus(`${shown} von ${all.length} angezeigt · ${checked} geprüft · ${usage}`);
}

function card(e) {
  const d = document.createElement("details");
  d.innerHTML = `<summary><span class="title"></span><span class="meta"></span></summary>`;
  const refresh = () => {
    d.querySelector(".title").textContent = titleOf(e);
    d.querySelector(".meta").innerHTML = metaOf(e);
    if (d.open) renderPreview($("preview"), e, pack().label);
  };
  refresh();
  d.addEventListener("toggle", () => {
    if (d.open) renderPreview($("preview"), e, pack().label);
    if (d.open && !d.querySelector("form")) d.append(entryForm(e, () => { markDirty(); refresh(); }, () => {
      pack().entries.splice(pack().entries.indexOf(e), 1);
      markDirty();
      d.remove();
    }, { images: pack().images }));
  });
  return d;
}

// A new entry has the pack's shape with its text emptied, placed after the chosen category.
function blank(v) {
  if (Array.isArray(v)) return v.map(blank);
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).filter(([k]) => !EDITORIAL.includes(k)).map(([k, x]) => [k, blank(x)]));
  return typeof v === "string" ? "" : v;
}

function add() {
  const entries = pack().entries;
  const group = $("group").value;
  const like = (group && entries.findLast((e) => groupOf(e) === group)) || entries.at(-1) || {};
  const fresh = blank(like);
  // A puzzle's type, a proverb's language and an Outquizzed entry's kind decide its shape; the category only when one is chosen.
  for (const k of ["lang", "type", "kind"]) if (k in like) fresh[k] = like[k];
  if (group && "category" in like) fresh.category = like.category;
  // A new set starts unmarked and without years, so nothing of the copied set passes for its own.
  if ("kids" in fresh) fresh.kids = false;
  if (Array.isArray(fresh.years)) fresh.years = fresh.years.map(() => 0);
  entries.splice(entries.indexOf(like) + 1, 0, fresh);
  $("q").value = ""; $("filter").value = "";
  markDirty(); render();
  const d = [...$("list").children][visible().indexOf(fresh)];
  d.open = true;
  d.scrollIntoView({ block: "center" });
}

async function saveAll() {
  for (const p of packs.filter((p) => p.dirty)) {
    const res = await fetch(`/api/packs/${encodeURIComponent(p.file)}`, { method: "PUT", body: JSON.stringify({ entries: p.entries, version: p.version }) });
    const body = await res.json();
    if (!res.ok) throw new Error(`${p.label}: ${body.error}`);
    p.version = body.version;
    p.dirty = false;
  }
  $("save").disabled = true;
  renderPackSelect();
}

async function run(button, work) {
  button.disabled = true;
  try { await work(); } catch (err) { setStatus(`<span class="warn">${escape(err.message)}</span>`); return; }
  finally { button.disabled = button.id === "save" && !packs.some((p) => p.dirty); }
  render();
}

function escape(s) {
  return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
}

$("pack").onchange = () => { current = Number($("pack").value); renderPreview($("preview"), null); $("q").value = ""; $("group").value = ""; renderGroups(); render(); };
for (const id of ["q", "group", "filter"]) $(id).addEventListener("input", render);
$("add").onclick = add;
$("save").onclick = () => run($("save"), saveAll);
$("check").onclick = () => run($("check"), async () => {
  await saveAll();
  $("output").textContent = "Prüfe … (cargo test, kann eine Minute dauern)";
  const { ok, output } = await (await fetch("/api/check", { method: "POST" })).json();
  $("output").textContent = (ok ? "✓ Alle Pakete halten die Regeln der Spiele ein.\n\n" : "✗ Ein Paket verletzt eine Regel:\n\n") + output;
});
addEventListener("beforeunload", (ev) => { if (packs.some((p) => p.dirty)) ev.preventDefault(); });

renderPreview($("preview"), null);
packs = await (await fetch("/api/packs")).json();
renderPackSelect();
renderGroups();
render();
// The host may be off; the list does not wait for its history.
history = await (await fetch("/api/history")).json();
render();
