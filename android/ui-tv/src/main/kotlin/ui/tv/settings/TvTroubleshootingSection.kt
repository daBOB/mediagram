package ui.tv.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalContext
import androidx.tv.material3.MaterialTheme
import androidx.tv.material3.Text
import designsystem.LocalCatalogueTones
import designsystem.Spacing
import designsystem.TvType
import model.CheckState
import model.FunstationCheck
import model.FunstationFix
import model.FunstationStatus
import model.isStale
import ui.common.settings.IndexStatus
import ui.tv.TvTextRow
import ui.tv.catalog.TvQuietLine
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

/**
 * Settings › Troubleshooting, on a funstation: each of the doctor's checks in its own words with
 * the button for its fix, the sound test, and what the box fixed on its own. Every summary is a
 * stop for the remote, the first [entryFocusRequester]'s, so entering always lands on a line and
 * the remote can step down a page longer than the screen. Every stop is full width: the remote's
 * search weighs how far a stop's centre sits to the side, so a short button between two
 * full-width lines lost to the line below it and Down skipped it.
 *
 * [nowMillis] is the hub's [rememberStaleClock], shared with the index line, so both call the
 * box silent at the same moment.
 */
@Composable
internal fun TvTroubleshootingSection(
    status: FunstationStatus,
    nowMillis: Long,
    focusInContent: Boolean,
    entryFocusRequester: FocusRequester,
) {
    val context = LocalContext.current
    LaunchedEffect(focusInContent) { if (focusInContent) entryFocusRequester.requestFocus() }
    var fixSentAt by remember { mutableStateOf<Long?>(null) }
    val fixUnanswered = rememberUnanswered(fixSentAt, status.checkedAt)

    Column(verticalArrangement = Arrangement.spacedBy(Spacing.large)) {
        if (status.silentAt(nowMillis)) Text(silentSince(status), style = TvType.bodyMedium, color = MaterialTheme.colorScheme.error)
        Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
            status.checks.forEachIndexed { i, check ->
                TvCheckLine(check, if (i == 0) Modifier.focusRequester(entryFocusRequester) else Modifier) {
                    fixSentAt = writeFunstationRequest(context, "fix-${check.id}")
                }
            }
            if (fixUnanswered) TvQuietLine(BOX_NOT_ANSWERING)
        }
        TvSoundTestBlock(status.soundTest, status.checkedAt)
        if (status.history.isNotEmpty()) {
            val today = LocalDate.now()
            TvInfoBlock(
                heading = "What the box fixed on its own",
                rows = status.history.map { stamp(it.at, today) to historyLine(it) },
                focusable = true,
            )
        }
    }
}

/** What was wrong and what the box did, and that it didn't help when the helper knows it didn't. */
private fun historyLine(fix: FunstationFix) = "${fix.what} — ${fix.did}" + if (fix.worked == false) " — it didn't help" else ""

/** One check: its summary, the helper's details under it, and its fix's button. */
@Composable
private fun TvCheckLine(
    check: FunstationCheck,
    modifier: Modifier,
    onFix: () -> Unit,
) {
    // The helper drops the label while the fix runs; the row stays, faint, as TvTextRow's own
    // rows do, so a remote resting on it is never left on nothing.
    var label by remember(check.id) { mutableStateOf(check.fix) }
    SideEffect { if (check.fix != null) label = check.fix }
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.extraSmall)) {
        TvInfoBlock(heading = check.summary, rows = emptyList(), modifier = modifier, focusable = true)
        for (line in check.details) Text(line, style = TvType.bodySmall, color = LocalCatalogueTones.current.quiet)
        (check.fix ?: label)?.let { TvTextRow(text = it, onClick = onFix, modifier = Modifier.fillMaxWidth(), enabled = check.fix != null) }
    }
}

/**
 * The index line: the worst check's summary, held unless a check is broken, being fixed or
 * needs someone — unknown is neutral, as tv-sound is until someone runs the sound test. A silent
 * box says since when instead, never held: an old "all good" is not news.
 */
internal fun troubleshootingStatus(status: FunstationStatus, nowMillis: Long): IndexStatus {
    if (status.silentAt(nowMillis)) return IndexStatus(silentSince(status))
    val worst = status.checks.maxBy { severity(it.state) }
    return IndexStatus(worst.summary, held = status.checks.none { severity(it.state) > 0 })
}

/** Whether the box has gone quiet, by [rememberStaleClock]'s [nowMillis] — never while it still reads 0. */
private fun FunstationStatus.silentAt(nowMillis: Long) = nowMillis > 0 && isStale(nowMillis / 1000)

private fun silentSince(status: FunstationStatus) = "The box hasn't reported since ${Clock.format(zoned(status.checkedAt))}"

private fun severity(state: CheckState): Int =
    when (state) {
        CheckState.NEEDS_YOU -> 3
        CheckState.BROKEN -> 2
        CheckState.FIXING -> 1
        CheckState.OK, CheckState.SKIPPED, CheckState.UNKNOWN -> 0
    }

private val Clock = DateTimeFormatter.ofPattern("HH:mm", Locale.ENGLISH)
private val DayAndClock = DateTimeFormatter.ofPattern("d MMM, HH:mm", Locale.ENGLISH)

private fun zoned(seconds: Long) = Instant.ofEpochSecond(seconds).atZone(ZoneId.systemDefault())

/** A history entry's time: the clock alone today, the day too before that. */
private fun stamp(seconds: Long, today: LocalDate): String {
    val at = zoned(seconds)
    return (if (at.toLocalDate() == today) Clock else DayAndClock).format(at)
}
