package com.mediagram.controller

/**
 * The drawer's finger on the paper, in ink coordinates: one line at a time. The first finger down
 * draws; any finger that touches while it draws is ignored until that finger lifts itself.
 */
class Pen {
    /** The line in progress as this board drew it since its last begin; null while no finger draws. */
    var stroke: Stroke? = null
        private set
    private var finger: Long? = null
    private val batcher = StrokeBatcher()

    fun draws(finger: Long) = this.finger == finger

    /** Starts a line, unless another finger is drawing; false when this finger is ignored. */
    fun down(
        finger: Long,
        color: Int,
        width: Int,
        x: Int,
        y: Int,
    ): Boolean {
        if (this.finger != null) return false
        this.finger = finger
        stroke = Stroke(color, width, emptyList())
        move(finger, x, y)
        return true
    }

    fun move(
        finger: Long,
        x: Int,
        y: Int,
    ) {
        val line = stroke ?: return
        if (!draws(finger) || line.points.takeLast(2) == listOf(x, y)) return
        if (line.points.isEmpty()) batcher.begin(line.color, line.width, x, y) else batcher.add(x, y)
        stroke = line.copy(points = line.points + listOf(x, y))
    }

    fun flush(): List<DrawOp> = batcher.flush()

    /** The finger lifted, or its touch was cancelled: the line's last ops. Null for a finger that was not drawing. */
    fun up(finger: Long): List<DrawOp>? {
        if (!draws(finger)) return null
        this.finger = null
        stroke = null
        return batcher.end()
    }

    /**
     * The board's ink was replaced, undone or cleared under the finger. Points not yet sent are dropped:
     * as a `more` they would join the box's last stroke. The finger's next point begins a new line.
     */
    fun inkReplaced() {
        batcher.end()
        stroke = stroke?.copy(points = emptyList())
    }
}

/** Collects a stroke's points and hands them out as draw ops: a `line` first, then `more`. */
class StrokeBatcher(
    maxPoints: Int = 128,
) {
    private val chunk = maxOf(1, maxPoints) * 2
    private var color = 0
    private var width = 0
    private var pending = mutableListOf<Int>()
    private var last: Pair<Int, Int>? = null
    private var lineSent = false
    private var active = false

    fun begin(
        color: Int,
        width: Int,
        x: Int,
        y: Int,
    ) {
        this.color = color
        this.width = width
        pending = mutableListOf(x, y)
        last = x to y
        lineSent = false
        active = true
    }

    fun add(
        x: Int,
        y: Int,
    ) {
        if (!active || last == x to y) return
        pending += listOf(x, y)
        last = x to y
    }

    /** Pending points as ops, split at `maxPoints` points each. */
    fun flush(): List<DrawOp> {
        val ops =
            pending.chunked(chunk).map { points ->
                (if (lineSent) DrawOp.More(points) else DrawOp.Line(color, width, points)).also { lineSent = true }
            }
        pending = mutableListOf()
        return ops
    }

    /** Flushes and closes the stroke (finger lifted or touch cancelled). */
    fun end(): List<DrawOp> {
        val ops = flush()
        active = false
        last = null
        return ops
    }
}
