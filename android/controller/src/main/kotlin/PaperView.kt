package com.mediagram.controller

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.view.MotionEvent
import android.view.View

/** How often the pen's points go to the page, as on the iPad. */
private const val FLUSH_MS = 50L

/** The paper: draws with one finger at a time, batching points every 50 ms. */
@SuppressLint("ViewConstructor")
class PaperView(
    context: Context,
    private val onOps: (List<DrawOp>) -> Unit,
) : View(context) {
    // tool row state
    var penColor = 0
    var penWidth = 1

    /** What is on the paper, own finished lines included; [paper] caches it as a picture. */
    private var strokes: List<Stroke> = emptyList()
    private var paper: Bitmap? = null
    private val pen = Pen()
    private val brush =
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            style = Paint.Style.STROKE
            strokeCap = Paint.Cap.ROUND
            strokeJoin = Paint.Join.ROUND
        }
    private val path = Path()
    private val flusher =
        object : Runnable {
            override fun run() {
                onOps(pen.flush())
                postDelayed(this, FLUSH_MS)
            }
        }

    /** After undo, clear, resync or a new turn: a finger still down starts a new line at its next point. */
    fun redraw(strokes: List<Stroke>) {
        this.strokes = strokes
        pen.inkReplaced()
        paper = null
        invalidate()
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        postDelayed(flusher, FLUSH_MS)
    }

    override fun onDetachedFromWindow() {
        removeCallbacks(flusher)
        super.onDetachedFromWindow()
    }

    override fun onSizeChanged(
        w: Int,
        h: Int,
        oldw: Int,
        oldh: Int,
    ) {
        paper = null
    }

    override fun onDraw(canvas: Canvas) {
        if (width <= 0 || height <= 0) return
        val picture = paper ?: whole().also { paper = it }
        canvas.drawBitmap(picture, 0f, 0f, null)
        // the line in progress, over the cached paper
        pen.stroke?.let { paint(canvas, it) }
    }

    @SuppressLint("ClickableViewAccessibility") // drawing has no click to announce
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val i = event.actionIndex
                val (x, y) = ink(event.getX(i), event.getY(i))
                if (pen.down(event.getPointerId(i), penColor, penWidth, x, y)) invalidate()
            }
            MotionEvent.ACTION_MOVE ->
                for (i in 0 until event.pointerCount) {
                    val finger = event.getPointerId(i)
                    if (!pen.draws(finger)) continue
                    // every sample since the last event, not only the newest: fast lines stay round
                    for (h in 0 until event.historySize) {
                        val (x, y) = ink(event.getHistoricalX(i, h), event.getHistoricalY(i, h))
                        pen.move(finger, x, y)
                    }
                    val (x, y) = ink(event.getX(i), event.getY(i))
                    pen.move(finger, x, y)
                    invalidate()
                }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> lift(event.getPointerId(event.actionIndex))
            // the system took the touch (a gesture, a call): the line ends like a lift
            MotionEvent.ACTION_CANCEL -> for (i in 0 until event.pointerCount) lift(event.getPointerId(i))
        }
        return true
    }

    private fun lift(finger: Int) {
        val line = pen.stroke ?: return
        val ops = pen.up(finger) ?: return
        onOps(ops)
        if (line.points.isNotEmpty()) {
            strokes = strokes + line
            paper?.let { paint(Canvas(it), line) }
        }
        invalidate()
    }

    private fun ink(
        x: Float,
        y: Float,
    ) = PaperStyle.quantize(x.toDouble(), y.toDouble(), width.toDouble(), height.toDouble())

    /** The whole drawing afresh. */
    private fun whole(): Bitmap {
        val picture = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(picture)
        canvas.drawColor(inkColor(PaperStyle.ERASER_INDEX))
        strokes.forEach { paint(canvas, it) }
        return picture
    }

    /** The page's curve (`paint-ink.ts`): through the midpoints, with the points as control points. */
    private fun paint(
        canvas: Canvas,
        line: Stroke,
    ) {
        val sx = width.toFloat() / PaperStyle.INK_MAX
        val sy = height.toFloat() / PaperStyle.INK_MAX
        val count = line.points.size / 2
        if (count == 0) return

        fun x(i: Int) = line.points[i * 2] * sx

        fun y(i: Int) = line.points[i * 2 + 1] * sy
        brush.color = inkColor(line.color)
        brush.strokeWidth = PaperStyle.lineWidth(line.color, line.width, width.toDouble()).toFloat()
        if (count == 1) {
            // a tap: a dot, via the round cap
            canvas.drawPoint(x(0), y(0), brush)
            return
        }
        path.rewind()
        path.moveTo(x(0), y(0))
        for (i in 1 until count - 1) path.quadTo(x(i), y(i), (x(i) + x(i + 1)) / 2, (y(i) + y(i + 1)) / 2)
        path.lineTo(x(count - 1), y(count - 1))
        canvas.drawPath(path, brush)
    }
}

/** An ink colour by index; an unknown index draws in the first, as on the page. */
private fun inkColor(index: Int): Int = Color.parseColor(PaperStyle.COLORS.getOrElse(index) { PaperStyle.COLORS[0] })
