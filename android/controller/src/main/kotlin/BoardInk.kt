package com.mediagram.controller

data class Stroke(
    val color: Int,
    val width: Int,
    val points: List<Int>,
)

/** The board's own copy of the drawing; follows the box's rules so both show the same ink. */
class InkModel {
    var turn: Int? = null
        private set
    var strokes: List<Stroke> = emptyList()
        private set

    /** Moves when strokes are replaced, undone or cleared, not on an own append; the paper redraws on it. */
    var epoch = 0
        private set

    // a `more` only extends a stroke while one is open: after a `line` or `more`, not after undo or clear
    private var open = false

    fun apply(op: DrawOp) {
        when (op) {
            is DrawOp.Line -> {
                strokes = strokes + Stroke(op.color, op.width, op.points)
                open = true
            }
            is DrawOp.More -> {
                val last = strokes.lastOrNull() ?: return
                if (open) strokes = strokes.dropLast(1) + last.copy(points = last.points + op.points)
            }
            DrawOp.Undo -> {
                strokes = strokes.dropLast(1)
                open = false
                epoch++
            }
            DrawOp.Clear -> {
                strokes = emptyList()
                open = false
                epoch++
            }
        }
    }

    /** Takes the box's drawing when [resync] or a new turn; keeps this board's own strokes otherwise. True when it replaced them. */
    fun show(
        turn: Int,
        ops: List<DrawOp>,
        resync: Boolean,
    ): Boolean {
        if (!resync && turn == this.turn) return false
        this.turn = turn
        strokes = emptyList()
        open = false
        ops.forEach(::apply)
        epoch++
        return true
    }
}
