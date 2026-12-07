// The right-hand column: a simple stand-in for how an entry looks on the Kopfnuss TV —
// category, question card and four coloured answer keys (colours and marks as in client/src/ui/answers.ts).
// It follows the entry being edited and redraws on every change.
const KEYS = [["blue", "●"], ["orange", "▲"], ["yellow", "■"], ["pink", "◆"]];

const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

// The question text and the answer keys an entry would show; `correct` marks the right ones.
function shape(e) {
  if (e.start !== undefined) return { text: `${e.start} …`, keys: [e.end, ...(e.wrong ?? [])], correct: [0] };
  if (e.text !== undefined && e.correct !== undefined && e.wrong) return { text: e.text, keys: [e.correct, ...e.wrong], correct: [0] };
  if (e.q !== undefined) return { text: e.q, list: e.answers ?? [] };
  if (e.text !== undefined) return { text: e.text, list: [e.correct, ...(e.also ?? []), ...(e.answers ?? [])].filter(Boolean) };
  return null;
}

// Answer keys are laid out as the TV does (the right one is not always first); a fixed rotation per entry keeps the preview steady.
const rotate = (keys, correct, text) => {
  const n = [...text].reduce((a, c) => a + c.charCodeAt(0), 0) % Math.max(keys.length, 1);
  return { keys: keys.map((_, i) => keys[(i + n) % keys.length]), correct: correct.map((i) => (i - n + keys.length) % keys.length) };
};

export function renderPreview(box, e, packLabel) {
  const s = e && shape(e);
  if (!s) {
    box.innerHTML = `<p class="pv-empty">${e ? "Für diese Art Eintrag gibt es keine Vorschau." : "Eintrag öffnen, um die Vorschau zu sehen."}</p>`;
    return;
  }
  const image = e.image ? `<img class="pv-img" alt="" src="/fragen/${encodeURIComponent(e.image)}">` : "";
  let answers;
  if (s.keys) {
    const r = rotate(s.keys, s.correct, s.text);
    answers = `<ol class="pv-answers">${r.keys.slice(0, 4).map((k, i) => `<li class="pv-key key-${KEYS[i][0]}${r.correct.includes(i) ? " is-correct" : ""}"><span aria-hidden="true">${KEYS[i][1]}</span>${esc(k) || "…"}</li>`).join("")}</ol>`;
  } else {
    answers = `<ul class="pv-list">${s.list.map((a) => `<li>${esc(a)}</li>`).join("")}</ul>`;
  }
  box.innerHTML = `<div class="pv-screen">
    <header><span class="pv-cat">Kopfnuss</span><span>${esc(e.category ?? packLabel)}</span></header>
    <article class="pv-card">${image}<p>${esc(s.text) || "…"}</p></article>
    ${answers}
  </div><p class="pv-note">Vereinfachte Vorschau. Grün = richtig; auf dem Fernseher sind die Antworten erst nach der Auflösung markiert.</p>`;
}
