package ui.tv.settings

import model.CheckState
import model.CheckState.BROKEN
import model.CheckState.FIXING
import model.CheckState.NEEDS_YOU
import model.CheckState.OK
import model.CheckState.SKIPPED
import model.CheckState.UNKNOWN
import model.FunstationCheck
import model.FunstationStatus
import org.junit.Test
import ui.common.settings.IndexStatus
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** Troubleshooting's line in the Settings index: the worst check, the held dot unless something is wrong, and the box's silence over both. */
class TvTroubleshootingIndexStatusTest {
    private val now = System.currentTimeMillis()

    private fun status(vararg states: CheckState, checkedAt: Long = now / 1000) =
        FunstationStatus(
            checkedAt = checkedAt,
            checks = states.mapIndexed { i, state -> FunstationCheck(IDS[i], state, "summary of ${IDS[i]}", emptyList(), null) },
            history = emptyList(),
            soundTest = null,
        )

    @Test
    fun anUnknownTvSoundStillHoldsTheDot() =
        assertEquals(IndexStatus("summary of android-sound", held = true), troubleshootingStatus(status(OK, OK, UNKNOWN), now))

    @Test
    fun aSkippedWifiStillHoldsTheDot() =
        assertEquals(IndexStatus("summary of android-sound", held = true), troubleshootingStatus(status(OK, SKIPPED, UNKNOWN), now))

    @Test
    fun theWorstCheckLeadsAndAnythingWrongDropsTheDot() {
        assertEquals(IndexStatus("summary of wifi", held = false), troubleshootingStatus(status(OK, BROKEN, UNKNOWN), now))
        assertEquals(IndexStatus("summary of tv-sound", held = false), troubleshootingStatus(status(BROKEN, OK, NEEDS_YOU), now))
        assertEquals(IndexStatus("summary of android-sound", held = false), troubleshootingStatus(status(FIXING, OK, OK), now))
    }

    @Test
    fun aSilentBoxSaysSinceWhenWithoutTheDot() {
        val line = troubleshootingStatus(status(OK, OK, OK, checkedAt = now / 1000 - 20 * 60), now)
        assertTrue(line.text.startsWith("The box hasn't reported since "), line.text)
        assertFalse(line.held)
    }

    @Test
    fun beforeTheClockHasSettledAnOldStatusIsNotCalledSilent() =
        assertEquals(
            IndexStatus("summary of android-sound", held = true),
            troubleshootingStatus(status(OK, OK, OK, checkedAt = now / 1000 - 20 * 60), nowMillis = 0),
        )

    private companion object {
        val IDS = listOf("android-sound", "wifi", "tv-sound")
    }
}
