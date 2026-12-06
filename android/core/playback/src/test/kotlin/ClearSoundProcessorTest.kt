package playback

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor.AudioFormat
import androidx.media3.common.audio.AudioProcessor.StreamMetadata
import data.settings.SoundMode
import data.settings.SoundMode.CLEAR_VOICES
import data.settings.SoundMode.NIGHT
import data.settings.SoundMode.ORIGINAL
import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.sqrt
import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class ClearSoundProcessorTest {
    private val rate = 48_000
    private val ms = rate / 1000
    private val pcm16 = C.ENCODING_PCM_16BIT
    private val float = C.ENCODING_PCM_FLOAT
    private val speechPeak = 10.0.pow(-30 / 20.0) * sqrt(2.0) // a sine at -30 dBFS RMS
    private val ceiling = 10.0.pow(-1 / 20.0)

    private fun processor(mode: SoundMode, tv: Boolean) = ClearSoundProcessor({ mode }, tv, SoundTuningSource.Defaults)

    private fun format(channels: Int, encoding: Int) = AudioFormat(rate, channels, encoding)

    /** Configures and flushes, as the sink does before the first buffer. */
    private fun ClearSoundProcessor.start(channels: Int, encoding: Int) = configure(format(channels, encoding)).also { flush(StreamMetadata.DEFAULT) }

    /** 1 kHz, so every 24 frames is half a period. */
    private fun sine(peak: Double, n: Int) = peak * sin(2 * PI * 1000 * n / rate)

    private fun bytesPerSample(encoding: Int) = if (encoding == float) 4 else 2

    /** Interleaved PCM made by [signal] (frame, channel) in -1..1; 16-bit maps 1 to 32767. */
    private fun pcm(frames: Int, channels: Int, encoding: Int, signal: (Int, Int) -> Double): ByteBuffer {
        val b = ByteBuffer.allocateDirect(frames * channels * bytesPerSample(encoding)).order(ByteOrder.nativeOrder())
        for (i in 0 until frames * channels) {
            val v = signal(i / channels, i % channels)
            if (encoding == float) b.putFloat(v.toFloat()) else b.putShort((v * 32767).roundToInt().toShort())
        }
        return b.also { it.flip() }
    }

    /** Feeds [input] in 10 ms buffers and returns everything that came out. */
    private fun ClearSoundProcessor.bytes(input: ByteBuffer, channels: Int, encoding: Int): ByteBuffer {
        val all = ByteArrayOutputStream()
        while (input.hasRemaining()) {
            val buffer = input.slice().order(ByteOrder.nativeOrder())
            buffer.limit(min(buffer.remaining(), 10 * ms * channels * bytesPerSample(encoding)))
            input.position(input.position() + buffer.limit())
            queueInput(buffer)
            val out = output
            all.write(ByteArray(out.remaining()).also { out.get(it) })
        }
        return ByteBuffer.wrap(all.toByteArray()).order(ByteOrder.nativeOrder())
    }

    /** Output samples, interleaved: float as is, 16-bit as raw sample values. */
    private fun ClearSoundProcessor.samples(input: ByteBuffer, channels: Int, encoding: Int) = bytes(input, channels, encoding)
        .let { out -> FloatArray(out.remaining() / bytesPerSample(encoding)) { if (encoding == float) out.getFloat() else out.getShort().toFloat() } }

    /** RMS in dBFS of channel 0 of [x], [width] channels per frame, frames [from] until [to]. */
    private fun rmsDb(x: FloatArray, width: Int, from: Int, to: Int) =
        10 * log10((from until to).sumOf { x[it * width].toDouble().pow(2) } / (to - from))

    private fun peak(x: FloatArray, width: Int, from: Int, to: Int) = (from until to).maxOf { abs(x[it * width]) }.toDouble()

    @Test
    fun originalOnAPhoneLeavesTheChainAlone() {
        val p = processor(ORIGINAL, tv = false)
        assertEquals(AudioFormat.NOT_SET, p.configure(format(6, pcm16)))
        assertFalse(p.isActive)
    }

    @Test
    fun originalOnATelevisionIsBitIdentical() {
        val p = processor(ORIGINAL, tv = true)
        p.start(6, pcm16)
        assertTrue(p.isActive)
        val input = pcm(rate / 2, 6, pcm16) { n, c -> 0.9 * sin(2 * PI * (200 + 100 * c) * n / rate) }
        val expected = ByteArray(input.remaining()).also { input.duplicate().get(it) }
        assertContentEquals(expected, p.bytes(input, 6, pcm16).array())
    }

    @Test
    fun clearVoicesOnAPhoneFoldsSixChannelsToTwo() {
        for (channels in listOf(6, 8)) for (encoding in listOf(pcm16, float)) {
            assertEquals(format(2, encoding), processor(CLEAR_VOICES, tv = false).configure(format(channels, encoding)))
        }
    }

    @Test
    fun clearVoicesOnATelevisionKeepsSixChannelsWithTheMixInFront() {
        val p = processor(CLEAR_VOICES, tv = true)
        assertEquals(format(6, pcm16), p.start(6, pcm16))
        val out = p.samples(pcm(rate / 2, 6, pcm16) { n, _ -> sine(0.5, n) }, 6, pcm16)
        for (n in 50 * ms until rate / 2) for (c in 2..5) assertEquals(0f, out[n * 6 + c], "frame $n channel $c")
        assertTrue(peak(out, 6, 0, rate / 2) > 1000)
    }

    @Test
    fun originalToClearVoicesOnATelevisionCrossfadesOver50Ms() {
        var mode = ORIGINAL
        val p = ClearSoundProcessor({ mode }, true, SoundTuningSource.Defaults).apply { start(6, pcm16) }
        p.bytes(pcm(10 * ms, 6, pcm16) { n, _ -> sine(0.5, n) }, 6, pcm16)
        mode = CLEAR_VOICES
        val out = p.samples(pcm(100 * ms, 6, pcm16) { n, _ -> sine(0.5, n) }, 6, pcm16)
        // The LFE is still sounding as the fade starts and gone once it ends.
        assertTrue((0 until ms).any { out[it * 6 + 3] != 0f })
        assertTrue((50 * ms until 100 * ms).all { out[it * 6 + 3] == 0f })
    }

    @Test
    fun aLoudBurstAfterQuietSpeechIsNoLouderThanOriginal() {
        val speech = 2 * rate
        val end = speech + rate / 2
        val burst = setOf(0, 1, 4, 5) // FL FR BL BR
        val signal = { n: Int, c: Int -> if (n < speech) (if (c == 2) sine(speechPeak, n) else 0.0) else if (c in burst) sine(ceiling, n) else 0.0 }
        // The standard downmix's left channel: FL + 0.7071 FC + 0.7071 BL, no LFE, clamped to full scale.
        val reference = FloatArray(end) { n -> (signal(n, 0) + 0.7071 * (signal(n, 2) + signal(n, 4))).coerceIn(-1.0, 1.0).toFloat() }
        fun left(mode: SoundMode) = processor(mode, tv = false).run { start(6, float); samples(pcm(end, 6, float, signal), 6, float) }
        val clear = left(CLEAR_VOICES)
        val night = left(NIGHT)
        fun speechDb(x: FloatArray, width: Int) = rmsDb(x, width, speech - rate, speech)
        fun gap(x: FloatArray, width: Int) = rmsDb(x, width, speech, end) - speechDb(x, width)

        val clearPeak = peak(clear, 2, speech, end)
        assertTrue(clearPeak <= peak(reference, 1, speech, end), "burst peak $clearPeak")
        assertTrue(speechDb(clear, 2) >= speechDb(reference, 1) + 6, "speech ${speechDb(clear, 2)} vs ${speechDb(reference, 1)}")
        assertTrue(gap(night, 2) < gap(clear, 2), "night gap ${gap(night, 2)}, clear gap ${gap(clear, 2)}")
        assertTrue(gap(clear, 2) < gap(reference, 1), "clear gap ${gap(clear, 2)}, reference gap ${gap(reference, 1)}")
    }

    @Test
    fun sixteenBitFullScaleStaysUnderTheCeiling() {
        val limit = 32767 * ceiling + 1
        for (mode in listOf(CLEAR_VOICES, NIGHT)) for (tv in listOf(false, true)) {
            val square = pcm(rate / 2, 6, pcm16) { n, _ -> if (n / 24 % 2 == 0) 1.0 else -1.0 }
            val loudest = processor(mode, tv).run { start(6, pcm16); samples(square, 6, pcm16) }.maxOf { abs(it) }
            assertTrue(loudest <= limit, "$mode tv=$tv loudest $loudest")
            assertTrue(loudest > 16_000, "$mode tv=$tv went quiet: $loudest")
        }
    }

    @Test
    fun unhandledLayoutsAndEncodingsPassThrough() {
        for (tv in listOf(false, true)) {
            val p = processor(CLEAR_VOICES, tv)
            for (f in listOf(format(4, pcm16), format(3, float), format(6, C.ENCODING_PCM_24BIT))) {
                assertEquals(AudioFormat.NOT_SET, p.configure(f))
                p.flush(StreamMetadata.DEFAULT)
                assertFalse(p.isActive)
            }
        }
    }

    @Test
    fun switchingClearToNightKeepsTheFormat() {
        var mode = CLEAR_VOICES
        val p = ClearSoundProcessor({ mode }, false, SoundTuningSource.Defaults)
        assertEquals(format(2, float), p.start(6, float))
        val speech = { n: Int, c: Int -> if (c == 2) sine(speechPeak, n) else 0.0 }
        val clear = p.samples(pcm(rate, 6, float, speech), 6, float)
        mode = NIGHT
        val night = p.samples(pcm(rate, 6, float, speech), 6, float)
        assertTrue(p.isActive)
        assertEquals(rate * 2, night.size) // still two float channels a frame
        assertTrue(rmsDb(night, 2, rate / 2, rate) > rmsDb(clear, 2, rate / 2, rate) + 3)
    }

    @Test
    fun theTuningIsReadAtConfigureAndFlush() {
        var reads = 0
        val p = ClearSoundProcessor({ CLEAR_VOICES }, false) { reads++; SoundTuning() }
        p.configure(format(6, float))
        assertEquals(1, reads)
        p.flush(StreamMetadata.DEFAULT)
        assertEquals(2, reads)
        p.bytes(pcm(100 * ms, 6, float) { _, _ -> 0.1 }, 6, float)
        assertEquals(2, reads)
    }
}
