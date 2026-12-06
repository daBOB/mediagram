// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { bumperFace, bumperUrl, bumperVolume } from "../src/tv/kopfnuss/kopfnuss-bumper";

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
