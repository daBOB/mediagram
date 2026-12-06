@file:androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)

package ui.tv.player

import android.os.Looper
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.media3.common.FlagSet
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.common.Timeline
import androidx.media3.common.Tracks
import androidx.media3.common.VideoSize
import androidx.media3.exoplayer.ExoPlayer
import data.CatalogRepository
import data.PlayerPreferences
import data.settings.InMemorySoundSettings
import data.ReportChannel
import data.TogetherLive
import data.WatchSync
import io.mockk.every
import io.mockk.mockk
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import org.robolectric.RuntimeEnvironment
import playback.HeldSetsQuery
import playback.PlaybackCounters
import playback.SKIP_MS
import playback.SeriesPreloading
import playback.SubtitleTrackSource
import playback.SummarySource
import player.DefaultPlayerHandle
import player.FULL_BUFFER_MS
import player.PlaybackServiceController
import player.PlayerViewModel
import player.ProgressRecorder
import player.together.ViewerRelay
import testing.FakeTogetherLive
import testing.WatchStateFixture

/**
 * The phone's player fixture, for the television: a real handle, ViewModel
 * and recorder over an [ExoPlayer] that decodes nothing. It answers play,
 * pause, seek and a speed the way the real one reports them — through its listeners
 * — so the screen's media3 state holders and the ViewModel's own state
 * both see a press land, and it offers the commands a playing film offers,
 * so the transport is enabled as it would be.
 *
 * [watchState] is the real watch-state repository the player reads and
 * writes, over a fake core: who is watching — a kids profile hides the Kids
 * mark — and the lists it files into, by default the plain viewer with
 * nothing saved. [catalog] and
 * [subtitles] are what the player resolves the open title and its cues
 * through; left out, the title has no subtitles at all, and [summary]
 * the same for its notes. [playerReady]
 * false holds the player back unbuilt, as a restore that comes back before
 * it is ready sees it. [together] is the watch-together channel it hears:
 * its own, unless a test shares one with a cast receiver.
 */
