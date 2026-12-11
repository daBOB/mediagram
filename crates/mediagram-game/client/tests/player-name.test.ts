// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { NAME_KEY, rename } from "../src/phone/player-name";

function fakes(stored: string) {
  const bag: Record<string, string | null> = { [NAME_KEY]: stored };
  let hellos = 0;
  return {
    bag,
    hellos: () => hellos,
    store: { set: (k: string, v: string | null) => void (bag[k] = v) },
    conn: {
      rehello: () => {
        hellos++;
        return true;
      },
    },
  };
}

test("a new name is remembered and sent to the box with the seat's next hello", () => {
  const f = fakes("Andre");
  expect(rename("  André ", "Andre", f.conn, f.store)).toBe(true);
  expect(f.bag[NAME_KEY]).toBe("André");
  expect(f.hellos()).toBe(1);
});

test("an empty or unchanged name changes nothing", () => {
  const f = fakes("Andre");
  expect(rename("   ", "Andre", f.conn, f.store)).toBe(false);
  expect(rename(" Andre ", "Andre", f.conn, f.store)).toBe(false);
  expect(f.bag[NAME_KEY]).toBe("Andre");
  expect(f.hellos()).toBe(0);
});

test("a name is as long as the join screen allows", () => {
  const f = fakes("Andre");
  rename("Maximilian-Alexander der Dritte", "Andre", f.conn, f.store);
  expect(f.bag[NAME_KEY]).toBe("Maximilian-Alexa");
});
