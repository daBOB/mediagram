package com.mediagram.controller

import org.junit.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class BoardInkTest {
    private fun line(
        color: Int,
        width: Int,
        vararg points: Int,
    ) = DrawOp.Line(color, width, points.toList())

    private fun stroke(
        color: Int,
        width: Int,
        vararg points: Int,
    ) = Stroke(color, width, points.toList())

    @Test
    fun lineThenMoreIsOneStroke() {
        val m = InkModel()
        m.apply(line(1, 2, 1, 2))
        m.apply(DrawOp.More(listOf(3, 4)))
        assertEquals(listOf(stroke(1, 2, 1, 2, 3, 4)), m.strokes)
    }

    @Test
    fun undoDropsTheLastStroke() {
        val m = InkModel()
        m.apply(line(0, 0, 1, 1))
        m.apply(line(1, 0, 2, 2))
        m.apply(DrawOp.Undo)
        assertEquals(listOf(stroke(0, 0, 1, 1)), m.strokes)
    }

    @Test
    fun clearEmpties() {
        val m = InkModel()
        m.apply(line(0, 0, 1, 1))
        m.apply(DrawOp.Clear)
        assertEquals(emptyList(), m.strokes)
    }

    @Test
    fun moreAfterUndoDoesNothing() {
        val m = InkModel()
        m.apply(line(0, 0, 1, 1))
        m.apply(line(1, 0, 2, 2))
        m.apply(DrawOp.Undo)
        m.apply(DrawOp.More(listOf(9, 9)))
        assertEquals(listOf(stroke(0, 0, 1, 1)), m.strokes)
        val empty = InkModel()
        empty.apply(DrawOp.More(listOf(9, 9)))
        assertEquals(emptyList(), empty.strokes)
    }

    @Test
    fun aNewTurnTakesTheBoxDrawing() {
        val m = InkModel()
        assertTrue(m.show(1, listOf(line(2, 1, 5, 5), DrawOp.More(listOf(6, 6))), resync = false))
        assertEquals(1, m.turn)
        assertEquals(listOf(stroke(2, 1, 5, 5, 6, 6)), m.strokes)
    }

    @Test
    fun theSameTurnKeepsWhatThisBoardDrew() {
        val m = InkModel()
        m.show(1, emptyList(), resync = false)
        m.apply(line(0, 0, 1, 1))
        assertFalse(m.show(1, listOf(line(4, 2, 8, 8)), resync = false))
        assertEquals(listOf(stroke(0, 0, 1, 1)), m.strokes)
    }

    @Test
    fun resyncTakesTheBoxDrawing() {
        val m = InkModel()
        m.show(1, emptyList(), resync = false)
        m.apply(line(0, 0, 1, 1))
        assertTrue(m.show(1, listOf(line(4, 2, 8, 8)), resync = true))
        assertEquals(listOf(stroke(4, 2, 8, 8)), m.strokes)
        m.apply(DrawOp.More(listOf(9, 9))) // a resynced stroke may still be continued by the box's own ops
        assertEquals(1, m.strokes.size)
    }

    @Test
    fun theEpochMovesOnReplaceUndoAndClearButNotOnOwnStrokes() {
        val m = InkModel()
        val e0 = m.epoch
        m.show(1, emptyList(), resync = false)
        val e1 = m.epoch
        assertTrue(e1 > e0)
        m.apply(line(0, 0, 1, 1))
        m.apply(DrawOp.More(listOf(2, 2)))
        assertEquals(e1, m.epoch)
        m.apply(DrawOp.Undo)
        assertTrue(m.epoch > e1)
        val e2 = m.epoch
        m.apply(DrawOp.Clear)
        assertTrue(m.epoch > e2)
    }
}
