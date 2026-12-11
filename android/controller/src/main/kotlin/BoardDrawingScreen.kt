package com.mediagram.controller

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import kotlinx.coroutines.delay

/** The drawer's screen: top bar, the paper, the tool row. */
@Composable
internal fun BoardDrawing(
    model: BoardModel,
    screen: NativeScreen.Drawing,
) {
    Column(Modifier.fillMaxSize().padding(horizontal = 20.dp)) {
        TopBar(screen)
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            Paper(model, Modifier.aspectRatio(PaperStyle.ASPECT.toFloat()).clip(RoundedCornerShape(12.dp)))
        }
        BoardToolRow(model.pen, { model.pen = it }, model::act, Modifier.padding(top = 10.dp, bottom = 14.dp))
    }
}

/**
 * The paper, 16:9 and as large as fits. It is redrawn when the board's ink is replaced, undone or
 * cleared; the drawer's own lines only ever paint onto it.
 */
@Composable
private fun Paper(
    model: BoardModel,
    modifier: Modifier,
) {
    var paper by remember { mutableStateOf<PaperView?>(null) }
    AndroidView(
        // Only the fingers that came down on the paper arrive here, each with every sample since the
        // last frame, so fast lines stay round. A touch the system takes away reads as a lift.
        modifier =
            modifier.pointerInput(Unit) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent()
                        val view = paper ?: continue
                        for (change in event.changes) {
                            val finger = change.id.value
                            when {
                                change.pressed && !change.previousPressed -> view.down(finger, change.position.x, change.position.y)
                                change.pressed -> {
                                    for (past in change.historical) view.move(finger, past.position.x, past.position.y)
                                    view.move(finger, change.position.x, change.position.y)
                                }
                                change.previousPressed -> view.lift(finger)
                            }
                            change.consume()
                        }
                    }
                }
            },
        factory = { context ->
            PaperView(context) { ops -> ops.forEach { model.act(BoardAct.Draw(it)) } }.also { view ->
                view.redraw(model.ink.strokes)
                model.onInkReplaced = { view.redraw(model.ink.strokes) }
                paper = view
            }
        },
        update = { view ->
            view.penColor = model.pen.color
            view.penWidth = model.pen.width
        },
        onRelease = {
            model.onInkReplaced = {}
            paper = null
        },
    )
}

@Composable
private fun TopBar(screen: NativeScreen.Drawing) {
    Row(
        Modifier.height(92.dp).fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        BoardToken(screen.drawer, 51.dp)
        Text(
            buildAnnotatedString {
                withStyle(SpanStyle(BoardColor.Card, fontWeight = FontWeight.ExtraBold)) { append(screen.drawer.name) }
                withStyle(SpanStyle(BoardColor.Muted, fontWeight = FontWeight.SemiBold)) { append(" zeichnet") }
            },
            fontFamily = BoardFonts.Display,
            fontSize = 21.sp,
            maxLines = 1,
        )
        Box(Modifier.weight(1f).padding(start = 6.dp), contentAlignment = Alignment.CenterStart) {
            WordCard(screen.word, 35f, ledge = true)
        }
        val left = leftMs(screen.clock)
        ClockRing(if (screen.clock.totalMs > 0) (left / screen.clock.totalMs).toFloat() else 0f)
        Text(
            BoardClock.label(left),
            color = BoardColor.Card,
            fontFamily = BoardFonts.Display,
            fontWeight = FontWeight.ExtraBold,
            fontSize = 35.sp,
            style = TextStyle(fontFeatureSettings = "tnum"),
        )
    }
}

/** The word to draw, or drawn, on its card. */
@Composable
internal fun WordCard(
    word: String,
    size: Float,
    ledge: Boolean = false,
) {
    val shape = RoundedCornerShape(10.dp)
    Text(
        word,
        color = BoardColor.Ink,
        fontFamily = BoardFonts.Display,
        fontWeight = FontWeight.ExtraBold,
        fontSize = size.sp,
        letterSpacing = 1.4.sp,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier =
            (if (ledge) Modifier.ledge(BoardColor.CardEdge, 10.dp, 4.dp) else Modifier)
                .background(BoardColor.Card, shape)
                .padding(horizontal = 22.dp, vertical = 8.dp),
    )
}

/** The time left on [clock] now, read again four times a second. */
@Composable
internal fun leftMs(clock: NativeClock): Double {
    var now by remember { mutableDoubleStateOf(System.currentTimeMillis().toDouble()) }
    LaunchedEffect(clock) {
        while (true) {
            now = System.currentTimeMillis().toDouble()
            delay(250)
        }
    }
    return BoardClock.leftMs(clock, now)
}

@Composable
private fun ClockRing(fraction: Float) {
    Canvas(Modifier.size(41.dp)) {
        val line = Stroke(9.dp.toPx())
        drawCircle(BoardColor.Deep, style = line)
        drawArc(BoardColor.Yellow, startAngle = -90f, sweepAngle = 360f * fraction.coerceIn(0f, 1f), useCenter = false, style = line)
    }
}
