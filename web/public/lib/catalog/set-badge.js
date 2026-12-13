/**
 * What a row or card says about a set beyond its name.
 *
 * Kept apart from either view because both need it: a film is a card and a
 * lesson is a row, and neither owns the question of whether the set will
 * play as it is.
 */

import { el } from "../dom.js";
import { playbackFor } from "../link.js";
import { playedOf, positionOf } from "../film-watch.js";
import { watchedFraction } from "../resume-point.js";

/**
 * How far into a title someone got, as a rule along its foot.
 *
 * Drawn for a plate and for a row alike: the same fact about the same title,
 * and a season where one episode is half-watched should say so whether it is
 * being shown as a picture or as a line.
 *
 * `null` for a title never started, and for one whose runtime is unknown —
 * see `watchedFraction`, which refuses to place a position it cannot measure.
 */
export function progressRule(fraction) {
  if (typeof fraction !== "number") return null;
  const rule = el("div", "watched");
  const done = el("div", "watched-at");
  done.style.width = `${Math.round(fraction * 100)}%`;
  rule.append(done);
  return rule;
}

/** The same rule, for a caller holding the set rather than the figure. */
export function progressRuleFor(set) {
  return progressRule(watchedFraction(positionOf(set)));
}

/**
 * Whether this has been watched to the end.
 *
 * A mark rather than a word: it sits in a row beside a title, and every row
 * that is not ticked would otherwise have to carry the absence of one. The
 * label is on the tooltip for anyone who cannot see a glyph.
 */
export function watchedTick(set) {
  if (!playedOf(set)) return null;
  const tick = el("span", "tick", "✓");
  tick.title = "Watched";
  tick.setAttribute("aria-label", "Watched");
  return tick;
}

/**
 * Whether this set is on the player's disk in full.
 *
 * "Offline" is about the player, not the browser: the page always needs the
 * server. What it promises is that the server needs nothing else — every byte
 * is already here, and the title plays with Telegram unreachable.
 *
 * Shown alongside the transcode badge rather than instead of it. The two are
 * not alternatives: a held Matroska still has to be converted, and the
 * conversion reads from the same cache, so it plays offline too.
 *
 * A mark, not a word: an arrow down onto a line, the sign for a finished
 * download, which a plate wears on its poster's corner (`catalog.css`). The
 * word "offline" read as "can't play now" (user, 2026-12-13). The tablet and
 * the television draw the same strokes (`core_designsystem_ic_held.xml`).
 */
export function offlineBadge(set) {
  if (set.offline !== true) return null;
  const mark = el("span", "badge held");
  mark.setAttribute("title", HELD_LABEL);
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  const strokes = document.createElementNS(SVG, "path");
  strokes.setAttribute("d", "M12 4.5v10M7.5 10l4.5 4.5 4.5-4.5M5.5 19.5h13");
  svg.append(strokes);
  mark.append(svg, el("span", "sr-only", HELD_LABEL));
  return mark;
}

/** What the downloaded mark says to a screen reader and on hover. */
export const HELD_LABEL = "Downloaded";
const SVG = "http://www.w3.org/2000/svg";

/**
 * How many copies a film held more than once offers; its page and the
 * chooser list them. Nothing for a title held once.
 */
export function versionsBadge(set) {
  return set.versions ? el("span", "badge", `${set.versions.length} versions`) : null;
}

/**
 * Whether this set will have to be converted before it plays. A film held
 * more than once is answered per copy, on its rows: one copy may play as it
 * is while another has to be converted.
 */
export function transcodeBadge(set) {
  if (set.versions) return null;
  const decision = playbackFor(set);
  if (decision.kind === "direct") return null;

  // `warn` because a shelf tag and a search tag share the badge shape, and
  // only this one is telling the viewer something might go wrong.
  const badge = el("span", "badge warn", "converted to play here");
  // The reason as a tooltip rather than as more text: a shelf of forty cards
  // each carrying "Matroska container, HEVC video" is a wall, and the reason
  // is a question a viewer asks about one card at a time. The player states
  // it in full once the title is open.
  badge.title = decision.reason;
  return badge;
}
