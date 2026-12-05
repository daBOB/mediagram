// usage: bun export-board-from-prototype.mjs
// Opens the Lebensberg prototype in the headless browser, shoots it from the comparison cameras ("before") and
// saves its geometry as a GLB for the Blender build. Everything lands in ~/.cache/lebensweg-board (out of git).
import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import { basename, join, resolve } from "node:path";

const HERE = import.meta.dir;
const PROTOTYPE = resolve(HERE, "../../../../plans/261112-0055-lebensweg");
const OUT = `${process.env.HOME}/.cache/lebensweg-board`;
const BROWSE = `${process.env.HOME}/.claude/skills/gstack/browse/dist/browse`;
const PORT = 8744;
const SHOT_DIR = "/tmp/lebensweg-board-shots"; // the browser only writes screenshots under /tmp or its own start folder
const BOARD = "lebensberg.glb";

// Eye and target of every shot in the prototype's coordinates (y up); the Blender build renders from the same places.
// Worked out in the page from what each shot is of: the mountain turns with every change of the board's length, and
// cameras kept by hand then look past their subject. `cam`: from p, `far` along u, `across` to its left, `up` above p.
const SHOTS = `(() => { const W = DBG.W, T = DBG.THREE, f = W.fields, by = l => f.find(x => x.label === l).p, B = W.V.bounds, r = v => +v.toFixed(2);
  const out = p => new T.Vector3(p.x, 0, p.z).normalize(), left = u => new T.Vector3(-u.z, 0, u.x);
  const cam = (p, u, far, across, up, at) => ({ eye: p.clone().addScaledVector(u, far).addScaledVector(left(u), across).setY(p.y + up).toArray().map(r), at: at.toArray().map(r) });
  const start = by('Start'), stop = by('Vorruhestand?'), finish = by('Ruhestand'), down = stop.clone().sub(finish).setY(0).normalize();
  const street = f.filter(x => x.run === 'Beruf'), office = street[Math.floor(street.length / 2)].p, box = new T.Box3();
  W.scene.children.filter(o => o.name === 'waterfall').forEach(o => box.expandByObject(o)); const falls = box.getCenter(new T.Vector3()).setY(0);
  const house = W.scene.children.find(o => o.name === 'mansion').position, door = finish.clone().sub(house).setY(0).normalize(), front = left(down).z > 0 ? 1 : -1;
  return {
    overview: { eye: [0, r(B.w * 1.21), r(B.w * 1.18)], at: [0, r(B.h * .35), 0] },
    waterfall: cam(falls, out(falls), 11, -4, 5, falls.clone().setY(B.h * .45)),
    start: cam(start, out(start), 8.6, -2.2, 4.1, start.clone().addScaledVector(out(start), -.9).setY(.9)),
    district: cam(office, out(office), 10.5, 3, 4.5, office.clone().setY(office.y + .2)),
    summit: cam(stop, down, 9.1, -1.1, 7, finish.clone().setY(finish.y - .8)),   // the last decision from below: the STOP, the ramp, the house, the way round
    retirement: cam(stop, down, 5.8, 9.7 * front, 3.5, stop.clone().lerp(finish, .5)),   // the ramp from the side, the one nearer the front
    house: cam(finish, door, 5.5, 0, 2.7, house.clone().setY(finish.y + .8)) }; })()`;   // the retirement house from beyond the finish

// The street's centre lines from the page's fields, which come in play order with a fork's two branches one after the
// other: first the whole way along every fork's first branch, then each second branch from the field before its fork
// to the field after it. A point is [x, the height of the disc's foot, z].
const STREETS = `(() => { const groups = [], main = [], sides = [];
  for (const f of DBG.W.fields) { const g = groups.at(-1); g && g.branch === f.branch ? g.fields.push(f) : groups.push({ branch: f.branch, fields: [f] }); }
  for (let i = 0; i < groups.length; i++) { const first = groups[i].fields;
    if (groups[i].branch) { sides.push([main.at(-1), ...groups[++i].fields, groups[i + 1]?.fields[0]].filter(Boolean));
      if (groups[i + 1]?.branch) throw new Error('two forks back to back: the way from one second branch to the next is not laid'); }
    main.push(...first); }
  return [main, ...sides].map(line => line.map(f => [f.p.x, f.y0, f.p.z])); })()`;

