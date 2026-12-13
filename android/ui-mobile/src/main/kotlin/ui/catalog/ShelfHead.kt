package ui.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp

/**
 * A reference page's own head — the web's `heading()` (`shelf-view.js`) as
 * `.shelf-head` sets it (`catalog.css`), less its title: how much is there in
 * small tracked capitals flush right, and a rule under it. Latest, Genres, a
 * genre, a person, a list and a course open with this.
 *
 * The title is left out on purpose. Every page drawing this sits under the
 * pushed bar, which already names it ([ui.chrome.LibraryScaffold]), and the
 * same name again in display type took a tablet's first fifth before any
 * plate; the web has no such bar, so it keeps its title. [start] sits where
 * the title stood — Latest's jump pills — and [leading] goes above the line,
 * a person's portrait, which the web prepends to the same header.
 *
 * Not [designsystem.PageHead]: that is a department's opener, a name in
 * huge capitals.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ShelfHead(
    sub: String?,
    modifier: Modifier = Modifier,
    leading: (@Composable () -> Unit)? = null,
    start: (@Composable () -> Unit)? = null,
) {
    Column(modifier = modifier.fillMaxWidth().padding(bottom = 16.dp)) {
        leading?.let {
            it()
            Spacer(Modifier.height(16.dp))
        }
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            start?.invoke()
            sub?.let {
                Text(
                    text = it.uppercase(),
                    style = MaterialTheme.typography.labelSmall.copy(letterSpacing = 0.24.em),
                    color = MaterialTheme.colorScheme.outline,
                    modifier = Modifier.align(Alignment.CenterVertically),
                )
            }
        }
        HorizontalDivider(modifier = Modifier.padding(top = 16.dp), thickness = 1.dp, color = MaterialTheme.colorScheme.outlineVariant)
    }
}

/** A part of such a page — "Movies", "Series", "Films" — the web's `.shelf-sub` (`catalog.css`), as a full-width item of the page's grid. */
internal fun LazyGridScope.shelfSub(label: String) {
    item(key = "heading-$label", span = { GridItemSpan(maxLineSpan) }) {
        Text(
            text = label,
            style = MaterialTheme.typography.headlineSmall.copy(fontWeight = FontWeight.SemiBold, fontSize = 24.sp, lineHeight = 1.2.em),
            modifier = Modifier.padding(top = 24.dp, bottom = 4.dp).semantics { heading() },
        )
    }
}
