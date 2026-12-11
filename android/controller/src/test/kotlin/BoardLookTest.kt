package com.mediagram.controller

import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import kotlin.test.assertTrue

/**
 * Draws the board's three screens as a 1280×800 dp tablet shows them and leaves the pictures in
 * `build/board-shots`, to be looked at beside the iPad's. Each must at least paint more than felt.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1280dp-h800dp-land-mdpi")
class BoardLookTest {
    private val anna = BoardPlayer(1, "Anna", "#2f6fde", null)
    private val guessers =
        listOf("Bo" to "#d8342b", "Celine-Ellen" to "#2f9e44", "Teo" to "#f2a20e", "Dagmar" to "#9b5de5")
            .mapIndexed { i, (name, color) -> BoardPlayer(i + 2, name, color, null) }
    private val running = NativeClock(System.currentTimeMillis() + 61_000.0, 61_000.0, 90_000.0)
    private val house =
        listOf(
            DrawOp.Line(0, 1, listOf(3000, 7000, 3000, 4500, 5000, 2500, 7000, 4500, 7000, 7000, 3000, 7000)),
            DrawOp.Line(1, 2, listOf(4600, 7000, 4600, 5600, 5400, 5600, 5400, 7000)),
            DrawOp.Line(2, 0, listOf(8200, 1800)),
        )

    private fun shot(
        name: String,
        show: NativeBoardShow,
    ) {
        val model = BoardModel()
        model.show(show)
        val activity = Robolectric.buildActivity(ComponentActivity::class.java).setup().get()
        activity.setContent { BoardOverlay(model) }
        shadowOf(Looper.getMainLooper()).idle()
        val root = activity.window.decorView
        val picture = Bitmap.createBitmap(root.width, root.height, Bitmap.Config.ARGB_8888)
        root.draw(Canvas(picture))
        val file = File("build/board-shots/$name.png").apply { parentFile?.mkdirs() }
        file.outputStream().use { picture.compress(Bitmap.CompressFormat.PNG, 100, it) }
        val colors = (0 until picture.width step 16).flatMap { x -> (0 until picture.height step 16).map { y -> picture.getPixel(x, y) } }.toSet()
        assertTrue(colors.size > 3, "$name painted only ${colors.size} colours")
    }

    @Test
    fun handover() = shot("handover", NativeBoardShow(NativeScreen.Handover(2, anna), emptyList(), true))

    @Test
    fun drawing() = shot("drawing", NativeBoardShow(NativeScreen.Drawing(2, anna, "Gartenhaus", running), house, true))

    @Test
    fun picking() = shot("picking", NativeBoardShow(NativeScreen.Picking(2, anna, "Gartenhaus", running, guessers, true), emptyList(), true))
}
