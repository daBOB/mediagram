// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { bumperFace, bumperUrl, bumperVolume, watchStart, watchStats } from "../src/tv/kopfnuss/kopfnuss-bumper";

const settings = { muted: false, music: 4, effects: 4, figures: "pawns" as const };

test("the film is asked for in the bumper folder", () => expect(bumperUrl("climb")).toBe("/kopfnuss-bumpers/climb.mp4"));
test("a fresh stage plays the film", () => expect(bumperFace(6200, 0, false)).toBe("film"));
test("half a second late still plays", () => expect(bumperFace(6200, 900, false)).toBe("film"));
test("a page that joins mid-bumper shows the name, not a cut-off film", () => expect(bumperFace(6200, 1500, false)).toBe("card"));
test("a film that cannot play shows the name", () => expect(bumperFace(6200, 0, true)).toBe("card"));
test("the film is as loud as the TV's effects", () => expect(bumperVolume(settings)).toEqual({ muted: false, volume: 0.5 }));
test("the loudest effects level does not ask a film for more than full volume", () =>
  expect(bumperVolume({ ...settings, effects: 10 })).toEqual({ muted: false, volume: 1 }));
test("a muted TV mutes the film", () => expect(bumperVolume({ ...settings, muted: true }).muted).toBe(true));
test("effects at zero mute the film", () => expect(bumperVolume({ ...settings, effects: 0 }).muted).toBe(true));

// A stage that ends at 5330 leaves a film 30 ms to start: after that it would run into the round.
test("a film that has not started by the time a late page would be refused gives way to the name", async () => {
  let gaveUp = false;
  watchStart({ currentTime: 0 }, 5330, 0, () => (gaveUp = true));
  await Bun.sleep(80);
  expect(gaveUp).toBe(true);
});
test("a film that is running by then is left alone", async () => {
  let gaveUp = false;
  watchStart({ currentTime: 0.2 }, 5330, 0, () => (gaveUp = true));
  await Bun.sleep(80);
  expect(gaveUp).toBe(false);
});
test("a stage that ends first takes its watch with it", async () => {
  let gaveUp = false;
  watchStart({ currentTime: 0 }, 5330, 0, () => (gaveUp = true))();
  await Bun.sleep(80);
  expect(gaveUp).toBe(false);
});

function fakeFilm(frames: { totalVideoFrames: number; droppedVideoFrames: number }) {
  const film = { firstFrame: () => {}, requestVideoFrameCallback: (cb: () => void) => (film.firstFrame = cb), getVideoPlaybackQuality: () => frames };
  return film;
}
test("the wait for the first picture is shown when the picture comes, not when the film ends", () => {
  const lines: string[] = [];
  const film = fakeFilm({ totalVideoFrames: 0, droppedVideoFrames: 0 });
  watchStats(film, "climb", (line) => lines.push(line));
  film.firstFrame();
  expect(lines).toHaveLength(1);
  expect(lines[0]).toMatch(/^climb: Start \d+ ms$/);
});
test("a film cut off by the end of its stage still leaves its frame counts", () => {
  const lines: string[] = [];
  watchStats(fakeFilm({ totalVideoFrames: 120, droppedVideoFrames: 3 }), "climb", (line) => lines.push(line))();
  expect(lines).toEqual(["climb: 120 Bilder · 3 verloren"]);
});
