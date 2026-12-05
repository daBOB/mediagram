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

private const val NO_ANSWER_AFTER_MILLIS = 10_000L

/**
 * [myId] is the id of the test this screen asked for and [sentAtMillis] when it
 * wrote the request; null before the person starts one. A test with another id
 * belongs to someone else's screen and is ignored. The helper may go from `play`
 * straight to `heard?` or `done`, so `measuring` at any time just means Checking.
 */
fun soundTestUi(
    myId: String?,
    test: FunstationSoundTest?,
    sentAtMillis: Long?,
    nowMillis: Long,
): SoundTestUi {
    if (sentAtMillis == null) return SoundTestUi.Idle
    if (test == null || test.id != myId) {
        return if (nowMillis - sentAtMillis > NO_ANSWER_AFTER_MILLIS) SoundTestUi.NoAnswer else SoundTestUi.Checking
    }
    return when (test.phase) {
        "play" -> SoundTestUi.PlayTone(if (test.retried) 2 else 1)
        "heard?" -> SoundTestUi.AskHeard
        "done" -> test.verdict?.let { SoundTestUi.Done(it) } ?: SoundTestUi.Checking
        else -> SoundTestUi.Checking
    }
}
