package ui.tv.catalog

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import androidx.tv.material3.Icon
import androidx.tv.material3.MaterialTheme
import androidx.tv.material3.Text
import com.mediagram.android.core.designsystem.R
import designsystem.Spacing
import designsystem.TvType

/** The progress rule's own tag, so a test can tell it apart from the tick. */
internal const val TvPlateProgressTag = "tv-plate-progress"

/** The rule's filled part, so a test can measure it against the track. */
internal const val TvPlateProgressFillTag = "tv-plate-progress-fill"

/** The watched tick's own tag, for the same reason [TvPlateProgressTag] carries one. */
internal const val TvPlateWatchedTickTag = "tv-plate-watched-tick"

/** The downloaded mark's own tag, so a test can find it without leaning on its description alone. */
internal const val TvHeldMarkTag = "tv-held-mark"

/**
 * The progress rule along the foot of a plate, and under the line a fetch
 * run counts on above the shelves. Not tv-material's own — it
 * ships no progress indicator — so this is the plain fractional-width box
 * that stands in for one, drawn in the catalogue's one accent. [modifier]
 * carries the `align` the caller's `BoxWithConstraints` scope alone can
 * grant — a scoped modifier only resolves inside the scope that produced it,
 * not in a composable split out from it.
 */
@Composable
internal fun TvProgressRule(
    fraction: Float,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier.testTag(TvPlateProgressTag).fillMaxWidth().height(ProgressHeight).background(MaterialTheme.colorScheme.borderVariant),
    ) {
        Box(
            modifier =
                Modifier
                    .testTag(TvPlateProgressFillTag)
                    .fillMaxHeight()
                    .fillMaxWidth(fraction = fraction.coerceIn(0f, 1f))
                    .background(MaterialTheme.colorScheme.primary),
        )
    }
}

/**
 * The tick a finished title draws — see [TvPlate]'s own note on why it is
 * a mark of its own rather than a full progress rule. Ported from the
 * phone plate's own mark, in the same corner. [modifier] carries `align` for
 * the same reason [TvProgressRule]'s does.
 */
@Composable
internal fun TvWatchedTick(modifier: Modifier = Modifier) {
    Box(
        modifier =
            modifier
                .testTag(TvPlateWatchedTickTag)
                .padding(Spacing.small)
                .size(TickSize)
                .background(MaterialTheme.colorScheme.primary, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        Text(text = "✓", style = TvType.bodySmall, color = MaterialTheme.colorScheme.onPrimary)
    }
}

private val TickSize = 28.dp
private val ProgressHeight = 4.dp

/**
 * The phone's [ui.catalog.HeldMark] at television size: a title this device
 * holds in full, which plays with Telegram out of reach, marked by an arrow
 * down onto a line in a small disc, as the web marks it too. It replaced the
 * word "offline", which read as "can't play now" (user, 2026-12-13). The
 * television plays through the same cache the phone does, so a film watched
 * through here is held here too. Callers place it only when their own `held`
 * is true, as the phone's do. A screen reader hears "Downloaded".
 */
@Composable
internal fun TvHeldMark(modifier: Modifier = Modifier) {
    Box(
        modifier =
            modifier
                .testTag(TvHeldMarkTag)
                .size(TickSize)
                .background(MaterialTheme.colorScheme.surface.copy(alpha = 0.8f), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            painter = painterResource(R.drawable.core_designsystem_ic_held),
            contentDescription = "Downloaded",
            tint = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.size(18.dp),
        )
    }
}


/**
 * The foot of a row that stands for one title — a search hit, a lesson or
 * an episode in a course's list: the progress rule, then the offline
 * badge under it, the phone's order. One place, so the two lists cannot
 * come to draw them differently.
 */
@Composable
internal fun TvItemMarks(
    progress: Float?,
    held: Boolean,
) {
    progress?.let { TvProgressRule(fraction = it, modifier = Modifier.padding(top = Spacing.small)) }
    if (held) TvHeldMark(modifier = Modifier.padding(top = Spacing.small))
}
