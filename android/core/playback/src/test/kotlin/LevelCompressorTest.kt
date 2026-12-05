package playback

import data.settings.SoundMode
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt
import kotlin.test.Test
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class LevelCompressorTest {
    private val rate = 48_000
    private val tuning = SoundTuning()
    private val clear = assertNotNull(tuning.curveFor(SoundMode.CLEAR_VOICES))
    private val night = assertNotNull(tuning.curveFor(SoundMode.NIGHT))

    /** A 1 kHz sine whose RMS is [rmsDb] dBFS, in both channels of a stereo frame. */
    private fun sine(rmsDb: Double, n: Int) =
        10.0.pow(rmsDb / 20) * sqrt(2.0) * sin(2 * PI * 1000 * n / rate)

    private fun run(c: LevelCompressor, rmsDb: Double, from: Int, to: Int, out: (Int, Float) -> Unit = { _, _ -> }) {
        val frame = FloatArray(2)
        for (n in from until to) {
            frame[0] = sine(rmsDb, n).toFloat()
            frame[1] = frame[0]
            c.process(frame, 2)
            out(n, frame[0])
        }
    }

    private fun rmsDbAfterSettling(curve: CompressorCurve): Double {
        val c = LevelCompressor(rate).also { it.setCurve(curve) }
        run(c, -40.0, 0, rate)
        var sum = 0.0
        run(c, -40.0, rate, 2 * rate) { _, v -> sum += v * v }
        return 10 * log10(sum / rate)
    }

    @Test
    fun quietSpeechComesUpByTheMakeUp() {
        val db = rmsDbAfterSettling(clear)
        assertTrue(abs(db - -28.0) <= 0.5, "was $db dBFS")
    }

    @Test
    fun nightLiftsQuietSpeechFurther() {
        val db = rmsDbAfterSettling(night)
        assertTrue(abs(db - -16.0) <= 0.5, "was $db dBFS")
    }

    @Test
    fun fullScaleStaysAtOrBelowTheCeiling() {
        val limit = 10.0.pow(-1.0 / 20) + 1e-4
        for (curve in listOf(clear, night)) {
            val c = LevelCompressor(rate).also { it.setCurve(curve) }
            val frame = FloatArray(2)
            var worst = 0f
            for (n in 0 until rate) {
                frame[0] = if ((n / 24) % 2 == 0) 1f else -1f
                frame[1] = frame[0]
                c.process(frame, 2)
                worst = max(worst, max(abs(frame[0]), abs(frame[1])))
            }
            assertTrue(worst <= limit, "peak $worst above $limit")
        }
    }

    @Test
    fun switchingCurvesRampsWithoutAStep() {
        val c = LevelCompressor(rate).also { it.setCurve(clear) }
        run(c, -40.0, 0, rate)
        c.setCurve(night)
        val ms = rate / 1000
        val peaks = DoubleArray(300)
        var peak = 0f
        run(c, -40.0, rate, rate + 300 * ms) { n, v ->
            peak = max(peak, abs(v))
            if ((n - rate + 1) % ms == 0) {
                peaks[(n - rate) / ms] = 20 * log10(peak.toDouble())
                peak = 0f
            }
        }
        for (i in 1 until peaks.size) {
            assertTrue(abs(peaks[i] - peaks[i - 1]) < 1.0, "step of ${peaks[i] - peaks[i - 1]} dB at ${i} ms")
        }
        // Peak of a sine sits 3.01 dB above its RMS.
        assertTrue(abs(peaks.last() - (-16.0 + 3.01)) <= 0.5, "ended at ${peaks.last()} dBFS peak")
    }

    @Test
    fun curveForOriginalIsNull() {
        assertNull(tuning.curveFor(SoundMode.ORIGINAL))
    }
}
