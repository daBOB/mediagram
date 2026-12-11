// Run with `bun test shelf-one-line` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { gameInOneLine } from "../src/ui/shelf-games";

test("a game in one line is the first sentence of what the shelf says about it", () => {
  expect(gameInOneLine("kritzelei")).toBe("Einer zeichnet mit dem Finger auf dem Tablet, der Fernseher zeigt jeden Strich live.");
  expect(gameInOneLine("preisfrage")).toBe("Seltsame Produkte aus dem Netz: Wer schätzt den Preis am genauesten?");
  expect(gameInOneLine("eulenspiegel")).toBe("Ein Wort oder ein Spruch, wörtlich gemalt.");
});
