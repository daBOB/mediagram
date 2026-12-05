package playback

import kotlin.math.abs
import kotlin.math.log10
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class DialogueMixTest {
    private fun weights(channels: Int) = assertNotNull(dialogueWeights(channels, 1f, 0.5f))

    @Test
    fun centreToneSitsThreeDecibelsAboveTheStandardMix() {
        val rows = weights(6)
        assertEquals(1f, rows[0][2])
        assertEquals(1f, rows[1][2])
        val decibels = 20 * log10(1.0 / 0.70710677)
        assertTrue(abs(decibels - 3.01) < 0.01, "centre gain was $decibels dB")
    }

    @Test
    fun surroundsFoldInAtHalf() {
        val rows = weights(6)
        assertEquals(0.5f, rows[0][4])
        assertEquals(0f, rows[0][5])
        assertEquals(0.5f, rows[1][5])
        assertEquals(0f, rows[1][4])
    }

    @Test
    fun lfeIsLeftOut() {
        val rows = weights(6)
        assertEquals(0f, rows[0][3])
        assertEquals(0f, rows[1][3])
    }

    @Test
    fun sevenOneSidesFoldInAtTheSurroundWeight() {
        val rows = weights(8)
        assertEquals(0.5f, rows[0][6])
        assertEquals(0.5f, rows[1][7])
    }

    @Test
    fun otherLayoutsGetNoWeights() {
        for (channels in listOf(1, 2, 3, 4, 5, 7)) {
            assertNull(dialogueWeights(channels, 1f, 0.5f), "$channels channels")
        }
    }
}
