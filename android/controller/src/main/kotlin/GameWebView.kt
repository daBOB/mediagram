package com.mediagram.controller

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.view.View
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

/**
 * The box's phone page, as a surface to tap and draw on: no zoom, no overscroll, screen kept on,
 * and never anywhere but this box. [onFailed] gets the box URL when the page cannot load.
 * [asBoard]: the Zeichenbrett app, where the page finds the bridge of a drawing board.
 */
@SuppressLint("SetJavaScriptEnabled", "JavascriptInterface")
@Composable
fun GameWebView(
    url: String,
    bridge: AppBridge,
    asBoard: Boolean,
    onFailed: (String) -> Unit,
    onWebView: (WebView) -> Unit,
    onPageStarted: () -> Unit,
    onReleased: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val box by rememberUpdatedState(url)
    val failed by rememberUpdatedState(onFailed)
    val pageStarted by rememberUpdatedState(onPageStarted)
    AndroidView(
        modifier = modifier,
        factory = { context ->
            WebView(context).apply {
                settings.javaScriptEnabled = true
                settings.domStorageEnabled = true
                settings.setSupportZoom(false)
                settings.builtInZoomControls = false
                settings.displayZoomControls = false
                overScrollMode = View.OVER_SCROLL_NEVER
                keepScreenOn = true
                val scriptAtStart = asBoard && WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)
                if (asBoard) {
                    addJavascriptInterface(bridge, "mediagramNative")
                    if (scriptAtStart) WebViewCompat.addDocumentStartJavaScript(this, BOARD_BRIDGE_SCRIPT, setOf("*"))
                } else {
                    addJavascriptInterface(bridge, "mediagramApp")
                }
                webViewClient =
                    object : WebViewClient() {
                        // a link or redirect off the box would take the bridge with it
                        override fun shouldOverrideUrlLoading(
                            view: WebView,
                            request: WebResourceRequest,
                        ) = !sameBox(box, request.url.toString())

                        // a fresh page has not asked for motion, so nothing of the last one may linger
                        override fun onPageStarted(
                            view: WebView,
                            url: String?,
                            favicon: Bitmap?,
                        ) {
                            pageStarted()
                            // an old system web view cannot run a script at the document's start: this is as early as it gets there
                            if (asBoard && !scriptAtStart) view.evaluateJavascript(BOARD_BRIDGE_SCRIPT, null)
                        }

                        override fun onReceivedError(
                            view: WebView,
                            request: WebResourceRequest,
                            error: WebResourceError,
                        ) {
                            if (request.isForMainFrame) failed(box)
                        }
                    }
                onWebView(this)
                tag = url
                loadUrl(url)
            }
        },
        update = { view ->
            // the box moved: follow it to its new address
            if (view.tag != url) {
                view.tag = url
                view.loadUrl(url)
            }
        },
        onRelease = {
            // leaving the page for any reason must let go of the sensors and the screen lock
            onReleased()
            it.destroy()
        },
    )
}

/**
 * `window.mediagramApp` in the Zeichenbrett app, as the iPad app builds it. The page reads `board`
 * and `boardOnly` as values, which a Java bridge cannot offer (it has methods only), so this plain
 * object stands in front of the bridge.
 */
internal const val BOARD_BRIDGE_SCRIPT = """
window.mediagramApp = {
  vibrate(k) { mediagramNative.vibrate(k) },
  getMemory() { return mediagramNative.getMemory() },
  setMemory(k, v) { mediagramNative.setMemory(k, v) },
  board: true,
  boardOnly: true,
  showBoard(j) { mediagramNative.showBoard(j) },
  hideBoard() { mediagramNative.hideBoard() },
  motionSupport() { return mediagramNative.motionSupport() },
  startMotion(j) { mediagramNative.startMotion(j) },
  stopMotion() { mediagramNative.stopMotion() },
};
"""
