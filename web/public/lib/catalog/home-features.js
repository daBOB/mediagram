/**
 * The three features under the cover: each one title, set like a magazine's
 * feature opener — its backdrop, a department label, the title in the
 * display face and its tagline as the standfirst.
 *
 * The label names the rule that chose the title (`editorial-picks.js`), so a
 * card never claims more than the library knows: "Trending on TMDB" is
 * TMDB's figure, not a claim about this household.
 */

import { el } from "../dom.js";
import { genresOf } from "./genres.js";
import { artworkUrl } from "./plate.js";
import { href } from "../address.js";

const FEATURE_LABELS = {
  editor: "Editor’s choice",
  staff: "Best-rated in the library",
  trending: "Trending on TMDB",
  new: "New in the library",
};

/** Letters in the longest word that still fits a feature card at full size. */
const LONG_WORD = 9;

/** Where a featured title opens: a film's page, or its show's. */
function featureHref(set) {
  return set.kind === "ep" && set.show
    ? href({ page: "show", section: "series", name: set.show, folders: [] })
    : href({ page: "film", setId: set.setId });
}

/** @param {import("./editorial-picks.js").Feature[]} features */
export function featureStrip(features) {
  const strip = el("section", "features reveal");
  strip.setAttribute("aria-label", "Features");
  for (const feature of features) strip.append(featureCard(feature));
  return strip;
}

function featureCard({ kind, set }) {
  const series = set.kind === "ep" && set.show;
  const title = series ? set.show : (set.title ?? set.setId);
  const card = el("a", `feature feature-${kind}`);
  card.href = featureHref(set);

  const art = set.backdrop ?? set.poster;
  if (art) {
    const image = el("img", set.backdrop ? "feature-image" : "feature-image poster-crop");
    image.src = artworkUrl(art);
    image.alt = "";
    image.loading = "lazy";
    image.decoding = "async";
    card.append(image);
  }
  card.append(el("span", "feature-scrim"));

  const copy = el("span", "feature-copy");
  copy.append(el("span", "eyebrow feature-eyebrow", FEATURE_LABELS[kind])); // deslop-ignore 10: names the fact that chose the title
  // A word longer than the card is wide at full size is set smaller rather than broken mid-word.
  const longWord = Math.max(...String(title).split(/\s+/).map((word) => word.length)) > LONG_WORD;
  copy.append(el("span", longWord ? "feature-title long" : "feature-title", title));
  copy.append(el("span", "feature-rule"));
  const deck = set.tagline ?? genresOf(set).slice(0, 3).join(", ");
  if (deck) copy.append(el("span", "feature-deck", deck));
  card.append(copy);
  return card;
}
