package ui.tv.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.tv.material3.MaterialTheme
import androidx.tv.material3.Text
import com.mediagram.android.core.designsystem.R
import designsystem.LocalCatalogueTones
import designsystem.Spacing
import designsystem.StatusDot
import designsystem.TvType
import designsystem.TvType.Eyebrow
import designsystem.tvSp
import ui.common.settings.IndexStatus
import ui.common.settings.SettingsSection
import ui.tv.TvIndexRow

/** The index pane's own width on a television — narrower than the phone's 320dp EXPANDED pane; there is no wordmark or tally competing with it here. */
internal val TvSettingsIndexWidth = 260.dp

private val IconOf =
    mapOf(
        SettingsSection.TELEGRAM to R.drawable.core_designsystem_ic_settings_telegram,
        SettingsSection.STORAGE to R.drawable.core_designsystem_ic_settings_storage,
        SettingsSection.APPEARANCE to R.drawable.core_designsystem_ic_settings_appearance,
        SettingsSection.PROFILES to R.drawable.core_designsystem_ic_settings_profile,
        SettingsSection.SYSTEM to R.drawable.core_designsystem_ic_settings_system,
        SettingsSection.TROUBLESHOOTING to R.drawable.core_designsystem_ic_settings_troubleshooting,
    )

/**
 * Settings' left pane on a television: the SETTINGS eyebrow and a row for
 * each section with a status — the phone index's own content
 * (`ui.settings.SettingsIndex`), without its wordmark or back arrow (the
 * remote's own Back already does that job) or the library tally
 * (unreadable at three metres, the same reason the web hides it on a
 * narrow window).
 *
 * A row gaining focus — the remote moving along the column — only calls
 * [onFocusSection]: the section shown beside it follows, but nothing is
 * entered yet. Pressing the row (Right or OK) calls [onEnterSection] too,
 * which is what actually steps the remote into that section's own first
 * control.
 */
@Composable
internal fun TvSettingsIndex(
    selected: SettingsSection,
    statuses: Map<SettingsSection, IndexStatus>,
    rowRequesters: Map<SettingsSection, FocusRequester>,
    onFocusSection: (SettingsSection) -> Unit,
    onEnterSection: (SettingsSection) -> Unit,
    modifier: Modifier = Modifier,
) {
    val tones = LocalCatalogueTones.current
    Column(
        modifier =
            modifier
                .background(tones.sidebar)
                .padding(horizontal = Spacing.medium, vertical = Spacing.extraLarge)
                .selectableGroup(),
    ) {
        Text(
            text = "SETTINGS",
            style = Eyebrow,
            color = tones.quiet,
            modifier = Modifier.padding(start = Spacing.small, bottom = Spacing.large),
        )
        for (section in SettingsSection.entries.filter { it in statuses }) {
            // The mockup's own "apart" gap: System reads as its own group,
            // away from the account/device questions above it, and the
            // funstation's Troubleshooting, about the box, apart again.
            if (section == SettingsSection.SYSTEM || section == SettingsSection.TROUBLESHOOTING) Spacer(Modifier.height(Spacing.medium))
            TvSettingsIndexRow(
                section = section,
                selected = section == selected,
                status = statuses[section],
                icon = painterResource(IconOf.getValue(section)),
                focusRequester = rowRequesters.getValue(section),
                onFocusSection = onFocusSection,
                onEnterSection = onEnterSection,
            )
        }
    }
}

@Composable
private fun TvSettingsIndexRow(
    section: SettingsSection,
    selected: Boolean,
    status: IndexStatus?,
    icon: Painter,
    focusRequester: FocusRequester,
    onFocusSection: (SettingsSection) -> Unit,
    onEnterSection: (SettingsSection) -> Unit,
) {
    TvIndexRow(
        icon = icon,
        label = section.title,
        selected = selected,
        focusRequester = focusRequester,
        onSelect = { onEnterSection(section) },
        minHeight = 56.dp,
        labelStyle = TvType.titleSmall,
        status = status?.let { { TvSettingsIndexStatus(it) } },
        onFocusChanged = { state -> if (state.isFocused) onFocusSection(section) },
    )
}

/** [IndexStatus]'s own line under a settings row — the held dot, then its words. */
@Composable
private fun TvSettingsIndexStatus(status: IndexStatus) {
    val tones = LocalCatalogueTones.current
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Spacing.extraSmall),
        modifier = Modifier.padding(top = 2.dp),
    ) {
        if (status.held) {
            StatusDot(MaterialTheme.colorScheme.tertiary)
        }
        Text(
            text = status.text,
            style = TvType.bodySmall.copy(fontSize = 12.tvSp),
            color = tones.quiet,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
