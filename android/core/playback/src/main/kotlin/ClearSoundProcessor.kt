// media3 marks BaseAudioProcessor @UnstableApi; the version is pinned, see CacheProvider.
@file:androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)

package playback

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor.AudioFormat
import androidx.media3.common.audio.AudioProcessor.StreamMetadata
import androidx.media3.common.audio.BaseAudioProcessor
import data.isTelevision
import data.settings.SoundMode
import java.nio.Buffer
import java.nio.ByteBuffer
import kotlin.math.max
import kotlin.math.min

/** A television hands 5.1 and 7.1 on to the receiver as they are; other devices fold them to stereo. */
internal fun keepsChannelCount(context: Context): Boolean = isTelevision(context)

/**
 * *Clear voices* and *Night* in the player's sink: a dialogue-first fold of 5.1 or 7.1
 * into the front pair ([dialogueWeights]) followed by a [LevelCompressor].
 *
 * A device that folds to stereo changes the channel count, so it is inactive in
 * *Original* and needs an audio restart to switch. A device that [keepsChannelCount]
 * puts the fold in front with the other channels silent, and crossfades over 50 ms
 * between that and the untouched input, so the viewer can switch mid-film; once
 * *Original* has faded in, samples go through bit for bit.
 *
 * Streams it cannot read (other channel counts, other encodings) are left alone,
 * never silenced. [mode] is read once per buffer on the playback thread; [tuning] at
 * configure and flush.
 */
internal class ClearSoundProcessor(
    private val mode: () -> SoundMode,
    private val keepsChannelCount: Boolean,
    private val tuning: SoundTuningSource,
) : BaseAudioProcessor() {
    // Sized for 7.1, the widest layout handled, so no buffer allocates.
    private val dry = FloatArray(MAX_CHANNELS)
    private val wet = FloatArray(MAX_CHANNELS)

    private var weights: Array<FloatArray>? = null
    private var curves: List<CompressorCurve?> = emptyList()
    private lateinit var compressor: LevelCompressor
    private var curve: CompressorCurve? = null
    private var downmixes = false
    private var share = 0f
    private var shareStep = 0f

    // media3 applies a new format only at the next flush, and the previous stream may
    // still drain through this instance until then, so this only decides the format.
    override fun onConfigure(input: AudioFormat): AudioFormat {
        val keeps = tuning.current().sixChannels ?: keepsChannelCount
        val channels = input.channelCount
        val readable = input.encoding == C.ENCODING_PCM_16BIT || input.encoding == C.ENCODING_PCM_FLOAT
        if (!readable || channels !in HANDLED_CHANNELS) return AudioFormat.NOT_SET
        if (!keeps && mode() == SoundMode.ORIGINAL) return AudioFormat.NOT_SET
        val outChannels = if (channels >= 6 && !keeps) 2 else channels
        return AudioFormat(input.sampleRate, outChannels, input.encoding)
    }

    override fun onFlush(streamMetadata: StreamMetadata) {
        if (outputAudioFormat == AudioFormat.NOT_SET) return
        val t = tuning.current()
        val rate = inputAudioFormat.sampleRate
        weights = dialogueWeights(inputAudioFormat.channelCount, t.voice, t.surround)
        curves = SoundMode.entries.map(t::curveFor)
        // A fresh compressor after a seek: its first curve snaps rather than gliding from before.
        compressor = LevelCompressor(rate)
        curve = null
        downmixes = outputAudioFormat.channelCount < inputAudioFormat.channelCount
        shareStep = 1000f / (RAMP_MS * rate)
        share = target(mode())
    }

    // Folded output cannot carry Original's channels, so it waits for the audio restart.
    private fun target(mode: SoundMode) = if (mode == SoundMode.ORIGINAL && !downmixes) 0f else 1f

    override fun queueInput(inputBuffer: ByteBuffer) {
        val mode = mode()
        val target = target(mode)
        curves[mode.ordinal]?.let {
            if (it !== curve) {
                compressor.setCurve(it)
                curve = it
            }
        }
        val frames = inputBuffer.remaining() / inputAudioFormat.bytesPerFrame
        val inBytes = frames * inputAudioFormat.bytesPerFrame
        val out = replaceOutputBuffer(frames * outputAudioFormat.bytesPerFrame)
        if (share == 0f && target == 0f) {
            // Original fully faded in: the bytes go out as they came, and the box skips the work.
            flip(out.put(inputBuffer.slice().limit(inBytes) as ByteBuffer))
            inputBuffer.position(inputBuffer.position() + inBytes)
            return
        }
        val channels = inputAudioFormat.channelCount
        val outChannels = outputAudioFormat.channelCount
        val float = inputAudioFormat.encoding == C.ENCODING_PCM_FLOAT
        val w = weights
        repeat(frames) {
            for (c in 0 until channels) dry[c] = if (float) inputBuffer.getFloat() else inputBuffer.getShort() / PCM16_SCALE
            if (w == null) {
                dry.copyInto(wet, endIndex = channels)
            } else {
                wet.fill(0f, 0, outChannels)
                for (c in 0 until channels) {
                    wet[0] += w[0][c] * dry[c]
                    wet[1] += w[1][c] * dry[c]
                }
            }
            compressor.process(wet, if (w == null) channels else 2)
            share = if (share < target) min(target, share + shareStep) else max(target, share - shareStep)
            for (c in 0 until outChannels) {
                val v = if (share >= 1f) wet[c] else dry[c] + (wet[c] - dry[c]) * share
                if (float) out.putFloat(v) else out.putShort(toPcm16(v))
            }
        }
        flip(out)
    }

    // As a Buffer: compileSdk's ByteBuffer declares its own flip(), which older devices may lack.
    private fun flip(buffer: Buffer) {
        buffer.flip()
    }

    // Symmetric with the read, so an untouched sample comes back bit for bit; truncating
    // toward zero never lifts a sample past the limiter's ceiling.
    private fun toPcm16(v: Float): Short = (v * PCM16_SCALE).coerceIn(-PCM16_SCALE, PCM16_SCALE - 1).toInt().toShort()

    private companion object {
        const val MAX_CHANNELS = 8
        val HANDLED_CHANNELS = intArrayOf(1, 2, 6, 8)
        const val RAMP_MS = 50f
        const val PCM16_SCALE = 32768f
    }
}
