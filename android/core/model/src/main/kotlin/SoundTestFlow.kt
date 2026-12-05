package model

/** What the sound-test screen shows, derived from the helper's status and this screen's own request. */
sealed interface SoundTestUi {
    data object Idle : SoundTestUi

    data object Checking : SoundTestUi

    /** The app plays its tone now; [round] is 2 after the box resent the TV its audio signal. */
    data class PlayTone(val round: Int) : SoundTestUi

    data object AskHeard : SoundTestUi

    data class Done(val verdict: String) : SoundTestUi

    data object NoAnswer : SoundTestUi
}

/** How long a request to the funstation doctor waits for a status before the page says the box isn't answering. */
const val NO_ANSWER_AFTER_MILLIS = 10_000L

/**
 * [myId] is the id of the test this screen asked for and [sentAtMillis] when it
 * wrote the request; null before the person starts one. A test with another id
 * belongs to someone else's screen and is ignored. The helper may go from `play`
 * straight to `heard?` or `done`, so `measuring` at any time just means Checking.
 * The caller latches [seenMine] once a status carrying [myId] has arrived: the
 * 10-second no-answer rule only applies until then.
 */
fun soundTestUi(
    myId: String?,
    test: FunstationSoundTest?,
    sentAtMillis: Long?,
    nowMillis: Long,
    seenMine: Boolean = false,
): SoundTestUi {
    if (sentAtMillis == null) return SoundTestUi.Idle
    if (test == null || test.id != myId) {
        // Once a status has carried our test, its later absence is the helper
        // clearing a finished test, not silence from the box.
        if (seenMine && test == null) return SoundTestUi.Idle
        return if (nowMillis - sentAtMillis > NO_ANSWER_AFTER_MILLIS) SoundTestUi.NoAnswer else SoundTestUi.Checking
    }
    return when (test.phase) {
        "play" -> SoundTestUi.PlayTone(if (test.retried) 2 else 1)
        "heard?" -> SoundTestUi.AskHeard
        "done" -> SoundTestUi.Done(test.verdict ?: "The sound test has finished.")
        else -> SoundTestUi.Checking
    }
}
