package ui.tv.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalContext
import designsystem.Spacing
import kotlinx.coroutines.delay
import model.FunstationSoundTest
import model.NO_ANSWER_AFTER_MILLIS
import model.SoundTestUi
import model.soundTestUi
import ui.tv.TvTextRow
import ui.tv.catalog.TvQuietLine
import kotlin.random.Random

/**
 * The sound test, started here: the box follows Android's sound through PipeWire to the HDMI
 * sink while this app plays its tone, then the person says whether the TV made a sound.
 * [soundTestUi] decides what shows; this keeps what it cannot — the test this page asked for,
 * whether a status has carried it yet (so the helper clearing a finished test reads as done, not
 * as silence), and the last round whose tone was played, since every status in `play` asks again.
 * Run stays on the page, faint while a test runs, so the remote always has somewhere to be.
 */
@Composable
internal fun TvSoundTestBlock(test: FunstationSoundTest?, checkedAt: Long) {
    val context = LocalContext.current
    var myId by remember { mutableStateOf<String?>(null) }
    var sentAt by remember { mutableStateOf<Long?>(null) }
    var seenMine by remember { mutableStateOf(false) }
    var playedRound by remember { mutableIntStateOf(0) }
    var answeredAt by remember { mutableStateOf<Long?>(null) }
    // Only the no-answer rule reads the clock, so it is read once, just after that rule's deadline.
    var now by remember { mutableLongStateOf(0L) }
    LaunchedEffect(sentAt) {
        if (sentAt == null) return@LaunchedEffect
        delay(NO_ANSWER_AFTER_MILLIS + 1)
        now = System.currentTimeMillis()
    }
    val ui = soundTestUi(myId, test, sentAt, now, seenMine)
    // SideEffects, not LaunchedEffects: they run with the very composition that saw the status, so a
    // `play` or our id followed at once by the next phase is never skipped.
    SideEffect {
        if (myId != null && test?.id == myId) seenMine = true
        if (ui is SoundTestUi.PlayTone && ui.round > playedRound) {
            playedRound = ui.round
            playTestTone()
        }
    }
    val answerUnanswered = rememberUnanswered(answeredAt, checkedAt)

    val run = remember { FocusRequester() }
    val yes = remember { FocusRequester() }
    val asking = ui == SoundTestUi.AskHeard
    var answersFocused by remember { mutableStateOf(false) }
    // The answers take the remote when they appear; once the question is over they stay, faint,
    // until the remote is back on Run — a focused row that vanished would leave it on nothing.
    LaunchedEffect(asking) {
        if (asking) yes.requestFocus() else if (answersFocused) run.requestFocus()
    }
    val start = {
        val id = Random.nextLong().toULong().toString(36)
        myId = id
        seenMine = false
        playedRound = 0
        answeredAt = null
        sentAt = writeFunstationRequest(context, "sound-test", id)
    }
    val answer: (Boolean) -> Unit = { heard ->
        myId?.let { answeredAt = writeFunstationRequest(context, if (heard) "heard-yes" else "heard-no", it) }
    }

    Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        TvInfoBlock(heading = "Sound test", rows = emptyList())
        when (ui) {
            SoundTestUi.Idle -> Unit
            SoundTestUi.Checking -> TvQuietLine("Checking the box…")
            is SoundTestUi.PlayTone -> TvQuietLine("Playing a tone on the TV…")
            SoundTestUi.AskHeard -> TvQuietLine("Did the TV play a tone?")
            is SoundTestUi.Done -> TvQuietLine(ui.verdict)
            SoundTestUi.NoAnswer -> TvQuietLine(BOX_NOT_ANSWERING)
        }
        if (answerUnanswered && ui != SoundTestUi.NoAnswer) TvQuietLine(BOX_NOT_ANSWERING)
        if (asking || answersFocused) {
            Column(Modifier.onFocusChanged { answersFocused = it.hasFocus }) {
                TvTextRow(text = "Yes, I heard it", onClick = { answer(true) }, modifier = Modifier.fillMaxWidth(), focusRequester = yes, enabled = asking)
                TvTextRow(text = "No sound", onClick = { answer(false) }, modifier = Modifier.fillMaxWidth(), enabled = asking)
            }
        }
        TvTextRow(
            text = "Run the sound test",
            onClick = start,
            // Full width like every stop on the page, or Down from the line above skips it.
            modifier = Modifier.fillMaxWidth(),
            focusRequester = run,
            enabled = ui == SoundTestUi.Idle || ui == SoundTestUi.NoAnswer || ui is SoundTestUi.Done,
        )
    }
}
