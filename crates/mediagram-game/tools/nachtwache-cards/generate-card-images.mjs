// usage: bun --env-file=<file with FLUX_API_KEY> generate-card-images.mjs <jobs.json> <out-dir> [--floor 1000] [--only <regex of ids>] [--dry-run]
//        bun generate-card-images.mjs --self-check
//
// Makes one picture per job with the Flux1 AI API (docs: https://flux1.ai/api/docs/llms.txt) and saves it as
// <out-dir>/<id>.<ext>. The jobs file:
//   { "defaults": { "model", "aspect_ratio", "resolution", "style" },
//     "styles":   { "<name>": "<how every picture of that style looks>" },
//     "jobs":     [ { "id", "scene", "style"?, "model"?, "aspect_ratio"?, "resolution"?, "version"?, "refs"?: ["<image file>"] } ] }
// `defaults` may hold any job field, `refs` too.
// A job's prompt is its scene followed by its style's text. `refs` are reference pictures, read relative to the jobs file.
//
// Money: before every submission the balance is read and the job's price taken from the live catalogue and set aside.
// A job that would leave less than the floor is not sent, and the run ends there. Requests still on their way count
// against the floor, so a run may stop a few pictures early; a rerun makes the rest. The floor holds exactly only while
// nothing else spends on the account (the web app draws on the same credits).
// <out-dir>/manifest.json is the record of paid requests: it keeps every job's Idempotency-Key, so a rerun never pays
// twice for the same request and only makes what is missing or was changed. Never delete it, and run one copy at a
// time per out-dir (two would overwrite each other's record). A failed request that was not refunded is asked again,
// never sent again. Changing a style text or a reference picture changes every job that uses it: all are paid again.
// To have a picture made again from the same words, remove its entry from manifest.json.
import assert from "node:assert/strict";
import { createHash, randomUUID } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, extname, join, resolve } from "node:path";
import { parseArgs } from "node:util";

const BASE = "https://flux1.ai/api/v1", IN_FLIGHT = 6, POLL_MS = 2500, GIVE_UP_MS = 15 * 60e3;   // the account may hold 10 queued at once
const sleep = ms => new Promise(r => setTimeout(r, ms));

/** Credits one request costs, from its model's entry in the live catalogue (`GET /models`). */
export function priceOf(model, body) {
  const p = model.pricing, extra = (p.extra_image_credits ?? 0) * Math.max(0, (body.images?.length ?? 0) - 1);
  if (p.type === "fixed") return p.credits + extra;
  if (p.type !== "resolution") throw new Error(`${model.id}: no price per picture (${p.type})`);
  if (!body.resolution) return Math.min(...Object.values(p.credits)) + extra;   // an omitted resolution is the cheapest tier
  const tier = Object.keys(p.credits).find(k => k.toLowerCase() === body.resolution.toLowerCase());
  if (!tier) throw new Error(`${model.id}: no resolution ${body.resolution}`);
  return p.credits[tier] + extra;
}

/** Whether a request may be sent: paying for it must not take the balance under the floor. */
export const affordable = (balance, price, floor) => balance - price >= floor;

/** The request body of a job: its model's fields, the prompt from scene and style, reference files as data URIs. */
export function bodyOf(job, { defaults = {}, styles = {} }, baseDir) {
  const j = { ...defaults, ...job }, style = j.style ? styles[j.style] : "";
  if (j.style && !style) throw new Error(`${job.id}: no style "${j.style}"`);
  const body = { model: j.model, prompt: [j.scene, style].filter(Boolean).join("\n\n") };
  for (const k of ["aspect_ratio", "resolution", "version"]) if (j[k]) body[k] = j[k];
  if (j.refs?.length) body.images = j.refs.map(f => {
    const ext = extname(f).slice(1).toLowerCase();
    return `data:image/${ext === "jpg" ? "jpeg" : ext};base64,${readFileSync(resolve(baseDir, f)).toString("base64")}`; });
  return body;
}

