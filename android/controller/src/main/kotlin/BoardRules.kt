package com.mediagram.controller

import kotlin.math.ceil
import kotlin.math.roundToInt

/** The paper's look and geometry; the same values as the page's ink style and the iPad's. */
object PaperStyle {
    const val ASPECT = 16.0 / 9.0
    const val INK_MAX = 10000

    /** Index 5 is the eraser: ink in the paper colour. */
    val COLORS = listOf("#1b1b1b", "#d8342b", "#2c6bed", "#2f9e44", "#f2a20e", "#fbf8f1")
    const val ERASER_INDEX = 5

    /** Fractions of the paper's width. */
    val WIDTHS = listOf(0.005, 0.01, 0.017)
    const val ERASER_SCALE = 3.0

    fun lineWidth(
        color: Int,
        width: Int,
        paperWidth: Double,
    ): Double = WIDTHS[width.coerceIn(0, WIDTHS.lastIndex)] * paperWidth * (if (color == ERASER_INDEX) ERASER_SCALE else 1.0)

    /** A point on a paper of [width]×[height] as 0..INK_MAX each, clamped to the paper. */
    fun quantize(
        x: Double,
        y: Double,
        width: Double,
        height: Double,
    ): Pair<Int, Int> {
        fun q(
            v: Double,
            extent: Double,
        ) = if (extent > 0 && v.isFinite()) ((v / extent).coerceIn(0.0, 1.0) * INK_MAX).roundToInt() else 0
        return q(x, width) to q(y, height)
    }
}

object BoardClock {
    /** Running: time to the end on the device's wall clock; paused: the time it stands at. */
    fun leftMs(
        clock: NativeClock,
        nowEpochMs: Double,
    ): Double = clock.endsAtEpochMs?.let { maxOf(0.0, it - nowEpochMs) } ?: clock.leftMs

    /** Whole seconds rounded up, as "m:ss". */
    fun label(leftMs: Double): String {
        val s = ceil(maxOf(0.0, leftMs) / 1000).toInt()
        return "${s / 60}:${(s % 60).toString().padStart(2, '0')}"
    }
}

/**
 * The drawer's chosen colour and width. It outlives a switch to the who-got-it screen and back, and
 * starts over with a new turn.
 */
data class PenChoice(
    val color: Int = 0,
    val width: Int = 1,
    val turn: Int? = null,
) {
    /** A different turn than the last one resets the choice. */
    fun show(turn: Int) = if (turn == this.turn) this else PenChoice(turn = turn)
}

/** One tap per screen: a second tap on a key would reach the box as an act for the next screen. Draws always pass. */
class ActLatch {
    private var spent = false

    /** Whether [act] goes to the page. */
    fun pass(act: BoardAct): Boolean {
        if (act is BoardAct.Draw) return true
        return !spent.also { spent = true }
    }
}
