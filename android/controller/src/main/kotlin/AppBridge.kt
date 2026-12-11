package com.mediagram.controller

import android.content.SharedPreferences
import android.webkit.JavascriptInterface
import androidx.core.content.edit
import org.json.JSONObject

/**
 * `window.mediagramApp` for the game-night page. The page keeps its memory (name, seat token,
 * avatar) here rather than in localStorage, which belongs to the box's address and is lost when
 * the router hands the box a new one. Called on the web view's bridge thread.
 */
class AppBridge(
    private val prefs: SharedPreferences,
    private val buzz: (String) -> Unit,
    private val motion: MotionControl,
    /** Set in the Zeichenbrett app alone: there the app is the drawing board and never a player. */
    private val board: BoardControl? = null,
) {
    // Read by the page only where this bridge itself is `window.mediagramApp` (GameWebView): a bridge
    // of this kind has methods and no values, so the two flags of a drawing board are methods there.
    @JavascriptInterface
    fun board(): Boolean = board != null

    @JavascriptInterface
    fun boardOnly(): Boolean = board != null

    @JavascriptInterface
    fun showBoard(json: String) {
        board?.show(json)
    }

    @JavascriptInterface
    fun hideBoard() {
        board?.hide()
    }

    @JavascriptInterface
    fun vibrate(kind: String) = buzz(kind)

    @JavascriptInterface
    fun getMemory(): String {
        val memory = JSONObject()
        for ((key, value) in prefs.all) {
            if (key.startsWith(PAGE) && value is String) memory.put(key.removePrefix(PAGE), value)
        }
        return memory.toString()
    }

    @JavascriptInterface
    fun setMemory(
        key: String,
        value: String?,
    ) {
        prefs.edit { if (value == null) remove(PAGE + key) else putString(PAGE + key, value) }
    }

    @JavascriptInterface
    fun motionSupport(): String = motion.support()

    @JavascriptInterface
    fun startMotion(json: String) {
        val request = runCatching { JSONObject(json) }.getOrNull() ?: return
        val orientation = request.optString("orientation")
        if (orientation != "landscape" && orientation != "portrait") return
        motion.start(orientation, request.optInt("rate", 0))
    }

    @JavascriptInterface
    fun stopMotion() = motion.stop()

    private companion object {
        // keeps the page's keys apart from the app's own (box.url)
        const val PAGE = "page."
    }
}
