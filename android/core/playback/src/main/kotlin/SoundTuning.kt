package playback

import android.util.Log
import java.io.File
import java.util.Properties
import java.util.concurrent.atomic.AtomicBoolean

/** Where the tuning build looks for overrides, inside the app's external files folder. */
const val SOUND_TUNING_FILE = "sound-tuning.properties"

private const val TAG = "SoundTuning"

/**
 * The numbers the sound processor works to. The defaults are the shipped
 * values; a tuning build can override any of them from [SOUND_TUNING_FILE]
 * so they can be judged by ear on a real box without a rebuild.
 *
 * [clearMakeupDb] and [nightMakeupDb] replace the make-up gain that the
 * threshold and ratio imply, so the boost can be lowered by ear.
 *
 * [sixChannels] forces the 5.1 layout on or off when set, and leaves the
 * decision to the stream when null.
 */
data class SoundTuning(
    val voice: Float = 1f,
    val surround: Float = 0.5f,
    val clearThresholdDb: Float = -24f,
    val clearRatio: Float = 2f,
    val nightThresholdDb: Float = -32f,
    val nightRatio: Float = 4f,
    val attackMs: Float = 10f,
    val releaseMs: Float = 250f,
    val ceilingDb: Float = -1f,
    val clearMakeupDb: Float? = null,
    val nightMakeupDb: Float? = null,
    val sixChannels: Boolean? = null,
)

/** Hands the processor its tuning each time it configures or flushes. */
fun interface SoundTuningSource {
    fun current(): SoundTuning

    companion object {
        val Defaults: SoundTuningSource = SoundTuningSource { SoundTuning() }
    }
}

/**
 * Reads [file] over the starting values. A missing file, an unreadable one
 * or a value that is not a finite number in its range all leave the starting value in place;
 * tuning must never be the reason a film does not play.
 */
fun readSoundTuning(file: File): SoundTuning = readSoundTuning(file) {}

private fun readSoundTuning(file: File, onUnreadable: (Exception) -> Unit): SoundTuning {
    if (!file.exists()) return SoundTuning()
    val props = Properties()
    try {
        file.inputStream().use(props::load)
    } catch (e: Exception) {
        onUnreadable(e)
        return SoundTuning()
    }
    val start = SoundTuning()
    // A value that is not finite or lies outside its range is treated like a garbled one:
    // the key keeps its starting value. The make-up gain derived from these goes to the speakers.
    fun number(key: String, fallback: Float, min: Float, max: Float, minExclusive: Boolean = false): Float {
        val value = props.getProperty(key)?.trim()?.toFloatOrNull() ?: return fallback
        val aboveMin = if (minExclusive) value > min else value >= min
        return if (value.isFinite() && aboveMin && value <= max) value else fallback
    }
    fun makeup(key: String): Float? {
        val value = number(key, Float.NaN, 0f, 30f)
        return if (value.isNaN()) null else value
    }
    return SoundTuning(
        voice = number("voice", start.voice, 0f, 2f),
        surround = number("surround", start.surround, 0f, 2f),
        clearThresholdDb = number("clear_threshold_db", start.clearThresholdDb, -60f, 0f),
        clearRatio = number("clear_ratio", start.clearRatio, 1f, 20f),
        nightThresholdDb = number("night_threshold_db", start.nightThresholdDb, -60f, 0f),
        nightRatio = number("night_ratio", start.nightRatio, 1f, 20f),
        attackMs = number("attack_ms", start.attackMs, 0f, 2000f, minExclusive = true),
        releaseMs = number("release_ms", start.releaseMs, 0f, 2000f, minExclusive = true),
        ceilingDb = number("ceiling_db", start.ceilingDb, -20f, 0f),
        clearMakeupDb = makeup("clear_makeup_db"),
        nightMakeupDb = makeup("night_makeup_db"),
        sixChannels = when (props.getProperty("six_channels")?.trim()?.lowercase()) {
            "true" -> true
            "false" -> false
            else -> null
        },
    )
}

/**
 * The source for a build: [Defaults] unless this is the tuning build and
 * there is a [folder] to read from, in which case the file is re-read on
 * every call so edits take effect on the next track. An unreadable file
 * is warned about once per source, not on every call.
 */
fun soundTuningSource(enabled: Boolean, folder: File?): SoundTuningSource {
    if (!enabled || folder == null) return SoundTuningSource.Defaults
    val file = File(folder, SOUND_TUNING_FILE)
    val warned = AtomicBoolean(false)
    return SoundTuningSource {
        readSoundTuning(file) { e ->
            if (warned.compareAndSet(false, true)) Log.w(TAG, "cannot read $file, using the starting values", e)
        }
    }
}
