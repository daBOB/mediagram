package com.mediagram.controller

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

// The drawing board's words with the page, spelled as the box and the iPad app spell them
// (ios/controller/ControllerCore/.../BoardWire.swift, client/src/phone/board-native.ts).

/** One drawing step. */
sealed interface DrawOp {
    data class Line(
        val color: Int,
        val width: Int,
        val points: List<Int>,
    ) : DrawOp

    data class More(
        val points: List<Int>,
    ) : DrawOp

    data object Undo : DrawOp

    data object Clear : DrawOp

    fun toJson(): JSONObject =
        when (this) {
            is Line -> JSONObject().put("t", "line").put("color", color).put("width", width).put("points", JSONArray(points))
            is More -> JSONObject().put("t", "more").put("points", JSONArray(points))
            Undo -> JSONObject().put("t", "undo")
            Clear -> JSONObject().put("t", "clear")
        }

    companion object {
        fun from(json: JSONObject): DrawOp =
            when (val t = json.getString("t")) {
                "line" -> Line(json.getInt("color"), json.getInt("width"), ints(json.getJSONArray("points")))
                "more" -> More(ints(json.getJSONArray("points")))
                "undo" -> Undo
                "clear" -> Clear
                else -> throw JSONException("unknown op $t")
            }

        private fun ints(array: JSONArray) = List(array.length()) { array.getInt(it) }
    }
}

/** What the board tells the page, which forwards it to the box. */
sealed interface BoardAct {
    data object Ready : BoardAct

    data object Skip : BoardAct

    data object Guessed : BoardAct

    data object KeepDrawing : BoardAct

    /** [player] null: nobody got it. */
    data class Pick(
        val player: Int?,
    ) : BoardAct

    data class Draw(
        val op: DrawOp,
    ) : BoardAct

    fun toJson(): JSONObject =
        when (this) {
            Ready -> JSONObject().put("t", "ready")
            Skip -> JSONObject().put("t", "skip")
            Guessed -> JSONObject().put("t", "guessed")
            KeepDrawing -> JSONObject().put("t", "keep_drawing")
            // nobody stays an explicit null
            is Pick -> JSONObject().put("t", "pick").put("player", player ?: JSONObject.NULL)
            is Draw -> JSONObject().put("t", "draw").put("op", op.toJson())
        }
}

/** The JavaScript that hands [act] to the page, which takes it as one string of JSON. */
fun boardReceiveScript(act: BoardAct): String =
    "window.mediagramBoard && window.mediagramBoard.receive(${JSONObject.quote(act.toJson().toString())})"

data class BoardPlayer(
    val id: Int,
    val name: String,
    val color: String,
    val avatar: String?,
) {
    companion object {
        fun from(json: JSONObject) =
            BoardPlayer(
                json.getInt("id"),
                json.getString("name"),
                json.getString("color"),
                if (json.isNull("avatar")) null else json.getString("avatar"),
            )
    }
}

/** [endsAtEpochMs]: the device's wall clock in ms when the clock runs; null when it stands at [leftMs]. */
data class NativeClock(
    val endsAtEpochMs: Double?,
    val leftMs: Double,
    val totalMs: Double,
) {
    companion object {
        fun from(json: JSONObject) =
            NativeClock(
                if (json.isNull("ends_at_epoch_ms")) null else json.getDouble("ends_at_epoch_ms"),
                json.getDouble("left_ms"),
                json.getDouble("total_ms"),
            )
    }
}

sealed interface NativeScreen {
    val turn: Int
    val drawer: BoardPlayer

    data class Handover(
        override val turn: Int,
        override val drawer: BoardPlayer,
    ) : NativeScreen

    data class Drawing(
        override val turn: Int,
        override val drawer: BoardPlayer,
        val word: String,
        val clock: NativeClock,
    ) : NativeScreen

    data class Picking(
        override val turn: Int,
        override val drawer: BoardPlayer,
        val word: String,
        val clock: NativeClock,
        val guessers: List<BoardPlayer>,
        val canGoBack: Boolean,
    ) : NativeScreen

    companion object {
        fun from(json: JSONObject): NativeScreen {
            val kind = json.getString("kind")
            // read after the kind, so a screen this app does not know fails on its kind
            val known = kind in setOf("handover", "drawing", "picking")
            if (!known) throw JSONException("unknown screen $kind")
            val turn = json.getInt("turn")
            val drawer = BoardPlayer.from(json.getJSONObject("drawer"))
            if (kind == "handover") return Handover(turn, drawer)
            val word = json.getString("word")
            val clock = NativeClock.from(json.getJSONObject("clock"))
            if (kind == "drawing") return Drawing(turn, drawer, word, clock)
            val guessers = json.getJSONArray("guessers")
            return Picking(
                turn,
                drawer,
                word,
                clock,
                List(guessers.length()) { BoardPlayer.from(guessers.getJSONObject(it)) },
                json.getBoolean("can_go_back"),
            )
        }
    }
}

/** What the page hands `showBoard`: the screen, the turn's whole drawing, and whether to redraw from it. */
data class NativeBoardShow(
    val screen: NativeScreen,
    val ops: List<DrawOp>,
    val resync: Boolean,
) {
    companion object {
        /** Throws [JSONException] for anything this app does not know: the page then stays as it is. */
        fun parse(text: String): NativeBoardShow {
            val json = JSONObject(text)
            val ops = json.getJSONArray("ops")
            return NativeBoardShow(
                NativeScreen.from(json.getJSONObject("screen")),
                List(ops.length()) { DrawOp.from(ops.getJSONObject(it)) },
                json.getBoolean("resync"),
            )
        }
    }
}
