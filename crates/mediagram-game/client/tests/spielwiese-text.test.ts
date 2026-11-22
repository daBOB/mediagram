import { expect, test } from "bun:test";
import { countdownText, minigameName, resultLine } from "../src/tv/spielwiese/spielwiese-text";

test("minigame names are German display names", () => {
  expect(minigameName("wiesenlauf")).toBe("Wiesenlauf");
  expect(minigameName("kraehenschreck")).toBe("Krähenschreck");
  expect(minigameName("hufeisen")).toBe("Hufeisen");
  expect(minigameName("seifenkiste")).toBe("Seifenkiste");
});

test("result line pluralises points", () => {
  expect(resultLine(1, 3)).toBe("+3 Punkte");
  expect(resultLine(2, 1)).toBe("+1 Punkt");
  expect(resultLine(3, 0)).toBe("+0 Punkte");
});

test("countdown counts whole seconds up to the start", () => {
  expect(countdownText(10_000, 7_000)).toBe("3");
  expect(countdownText(10_000, 8_001)).toBe("2");
  expect(countdownText(10_000, 9_999)).toBe("1");
  expect(countdownText(10_000, 10_000)).toBeNull();
});
