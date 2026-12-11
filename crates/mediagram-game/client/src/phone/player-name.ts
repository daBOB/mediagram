// A player's name: asked once at joining and remembered, by the controller apps for good. A phone
// that has a name and a seat never sees the join screen again, so the lobby lets it be changed.

import type { Connection } from "../net";
import { memory } from "./app-bridge";

export const NAME_KEY = "spieltisch.name";
/** As long as the join screen's field allows. */
export const NAME_MAX = 16;

/**
 * Remembers `typed` as the seated player's name and tells the box: a hello with the seat's token
 * carries the name, and the box takes it over. False, and nothing happens, for an empty name or the one
 * the player already has.
 */
export function rename(
  typed: string,
  current: string,
  conn: Pick<Connection, "rehello">,
  store: Pick<typeof memory, "set"> = memory,
): boolean {
  const name = typed.trim().slice(0, NAME_MAX);
  if (!name || name === current) return false;
  store.set(NAME_KEY, name);
  conn.rehello();
  return true;
}
