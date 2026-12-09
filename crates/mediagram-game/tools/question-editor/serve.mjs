// The question editor: edits the bundled packs in crates/mediagram-game/questions
// and shows how often the Spieltisch host has used (drawn) each question.
// Usage: bun crates/mediagram-game/tools/question-editor/serve.mjs
//   SPIELTISCH_URL  the host whose /question-history is shown (default http://192.168.0.44:8080)
//   PORT            the editor's own port on localhost (default 8791)
// Listens on localhost only: it writes into the repository.
import { rename } from "node:fs/promises";
import { join } from "node:path";
import { PACKS, packPath, IMAGE_DIR } from "./packs.mjs";
import { formatPack, layoutOf } from "./pack-format.mjs";

const HOST = process.env.SPIELTISCH_URL ?? "http://192.168.0.44:8080";
const PORT = Number(process.env.PORT ?? 8791);
const REPO = join(import.meta.dir, "../../../..");
// The tests that hold the packs to the games' rules; fakten and Sag's doch einfach have none.
const CHECKS = ["general::", "letztes_wort_config::", "spruchreif::", "gleich_und_gleich::", "der_reihe_nach::", "eulenspiegel::", "im_bilde::"];

const json = (body, status = 200) => Response.json(body, { status });
const hashOf = (text) => Bun.hash(text).toString(16);

// Packs whose file is missing (one not committed yet, in a fresh clone) are left out.
async function readPacks() {
  const present = [];
  for (const pack of PACKS) {
    const file = Bun.file(packPath(pack));
    if (!(await file.exists())) continue;
    const text = await file.text();
    present.push({ ...pack, entries: JSON.parse(text), version: hashOf(text) });
  }
  return present;
}

// One save at a time, so two quick saves cannot both pass the version check.
let saving = Promise.resolve();

// Saves one pack unless its file changed since the page loaded it (another
// session adding questions, say), so nobody's work is overwritten unseen.
function savePack(file, req) {
  const done = saving.then(() => writePack(file, req));
  saving = done.catch(() => {});
  return done;
}

async function writePack(file, req) {
  const pack = PACKS.find((p) => p.file === file);
  if (!pack) return json({ error: "unbekannte Datei" }, 404);
  const { entries, version } = await req.json();
  if (!Array.isArray(entries) || entries.some((e) => !e || typeof e !== "object")) {
    return json({ error: "Einträge müssen eine Liste von Objekten sein" }, 400);
  }
  const text = await Bun.file(packPath(pack)).text();
  if (hashOf(text) !== version) return json({ error: "Die Datei wurde inzwischen geändert. Bitte neu laden." }, 409);
  const next = formatPack(entries, layoutOf(text, pack.blankBetween));
  // Written beside and renamed over, so a crash mid-write never leaves half a pack.
  await Bun.write(packPath(pack) + ".tmp", next);
  await rename(packPath(pack) + ".tmp", packPath(pack));
  return json({ version: hashOf(next) });
}

// The host's history as key → { count, last }, or an error the page shows.
async function history() {
  try {
    const res = await fetch(`${HOST}/question-history`, { signal: AbortSignal.timeout(3000) });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const byKey = {};
    for (const line of (await res.text()).split("\n")) {
      let entry;
      // A line cut short (the box lost power mid-append) is skipped, not fatal.
      try { entry = JSON.parse(line); } catch { continue; }
      const { asked, unix_ms } = entry;
      if (typeof asked !== "string") continue;
      const seen = (byKey[asked] ??= { count: 0, last: 0 });
      seen.count++;
      seen.last = Math.max(seen.last, unix_ms ?? 0);
    }
    return json({ host: HOST, byKey });
  } catch (e) {
    return json({ host: HOST, error: String(e.message ?? e) });
  }
}

async function check() {
  const proc = Bun.spawn(["cargo", "test", "-p", "mediagram-game", "--lib", "--", ...CHECKS], { cwd: REPO, stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
  const lines = (err + out).split("\n").filter((l) => !/^\s*(Compiling|Blocking|Running|Finished|Downloaded)/.test(l));
  return json({ ok: code === 0, output: lines.slice(-60).join("\n") });
}

const page = (name, type) => new Response(Bun.file(join(import.meta.dir, name)), { headers: { "content-type": type } });

Bun.serve({
  hostname: "127.0.0.1",
  port: PORT,
  async fetch(req) {
    // Only pages from this editor itself: another site (or a DNS-rebinding one) could otherwise write the packs.
    if (![`127.0.0.1:${PORT}`, `localhost:${PORT}`].includes(req.headers.get("host"))) return new Response("Forbidden", { status: 403 });
    const { pathname } = new URL(req.url);
    try {
      if (pathname === "/") return page("index.html", "text/html; charset=utf-8");
      if (["/editor.js", "/entry-form.js", "/set-form.js", "/preview.js"].includes(pathname)) return page(pathname.slice(1), "text/javascript; charset=utf-8");
      if (pathname === "/api/packs" && req.method === "GET") return json(await readPacks());
      if (pathname.startsWith("/api/packs/") && req.method === "PUT") return await savePack(decodeURIComponent(pathname.slice(11)), req);
      if (pathname === "/api/history") return await history();
      // A picture by its bare file name, so no path can leave the folder.
      const picture = pathname.match(/^\/fragen\/([\w.-]+\.(webp|jpg|png))$/);
      if (picture) return new Response(Bun.file(join(IMAGE_DIR, picture[1])));
      if (pathname === "/api/check" && req.method === "POST") return await check();
      return new Response("Not found", { status: 404 });
    } catch (e) {
      return json({ error: String(e.message ?? e) }, 500);
    }
  },
});
console.log(`Fragen-Redaktion: http://localhost:${PORT}/  (Verlauf von ${HOST})`);
