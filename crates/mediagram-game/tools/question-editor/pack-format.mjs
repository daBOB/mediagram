// Writes a question pack back in the layout its file already has, so an edit
// changes only the lines it touched. Two layouts exist: one entry per line
// (Python json.dumps spacing, a blank line where a group changes) and
// JSON.stringify-style indentation.
// Self-check: `bun pack-format.mjs` re-formats every pack and fails on any byte of difference.

export function layoutOf(text, blankBetween = []) {
  const second = text.split("\n")[1] ?? "";
  const indent = second.match(/^\s*/)[0];
  const oneLine = /^\s*\{".*\},?$/.test(second);
  return { oneLine, indent, blankBetween, newline: text.endsWith("\n") };
}

// Python's json.dumps(ensure_ascii=False) spacing: ", " between items and ": " after keys.
function compact(v) {
  if (Array.isArray(v)) return "[" + v.map(compact).join(", ") + "]";
  if (v && typeof v === "object") return "{" + Object.entries(v).map(([k, x]) => JSON.stringify(k) + ": " + compact(x)).join(", ") + "}";
  return JSON.stringify(v);
}

export function formatPack(entries, layout) {
  let body;
  if (layout.oneLine) {
    const group = (e) => layout.blankBetween.map((k) => e[k]).join("\u0000");
    body = "[\n" + entries.map((e, i) => {
      const blank = i > 0 && layout.blankBetween.length && group(e) !== group(entries[i - 1]) ? "\n" : "";
      return blank + layout.indent + compact(e);
    }).join(",\n") + "\n]";
  } else {
    body = JSON.stringify(entries, null, layout.indent.length);
  }
  return body + (layout.newline ? "\n" : "");
}

if (import.meta.main) {
  const { PACKS, packPath } = await import("./packs.mjs");
  let failed = 0;
  for (const pack of PACKS) {
    if (!(await Bun.file(packPath(pack)).exists())) {
      console.log("--  ", pack.file, "(fehlt)");
      continue;
    }
    const text = await Bun.file(packPath(pack)).text();
    const again = formatPack(JSON.parse(text), layoutOf(text, pack.blankBetween));
    const same = again === text;
    if (!same) failed++;
    console.log(same ? "ok  " : "DIFF", pack.file);
  }
  process.exit(failed ? 1 : 0);
}
