package com.mediagram.controller

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

@RunWith(RobolectricTestRunner::class)
class BoardWireTest {
    // org.json objects compare by identity: their text, re-read, is the same for the same JSON
    private fun same(
        a: JSONObject,
        text: String,
    ) = assertEquals(JSONObject(text).toString(), JSONObject(a.toString()).toString(), text)

    @Test
    fun actsEncodeAsTheBoxReadsThem() {
        same(BoardAct.Ready.toJson(), """{"t":"ready"}""")
        same(BoardAct.Skip.toJson(), """{"t":"skip"}""")
        same(BoardAct.Guessed.toJson(), """{"t":"guessed"}""")
        same(BoardAct.KeepDrawing.toJson(), """{"t":"keep_drawing"}""")
        same(BoardAct.Pick(3).toJson(), """{"t":"pick","player":3}""")
        same(BoardAct.Pick(null).toJson(), """{"t":"pick","player":null}""")
        same(
            BoardAct.Draw(DrawOp.Line(0, 1, listOf(10, 20, 30, 40))).toJson(),
            """{"t":"draw","op":{"t":"line","color":0,"width":1,"points":[10,20,30,40]}}""",
        )
        same(BoardAct.Draw(DrawOp.More(listOf(1, 2))).toJson(), """{"t":"draw","op":{"t":"more","points":[1,2]}}""")
        same(BoardAct.Draw(DrawOp.Undo).toJson(), """{"t":"draw","op":{"t":"undo"}}""")
        same(BoardAct.Draw(DrawOp.Clear).toJson(), """{"t":"draw","op":{"t":"clear"}}""")
    }

    @Test
    fun aPickOfNobodySendsNull() {
        val json = BoardAct.Pick(null).toJson()
        assertTrue(json.has("player") && json.isNull("player"), json.toString())
    }

    @Test
    fun theShowDecodesFromThePage() {
        val anna = """{"id":1,"name":"Anna","color":"#2f6fde","avatar":"fox"}"""
        val bo = """{"id":2,"name":"Bo","color":"#d8342b","avatar":null}"""
        val ops =
            """[{"t":"line","color":0,"width":1,"points":[1200,3400]},{"t":"more","points":[1230,3450]},{"t":"undo"},{"t":"clear"}]"""

        fun show(screen: String) = NativeBoardShow.parse("""{"screen":$screen,"ops":$ops,"resync":true}""")
        val a = BoardPlayer(1, "Anna", "#2f6fde", "fox")
        val b = BoardPlayer(2, "Bo", "#d8342b", null)

        val handover = show("""{"kind":"handover","turn":2,"drawer":$anna}""")
        assertEquals(NativeScreen.Handover(2, a), handover.screen)
        assertEquals(
            listOf(DrawOp.Line(0, 1, listOf(1200, 3400)), DrawOp.More(listOf(1230, 3450)), DrawOp.Undo, DrawOp.Clear),
            handover.ops,
        )
        assertTrue(handover.resync)

        val running =
            show(
                """{"kind":"drawing","turn":2,"drawer":$anna,"word":"Hund","clock":{"ends_at_epoch_ms":1700000030000,"left_ms":90000,"total_ms":90000}}""",
            )
        assertEquals(NativeScreen.Drawing(2, a, "Hund", NativeClock(1700000030000.0, 90000.0, 90000.0)), running.screen)

        val picking =
            show(
                """{"kind":"picking","turn":3,"drawer":$anna,"word":"Hund","clock":{"ends_at_epoch_ms":null,"left_ms":31500.5,"total_ms":90000},"guessers":[$bo],"can_go_back":true}""",
            )
        assertEquals(
            NativeScreen.Picking(3, a, "Hund", NativeClock(null, 31500.5, 90000.0), listOf(b), true),
            picking.screen,
        )
        assertEquals(3, picking.screen.turn)
    }

    @Test
    fun anActReachesThePageAsOneStringArgument() {
        val script = boardReceiveScript(BoardAct.Draw(DrawOp.Line(0, 1, listOf(1200, 3400))))
        val call = "window.mediagramBoard && window.mediagramBoard.receive("
        assertTrue(script.startsWith(call) && script.endsWith(")"), script)
        // the argument is a quoted string whose text is the act's JSON, quotes and all
        val text = JSONArray("[" + script.removePrefix(call).removeSuffix(")") + "]").getString(0)
        same(JSONObject(text), """{"t":"draw","op":{"t":"line","color":0,"width":1,"points":[1200,3400]}}""")
    }

    @Test
    fun anUnknownScreenKindFails() {
        assertFailsWith<JSONException> {
            NativeBoardShow.parse("""{"screen":{"kind":"lobby","turn":1},"ops":[],"resync":false}""")
        }
    }

    @Test
    fun whatIsNoJsonAtAllFails() {
        assertFailsWith<JSONException> { NativeBoardShow.parse("board") }
    }
}
