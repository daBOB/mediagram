package playback

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.Format
import androidx.media3.common.MimeTypes
import androidx.media3.common.TrackGroup
import androidx.media3.common.TrackSelectionParameters
import androidx.media3.common.Tracks
import androidx.media3.exoplayer.ExoPlayer
import androidx.test.core.app.ApplicationProvider
import data.settings.SoundMode
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@RunWith(RobolectricTestRunner::class)
class SoundRouteTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    private fun audioTracks(selected: Boolean) =
        Tracks(
            listOf(
                Tracks.Group(
                    TrackGroup(Format.Builder().setSampleMimeType(MimeTypes.AUDIO_AC3).build()),
                    false,
                    intArrayOf(C.FORMAT_HANDLED),
                    booleanArrayOf(selected),
                ),
            ),
        )

    @Test
    fun clearAndNightNeverTouchTheRoute() {
        for (keeps in listOf(true, false)) {
            assertEquals(SoundRouteChange.NONE, soundRouteChange(SoundMode.CLEAR_VOICES, SoundMode.NIGHT, keeps))
            assertEquals(SoundRouteChange.NONE, soundRouteChange(SoundMode.NIGHT, SoundMode.CLEAR_VOICES, keeps))
        }
    }

    @Test
    fun aTelevisionReselects() {
        assertEquals(SoundRouteChange.RESELECT, soundRouteChange(SoundMode.ORIGINAL, SoundMode.CLEAR_VOICES, true))
    }

    @Test
    fun aPhoneRestartsItsAudio() {
        assertEquals(SoundRouteChange.RESTART_AUDIO, soundRouteChange(SoundMode.CLEAR_VOICES, SoundMode.ORIGINAL, false))
    }

    @Test
    fun theSameModeIsNoChange() {
        for (mode in SoundMode.entries) {
            assertEquals(SoundRouteChange.NONE, soundRouteChange(mode, mode, false))
        }
    }

    @Test
    fun restartWithNoAudioSelectedChangesNothing() {
        val player = ExoPlayer.Builder(context).build()
        try {
            val before = player.trackSelectionParameters
            player.restartAudio()
            assertEquals(before, player.trackSelectionParameters)
        } finally {
            player.release()
        }
    }

    @Test
    fun aSecondRestartWhileTheFirstRunsLeavesAudioOn() {
        val on = TrackSelectionParameters.Builder().build()
        val off = on.buildUpon().setTrackTypeDisabled(C.TRACK_TYPE_AUDIO, true).build()
        assertTrue(shouldRestartAudio(audioTracks(selected = true), on))
        assertFalse(shouldRestartAudio(audioTracks(selected = true), off))
        assertFalse(shouldRestartAudio(audioTracks(selected = false), on))
    }

    @Test
    fun restoreKeepsOtherParameterChanges() {
        val player = ExoPlayer.Builder(context).build()
        player.trackSelectionParameters =
            player.trackSelectionParameters.buildUpon()
                .setPreferredAudioLanguage("de")
                .setTrackTypeDisabled(C.TRACK_TYPE_AUDIO, true)
                .build()

        player.restoreAudio()

        assertEquals("de", player.trackSelectionParameters.preferredAudioLanguages.first())
        assertFalse(C.TRACK_TYPE_AUDIO in player.trackSelectionParameters.disabledTrackTypes)
        player.release()
    }
}