// One browser command; its answer is stdout alone (notices go to stderr), and a failed command stops the export.
// Async on purpose: a blocking spawn would stop this script's own server from answering the page.
const browse = async (...args) => {
  const run = Bun.spawn([BROWSE, ...args], { stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(run.stdout).text(), new Response(run.stderr).text(), run.exited]);
  if (code !== 0) throw new Error(`browse ${args[0]}: ${err.trim() || out.trim()}`);
  return out.trim();
};
const inPage = async expression => JSON.parse((await browse("js", `JSON.stringify(${expression})`)).split("\n").at(-1));
const titleStarts = async (prefix, tries) => {
  for (let i = 0; i < tries; i++) {
    const title = (await browse("js", "document.title")).split("\n").at(-1);
    if (title.startsWith(prefix)) return title;
    if (title.startsWith("export failed")) throw new Error(title);
    await Bun.sleep(1000);
  }
  throw new Error(`the page never reached "${prefix}"`);
};

mkdirSync(OUT, { recursive: true });
mkdirSync(SHOT_DIR, { recursive: true });
const server = Bun.serve({
  port: PORT,
  hostname: "127.0.0.1",
  maxRequestBodySize: 1 << 30,
  async fetch(request) {
    const path = decodeURIComponent(new URL(request.url).pathname);
    if (request.method === "PUT") {
      if (path !== `/out/${BOARD}`) return new Response("not the board", { status: 403 });
      rmSync(join(OUT, "cameras.json"), { force: true }); // they belong to the board before: if the export stops here, the build must not find them
      await Bun.write(join(OUT, BOARD), await request.arrayBuffer());
      return new Response("saved");
    }
    const file = Bun.file(join(PROTOTYPE, basename(path))); // the prototype is one flat folder
    return (await file.exists()) ? new Response(file) : new Response("not found", { status: 404 });
  },
});

try {
  await browse("status"); // starts the daemon, so the viewport command is not lost in its start-up
  await browse("viewport", "1280x720"); // at 1920x1080 the prototype (shadows, AO, depth of field) crashes the headless browser
  await browse("console", "--clear"); // the daemon keeps the log across pages: an older load's snow line must not be read
  await browse("goto", `http://127.0.0.1:${PORT}/lebensweg-diorama-look-prototype.html?variant=A&still=1&labels=0&cam=over`);
  await titleStarts("Lebensweg · fertig", 180);
  const log = await browse("console");
  // a scan that failed to load would leave its material untagged, and the Blender build would keep it untextured
  if (log.includes("texture failed")) throw new Error("the prototype could not load all its textures: " + log.match(/texture failed.*/)[0]);
  const snow = log.match(/snow line ([\d.]+) top/);
  if (!snow) throw new Error("the prototype did not log its snow line");
  await browse("js", "document.querySelectorAll('.hud,.bar,.hint').forEach(e => e.style.display = 'none')");
  const shots = await inPage(SHOTS);
  for (const [name, { eye, at }] of Object.entries(shots)) {
    await browse("js", `DBG.shot(${JSON.stringify(eye)}, ${JSON.stringify(at)})`);
    await browse("screenshot", "--viewport", join(SHOT_DIR, `before-${name}.png`));
    copyFileSync(join(SHOT_DIR, `before-${name}.png`), join(OUT, `before-${name}.png`));
    console.log("shot", name);
  }
  const cameras = { fov: await inPage("DBG.camera.fov"), sun: await inPage("DBG.W.V.sun.toArray()"), snowLine: +snow[1], shots,
    streets: await inPage(STREETS) };
  await browse("js", await Bun.file(join(HERE, "export-board-in-page.js")).text());
  console.log(await titleStarts("export ok", 300));
  await Bun.write(join(OUT, "cameras.json"), JSON.stringify(cameras, null, 1)); // last: never new numbers beside an old board
} finally {
  server.stop(true);
}
