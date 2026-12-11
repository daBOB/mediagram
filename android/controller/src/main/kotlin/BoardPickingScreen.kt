package com.mediagram.controller

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.ceil

private const val COLUMNS = 3

/** Who got it: one big button per guesser, then nobody, or back to drawing. */
@Composable
internal fun BoardPicking(
    screen: NativeScreen.Picking,
    act: (BoardAct) -> Unit,
) {
    Column(
        // more guessers than a small tablet shows at once can be scrolled to
        Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(vertical = 12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(22.dp),
    ) {
        WordCard(screen.word, 34f)
        if (screen.clock.endsAtEpochMs != null) {
            // the time is up: the box closes the list as "Niemand" when this clock runs out
            val seconds = ceil(leftMs(screen.clock) / 1000).toInt()
            Text(
                if (seconds == 1) "Noch 1 Sekunde" else "Noch $seconds Sekunden",
                color = BoardColor.Muted,
                fontFamily = BoardFonts.Text,
                fontSize = 24.sp,
                style = TextStyle(fontFeatureSettings = "tnum"),
            )
        }
        Column(Modifier.padding(horizontal = 40.dp), verticalArrangement = Arrangement.spacedBy(20.dp)) {
            for (row in screen.guessers.chunked(COLUMNS)) {
                Row(horizontalArrangement = Arrangement.spacedBy(20.dp)) {
                    for (player in row) GuesserTile(player, Modifier.weight(1f)) { act(BoardAct.Pick(player.id)) }
                    repeat(COLUMNS - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
        BoardKey("Niemand", 24f, quiet = true) { act(BoardAct.Pick(null)) }
        if (screen.canGoBack) {
            Text(
                "Doch nicht – weiterzeichnen",
                color = BoardColor.Muted,
                fontFamily = BoardFonts.Text,
                fontSize = 22.sp,
                textDecoration = TextDecoration.Underline,
                modifier = Modifier.clickable { act(BoardAct.KeepDrawing) }.padding(16.dp),
            )
        }
    }
}

@Composable
private fun GuesserTile(
    player: BoardPlayer,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    val shape = RoundedCornerShape(16.dp)
    Row(
        modifier
            .ledge(BoardColor.TileEdge, 16.dp, 5.dp)
            .background(BoardColor.Deep, shape)
            .clip(shape)
            .clickable(onClick = onClick)
            .defaultMinSize(minHeight = 84.dp)
            .padding(16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        BoardToken(player, 53.dp)
        Text(
            player.name,
            color = BoardColor.Card,
            fontFamily = BoardFonts.Display,
            fontWeight = FontWeight.ExtraBold,
            fontSize = 26.sp,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/** The tablet changes hands: the word stays hidden until the drawer taps. */
@Composable
internal fun BoardHandover(
    drawer: BoardPlayer,
    act: (BoardAct) -> Unit,
) {
    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(20.dp)) {
        BoardToken(drawer, 150.dp)
        Text(
            "${drawer.name} ist dran",
            color = BoardColor.Card,
            fontFamily = BoardFonts.Display,
            fontWeight = FontWeight.ExtraBold,
            fontSize = 55.sp,
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(15.dp))
        BoardKey("Ich bin dran", 33f) { act(BoardAct.Ready) }
        Text(
            "Überspringen",
            color = BoardColor.Muted,
            fontFamily = BoardFonts.Text,
            fontSize = 22.sp,
            modifier = Modifier.clickable { act(BoardAct.Skip) }.padding(horizontal = 28.dp, vertical = 16.dp),
        )
    }
}
