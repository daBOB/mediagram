import { expect, test } from "bun:test";
import { DelayStats } from "../src/tv/spielwiese/pad-delay";

test("median_and_p95_of_known_samples", () => {
  const d = new DelayStats();
  for (let i = 1; i <= 100; i++) d.add(i);
  // p95 is nearest-rank: the 95th of 100 sorted samples
  expect(d.summary()).toEqual({ n: 100, median: 50.5, p95: 95 });
});

test("keeps_the_last_200", () => {
  const d = new DelayStats();
  for (let i = 1; i <= 250; i++) d.add(i);
  expect(d.summary().n).toBe(200);
  expect(d.summary().median).toBe(150.5);
});
