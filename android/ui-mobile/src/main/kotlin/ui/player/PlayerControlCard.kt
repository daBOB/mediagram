// media3 marks its extension surface @UnstableApi and may change it in any
// minor release; see CacheProvider for why the version is pinned rather
// than floored, and why this is androidx's opt-in and not Kotlin's.
@file:androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)

package ui.player

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.roundToIntRect
import androidx.media3.common.Player
import androidx.media3.ui.compose.state.rememberPlaybackSpeedState
import androidx.media3.ui.compose.state.rememberProgressStateWithTickInterval
import designsystem.Spacing
import player.PlayerChoices
import player.READOUT_TICK_MS
import player.UpNextUiState
import player.endsLine
import player.together.TogetherUi
import ui.common.player.playerCard

/** Finds the card in a test. */
internal const val PlayerCardTag = "player-card"

/** Past this a tablet's card reads as a strip across the picture rather than a card on it. */
private val CARD_MAX_WIDTH = 720.dp

/** The card's distance from the window's sides and bottom edge. */
private val CARD_MARGIN = 12.dp

/** What the card's buttons do, to the ViewModel and to the card's own state — one bundle, so its call site hands over one thing. */
internal class PlayerCardActions(
    val onRestart: () -> Unit,
    val onPrevious: () -> Unit,
    val onNext: () -> Unit,
    val onToggleSubtitles: () -> Unit,
    val onOpenMenu: (CardMenu) -> Unit,
    val onToggleStats: () -> Unit,
    val onEpisodes: () -> Unit,
    /** Null where picture-in-picture is not offered, which leaves its button out. */
    val onEnterPip: (() -> Unit)?,
    /** Where each menu's button sits, in root coordinates — what the menu is drawn above. */
    val onAnchor: (CardMenu, IntRect) -> Unit = { _, _ -> },
    /** The focus target of [CardMenu]'s opener, or of the episodes button for null — where focus returns when what it opened closes. */
    val focusOf: (CardMenu?) -> FocusRequester = { FocusRequester() },
    /** Watch together's button: start, join or leave, whichever it says. */
    val onTogether: () -> Unit = {},
    /** Play on TV's button, after Watch together; null leaves it out. */
    val onPlayOnTv: (() -> Unit)? = null,
    /**
     * The remote's card: the picture is on a TV, not under the card — the TV
     * box's remote, and this player while a wireless display shows its
     * picture — so what only a picture on this screen has (Restart,
     * Previous, Stats, Framing, Watch together) is left out, as the web's
     * remote leaves it out.
     */
    val drivesTv: Boolean = false,
    /** Stop, where picture-in-picture sits: set only on the TV box's remote, which stops the box's player. */
    val onStop: (() -> Unit)? = null,
    /** The sound choices live in the Audio menu, so it opens even for a film with one track. */
    val soundOffered: Boolean = false,
)

/** What the card reads, beside the player itself. */
internal class PlayerCardView(
    val choices: PlayerChoices,
    val upNext: UpNextUiState,
    val statsShown: Boolean,
    /** Whether the open title has a run to list; ☰ is left out without one. */
    val hasEpisodes: Boolean,
    /** The catalogue's own runtime in whole seconds, trusted over media3's until it has one; see [endsLine]. */
    val catalogedDurationSecs: Int?,
    /** What a screen reader hears each opener report as expanded: the open menu, and whether the sidebar is out. */
    val openMenu: CardMenu? = null,
    val sidebarOpen: Boolean = false,
    /** Watch together's button, as the player decides it. */
    val together: TogetherUi = TogetherUi(),
    /** Why Play on TV is greyed, or null while it can be pressed: always null where it asks which way, as one way touches no channel. */
    val castReason: String? = null,
    /** The wireless display this player's picture is on, which Play on TV then names ([playingOn]). */
    val presentingOn: String? = null,
)

/**
 * The player's controls as one card at the bottom of the picture: where the
 * film is (row 1), how it plays (row 2, [CardToolsRow]) and what moves it
 * (row 3, [CardTransportRow]) — the web's card, filled with a flat dark tint
 * instead of its blur (see [playerCard] for why).
 *
 * Everything about the playhead is read through media3's own state holders
 * rather than carried through the ViewModel — see
 * `feature/player/build.gradle.kts` for where that line is drawn.
 *
 * Inset by the navigation bar and any side cutout, then by its own margin,
 * so a drag meant for the scrub bar never lands on a three-button
 * navigation bar. [onBounds] reports the card itself, margin excluded: the
 * subtitles lift clear of its top, and a menu stays inside its width.
 */
@Composable
internal fun PlayerControlCard(
    player: Player,
    view: PlayerCardView,
    actions: PlayerCardActions,
    onScrubbingChanged: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    onBounds: (IntRect) -> Unit = {},
) {
    val progress = rememberProgressStateWithTickInterval(player, READOUT_TICK_MS)
    // The speed playing, which the web's button says too: in watch together it
    // can be another screen's, not the one this viewer chose.
    val speed = rememberPlaybackSpeedState(player).playbackSpeed

    // Null except mid-drag, when it holds where the thumb is rather than
    // where the film is. A slider snapped back to the playhead twice a
    // second could not be dragged at all — the web solves this the same way.
    var scrubbingTo by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(scrubbingTo == null) { onScrubbingChanged(scrubbingTo != null) }

    val durationMs = progress.durationMs.coerceAtLeast(0L)
    val positionMs = scrubbingTo?.toLong() ?: progress.currentPositionMs.coerceAtLeast(0L)
    // Counted from the playhead, not the scrub thumb, which only previews where a seek would land.
    val endsLabel =
        endsLine(
            cataloguedSecs = view.catalogedDurationSecs,
            positionMs = progress.currentPositionMs,
            durationMs = progress.durationMs,
            speed = speed,
            nowMs = System.currentTimeMillis(),
        )

    Column(
        modifier =
            modifier
                .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom))
                .padding(start = CARD_MARGIN, end = CARD_MARGIN, bottom = CARD_MARGIN)
                .widthIn(max = CARD_MAX_WIDTH)
                .fillMaxWidth()
                .onGloballyPositioned { onBounds(it.boundsInRoot().roundToIntRect()) }
                .testTag(PlayerCardTag)
                .playerCard()
                .padding(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.small),
    ) {
        PlayerScrubber(
            positionMs = positionMs,
            durationMs = durationMs,
            bufferedMs = progress.bufferedPositionMs,
            endsLabel = endsLabel,
            scrubbingTo = scrubbingTo,
            onScrubbingToChange = { scrubbingTo = it },
            onSeek = player::seekTo,
        )
        CardToolsRow(
            choices = view.choices,
            speed = speed,
            actions = actions,
            openMenu = view.openMenu,
            together = view.together,
            castReason = view.castReason,
            presentingOn = view.presentingOn,
        )
        CardTransportRow(player = player, upNext = view.upNext, statsShown = view.statsShown, hasEpisodes = view.hasEpisodes, actions = actions, sidebarOpen = view.sidebarOpen)
    }
}
