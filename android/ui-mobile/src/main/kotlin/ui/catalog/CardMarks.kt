package ui.catalog

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.mediagram.android.core.designsystem.R
import designsystem.Spacing

/**
 * The mark of a title this device holds in full, so it plays with Telegram
 * out of reach: an arrow down onto a line, the sign for a finished download,
 * in a small disc. It sits on a poster's top-left corner ([PosterArt], across
 * from the watched tick), or inline in a row that has no poster. It replaced
 * the word "offline", which read as "can't play now" (user, 2026-12-13); the
 * web draws the same mark (`set-badge.js`'s `offlineBadge`). A screen reader
 * hears [HELD_LABEL]. Callers place it only when their own `held` is true.
 */
@Composable
internal fun HeldMark(modifier: Modifier = Modifier) {
    Box(
        modifier = modifier.size(HELD_MARK_SIZE).background(MaterialTheme.colorScheme.surface.copy(alpha = 0.8f), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            painter = painterResource(R.drawable.core_designsystem_ic_held),
            contentDescription = HELD_LABEL,
            tint = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.size(14.dp),
        )
    }
}

/** What a screen reader says for [HeldMark], and what tests look for. */
internal const val HELD_LABEL = "Downloaded"

/** The size of the watched tick on the poster's other corner. */
private val HELD_MARK_SIZE = 20.dp

/** A small tag on a card or a row — "2 versions" on a film held more than once. */
@Composable
internal fun CardBadge(
    text: String,
    modifier: Modifier = Modifier,
) {
    Text(
        text = text,
        style = MaterialTheme.typography.labelSmall,
        color = MaterialTheme.colorScheme.onSecondaryContainer,
        textAlign = TextAlign.Center,
        modifier = modifier
            .background(MaterialTheme.colorScheme.secondaryContainer, RoundedCornerShape(BADGE_RADIUS))
            .padding(horizontal = Spacing.small, vertical = Spacing.extraSmall),
    )
}

private val BADGE_RADIUS = 4.dp
