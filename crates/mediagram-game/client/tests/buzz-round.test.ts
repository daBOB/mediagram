// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { seatNote } from "../src/ui/buzz-round";

test("each seat says where its player stands on the picture", () => {
  expect((["waiting", "passed", "out", "answering", "right"] as const).map(seatNote)).toEqual(["", "passt", "raus", "antwortet", "richtig!"]);
});
