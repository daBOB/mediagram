package ui.player

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.unit.roundToIntRect
import designsystem.Spacing
import model.together.CastWords
import player.PlayerChoices
import player.speedLabel
import player.together.TogetherUi
import player.together.description
import player.together.words

/**
 * The card's middle row: what changes how the title plays, never where it is.
 *
 * CC turns regular subtitles on and off in one press, and is disabled rather
 * than hidden for a title without a regular track, so the row does not shift
 * from one title to the next; ▾ beside it opens the languages and the style,
 * and stays open to a forced-only title, whose lines still take a size.
 * Speed names the speed playing, which in watch together can be another
 * screen's while its menu still marks this viewer's choice, as on the web;
 * Framing names the current choice. Audio is left out for a single
 * track, which is a label, not a choice. Watch together and Play on TV end
 * the tools, as on the web: each says what it does, and greyed out tells a
 * screen reader why ([together], [castReason]). While a wireless display
 * shows the picture, Play on TV names that display instead ([presentingOn]).
 * The tools stand at the left and picture-in-picture at the right end, as
 * volume and fullscreen do on the web; on the TV box's remote
 * ([PlayerCardActions.onStop]) Stop stands there instead.
 *
 * The tools wrap rather than squeeze: on a 360dp phone a row of 48dp targets
 * does not fit one line. [openMenu] is what a screen reader hears as each
 * opener being expanded or collapsed.
 */
@Composable
internal fun CardToolsRow(
    choices: PlayerChoices,
    speed: Float,
    actions: PlayerCardActions,
    openMenu: CardMenu? = null,
    together: TogetherUi = TogetherUi(),
    castReason: String? = null,
    presentingOn: String? = null,
) {
    fun expanded(vararg menus: CardMenu) = if (openMenu in menus) "Expanded" else "Collapsed"
    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        FlowRow(
            modifier = Modifier.weight(1f),
            horizontalArrangement = Arrangement.spacedBy(Spacing.small),
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            // On the remote CC opens the list, as the web remote's does: which track "on" means is the viewer's to say.
            val ccOpens = actions.drivesTv
            GlyphButton(
                glyph = "CC",
                description = "Subtitles",
                enabled = choices.ccVisible,
                onClick = if (ccOpens) ({ actions.onOpenMenu(CardMenu.Subtitles) }) else actions.onToggleSubtitles,
                dimmed = !choices.subtitlesOn,
                modifier = if (ccOpens) actions.openerFor(CardMenu.Subtitles) else Modifier,
                state = if (ccOpens) expanded(CardMenu.Subtitles) else if (choices.subtitlesOn) "On" else "Off",
            )
            if (!ccOpens) {
                GlyphButton(
                    glyph = "▾",
                    description = "Subtitle options",
                    enabled = choices.ccVisible || choices.subtitleStyleVisible,
                    onClick = { actions.onOpenMenu(CardMenu.Subtitles) },
                    modifier = actions.openerFor(CardMenu.Subtitles),
                    state = expanded(CardMenu.Subtitles, CardMenu.SubtitleStyle),
                )
            }
            LabelButton(
                label = speedLabel(speed),
                description = "Speed",
                onClick = { actions.onOpenMenu(CardMenu.Speed) },
                modifier = actions.openerFor(CardMenu.Speed),
                state = expanded(CardMenu.Speed),
            )
            if (choices.audioOptions.isNotEmpty() || actions.soundOffered) {
                LabelButton(
                    label = "Audio",
                    description = "Audio",
                    onClick = { actions.onOpenMenu(CardMenu.Audio) },
                    modifier = actions.openerFor(CardMenu.Audio),
                    state = expanded(CardMenu.Audio),
                )
            }
            if (!actions.drivesTv) {
                if (choices.framingOffered) {
                    LabelButton(
                        label = choices.framing.label,
                        description = "Framing",
                        onClick = { actions.onOpenMenu(CardMenu.Framing) },
                        modifier = actions.openerFor(CardMenu.Framing),
                        state = expanded(CardMenu.Framing),
                    )
                }
                LabelButton(
                    label = together.button.words,
                    description = together.description,
                    onClick = actions.onTogether,
                    enabled = together.enabled,
                )
            }
            actions.onPlayOnTv?.let { press ->
                val words = presentingOn?.let(::playingOn) ?: CastWords.PLAY_ON_TV
                LabelButton(
                    label = words,
                    description = listOfNotNull(words, castReason).joinToString(", "),
                    onClick = press,
                    enabled = castReason == null,
                )
            }
        }
        actions.onStop?.let { stop -> LabelButton(label = CastWords.STOP, description = CastWords.STOP, onClick = stop) }
        actions.onEnterPip?.let { enter ->
            GlyphButton(glyph = "⧉", description = "Picture in picture", enabled = true, onClick = enter)
        }
    }
}

/**
 * What an opener reports about itself: where its button sits, in root
 * coordinates, so the menu can be drawn directly above it, and the focus
 * target the menu hands focus back to when it closes.
 */
private fun PlayerCardActions.openerFor(menu: CardMenu): Modifier =
    Modifier
        .onGloballyPositioned { onAnchor(menu, it.boundsInRoot().roundToIntRect()) }
        .focusRequester(focusOf(menu))