internal class TvPlayerFixture(
    val watchState: WatchStateFixture = WatchStateFixture(),
    private val catalog: CatalogRepository = mockk(relaxed = true),
    private val subtitles: SubtitleTrackSource = mockk(relaxed = true),
    playerReady: Boolean = true,
    private val summary: SummarySource = SummarySource.None,
    private val together: TogetherLive = FakeTogetherLive(),
) : AutoCloseable {
    val media = mockk<ExoPlayer>(relaxed = true)
    val repository = watchState.repository
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val listeners = mutableListOf<Player.Listener>()
    private var playbackState = Player.STATE_IDLE
    private var playWhenReady = true
    var positionMs = 42_000L

    /** A full buffer and a loader that has stopped, as a ready title has once it warmed up; a test lowers it to hold a start back. */
    var bufferedAheadMs = FULL_BUFFER_MS
    var loading = false
    val durationMs = 600_000L

    init {
        every { media.applicationLooper } returns Looper.getMainLooper()
        every { media.videoSize } returns VideoSize.UNKNOWN
        every { media.currentTracks } returns Tracks.EMPTY
        every { media.mediaMetadata } returns MediaMetadata.EMPTY
        every { media.currentTimeline } returns Timeline.EMPTY
        every { media.playbackParameters } returns PlaybackParameters.DEFAULT
        every { media.setPlaybackSpeed(any()) } answers { playAt(firstArg()) }
        every { media.availableCommands } returns Player.Commands.Builder().addAll(*OFFERED).build()
        every { media.isCommandAvailable(any()) } answers { firstArg<Int>() in OFFERED }
        every { media.seekBackIncrement } returns SKIP_MS
        every { media.seekForwardIncrement } returns SKIP_MS
        every { media.playbackState } answers { playbackState }
        every { media.playWhenReady } answers { playWhenReady }
        every { media.isPlaying } answers { playbackState == Player.STATE_READY && playWhenReady }
        every { media.currentPosition } answers { positionMs }
        every { media.contentPosition } answers { positionMs }
        every { media.bufferedPosition } answers { positionMs + bufferedAheadMs }
        every { media.isLoading } answers { loading }
        every { media.duration } returns durationMs
        every { media.contentDuration } returns durationMs
        every { media.addListener(any()) } answers { listeners.add(firstArg()) }
        every { media.removeListener(any()) } answers { listeners.remove(firstArg()) }
        every { media.prepare() } answers {
            if (holdPrepare) {
                // Quiet while buffering: the player's own ready event is the next thing it says.
                playbackState = Player.STATE_BUFFERING
            } else {
                becomeReady()
            }
        }
        every { media.play() } answers { setPlaying(true) }
        every { media.pause() } answers { setPlaying(false) }
        // How the handle opens a title paused — the one an unattended
        // switch waits on the autoplay gate with.
        every { media.playWhenReady = any() } answers { setPlaying(firstArg()) }
        every { media.seekTo(any<Long>()) } answers { positionMs = firstArg() }
        every { media.stop() } answers {
            playbackState = Player.STATE_IDLE
            listeners.toList().forEach { it.onIsPlayingChanged(false) }
        }
    }

    val isPlaying: Boolean get() = media.isPlaying

    /** The reports the player sent, as their text; while [reportFails], a send fails as an unreachable Telegram does. */
    val reports = mutableListOf<String>()
    var reportFails = false

    /** While set, `prepare()` leaves the title preparing until [becomeReady] — as a real file takes a while to open. */
    var holdPrepare = false

    /** The prepared title is ready to play, as media3 reports it. */
    fun becomeReady() {
        playbackState = Player.STATE_READY
        listeners.toList().forEach { it.onPlaybackStateChanged(playbackState) }
    }

    /** The player now running at [speed], as media3 reports a change of it: another screen's, in watch together. */
    fun playAt(speed: Float) {
        val parameters = PlaybackParameters(speed)
        every { media.playbackParameters } returns parameters
        listeners.toList().forEach {
            it.onPlaybackParametersChanged(parameters)
            it.onEvents(media, Player.Events(FlagSet.Builder().add(Player.EVENT_PLAYBACK_PARAMETERS_CHANGED).build()))
        }
    }

    /** The open title's tracks, as the player reports them once it has probed the file. */
    fun reportTracks(tracks: Tracks) = listeners.toList().forEach { it.onTracksChanged(tracks) }

    /** Fails the title the way media3 reports a failure: the player drops to idle, and says so. */
    fun fail() {
        playbackState = Player.STATE_IDLE
        playWhenReady = false
        val error = PlaybackException("no route to the file", null, PlaybackException.ERROR_CODE_IO_NETWORK_CONNECTION_FAILED)
        listeners.toList().forEach {
            it.onIsPlayingChanged(false)
            it.onPlayerError(error)
        }
    }

    private fun setPlaying(playing: Boolean) {
        playWhenReady = playing
        if (holdPrepare && playbackState == Player.STATE_BUFFERING) return
        listeners.toList().forEach {
            it.onPlayWhenReadyChanged(playing, Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST)
            it.onIsPlayingChanged(media.isPlaying)
            it.onEvents(media, Player.Events(FlagSet.Builder().add(Player.EVENT_IS_PLAYING_CHANGED).add(Player.EVENT_PLAY_WHEN_READY_CHANGED).build()))
        }
    }

    val sound = InMemorySoundSettings()
    val handle = DefaultPlayerHandle(CompletableDeferred<ExoPlayer>().also { if (playerReady) it.complete(media) }, scope)
    val factory =
        object : ViewModelProvider.Factory {
            override fun <T : ViewModel> create(modelClass: Class<T>): T {
                @Suppress("UNCHECKED_CAST")
                return PlayerViewModel(
                    handle,
                    PlaybackCounters(),
                    this@TvPlayerFixture.repository,
                    ProgressRecorder(this@TvPlayerFixture.repository),
                    mockk<WatchSync>(relaxed = true),
                    catalog,
                    mockk<PlayerPreferences>(relaxed = true),
                    subtitles,
                    PlaybackServiceController.Noop,
                    SeriesPreloading.Noop,
                    HeldSetsQuery.Noop,
                    summary,
                    togetherLive = together,
                    relay = ViewerRelay(),
                    // A real one: a report names the screen it was sent from, which the context answers.
                    context = RuntimeEnvironment.getApplication(),
                    soundSettings = sound,
                    reportChannel =
                        object : ReportChannel {
                            override suspend fun send(text: String) {
                                check(!reportFails) { "Telegram unreachable" }
                                reports += text
                            }
                        },
                ) as T
            }
        }

    override fun close() = scope.cancel()

    private companion object {
        val OFFERED =
            intArrayOf(
                Player.COMMAND_PLAY_PAUSE,
                Player.COMMAND_SEEK_BACK,
                Player.COMMAND_SEEK_FORWARD,
                Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM,
            )
    }
}