function selfCheck() {
  const byTier = { id: "m", pricing: { type: "resolution", credits: { "1K": 10, "2K": 14 }, extra_image_credits: 1 } };
  assert.equal(priceOf({ pricing: { type: "fixed", credits: 12 } }, { images: ["a", "b"] }), 12);
  assert.equal(priceOf(byTier, { resolution: "2k" }), 14);
  assert.equal(priceOf(byTier, {}), 10);
  assert.equal(priceOf(byTier, { resolution: "1K", images: ["a", "b", "c"] }), 12);
  assert.throws(() => priceOf(byTier, { resolution: "8K" }));
  assert.throws(() => priceOf({ id: "v", pricing: { type: "per_second" } }, {}));
  assert.equal(affordable(1010, 10, 1000), true);    // lands exactly on the floor
  assert.equal(affordable(1009, 10, 1000), false);
  assert.equal(affordable(500, 3, 1000), false);
  assert.equal(bodyOf({ id: "a", scene: "a lake" }, { defaults: { model: "m", style: "s" }, styles: { s: "painted" } }, ".").prompt, "a lake\n\npainted");
  assert.throws(() => bodyOf({ id: "a", scene: "x", style: "none" }, {}, "."));
  console.log("self-check ok");
}

async function main(args) {
  const { values: opt, positionals: [jobsFile, out, ...rest] } = parseArgs({ args, allowPositionals: true,   // strict: an unknown flag is an error
    options: { floor: { type: "string", default: "1000" }, only: { type: "string" }, "dry-run": { type: "boolean" } } });
  const key = process.env.FLUX_API_KEY, floor = +opt.floor, dry = opt["dry-run"];
  if (!key) throw new Error("FLUX_API_KEY is not set");
  if (!jobsFile || !out || rest.length || !/^\d+$/.test(opt.floor)) throw new Error("usage: generate-card-images.mjs <jobs.json> <out-dir> [--floor 1000] [--only <regex of ids>] [--dry-run]");
  const spec = JSON.parse(readFileSync(jobsFile, "utf8")), manifestFile = join(out, "manifest.json");
  if (opt.only) { const only = new RegExp(opt.only); spec.jobs = spec.jobs.filter(j => only.test(j.id)); }
  mkdirSync(out, { recursive: true });
  const manifest = existsSync(manifestFile) ? JSON.parse(readFileSync(manifestFile, "utf8")) : {};
  const save = () => { if (dry) return; writeFileSync(manifestFile + ".tmp", JSON.stringify(manifest, null, 1)); renameSync(manifestFile + ".tmp", manifestFile); };

  // One call; waits and repeats on a rate limit, a server fault or a lost connection. A repeat of a POST carries the same
  // key and body, so it cannot pay twice.
  const api = async (path, init = {}) => {
    for (let t = 0; ; t++) {
      const res = await fetch(BASE + path, { ...init, headers: { Authorization: `Bearer ${key}`, ...init.headers } }).catch(e => t < 6 ? { status: 599, headers: new Headers() } : Promise.reject(e));
      if ((res.status === 429 || res.status >= 500) && t < 6) { await sleep((+res.headers.get("retry-after") || 3 * (t + 1)) * 1000); continue; }
      const json = await res.json().catch(() => ({}));
      if (!res.ok) throw new Error(`${path}: ${res.status} ${json.error?.code}: ${json.error?.message} ${JSON.stringify(json.error?.issues ?? "")}`);
      return json;
    }
  };

  // Waits for a generation, saves its picture, records what it cost.
  const finish = async (id, entry) => {
    let gen;
    for (const t0 = Date.now(); ; await sleep(POLL_MS)) {
      gen = await api(`/generations/${entry.gen}`);
      if (gen.status !== "queued") break;
      if (Date.now() - t0 > GIVE_UP_MS) return console.log(`${id}: still queued after 15 min, run again later (${entry.gen})`);
    }
    Object.assign(entry, { status: gen.status, credits: gen.credits, refunded: gen.credits_refunded });
    if (gen.status === "succeeded") {
      const url = gen.output.images[0].url, file = id + (extname(new URL(url).pathname) || ".png");
      const picture = await fetch(url);   // results expire on their side after 30 days
      if (!picture.ok) throw new Error(`download ${picture.status}, run again (${entry.gen})`);
      writeFileSync(join(out, file), Buffer.from(await picture.arrayBuffer()));
      Object.assign(entry, { file, url });
    } else entry.error = gen.error?.message;
    save();
    console.log(`${id}: ${gen.status}${entry.error ? ` (${entry.error}, refunded: ${gen.credits_refunded})` : ""}, ${gen.credits} credits`);
  };

  const models = Object.fromEntries((await api("/models")).data.map(m => [m.id, m]));
  let balance = (await api("/credits")).credits, pending = 0, stopped = false, fault = false, next = 0;
  console.log(`balance ${balance}, floor ${floor}, ${spec.jobs.length} jobs`);
  // One of a few workers that each take the next job, send it and wait for its picture: the service needs about 20 s
  // to accept a request, so one at a time is slow.
  const worker = async () => {
    while (!stopped && next < spec.jobs.length) {
      const job = spec.jobs[next++], body = bodyOf(job, spec, dirname(jobsFile)), hash = createHash("sha256").update(JSON.stringify(body)).digest("hex");
      let entry = manifest[job.id];
      if (entry?.hash === hash && entry.status === "succeeded" && entry.file && existsSync(join(out, entry.file))) continue;
      // a changed request, a rejected one or a refunded failure is a new generation and gets a new key
      if (entry?.hash !== hash || entry.status === "rejected" || (entry.status === "failed" && (entry.refunded || !entry.credits))) entry = manifest[job.id] = { hash, key: `${job.id}-${randomUUID()}` };
      if (!entry.gen) {
        if (!models[body.model]) throw new Error(`${job.id}: no model ${body.model}`);
        const price = priceOf(models[body.model], body), onAccount = (await api("/credits")).credits;
        // From here to the reservation nothing waits, so two workers can never spend the same credits. The account's
        // number, less what our requests on their way may still take, lowers ours when anything else has spent.
        balance = Math.min(balance, onAccount - pending);
        if (stopped) return;
        if (!affordable(balance, price, floor)) { console.log(`STOP at ${job.id}: balance ${balance}, it costs ${price}, the floor is ${floor}`); stopped = true; return; }
        balance -= price; pending += price;
        if (dry) { console.log(`${job.id}: would cost ${price} (${body.model})`); continue; }
        save();   // the key is on disk before the request leaves
        const gen = await api("/generations", { method: "POST", headers: { "Content-Type": "application/json", "Idempotency-Key": entry.key }, body: JSON.stringify(body) });
        pending -= price;
        Object.assign(entry, { gen: gen.id, status: gen.status, credits: gen.credits, model: body.model });
        save();
        if (gen.credits > price) { balance -= gen.credits - price; stopped = true; console.log(`STOP: ${job.id} was charged ${gen.credits}, the catalogue said ${price}`); }
      }
      if (!dry) await finish(job.id, entry).catch(e => console.log(`${job.id}: ${e.message}`));
    }
  };
  await Promise.all(Array.from({ length: IN_FLIGHT }, () => worker().catch(e => { stopped = fault = true; console.error(e.message); })));
  const done = spec.jobs.filter(j => manifest[j.id]?.status === "succeeded" && manifest[j.id].file).length;
  console.log(`${done} of ${spec.jobs.length} pictures in ${out}; balance ${(await api("/credits")).credits}${stopped ? "; stopped early" : ""}`);
  if (fault) process.exitCode = 1;
}

if (import.meta.main) {
  if (process.argv[2] === "--self-check") selfCheck();
  else main(process.argv.slice(2)).catch(e => { console.error(e.message); process.exit(1); });
}
