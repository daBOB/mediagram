package com.mediagram.spieltisch

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.util.Log
import android.webkit.JavascriptInterface
import androidx.core.content.ContextCompat
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import org.json.JSONException
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.util.concurrent.atomic.AtomicReference

/*
 * The iPhone service on the funstation host installs the controller on phones plugged into its
 * cable. It hands its status in with `am broadcast -a IPHONE_STATUS_ACTION -p com.mediagram.spieltisch
 * --es status '<json>'` through `waydroid shell`, which runs as root, and reads this app's heartbeat
 * file to learn whether a night runs and whether the guide is open. No port opens on either side.
 */
const val IPHONE_STATUS_ACTION = "com.mediagram.spieltisch.IPHONE_STATUS"
const val IPHONE_STATUS_EXTRA = "status"

// Only the system, the shell and root hold it, so no installed app can fake the host's status.
const val IPHONE_STATUS_SENDER = "android.permission.DUMP"

/** Bigger than any real status (a handful of devices): anything above is not the host's. */
const val IPHONE_STATUS_MAX = 16_384

/** The host treats a heartbeat older than 90 s as Spieltisch gone. */
private const val BEAT_MILLIS = 30_000L
private val LAST_STATUS = AtomicReference("")
private const val TAG = "IphoneSetupLink"

/**
 * The TV page's window to the host, as `window.SpieltischIphone`: [status] is the host's last word,
 * [guide] says the guide page opened or closed. While [start]ed it keeps `iphone.json` in [dir]
 * fresh, `{"at": <millis>, "guide": <bool>}`: a fresh file means a night runs, so the host waits
 * with re-signing until it is gone. A device nobody tells (the TV box) never hears a status.
 */
class IphoneSetupLink(
    private val context: Context,
    private val dir: File?,
    // Kept for the whole process: each night makes a new link, and the host resends only every 30 s,
    // so a fresh one would hide the settings row for that long. The page drops a status that is too old.
    private val latest: AtomicReference<String> = LAST_STATUS,
    private val clock: () -> Long = System::currentTimeMillis,
) {

    @Volatile private var guideOpen = false

    @Volatile private var running = false
    private var beat: Job? = null

    private val receiver =
        object : BroadcastReceiver() {
            override fun onReceive(
                context: Context,
                intent: Intent,
            ) = accept(intent.getStringExtra(IPHONE_STATUS_EXTRA))
        }

    /** The host's last status as JSON, `""` until it has said one. */
    @JavascriptInterface
    fun status(): String = latest.get()

    @JavascriptInterface
    fun guide(open: Boolean) {
        guideOpen = open
        write()
    }

    fun start(scope: CoroutineScope) {
        running = true
        ContextCompat.registerReceiver(
            context, receiver, IntentFilter(IPHONE_STATUS_ACTION), IPHONE_STATUS_SENDER, null, ContextCompat.RECEIVER_EXPORTED,
        )
        beat =
            scope.launch {
                while (isActive) {
                    write()
                    delay(BEAT_MILLIS)
                }
            }
    }

    /** The night is over: the host may re-sign again at once, and first installs stop. */
    fun stop() {
        running = false
        beat?.cancel()
        runCatching { context.unregisterReceiver(receiver) }
        synchronized(this) { file()?.delete() }
    }

    private fun accept(json: String?) {
        if (json == null || json.length > IPHONE_STATUS_MAX) return
        try {
            JSONObject(json) // only an object is a status; the page checks its fields
            latest.set(json)
        } catch (e: JSONException) {
            Log.w(TAG, "ignored a status that is not a JSON object", e)
        }
    }

    private fun file(): File? = dir?.resolve("iphone.json")

    // The page calls in on the WebView's bridge thread, the beat runs on its own: one writer at a time.
    @Synchronized
    private fun write() {
        val target = file() ?: return
        if (!running) return
        try {
            target.parentFile?.mkdirs()
            // renamed into place, so the host never reads half a file
            val tmp = File(target.path + ".tmp")
            tmp.writeText(JSONObject().put("at", clock()).put("guide", guideOpen).toString())
            if (!tmp.renameTo(target)) Log.w(TAG, "could not move the heartbeat into place")
        } catch (e: IOException) {
            Log.w(TAG, "could not write the heartbeat", e)
        }
    }
}
