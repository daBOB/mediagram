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

test("a turned page is as long as the window that is visible", async () => {
  // a phone browser's toolbar never retracts over a page that cannot scroll: `vh` would reach under it and
  // hide the right end of the frame, where the answer keys are
  const css = await Bun.file(new URL("../src/phone/phone-frame.css", import.meta.url)).text();
  const turned = css.slice(css.indexOf(".phone.framed.sideways {")).split("}")[0];
  expect(turned).toMatch(/width:\s*100dvh/);
  expect(turned.indexOf("100dvh")).toBeGreaterThan(turned.indexOf("width: 100vh"));
});

test("on a turned page the frame keeps clear of the cutout on the window's own sides", async () => {
  // the frame lies a quarter turn on: its left (the grip) is the window's top, its top the window's right
  const css = await Bun.file(new URL("../src/phone/phone-frame.css", import.meta.url)).text();
  const turned = css.slice(css.indexOf(".phone.framed.sideways .frame {")).split("}")[0];
  const order = ["right", "bottom", "left", "top"].map((side) => turned.indexOf(`safe-area-inset-${side}`));
  expect(order.every((at) => at > 0)).toBe(true);
  expect([...order].sort((a, b) => a - b)).toEqual(order);
});
