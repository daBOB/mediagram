package com.mediagram.controller

import org.junit.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class BoardRulesTest {
    @Test
    fun onlyTheFirstTapOfAScreenGoesThrough() {
        val latch = ActLatch()
        assertTrue(latch.pass(BoardAct.Skip))
        assertFalse(latch.pass(BoardAct.Skip))
        assertFalse(latch.pass(BoardAct.Ready))
        assertFalse(latch.pass(BoardAct.Pick(null)))
    }

    @Test
    fun drawsAlwaysGoThroughAndSpendNothing() {
        val latch = ActLatch()
        assertTrue(latch.pass(BoardAct.Draw(DrawOp.Line(0, 1, listOf(1, 2)))))
        assertTrue(latch.pass(BoardAct.Draw(DrawOp.Undo)))
        assertTrue(latch.pass(BoardAct.Guessed))
        assertTrue(latch.pass(BoardAct.Draw(DrawOp.Clear)))
        assertFalse(latch.pass(BoardAct.KeepDrawing))
    }

    @Test
    fun theChoiceSurvivesTheSameTurnShownAgain() {
        val pen = PenChoice().show(3).copy(color = 2, width = 0).show(3)
        assertEquals(2, pen.color)
        assertEquals(0, pen.width)
    }

    @Test
    fun aNewTurnStartsWithBlackAndMedium() {
        val pen = PenChoice().show(3).copy(color = 2, width = 0).show(4)
        assertEquals(0, pen.color)
        assertEquals(1, pen.width)
    }

    @Test
    fun aRunningClockCountsDownAndNeverGoesNegative() {
        val c = NativeClock(endsAtEpochMs = 100_000.0, leftMs = 0.0, totalMs = 90_000.0)
        assertEquals(60_000.0, BoardClock.leftMs(c, nowEpochMs = 40_000.0))
        assertEquals(0.0, BoardClock.leftMs(c, nowEpochMs = 150_000.0))
    }

    @Test
    fun aPausedClockStands() {
        val c = NativeClock(endsAtEpochMs = null, leftMs = 33_000.0, totalMs = 90_000.0)
        assertEquals(33_000.0, BoardClock.leftMs(c, nowEpochMs = 1_000_000.0))
    }

    @Test
    fun labels() {
        assertEquals("1:30", BoardClock.label(90_000.0))
        assertEquals("0:05", BoardClock.label(4_001.0))
        assertEquals("0:00", BoardClock.label(0.0))
        assertEquals("0:00", BoardClock.label(-5.0))
    }

    @Test
    fun quantizeClampsToThePaper() {
        assertEquals(0 to 889, PaperStyle.quantize(-5.0, 50.0, 1000.0, 562.5))
        assertEquals(10000 to 0, PaperStyle.quantize(1000.0, 0.0, 1000.0, 562.5))
        assertEquals(5000 to 5000, PaperStyle.quantize(500.0, 281.25, 1000.0, 562.5))
        assertEquals(0 to 0, PaperStyle.quantize(Double.NaN, 5.0, 1000.0, 0.0))
    }

    @Test
    fun theEraserIsThreeTimesWider() {
        assertEquals(30.0, PaperStyle.lineWidth(color = 5, width = 1, paperWidth = 1000.0), 1e-9)
        assertEquals(10.0, PaperStyle.lineWidth(color = 0, width = 1, paperWidth = 1000.0), 1e-9)
    }

    @Test
    fun anOutOfRangeWidthIsClamped() {
        assertEquals(17.0, PaperStyle.lineWidth(color = 0, width = 9, paperWidth = 1000.0), 1e-9)
        assertEquals(5.0, PaperStyle.lineWidth(color = 0, width = -1, paperWidth = 1000.0), 1e-9)
    }

    @Test
    fun aTokenShowsTheNamesFirstCharacterWhole() {
        assertEquals("A", initial("anna"))
        assertEquals("\uD83D\uDE00", initial("\uD83D\uDE00Bo"))
        assertEquals("", initial(""))
    }

    /** The same values as client/src/ink/ink-style.ts and the iPad's PaperStyle, which pin them on their side. */
    @Test
    fun thePaperConstantsMatchThePage() {
        assertEquals(listOf("#1b1b1b", "#d8342b", "#2c6bed", "#2f9e44", "#f2a20e", "#fbf8f1"), PaperStyle.COLORS)
        assertEquals(listOf(0.005, 0.01, 0.017), PaperStyle.WIDTHS)
        assertEquals(5, PaperStyle.ERASER_INDEX)
        assertEquals(3.0, PaperStyle.ERASER_SCALE)
    }
}
