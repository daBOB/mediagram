import { expect, test } from "bun:test";
import { fraction, isUpright, padHold } from "../src/phone/landscape";

test("a window taller than wide is upright", () => {
  expect(isUpright(375, 667)).toBe(true);
  expect(isUpright(667, 375)).toBe(false);
});

test("a touch on a turned page maps to the frame: it reads in the element's own directions", () => {
  // the box the window reports for an element whose own width runs down the window
  const box = { left: 50, top: 200, right: 150, bottom: 500, width: 100, height: 300 };
  expect(fraction(150, 200, box, true)).toEqual([0, 0]);
  expect(fraction(50, 500, box, true)).toEqual([1, 1]);
  expect(fraction(125, 275, box, true)).toEqual([0.25, 0.25]);
});

test("a touch inside an element that is not turned reads as it always did", () => {
  const box = { left: 50, top: 200, right: 150, bottom: 500, width: 100, height: 300 };
  expect(fraction(75, 275, box, false)).toEqual([0.25, 0.25]);
});

test("only the two motion pads held like a remote keep the phone upright", () => {
  const pad = (kind: "stick" | "aim" | "throw" | "wheel") => ({ kind: "pad" as const, pad: kind, calibrate: false, title: "" });
  expect(padHold(pad("aim"))).toBe("upright");
  expect(padHold(pad("throw"))).toBe("upright");
  expect(padHold(pad("stick"))).toBe("sideways");
  expect(padHold(pad("wheel"))).toBe("sideways");
  expect(padHold({ kind: "wait", title: "", text: null })).toBe("none");
  expect(padHold(null)).toBe("none");
});
