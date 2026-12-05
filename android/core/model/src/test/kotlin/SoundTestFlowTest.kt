package model

import kotlin.test.Test
import kotlin.test.assertEquals

class SoundTestFlowTest {
    private fun test(
        phase: String,
        id: String = "me",
        retried: Boolean = false,
    ) = FunstationSoundTest(id, phase, null, null, null, retried, if (phase == "done") "All good" else null)

    @Test
    fun playsOncePerRound() {
        assertEquals(SoundTestUi.PlayTone(1), soundTestUi("me", test("play"), 0, 1000))
        assertEquals(SoundTestUi.PlayTone(2), soundTestUi("me", test("play", retried = true), 0, 1000))
    }

    @Test
    fun asksAfterTheBoxPassed() {
        assertEquals(SoundTestUi.AskHeard, soundTestUi("me", test("heard?"), 0, 1000))
    }

    @Test
    fun doneCarriesTheVerdict() {
        assertEquals(SoundTestUi.Done("All good"), soundTestUi("me", test("done"), 0, 1000))
    }

    @Test
    fun measuringAnyTimeIsChecking() {
        assertEquals(SoundTestUi.Checking, soundTestUi("me", test("measuring"), 0, 60_000))
        assertEquals(SoundTestUi.Checking, soundTestUi("me", test("measuring", retried = true), 0, 1000))
    }

    @Test
    fun noAnswerAfterTenSeconds() {
        assertEquals(SoundTestUi.NoAnswer, soundTestUi("me", null, 0, 10_001))
        assertEquals(SoundTestUi.Checking, soundTestUi("me", null, 0, 9_000))
    }

    @Test
    fun ignoresSomeoneElsesTest() {
        assertEquals(SoundTestUi.Checking, soundTestUi("me", test("play", id = "other"), 0, 5_000))
        assertEquals(SoundTestUi.NoAnswer, soundTestUi("me", test("play", id = "other"), 0, 10_001))
    }

    @Test
    fun idleWithoutARequest() {
        assertEquals(SoundTestUi.Idle, soundTestUi(null, null, null, 1000))
        assertEquals(SoundTestUi.Idle, soundTestUi("me", null, null, 1000))
    }

    @Test
    fun aFinishedTestThatTheHelperClearedIsIdleNotNoAnswer() {
        assertEquals(SoundTestUi.Idle, soundTestUi("me", null, 0, 600_000, seenMine = true))
    }

    @Test
    fun neverAnsweredStillGivesNoAnswer() {
        assertEquals(SoundTestUi.NoAnswer, soundTestUi("me", null, 0, 10_001, seenMine = false))
    }

    @Test
    fun doneWithoutAVerdictStillEnds() {
        val t = FunstationSoundTest("me", "done", null, null, null, false, null)
        assertEquals(SoundTestUi.Done("The sound test has finished."), soundTestUi("me", t, 0, 1000))
    }
}
