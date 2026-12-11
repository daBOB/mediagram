package com.mediagram.controller

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

@RunWith(RobolectricTestRunner::class)
class BoardModelTest {
    private val anna = BoardPlayer(1, "Anna", "#2f6fde", null)
    private val clock = NativeClock(null, 90_000.0, 90_000.0)
    private val sent = mutableListOf<BoardAct>()
    private var replaced = 0
    private val model =
        BoardModel().also {
            it.send = sent::add
            it.onInkReplaced = { replaced++ }
        }

    private fun drawing(
        turn: Int,
        ops: List<DrawOp> = emptyList(),
        resync: Boolean = false,
    ) = NativeBoardShow(NativeScreen.Drawing(turn, anna, "Hund", clock), ops, resync)

    private val line = DrawOp.Line(0, 1, listOf(1, 2, 3, 4))

    @Test
    fun aShowPutsUpTheScreenAndTheBoxDrawing() {
        model.show(drawing(2, listOf(line)))

        assertEquals(NativeScreen.Drawing(2, anna, "Hund", clock), model.screen)
        assertEquals(listOf(Stroke(0, 1, listOf(1, 2, 3, 4))), model.ink.strokes)
        assertEquals(1, replaced)
        model.hide()
        assertNull(model.screen)
    }

    @Test
    fun ownStrokesGoToThePageWithoutRedrawingThePaper() {
        model.show(drawing(2))
        replaced = 0

        model.act(BoardAct.Draw(line))
        model.act(BoardAct.Draw(DrawOp.More(listOf(5, 6))))

        assertEquals(listOf<BoardAct>(BoardAct.Draw(line), BoardAct.Draw(DrawOp.More(listOf(5, 6)))), sent)
        assertEquals(listOf(1, 2, 3, 4, 5, 6), model.ink.strokes.single().points)
        assertEquals(0, replaced)
    }

    @Test
    fun undoAndClearRedrawThePaper() {
        model.show(drawing(2, listOf(line)))
        replaced = 0

        model.act(BoardAct.Draw(DrawOp.Undo))
        model.act(BoardAct.Draw(DrawOp.Clear))

        assertEquals(2, replaced)
        assertTrue(model.ink.strokes.isEmpty())
    }

    @Test
    fun theSameTurnShownAgainKeepsThePenAndTheOwnInk() {
        model.show(drawing(2))
        model.pen = model.pen.copy(color = 3, width = 2)
        model.act(BoardAct.Draw(line))
        replaced = 0

        // who-got-it and back: the same turn, no resync
        model.show(NativeBoardShow(NativeScreen.Picking(2, anna, "Hund", clock, emptyList(), true), emptyList(), false))
        model.show(drawing(2))

        assertEquals(3, model.pen.color)
        assertEquals(1, model.ink.strokes.size)
        assertEquals(0, replaced)
        model.show(drawing(3))
        assertEquals(PenChoice(turn = 3), model.pen)
        assertTrue(model.ink.strokes.isEmpty())
    }

    @Test
    fun aKeyTapsOncePerScreen() {
        model.show(drawing(2))

        model.act(BoardAct.Guessed)
        model.act(BoardAct.Guessed)
        model.act(BoardAct.Pick(null))
        assertEquals(listOf<BoardAct>(BoardAct.Guessed), sent)

        // the next screen takes a tap again
        model.show(NativeBoardShow(NativeScreen.Picking(2, anna, "Hund", clock, emptyList(), true), emptyList(), false))
        model.act(BoardAct.KeepDrawing)
        assertEquals(listOf(BoardAct.Guessed, BoardAct.KeepDrawing), sent)
    }

    @Test
    fun thePageShowsReachTheBoardInOrderAndAnUnknownOneIsLeftOut() {
        val posted = mutableListOf<() -> Unit>()
        val bridge = BoardBridge(model) { posted += it }

        bridge.show("""{"screen":{"kind":"handover","turn":4,"drawer":{"id":1,"name":"Anna","color":"#2f6fde","avatar":null}},"ops":[],"resync":true}""")
        bridge.show("""{"screen":{"kind":"lobby","turn":1},"ops":[],"resync":false}""")
        bridge.show("no json")
        bridge.hide()

        // nothing happens on the bridge's thread
        assertNull(model.screen)
        assertEquals(2, posted.size)
        posted[0]()
        assertEquals(NativeScreen.Handover(4, anna), model.screen)
        posted[1]()
        assertNull(model.screen)
    }

    @Test
    fun theBridgeHandsThePagesBoardCallsOn() {
        val calls = mutableListOf<String>()
        val control =
            object : BoardControl {
                override fun show(json: String) {
                    calls += "show $json"
                }

                override fun hide() {
                    calls += "hide"
                }
            }
        val prefs = ApplicationProvider.getApplicationContext<Context>().getSharedPreferences("board-test", Context.MODE_PRIVATE)
        val motion =
            object : MotionControl {
                override fun support() = "no_gyro"

                override fun start(
                    orientation: String,
                    rate: Int,
                ) = Unit

                override fun stop() = Unit
            }

        AppBridge(prefs, {}, motion, control).apply {
            showBoard("{}")
            hideBoard()
        }
        // the Spieltisch app has no board: the calls go nowhere
        AppBridge(prefs, {}, motion).apply {
            showBoard("{}")
            hideBoard()
        }

        assertEquals(listOf("show {}", "hide"), calls)
    }
}
