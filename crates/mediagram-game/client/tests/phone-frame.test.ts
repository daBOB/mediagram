import { expect, test } from "bun:test";
import { gripInk, points, slots } from "../src/phone/phone-frame-parts";
import { POWER_MARKS } from "../src/ui/power-plays";

test("the grip shows three slots, filled from the bag", () => {
  expect(slots(["eiszeit", "lauffeuer"])).toEqual(["eiszeit", "lauffeuer", null]);
  expect(slots([])).toEqual([null, null, null]);
});

test("a bag never shows more than its three slots", () => {
  expect(slots(["eiszeit", "glibber", "lauffeuer", "lichtkegel"])).toHaveLength(3);
});

test("every power play has a mark for its slot", () => {
  for (const play of ["eiszeit", "glibber", "verschnuert", "lauffeuer", "lichtkegel"] as const) expect(POWER_MARKS[play]).toBeTruthy();
});

test("points read the German way", () => {
  expect(points(2400)).toBe("2.400 Punkte");
  expect(points(1)).toBe("1 Punkt");
  expect(points(0)).toBe("0 Punkte");
});

test("a light grip is written on in dark ink, a dark one in white", () => {
  expect(gripInk("#f6c731")).toBe("#1b2440");
  expect(gripInk("#2c6bed")).toBe("#ffffff");
  expect(gripInk("#ff6a3d")).toBe("#ffffff");
});
