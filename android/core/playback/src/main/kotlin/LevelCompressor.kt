package playback

import data.settings.SoundMode
import kotlin.math.abs
import kotlin.math.exp
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow

/** One compressor setting. The make-up gain brings a full-scale passage back to full scale. */
internal data class CompressorCurve(
    val thresholdDb: Float,
    val ratio: Float,
    val attackMs: Float,
    val releaseMs: Float,
    val ceilingDb: Float,
) {
    val makeupDb: Float get() = -thresholdDb * (1 - 1 / ratio)
}

internal fun SoundTuning.curveFor(mode: SoundMode): CompressorCurve? = when (mode) {
    SoundMode.ORIGINAL -> null
    SoundMode.CLEAR_VOICES -> CompressorCurve(clearThresholdDb, clearRatio, attackMs, releaseMs, ceilingDb)
    SoundMode.NIGHT -> CompressorCurve(nightThresholdDb, nightRatio, attackMs, releaseMs, ceilingDb)
}

/**
 * A linked feed-forward compressor followed by a limiter. One gain serves all
 * channels, taken from the loudest sample of the frame, so the stereo image
 * does not lean when one side is louder. Samples are float, -1..1.
 *
 * The detector is a plain peak: with no look-ahead the limiter, not the
 * detector, is what guards the ceiling, so a smarter detector would not
 * change what reaches the speakers. Gain is smoothed in dB.
 */
internal class LevelCompressor(private val sampleRate: Int) {
    private var curve: CompressorCurve? = null
    private var makeupDb = 0f
    private var makeupStep = 0f
    private var makeupTarget = 0f
    private var reductionDb = 0f
    private var limiterDb = 0f
    private val limiterRelease = coefficient(LIMITER_RELEASE_MS)

    /** Takes effect smoothly: the make-up ramps linearly, so switching mid-film makes no step. */
    fun setCurve(curve: CompressorCurve) {
        val first = this.curve == null
        this.curve = curve
        makeupTarget = curve.makeupDb
        if (first) {
            makeupDb = makeupTarget
            makeupStep = 0f
        } else {
            makeupStep = (makeupTarget - makeupDb) / (RAMP_MS * sampleRate / 1000f)
        }
    }

    fun reset() {
        reductionDb = 0f
        limiterDb = 0f
        makeupDb = makeupTarget
        makeupStep = 0f
    }

    fun process(frame: FloatArray, channels: Int) {
        val c = curve ?: return
        var peak = 0f
        for (i in 0 until channels) peak = max(peak, abs(frame[i]))
        val levelDb = if (peak > SILENCE) 20f * log10(peak) else SILENCE_DB

        // Level above the threshold is reduced by (1 - 1/ratio); attack when the gain must fall.
        val wanted = -max(0f, levelDb - c.thresholdDb) * (1 - 1 / c.ratio)
        val coef = coefficient(if (wanted < reductionDb) c.attackMs else c.releaseMs)
        reductionDb = wanted + (reductionDb - wanted) * coef

        if (makeupStep != 0f) {
            makeupDb += makeupStep
            if ((makeupStep > 0 && makeupDb >= makeupTarget) || (makeupStep < 0 && makeupDb <= makeupTarget)) {
                makeupDb = makeupTarget
                makeupStep = 0f
            }
        }

        // Instant attack, 50 ms release: the frame itself is never allowed above the ceiling.
        val gainDb = makeupDb + reductionDb
        val outDb = levelDb + gainDb
        limiterDb = min(limiterDb * limiterRelease, min(0f, c.ceilingDb - outDb))
        val gain = 10f.pow((gainDb + limiterDb) / 20f)
        for (i in 0 until channels) frame[i] *= gain
    }

    private fun coefficient(ms: Float): Float = exp(-1f / (ms * sampleRate / 1000f))

    private companion object {
        const val RAMP_MS = 50f
        const val LIMITER_RELEASE_MS = 50f
        const val SILENCE = 1e-7f
        const val SILENCE_DB = -140f
    }
}
