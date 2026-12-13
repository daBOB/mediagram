/**
 * Play on TV on a title page: a pill beside Play or Resume that offers the
 * title to the TV from the point Play would start at. It is greyed, with the
 * reason, while Telegram is out of reach, as the player's button is.
 */

import { el } from "../dom.js";
import { inTogether, onTogether, togetherNow, UNREACHABLE } from "../together-now.js";
import { profileId } from "../watch-state.js";
import { householdId } from "../household.js";
import { CAST_WORDS } from "../together/cast-words.js";
import { askTv } from "./cast-ask.js";
import { openRemote } from "./cast-remote.js";

/** Why Play on TV can't be pressed now, or `null` when it can. Only a TV of this device's household is asked. */
export function castReason() {
  if (householdId() === null) return CAST_WORDS.joinFirst;
  if (inTogether()) return CAST_WORDS.leaveFirst;
  const { available, reason } = togetherNow();
  return available ? null : reason ?? UNREACHABLE;
}

/** Greys `button` with its reason, or enables it. */
export function grey(button) {
  const reason = castReason();
  button.disabled = reason !== null;
  button.title = reason ?? "";
  if (reason) button.setAttribute("aria-label", `${CAST_WORDS.playOnTv}: ${reason}`);
  else button.removeAttribute("aria-label");
}

/** Greys `button` now and on every change, until the returned function is called. */
export function greyWhileUnavailable(button) {
  const draw = () => grey(button);
  draw();
  return onTogether(draw);
}

/** The listener of the pill drawn last: a page is drawn again before the next one is shown. */
let stopFollowing = null;

/**
 * @param {string} setId the title to cast
 * @param {number} pos the second to start from
 * @returns {HTMLElement} the pill, with its reason beside it while greyed
 */
export function castPill(setId, pos) {
  const button = el("button", "pill pill-line", CAST_WORDS.playOnTv);
  button.type = "button";
  // The reason is also said beside the pill: a disabled button takes no focus and touch has no hover.
  const why = el("span", "cast-why");
  const draw = () => { grey(button); why.textContent = button.getAttribute("aria-label") ?? ""; };
  stopFollowing?.();
  draw();
  stopFollowing = onTogether(draw);
  button.addEventListener("click", async () => {
    const live = await askTv({ set: setId, playing: true, pos, rate: 1 }, profileId());
    if (live) openRemote(live);
  });
  const offer = el("span", "cast-offer");
  offer.append(button, why);
  return offer;
}
