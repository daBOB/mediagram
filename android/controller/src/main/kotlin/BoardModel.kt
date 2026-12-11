package com.mediagram.controller

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

/**
 * The native drawing board the page drives: the screen it asked for, the drawing, and the acts going
 * back. Main thread only.
 */
class BoardModel {
    var screen by mutableStateOf<NativeScreen?>(null)
        private set

    /** Not state: an own stroke batch must not recompose the board. The paper hears of changes through [onInkReplaced]. */
    val ink = InkModel()

    /** The drawer's colour and width for the turn; kept across the who-got-it screen and back. */
    var pen by mutableStateOf(PenChoice())

    /** Posts one act to the page. */
    var send: (BoardAct) -> Unit = {}

    /**
     * The paper's hook, called inside the show or act that replaced, undid or cleared the ink: before
     * the pen can send another point, which would join the box's last stroke.
     */
    var onInkReplaced: () -> Unit = {}
    private var latch = ActLatch()

    fun show(show: NativeBoardShow) {
        screen = show.screen
        pen = pen.show(show.screen.turn)
        if (ink.show(show.screen.turn, show.ops, show.resync)) onInkReplaced()
        latch = ActLatch()
    }

    fun hide() {
        screen = null
    }

    fun act(act: BoardAct) {
        if (!latch.pass(act)) return
        send(act)
        if (act is BoardAct.Draw) {
            val before = ink.epoch
            ink.apply(act.op)
            if (ink.epoch != before) onInkReplaced()
        }
    }
}
