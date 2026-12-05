package playback

import data.settings.SoundMode
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class LevelCompressorTest {
    private val rate = 48_000
    private val ms = rate / 1000
    private val tuning = SoundTuning()
    private val clear = assertNotNull(tuning.curveFor(SoundMode.CLEAR_VOICES))
    private val night = assertNotNull(tuning.curveFor(SoundMode.NIGHT))

    private fun compressor(curve: CompressorCurve) = LevelCompressor(rate).also { it.setCurve(curve) }

    /** A 1 kHz sine of [peakDb] dBFS peak in both channels of a stereo frame; each 1 ms holds one period. */
    private fun run(c: LevelCompressor, peakDb: Double, from: Int, to: Int, out: (Int, Float) -> Unit = { _, _ -> }) {
        val frame = FloatArray(2)
        for (n in from until to) {
            frame[0] = (10.0.pow(peakDb / 20) * sin(2 * PI * 1000 * n / rate)).toFloat()
            frame[1] = frame[0]
            c.process(frame, 2)
            out(n, frame[0])
        }
    }

    /** Peak in dBFS of each successive millisecond starting at frame [from]. */
    private fun peaksPerMs(c: LevelCompressor, peakDb: Double, from: Int, count: Int): DoubleArray {
        val peaks = DoubleArray(count)
        var peak = 0f
        run(c, peakDb, from, from + count * ms) { n, v ->
            peak = max(peak, abs(v))
            if ((n - from + 1) % ms == 0) {
                peaks[(n - from) / ms] = 20 * log10(peak.toDouble())
                peak = 0f
            }
        }
        return peaks
    }

    private fun staticPeakDb(curve: CompressorCurve, peakDb: Double) =
        peakDb + curve.makeupDb + curve.reductionAt(peakDb.toFloat())

    private fun rmsDbAfterSettling(curve: CompressorCurve): Double {
        val c = compressor(curve)
        val rmsDb = -40.0
        val peakDb = rmsDb + 20 * log10(sqrt(2.0))
        run(c, peakDb, 0, rate)
        var sum = 0.0
        run(c, peakDb, rate, 2 * rate) { _, v -> sum += v * v }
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
            val c = compressor(curve)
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

    private fun assertSmoothSwitch(from: CompressorCurve, to: CompressorCurve, peakDb: Double) {
        val c = compressor(from)
        run(c, peakDb, 0, rate)
        c.setCurve(to)
        val peaks = peaksPerMs(c, peakDb, rate, 300)
        val low = min(staticPeakDb(from, peakDb), staticPeakDb(to, peakDb))
        for (i in 1 until peaks.size) {
            assertTrue(abs(peaks[i] - peaks[i - 1]) < 1.0, "step of ${peaks[i] - peaks[i - 1]} dB at $i ms")
        }
        assertTrue(peaks.min() >= low - 0.5, "dipped to ${peaks.min()} dBFS, lower static level is $low")
        assertEquals(staticPeakDb(to, peakDb), peaks.last(), 0.5)
    }

    @Test
    fun switchingCurvesRampsWithoutAStep() {
        assertSmoothSwitch(clear, night, -37.0)
        assertSmoothSwitch(clear, night, -10.0)
        assertSmoothSwitch(night, clear, -10.0)
    }

    /** A second switch while the first ramp is still running must not drop the gain still owed. */
    @Test
    fun aSwitchDuringARampDoesNotStep() {
        val c = compressor(clear)
        run(c, -37.0, 0, rate)
        c.setCurve(night)
        val first = peaksPerMs(c, -37.0, rate, 20)
        c.setCurve(clear)
        val second = peaksPerMs(c, -37.0, rate + 20 * ms, 300)
        val peaks = first + second
        for (i in 1 until peaks.size) {
            assertTrue(abs(peaks[i] - peaks[i - 1]) < 1.0, "step of ${peaks[i] - peaks[i - 1]} dB at $i ms")
        }
    }

    @Test
    fun loudPassagesAreReducedByTheRatio() {
        for ((curve, expected) in listOf(clear to -5.0, night to -2.5)) {
            val c = compressor(curve)
            run(c, -10.0, 0, rate)
            assertEquals(expected, peaksPerMs(c, -10.0, rate, 1).last(), 0.5)
        }
    }

    @Test
    fun attackCatchesALoudOnsetQuickly() {
        val c = compressor(clear)
        run(c, -40.0, 0, rate)
        val peaks = peaksPerMs(c, -10.0, rate, 50)
        assertEquals(-5.0, peaks.last(), 1.0)
    }

    @Test
    fun releaseLetsGoSlowly() {
        val c = compressor(clear)
        run(c, -10.0, 0, rate)
        val quietStatic = staticPeakDb(clear, -40.0) + 40
        val loudStatic = staticPeakDb(clear, -10.0) + 10
        val after50 = peaksPerMs(c, -40.0, rate, 50).last() + 40
        assertTrue((after50 - loudStatic) / (quietStatic - loudStatic) < 0.5, "recovered to $after50 dB of gain")
        val later = peaksPerMs(c, -40.0, rate + 50 * ms, 950).last() + 40
        assertEquals(quietStatic, later, 0.5)
    }

    @Test
    fun channelsShareOneGain() {
        val c = compressor(clear)
        val frame = FloatArray(2)
        repeat(rate / 10) {
            frame[0] = 0.5f
            frame[1] = 0.01f
            c.process(frame, 2)
        }
        assertEquals(frame[0] / 0.5f, frame[1] / 0.01f, 1e-4f)
    }

    @Test
    fun curveForUsesTheMakeUpOverride() {
        val curve = assertNotNull(SoundTuning(nightMakeupDb = 10f).curveFor(SoundMode.NIGHT))
        assertEquals(10f, curve.makeupDb)
        assertEquals(12f, assertNotNull(SoundTuning(nightMakeupDb = 10f).curveFor(SoundMode.CLEAR_VOICES)).makeupDb)
    }

    @Test
    fun curveForOriginalIsNull() {
        assertNull(tuning.curveFor(SoundMode.ORIGINAL))
    }
}
