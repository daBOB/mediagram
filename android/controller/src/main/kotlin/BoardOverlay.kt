package com.mediagram.controller

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** The iPad's screen width in points, which the board's sizes are made for; a narrower tablet shrinks them together. */
private val DESIGN_WIDTH = 1024.dp

/** The native board over the page while the page asks for one. The look is the iPad Zeichenbrett's. */
@Composable
fun BoardOverlay(
    model: BoardModel,
    modifier: Modifier = Modifier,
) {
    val screen = model.screen ?: return
    // the empty pointer input takes the touches the board does not use: none reaches the page beneath
    BoxWithConstraints(modifier.fillMaxSize().background(BoardColor.Felt).pointerInput(Unit) {}) {
        val scale = (maxWidth / DESIGN_WIDTH).coerceAtMost(1f)
        // font scale 1: the board's text is sized to its keys, not to the tablet's reading size
        CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density * scale, fontScale = 1f)) {
            Box(Modifier.fillMaxSize().safeDrawingPadding(), contentAlignment = Alignment.Center) {
                when (screen) {
                    is NativeScreen.Handover -> BoardHandover(screen.drawer, model::act)
                    is NativeScreen.Drawing -> BoardDrawing(model, screen)
                    is NativeScreen.Picking -> BoardPicking(screen, model::act)
                }
            }
        }
    }
}

/** The look's colours. */
internal object BoardColor {
    val Felt = Color(0xFF0F5A43)
    val Deep = Color(0xFF0A4433)
    val Line = Color(0xFF1C7258)
    val Card = Color(0xFFFBF8F1)
    val CardEdge = Color(0xFFDDD3BD)
    val Ink = Color(0xFF0C2A22)
    val Muted = Color(0xFFA9CDBF)
    val Yellow = Color(0xFFF6C731)
    val YellowEdge = Color(0xFFB98F0D)
    val TileEdge = Color(0xFF073326)
}

/** `#rrggbb`; anything else reads as the card colour. */
internal fun hexColor(hex: String): Color =
    runCatching { Color(android.graphics.Color.parseColor(hex)) }.getOrDefault(BoardColor.Card)

/** Bricolage Grotesque (display, a variable font) and Atkinson Hyperlegible (text), as on the iPad and the page. */
internal object BoardFonts {
    @OptIn(ExperimentalTextApi::class)
    val Display =
        FontFamily(
            Font(R.font.bricolage_grotesque, FontWeight.ExtraBold, variationSettings = FontVariation.Settings(FontVariation.weight(800))),
            Font(R.font.bricolage_grotesque, FontWeight.SemiBold, variationSettings = FontVariation.Settings(FontVariation.weight(600))),
        )
    val Text =
        FontFamily(
            Font(R.font.atkinson_hyperlegible_regular, FontWeight.Normal),
            Font(R.font.atkinson_hyperlegible_bold, FontWeight.Bold),
        )
}

/** A slab's ledge: the same shape in [color], [drop] lower, drawn behind it. */
internal fun Modifier.ledge(
    color: Color,
    radius: Dp,
    drop: Dp,
) = drawBehind {
    drawRoundRect(color, topLeft = Offset(0f, drop.toPx()), size = size, cornerRadius = CornerRadius(radius.toPx()))
}

/** A name's first character, whole also when it is an emoji, which a string holds as two units. */
internal fun initial(name: String): String = if (name.isEmpty()) "" else String(Character.toChars(name.codePointAt(0))).uppercase()

/** A player: their initial in their colour. */
@Composable
internal fun BoardToken(
    player: BoardPlayer,
    size: Dp,
) {
    Box(Modifier.size(size).background(hexColor(player.color), CircleShape), contentAlignment = Alignment.Center) {
        Text(
            initial(player.name),
            color = BoardColor.Ink,
            fontFamily = BoardFonts.Display,
            fontWeight = FontWeight.ExtraBold,
            fontSize = (size.value * 0.48f).sp,
        )
    }
}

/** A key of the look: a rounded slab with a ledge beneath it. */
@Composable
internal fun BoardKey(
    title: String,
    size: Float,
    quiet: Boolean = false,
    onClick: () -> Unit,
) {
    val shape = RoundedCornerShape(14.dp)
    Box(
        Modifier
            .ledge(if (quiet) BoardColor.Deep else BoardColor.YellowEdge, 14.dp, 5.dp)
            .background(if (quiet) BoardColor.Line else BoardColor.Yellow, shape)
            .clip(shape)
            .clickable(onClick = onClick)
            .defaultMinSize(minHeight = 56.dp)
            .padding(horizontal = (size * 0.9f).dp, vertical = (size * 0.55f).dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            title,
            color = if (quiet) BoardColor.Card else BoardColor.Ink,
            fontFamily = BoardFonts.Display,
            fontWeight = FontWeight.ExtraBold,
            fontSize = size.sp,
            maxLines = 1,
            softWrap = false,
        )
    }
}
