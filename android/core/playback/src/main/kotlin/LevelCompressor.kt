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
    val makeupDb: Float = -thresholdDb * (1 - 1 / ratio),
) {
    /** Reduction the static curve applies to a peak at [levelDb]. */
    fun reductionAt(levelDb: Float): Float = -max(0f, levelDb - thresholdDb) * (1 - 1 / ratio)

    /** The level whose static reduction is [reductionDb], or null when there is none to invert. */
    fun levelFor(reductionDb: Float): Float? =
        if (reductionDb < 0f && ratio > 1f) thresholdDb - reductionDb / (1 - 1 / ratio) else null
}

private fun CompressorCurve.withMakeup(override: Float?) = if (override == null) this else copy(makeupDb = override)

internal fun SoundTuning.curveFor(mode: SoundMode): CompressorCurve? = when (mode) {
    SoundMode.ORIGINAL -> null
    SoundMode.CLEAR_VOICES -> CompressorCurve(clearThresholdDb, clearRatio, attackMs, releaseMs, ceilingDb).withMakeup(clearMakeupDb)
    SoundMode.NIGHT -> CompressorCurve(nightThresholdDb, nightRatio, attackMs, releaseMs, ceilingDb).withMakeup(nightMakeupDb)
}

/**
 * A linked feed-forward compressor followed by a limiter. One gain serves all
 * channels, taken from the loudest sample of the frame, so the stereo image
 * does not lean when one side is louder. Samples are float, -1..1.
 *
 * The detector is a peak follower that falls over 20 ms, so a sine reads as
 * its crest rather than ripple between crests. With no look-ahead the
 * limiter, which reads the frame's own peak, is what guards the ceiling.
 * Gain is smoothed in dB.
 */
internal class LevelCompressor(private val sampleRate: Int) {
    private var curve: CompressorCurve? = null
    private var reductionDb = 0f
    private var limiterDb = 0f
    private var envelope = 0f
    private val envelopeDecay = coefficient(ENVELOPE_DECAY_MS)
    private val limiterRelease = coefficient(LIMITER_RELEASE_MS)
    private val rampFrames = (RAMP_MS * sampleRate / 1000f).toInt()

    // Gain still owed to the old curve after a switch; it runs down linearly to zero.
    private var offsetDb = 0f
    private var offsetFramesLeft = 0

    /**
     * Takes effect smoothly. The total gain stays continuous at the switch and
     * moves to the new curve's value over 50 ms: the reduction is re-based onto
     * the new curve at the level it implies, and the remaining difference
     * runs down as a linear offset. Attack and release carry on from there.
     */
    fun setCurve(curve: CompressorCurve) {
        val old = this.curve
        this.curve = curve
        if (old == null) return
        val oldTotal = old.makeupDb + reductionDb + offsetDb
        reductionDb = old.levelFor(reductionDb)?.let(curve::reductionAt) ?: 0f
        offsetDb = oldTotal - (curve.makeupDb + reductionDb)
        offsetFramesLeft = rampFrames
    }

    fun reset() {
        reductionDb = 0f
        limiterDb = 0f
        envelope = 0f
        offsetDb = 0f
        offsetFramesLeft = 0
    }

    fun process(frame: FloatArray, channels: Int) {
        val c = curve ?: return
        var peak = 0f
        for (i in 0 until channels) peak = max(peak, abs(frame[i]))
        envelope = max(peak, envelope * envelopeDecay)
        val levelDb = toDb(peak)
        val envelopeDb = toDb(envelope)

        // Level above the threshold is reduced by (1 - 1/ratio); attack when the gain must fall.
        val wanted = c.reductionAt(envelopeDb)
        val coef = coefficient(if (wanted < reductionDb) c.attackMs else c.releaseMs)
        reductionDb = wanted + (reductionDb - wanted) * coef

        if (offsetFramesLeft > 0) {
            offsetDb -= offsetDb / offsetFramesLeft
            offsetFramesLeft--
        }

        // Instant attack, 50 ms release: the frame itself is never allowed above the ceiling.
        val gainDb = c.makeupDb + reductionDb + offsetDb
        val outDb = levelDb + gainDb
        limiterDb = min(limiterDb * limiterRelease, min(0f, c.ceilingDb - outDb))
        val gain = 10f.pow((gainDb + limiterDb) / 20f)
        for (i in 0 until channels) frame[i] *= gain
    }

    private fun toDb(amplitude: Float) = if (amplitude > SILENCE) 20f * log10(amplitude) else SILENCE_DB

    private fun coefficient(ms: Float): Float = exp(-1f / (ms * sampleRate / 1000f))

    private companion object {
        const val RAMP_MS = 50f
        const val LIMITER_RELEASE_MS = 50f
        const val ENVELOPE_DECAY_MS = 20f
        const val SILENCE = 1e-7f
        const val SILENCE_DB = -140f
    }
}
