package ui.tv.settings

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.util.Log
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.ContextCompat
import androidx.core.content.edit
import kotlinx.coroutines.delay
import model.FunstationStatus
import model.NO_ANSWER_AFTER_MILLIS
import model.parseFunstationStatus
import java.io.File
import java.io.IOException

/*
 * The funstation-doctor helper on the Linux host checks and fixes the box, and hands its status in
 * with `am broadcast -a FUNSTATION_STATUS_ACTION -p com.mediagram.android --es status '<json>'`
 * through `waydroid shell`, which runs as root; the page answers with request files the helper
 * polls. A device nobody tells — the TV box, a phone — never shows Troubleshooting.
 */
internal const val FUNSTATION_STATUS_ACTION = "com.mediagram.android.FUNSTATION_STATUS"
internal const val FUNSTATION_STATUS_EXTRA = "status"

// Only the system, the shell and root hold it, so no installed app can fake the box's status.
internal const val FUNSTATION_STATUS_SENDER = "android.permission.DUMP"

private const val PREFS = "funstation_status"
private const val KEY = "json"
private const val REQUESTS = "funstation/requests"
private const val REQUEST_MAX_AGE_MILLIS = 60_000L
private const val TAG = "FunstationLink"

/**
 * The helper's last status, or `null` when it never reported one; kept as the raw JSON across
 * launches. Only heard while Settings is open, and the helper speaks unasked only on a change or
 * every 10 minutes, so every visit asks for one (a `check` request) as soon as this listens —
 * told before or not, since a box set up a moment ago has told nobody yet.
 */
@Composable
internal fun rememberFunstationStatus(): FunstationStatus? {
    val context = LocalContext.current
    val prefs = remember(context) { context.getSharedPreferences(PREFS, Context.MODE_PRIVATE) }
    var status by remember(prefs) { mutableStateOf(prefs.getString(KEY, null)?.let(::parseFunstationStatus)) }
    DisposableEffect(context) {
        val receiver =
            object : BroadcastReceiver() {
                override fun onReceive(context: Context, intent: Intent) {
                    val json = intent.getStringExtra(FUNSTATION_STATUS_EXTRA) ?: return
                    status = parseFunstationStatus(json) ?: return
                    prefs.edit { putString(KEY, json) }
                }
            }
        ContextCompat.registerReceiver(
            context, receiver, IntentFilter(FUNSTATION_STATUS_ACTION), FUNSTATION_STATUS_SENDER, null, ContextCompat.RECEIVER_EXPORTED,
        )
        pruneFunstationRequests(context)
        writeFunstationRequest(context, "check")
        onDispose { context.unregisterReceiver(receiver) }
    }
    return status
}

/**
 * Leaves the helper a request, `<millis>-<kind>` holding [testId] or nothing, and returns those
 * millis: wall-clock, since the helper drops requests older than a minute by its own clock, the
 * same kernel's under WayDroid. Written as `.tmp` and renamed, so the helper never reads half a
 * file. A failed write only logs: the box never answers it, and the page says so after 10 s.
 */
internal fun writeFunstationRequest(context: Context, kind: String, testId: String? = null): Long {
    val millis = System.currentTimeMillis()
    val name = "$millis-$kind"
    try {
        val folder = File(context.getExternalFilesDir(null) ?: throw IOException("no external files folder"), REQUESTS)
        folder.mkdirs()
        val tmp = File(folder, "$name.tmp")
        tmp.writeText(testId.orEmpty())
        if (!tmp.renameTo(File(folder, name))) {
            tmp.delete()
            throw IOException("could not rename $tmp")
        }
    } catch (e: IOException) {
        Log.w(TAG, "request $name not written", e)
    }
    return millis
}

/**
 * Deletes this app's request files older than a minute, by the millis in their names: the helper
 * drops those unread anyway, and a device without one keeps at most the latest visit's `check`.
 */
private fun pruneFunstationRequests(context: Context) {
    val cutoff = System.currentTimeMillis() - REQUEST_MAX_AGE_MILLIS
    val files = File(context.getExternalFilesDir(null) ?: return, REQUESTS).listFiles() ?: return
    for (file in files) {
        val millis = file.name.substringBefore('-').toLongOrNull() ?: continue
        if (millis < cutoff && !file.delete()) Log.w(TAG, "old request ${file.name} not deleted")
    }
}

/**
 * The wall clock the stale rule reads, `0` for the first [NO_ANSWER_AFTER_MILLIS] of a Settings
 * visit and then re-read every minute. A stored status is old by nature when Settings opens, and
 * the `check` asked for then has that long to answer before the box is called silent.
 */
@Composable
internal fun rememberStaleClock(): Long {
    var now by remember { mutableLongStateOf(0L) }
    LaunchedEffect(Unit) {
        delay(NO_ANSWER_AFTER_MILLIS)
        while (true) {
            now = System.currentTimeMillis()
            delay(60_000)
        }
    }
    return now
}

/**
 * True once the request written at [sentAt] has waited [NO_ANSWER_AFTER_MILLIS] and no status sent
 * since has come ([checkedAt], the latest status's own whole seconds, is older than the request).
 */
@Composable
internal fun rememberUnanswered(sentAt: Long?, checkedAt: Long): Boolean {
    var waited by remember(sentAt) { mutableStateOf(false) }
    LaunchedEffect(sentAt) {
        if (sentAt == null) return@LaunchedEffect
        delay(NO_ANSWER_AFTER_MILLIS)
        waited = true
    }
    return waited && sentAt != null && checkedAt < sentAt / 1000
}

/** What the page says when a request has waited [NO_ANSWER_AFTER_MILLIS] without a status. */
internal const val BOX_NOT_ANSWERING = "The box isn't answering"
