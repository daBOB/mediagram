package ui.tv.settings

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.util.Log
import kotlin.concurrent.thread
import kotlin.math.PI
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin

private const val RATE = 48_000
private const val SECONDS = 2
private const val HERTZ = 440.0
private const val LEVEL_DBFS = -12.0

/**
 * The sound test's tone: 2 seconds of a 440 Hz sine at −12 dBFS, 48 kHz stereo 16-bit, on the
 * media stream — the path a film's sound takes, which is what the box measures on its HDMI sink.
 * Played on its own thread; a device that cannot open the track logs it, and the box hears silence.
 */
internal fun playTestTone() {
    thread(name = "funstation-test-tone", isDaemon = true) {
        try {
            val frames = RATE * SECONDS
            val peak = Short.MAX_VALUE * 10.0.pow(LEVEL_DBFS / 20)
            val pcm = ShortArray(frames * 2)
            for (i in 0 until frames) {
                val sample = (peak * sin(2 * PI * HERTZ * i / RATE)).roundToInt().toShort()
                pcm[2 * i] = sample
                pcm[2 * i + 1] = sample
            }
            val track =
                AudioTrack.Builder()
                    .setAudioAttributes(
                        AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build(),
                    ).setAudioFormat(
                        AudioFormat.Builder()
                            .setSampleRate(RATE)
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                            .build(),
                    ).setTransferMode(AudioTrack.MODE_STATIC)
                    .setBufferSizeInBytes(pcm.size * Short.SIZE_BYTES)
                    .build()
            try {
                track.write(pcm, 0, pcm.size)
                track.play()
                Thread.sleep(SECONDS * 1_000L + 200)
            } finally {
                track.release()
            }
        } catch (e: Exception) {
            Log.w("ToneTestPlayer", "test tone not played", e)
        }
    }
}
