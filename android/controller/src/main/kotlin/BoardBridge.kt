package com.mediagram.controller

import android.util.Log
import org.json.JSONException

/** What the page may ask of the native drawing board. Called on the web view's bridge thread. */
interface BoardControl {
    fun show(json: String)

    fun hide()
}

/** Hands the page's shows to [model] on the main thread, in the order they came. */
class BoardBridge(
    private val model: BoardModel,
    private val post: (() -> Unit) -> Unit,
) : BoardControl {
    override fun show(json: String) {
        val show =
            try {
                NativeBoardShow.parse(json)
            } catch (e: JSONException) {
                // a screen this app does not know yet: the page stays as it is
                Log.w("Zeichenbrett", "ignored a board show", e)
                return
            }
        post { model.show(show) }
    }

    override fun hide() = post { model.hide() }
}
