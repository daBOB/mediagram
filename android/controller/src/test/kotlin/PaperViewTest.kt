package com.mediagram.controller

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.test.assertEquals

@RunWith(RobolectricTestRunner::class)
class PaperViewTest {
    private val ops = mutableListOf<DrawOp>()
    private val paper =
        PaperView(ApplicationProvider.getApplicationContext<Context>()) { ops += it }.apply { layout(0, 0, 1600, 900) }

    @Test
    fun aFingersLineGoesOutInInkCoordinatesWhenItLifts() {
        paper.penColor = 2
        paper.penWidth = 0

        paper.down(7, 800f, 450f)
        paper.move(7, 1600f, 900f)
        paper.lift(7)

        assertEquals(listOf<DrawOp>(DrawOp.Line(2, 0, listOf(5000, 5000, 10000, 10000))), ops)
    }

    @Test
    fun aSecondFingerNeitherDrawsNorEndsTheLine() {
        paper.down(7, 0f, 0f)
        paper.down(9, 1600f, 900f)
        paper.move(9, 800f, 450f)
        paper.lift(9)
        assertEquals(emptyList(), ops)

        paper.move(7, 1600f, 0f)
        paper.lift(7)
        assertEquals(listOf<DrawOp>(DrawOp.Line(0, 1, listOf(0, 0, 10000, 0))), ops)
    }

    @Test
    fun aFingerThatSlidesOffThePaperDrawsToItsEdge() {
        paper.down(7, 800f, 450f)
        paper.move(7, 2400f, -300f)
        paper.lift(7)

        assertEquals(listOf<DrawOp>(DrawOp.Line(0, 1, listOf(5000, 5000, 10000, 0))), ops)
    }

    @Test
    fun aRedrawUnderTheFingerStartsANewLine() {
        paper.down(7, 0f, 0f)
        paper.redraw(emptyList())
        paper.move(7, 1600f, 900f)
        paper.lift(7)

        // the point from before the redraw is not sent: it would join a stroke the box no longer has
        assertEquals(listOf<DrawOp>(DrawOp.Line(0, 1, listOf(10000, 10000))), ops)
    }
}
