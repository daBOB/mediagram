package playback

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.Player
import androidx.media3.common.TrackSelectionParameters
import androidx.media3.common.Tracks
import androidx.media3.exoplayer.ExoPlayer
import data.settings.SoundMode
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.drop

internal enum class SoundRouteChange { NONE, RESELECT, RESTART_AUDIO }

/**
 * Only a change from or to *Original* moves the audio route (the decoder, and where a
 * device folds to stereo, the channel count); *Clear voices* and *Night* share it.
 * Where the output keeps its channel count a re-selection is enough; elsewhere the
 * audio renderer has to be re-initialised.
 */
internal fun soundRouteChange(
    old: SoundMode,
    new: SoundMode,
    keepsChannelCount: Boolean,
): SoundRouteChange =
    when {
        (old == SoundMode.ORIGINAL) == (new == SoundMode.ORIGINAL) -> SoundRouteChange.NONE
        keepsChannelCount -> SoundRouteChange.RESELECT
        else -> SoundRouteChange.RESTART_AUDIO
    }

/** Applies each change of [modes] to [player], not the value it starts with. Main thread. */
suspend fun followSoundMode(
    context: Context,
    player: ExoPlayer,
    modes: StateFlow<SoundMode>,
) {
    var previous = modes.value
    val keeps = keepsChannelCount(context)
    modes.drop(1).collect { mode ->
        when (soundRouteChange(previous, mode, keeps)) {
            SoundRouteChange.NONE -> Unit
            SoundRouteChange.RESELECT -> (player.trackSelector as SoundTrackSelector).reselect()
            SoundRouteChange.RESTART_AUDIO -> player.restartAudio()
        }
        previous = mode
    }
}

/**
 * Not while audio is already disabled: a restart in flight owns the saved parameters,
 * and a second one would save the disabled set and leave audio off for good.
 */
internal fun shouldRestartAudio(
    tracks: Tracks,
    parameters: TrackSelectionParameters,
): Boolean = tracks.isTypeSelected(C.TRACK_TYPE_AUDIO) && C.TRACK_TYPE_AUDIO !in parameters.disabledTrackTypes

/** Drops the audio renderer's track, then restores the parameters once media3 reports it deselected. */
internal fun ExoPlayer.restartAudio() {
    if (!shouldRestartAudio(currentTracks, trackSelectionParameters)) return
    val remembered = trackSelectionParameters
    addListener(
        object : Player.Listener {
            override fun onTracksChanged(tracks: Tracks) {
                if (tracks.isTypeSelected(C.TRACK_TYPE_AUDIO)) return
                removeListener(this)
                trackSelectionParameters = remembered
            }
        },
    )
    trackSelectionParameters = remembered.buildUpon().setTrackTypeDisabled(C.TRACK_TYPE_AUDIO, true).build()
}
