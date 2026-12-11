package com.mediagram.controller

import androidx.annotation.DrawableRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

private val COLOR_NAMES = listOf("Schwarz", "Rot", "Blau", "Grün", "Orange")
private val WIDTH_NAMES = listOf("Dünn", "Mittel", "Dick")
private val WIDTH_BARS = listOf(4.5f, 9f, 16f)

/** Under the paper: colours, widths, eraser, undo, clear, and the two keys under the drawing hand. */
@Composable
internal fun BoardToolRow(
    pen: PenChoice,
    onPen: (PenChoice) -> Unit,
    act: (BoardAct) -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier.height(56.dp).fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        for (index in 0 until PaperStyle.ERASER_INDEX) {
            ColorDot(index, selected = pen.color == index) { onPen(pen.copy(color = index)) }
        }
        Separator()
        for (index in PaperStyle.WIDTHS.indices) {
            Slot(WIDTH_NAMES[index], selected = pen.width == index, onClick = { onPen(pen.copy(width = index)) }) {
                Box(Modifier.size(27.dp, WIDTH_BARS[index].dp).background(BoardColor.Card, CircleShape))
            }
        }
        Separator()
        Slot("Radierer", pen.color == PaperStyle.ERASER_INDEX, { onPen(pen.copy(color = PaperStyle.ERASER_INDEX)) }) {
            ToolIcon(R.drawable.ic_board_eraser)
        }
        Slot("Rückgängig", false, { act(BoardAct.Draw(DrawOp.Undo)) }) { ToolIcon(R.drawable.ic_board_undo) }
        Slot("Alles löschen", false, { act(BoardAct.Draw(DrawOp.Clear)) }) { ToolIcon(R.drawable.ic_board_trash) }
        Spacer(Modifier.weight(1f))
        BoardKey("Niemand", 22f, quiet = true) { act(BoardAct.Pick(null)) }
        BoardKey("Erraten!", 22f) { act(BoardAct.Guessed) }
    }
}

@Composable
private fun ColorDot(
    index: Int,
    selected: Boolean,
    onClick: () -> Unit,
) {
    Box(
        Modifier
            .size(48.dp)
            .semantics { contentDescription = COLOR_NAMES[index] }
            .clickable(interactionSource = null, indication = null, onClick = onClick)
            .drawBehind {
                drawCircle(hexColor(PaperStyle.COLORS[index]), radius = 18.dp.toPx())
                // the chosen colour wears a ring a little wider than its slot
                if (selected) drawCircle(BoardColor.Card, radius = 25.dp.toPx(), style = Stroke(5.dp.toPx()))
            },
    )
}

@Composable
private fun Separator() {
    Box(Modifier.size(3.dp, 41.dp).background(BoardColor.Line, CircleShape))
}

@Composable
private fun ToolIcon(
    @DrawableRes icon: Int,
) {
    Image(painterResource(icon), contentDescription = null, Modifier.size(28.dp))
}

@Composable
private fun Slot(
    name: String,
    selected: Boolean,
    onClick: () -> Unit,
    content: @Composable () -> Unit,
) {
    val shape = RoundedCornerShape(12.dp)
    Box(
        Modifier
            .size(48.dp)
            .background(if (selected) BoardColor.Line else BoardColor.Deep, shape)
            .then(if (selected) Modifier.border(3.5.dp, BoardColor.Card, shape) else Modifier)
            .clip(shape)
            .semantics { contentDescription = name }
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) { content() }
}
