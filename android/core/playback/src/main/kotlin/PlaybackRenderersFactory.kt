// See PlayerFactory.kt for why this opt-in is androidx's and not Kotlin's.
@file:androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)

package playback

import android.content.Context
import android.os.Handler
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.Renderer
import androidx.media3.exoplayer.audio.AudioRendererEventListener
import androidx.media3.exoplayer.audio.AudioSink
import androidx.media3.exoplayer.audio.DefaultAudioSink
import androidx.media3.exoplayer.audio.MediaCodecAudioRenderer
import androidx.media3.exoplayer.mediacodec.MediaCodecSelector
import androidx.media3.exoplayer.trackselection.DefaultTrackSelector
import androidx.media3.exoplayer.video.MediaCodecVideoRenderer
import androidx.media3.exoplayer.video.VideoRendererEventListener
import data.settings.SoundMode

/**
 * [DefaultRenderersFactory] whose audio sink refuses DTS and TrueHD passthrough — see [NoLosslessPassthroughSink] —
 * and whose platform audio renderer downmixes surround for outputs that can't play it — see [StereoDownmixAudioRenderer].
 * Its sink carries the sound processor, and while Clear voices or Night is on the platform renderer
 * declines Dolby that FFmpeg can decode, so the processor sees every channel.
 * It builds two video renderers, one that takes effects and one that does not — see [routeVideo].
 */
internal class PlaybackRenderersFactory(
    context: Context,
    private val soundMode: () -> SoundMode = { SoundMode.ORIGINAL },
    private val soundTuning: SoundTuningSource = SoundTuningSource.Defaults,
) : DefaultRenderersFactory(context) {
    override fun buildAudioRenderers(
        context: Context,
        extensionRendererMode: Int,
        mediaCodecSelector: MediaCodecSelector,
        enableDecoderFallback: Boolean,
        audioSink: AudioSink,
        eventHandler: Handler,
        eventListener: AudioRendererEventListener,
        out: ArrayList<Renderer>,
    ) {
        super.buildAudioRenderers(context, extensionRendererMode, mediaCodecSelector, enableDecoderFallback, audioSink, eventHandler, eventListener, out)
        // media3 builds its MediaCodecAudioRenderer in-line, with no hook for the class, so it is swapped in place:
        // same arguments, same slot ahead of FFmpeg.
        out[out.indexOfFirst { it is MediaCodecAudioRenderer }] =
            StereoDownmixAudioRenderer(context, codecAdapterFactory, mediaCodecSelector, enableDecoderFallback, eventHandler, eventListener, audioSink, soundMode)
    }

    override fun buildVideoRenderers(
        context: Context,
        extensionRendererMode: Int,
        mediaCodecSelector: MediaCodecSelector,
        enableDecoderFallback: Boolean,
        eventHandler: Handler,
        eventListener: VideoRendererEventListener,
        allowedVideoJoiningTimeMs: Long,
        out: ArrayList<Renderer>,
    ) {
        super.buildVideoRenderers(context, extensionRendererMode, mediaCodecSelector, enableDecoderFallback, eventHandler, eventListener, allowedVideoJoiningTimeMs, out)
        // Like the audio renderer, built in-line with no hook for the class. Swapped in place for the plain one, with the
        // effects renderer ahead of it so it wins track selection whenever it claims a format (see EffectsVideoRenderer).
        fun builder() =
            MediaCodecVideoRenderer.Builder(context)
                .setCodecAdapterFactory(codecAdapterFactory)
                .setMediaCodecSelector(mediaCodecSelector)
                .setAllowedJoiningTimeMs(allowedVideoJoiningTimeMs)
                .setEnableDecoderFallback(enableDecoderFallback)
                .setEventHandler(eventHandler)
                .setEventListener(eventListener)
                .setMaxDroppedFramesToNotify(MAX_DROPPED_VIDEO_FRAME_COUNT_TO_NOTIFY)
        val at = out.indexOfFirst { it is MediaCodecVideoRenderer }
        out[at] = PlainVideoRenderer(builder())
        out.add(at, EffectsVideoRenderer(builder()))
    }

    override fun buildAudioSink(
        context: Context,
        enableFloatOutput: Boolean,
        enableAudioTrackPlaybackParams: Boolean,
    ): AudioSink? =
        // Built as media3's own default is (same two flags), plus the sound processor.
        NoLosslessPassthroughSink(
            DefaultAudioSink.Builder(context)
                .setEnableFloatOutput(enableFloatOutput)
                .setEnableAudioOutputPlaybackParameters(enableAudioTrackPlaybackParams)
                .setAudioProcessors(arrayOf(ClearSoundProcessor(soundMode, keepsChannelCount(context), soundTuning)))
                .build(),
        )

    /** The sink the renderers get, for a test to check what it is. */
    internal fun audioSinkFor(context: Context): AudioSink? = buildAudioSink(context, false, false)
}

/** A track selector that lets the sound choice ask for a fresh selection without a seek. */
internal class SoundTrackSelector(context: Context) : DefaultTrackSelector(context) {
    fun reselect() = invalidate()
}
