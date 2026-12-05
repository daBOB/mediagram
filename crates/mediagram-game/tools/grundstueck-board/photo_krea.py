"""Run a photo-pass job list (photo_jobs.py's format) through the Krea API and save each result as <out>/<id>.png,
at the exact pixel size of its reference, so it lies pixel for pixel on the board.

usage: KREA_API_KEY=... python3 -I photo_krea.py <jobs.json> <out dir> [--max-usd 15] [--only <regex>] [--dry-run]
       python3 -I photo_krea.py --self-check
(the key lives in spieltisch/.env: set -a; . .env; set +a)

Money: every job's price comes from PRICES; a run stops before the jobs it has paid for would pass --max-usd.
<out>/manifest-krea.json records each job's Krea id the moment Krea returns it, so a rerun waits for that job
instead of paying for a new one, and only makes what is missing or changed. Never delete it.
"""
import argparse
import base64
import concurrent.futures as cf
import hashlib
import io
import json
import os
import re
import sys
import threading
import time
import urllib.error
import urllib.request

API = "https://api.krea.ai"
MODELS = {"nano-banana-2": "google/nano-banana-2"}                 # our job lists' names -> Krea's endpoint names
PRICES = {"google/nano-banana-2": {"1K": .08, "2K": .12, "4K": .16}}  # USD, from Krea's API docs, 2026-11-25
lock = threading.Lock()


def body_of(job, spec, base):
    """The request body of a job: the scene and its style as the prompt, its references as data URIs."""
    j = {**spec.get("defaults", {}), **job}
    prompt = "\n\n".join(x for x in (j.get("scene"), spec.get("styles", {}).get(j.get("style"), "")) if x)
    body = {"prompt": prompt, "aspect_ratio": j["aspect_ratio"], "resolution": j["resolution"]}
    body["image_urls"] = ["data:image/jpeg;base64," + base64.b64encode(open(os.path.join(base, f), "rb").read()).decode()
                          for f in j.get("refs", [])]
    return MODELS.get(j["model"], j["model"]), body


def price(model, body):
    return PRICES[model][body["resolution"]]


def call(method, path, key, body=None):
    """One API call; waits and repeats on a rate limit (Krea then creates no job), raises on anything else."""
    for attempt in range(8):
        req = urllib.request.Request(API + path, method=method, data=json.dumps(body).encode() if body else None,
                                     headers={"Authorization": f"Bearer {key}", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(req, timeout=120) as res:
                return json.load(res)
        except urllib.error.HTTPError as e:
            if e.code == 429 or (e.code >= 500 and method == "GET"):
                time.sleep(5 * (attempt + 1))
                continue
            raise RuntimeError(f"{method} {path}: {e.code} {e.read()[:300]!r}") from None
    raise RuntimeError(f"{method} {path}: still limited after 8 tries")


def save(manifest, path):
    with lock:
        json.dump(manifest, open(path + ".tmp", "w"), indent=1)
        os.replace(path + ".tmp", path)


def run_job(job, spec, base, out, key, manifest, mpath):
    from PIL import Image
    model, body = body_of(job, spec, base)
    digest = hashlib.sha256(json.dumps([model, body], sort_keys=True).encode()).hexdigest()
    entry = manifest.get(job["id"])
    if not entry or entry["hash"] != digest or entry.get("status") in ("failed", "cancelled"):
        made = call("POST", f"/generate/image/{model}", key, body)
        with lock:                                           # another thread may be writing the manifest out
            entry = manifest[job["id"]] = {"hash": digest, "job": made["job_id"], "status": made["status"], "usd": price(model, body)}
        save(manifest, mpath)                                # the id is on disk before we wait for the picture
    while entry["status"] not in ("completed", "failed", "cancelled"):
        time.sleep(4)
        got = call("GET", f"/jobs/{entry['job']}", key)
        entry["status"] = got["status"]
        if got["status"] == "completed":
            urls = got["result"]["urls"]
            url = urls[0] if isinstance(urls[0], str) else urls[0]["url"]
            raw = urllib.request.urlopen(url, timeout=120).read()
            ref = Image.open(os.path.join(base, job.get("refs", spec["defaults"].get("refs", []))[0]))
            pic = Image.open(io.BytesIO(raw)).convert("RGB")
            entry["size"] = list(pic.size)
            if pic.size != ref.size:                         # the model's own size: back to the crop's pixels
                pic = pic.resize(ref.size, Image.LANCZOS)
            pic.save(os.path.join(out, job["id"] + ".png"))
            entry["file"] = job["id"] + ".png"
        elif got["status"] in ("failed", "cancelled"):
            entry["error"] = got.get("error")
    save(manifest, mpath)
    return job["id"], entry["status"]


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("jobs")
    ap.add_argument("out")
    ap.add_argument("--max-usd", type=float, default=15.0)
    ap.add_argument("--only")
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args(argv)
    key = os.environ.get("KREA_API_KEY")
    if not key and not a.dry_run:
        sys.exit("KREA_API_KEY is not set")
    spec, base = json.load(open(a.jobs)), os.path.dirname(os.path.abspath(a.jobs))
    jobs = [j for j in spec["jobs"] if not a.only or re.search(a.only, j["id"])]
    os.makedirs(a.out, exist_ok=True)
    mpath = os.path.join(a.out, "manifest-krea.json")
    manifest = json.load(open(mpath)) if os.path.exists(mpath) else {}
    spent = sum(e["usd"] for e in manifest.values() if e.get("status") != "failed")
    todo, plan = [], 0.0
    for j in jobs:
        e, (model, body) = manifest.get(j["id"]), body_of(j, spec, base)
        if e and e.get("file") and os.path.exists(os.path.join(a.out, e["file"])) and e["status"] == "completed":
            continue
        new = not e or e.get("status") in ("failed", "cancelled")
        if new and spent + plan + price(model, body) > a.max_usd:
            print(f"STOP before {j['id']}: ${spent + plan:.2f} spent or planned, cap ${a.max_usd:.2f}")
            break
        plan += price(model, body) if new else 0.0
        todo.append(j)
    print(f"{len(todo)} jobs to run, ${plan:.2f} new, ${spent:.2f} already in this folder")
    if a.dry_run:
        return
    with cf.ThreadPoolExecutor(3) as pool:
        for fut in cf.as_completed([pool.submit(run_job, j, spec, base, a.out, key, manifest, mpath) for j in todo]):
            try:
                print(*fut.result(), flush=True)
            except Exception as fault:
                print("FAILED:", fault, flush=True)


def self_check():
    spec = {"defaults": {"model": "nano-banana-2", "aspect_ratio": "16:9", "resolution": "2K", "style": "s"},
            "styles": {"s": "photo"}, "jobs": []}
    model, body = body_of({"id": "a", "scene": "a town"}, spec, ".")
    assert model == "google/nano-banana-2" and body["prompt"] == "a town\n\nphoto" and price(model, body) == .12
    assert body["image_urls"] == [] and body["aspect_ratio"] == "16:9"
    print("self-check ok")


if __name__ == "__main__":
    self_check() if sys.argv[1:] == ["--self-check"] else main(sys.argv[1:])
