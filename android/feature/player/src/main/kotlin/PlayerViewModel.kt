package player

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.media3.common.Player
import dagger.hilt.android.lifecycle.HiltViewModel
import dagger.hilt.android.qualifiers.ApplicationContext
import data.CatalogRepository
import data.ReportChannel
import data.PlayerPreferences
import data.orDefault
import data.TogetherLive
import data.WatchStateRepository
import data.WatchSync
import data.settings.InMemorySoundSettings
import data.settings.SoundSettings
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import playback.Framing
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import model.DailyLimitWords
import model.Kind
import model.MediaSet
import model.Profile
import model.ReportFacts
import model.ReportReason
import playback.HeldSetsQuery
import playback.PlaybackCounters
import playback.PlaybackTotals
import playback.SeriesPreloading
import playback.SubtitleTrackSource
import playback.SummarySource
import playback.TimedCue
import playback.UpstreamTraffic
import player.together.TogetherUi
import player.together.ViewerRelay
import player.together.outOfTime
import javax.inject.Inject

/** Tracks what the player is doing for whichever set is currently open. */
@HiltViewModel
class PlayerViewModel @Inject constructor(
    internal val handle: PlayerHandle,
    counters: PlaybackCounters,
    internal val repository: WatchStateRepository,
    private val recorder: ProgressRecorder,
    private val watchSync: WatchSync,
    private val catalogRepository: CatalogRepository,
    preferences: PlayerPreferences,
    subtitleTrackSource: SubtitleTrackSource,
    internal val playbackServiceController: PlaybackServiceController = PlaybackServiceController.Noop,
    seriesPreloader: SeriesPreloading,
    heldSets: HeldSetsQuery,
    summarySource: SummarySource = SummarySource.None,
    internal val togetherLive: TogetherLive,
    private val relay: ViewerRelay,
    @ApplicationContext private val context: Context,
    reportChannel: ReportChannel = NoReportChannel,
    /** Null in a view model built by hand, as a test's: no picture ever goes to another screen. */
    displays: PresentationDisplays? = null,
    traffic: UpstreamTraffic = UpstreamTraffic(),
    internal val soundSettings: SoundSettings = InMemorySoundSettings(),
) : ViewModel(), PlayerHandle.Listener {

    internal val _state = MutableStateFlow<PlayerUiState>(PlayerUiState.Preparing)
    val state: StateFlow<PlayerUiState> = _state.asStateFlow()

    /**
     * What the byte path has done, read on demand rather than copied into
     * [state]: these numbers move on ExoPlayer's loader thread between one
     * frame and the next, and a copy held in state could only be the same
     * number later, or a different one wrongly. One instance, so a caller
     * that passes it down does not hand a fresh object over on every
     * recomposition.
     */
    val totals: () -> PlaybackTotals = counters::totals

    /**
     * Handed straight to `PlayerSurface` by the UI layer once non-null;
     * not part of [state] — [state] stays `Preparing` on its own account
     * while this is still null.
     */
    val player: StateFlow<Player?> = viewerPlayer(relay)

    /** The wireless display the picture goes to, by the name Android gives it; see [presentingOn]. */
    val presenting: StateFlow<String?> = presentingOn(displays)

    internal val _playingAs = MutableStateFlow<Profile?>(null)

    /** The caster, while this player plays a cast: progress, the daily limit and preferences are theirs, not the chosen profile's. */
    val playingAs: StateFlow<Profile?> = _playingAs.asStateFlow()

    /** The kid's daily limit: asked before an in-player switch, and the source of the one warning per title. */
    private val dailyLimit = DailyLimitGate(
        repository,
        isBook = { catalogRepository.mediaSet(it)?.kind == Kind.AUDIOBOOK },
        profile = { playingAs.value ?: repository.chosenProfile.value },
    )
    private val limitWarning = DailyLimitWarning(viewModelScope, dailyLimit, ::tellLimit)

    /** The ten-second save ticker and which set it saves against. */
    internal val session = PlayerSession(viewModelScope, handle, recorder, onTick = limitWarning::tick) { playingAs.value?.id }

    internal val _openSetId = MutableStateFlow<String?>(null)

    /** The open title's age rating, as the catalog listed it; see [open]. */
    internal val openFsk = MutableStateFlow<String?>(null)

    internal val choicesController =
        PlayerChoicesController(
            viewModelScope, session, { playingAs.value?.id ?: repository.chosenProfileId.value },
            catalogRepository, preferences, handle, subtitleTrackSource,
        )

    /** The resolved set behind the open id, for the title line — null before it resolves, or with nothing open. */
    val openSet: StateFlow<MediaSet?> = choicesController.openSet

    /** How far the buffer reaches past the playhead now, for the warm-up line. */
    val bufferedAheadMs: () -> Long = { ((handle.bufferedPositionMs() ?: 0L) - (handle.positionMs() ?: 0L)).coerceAtLeast(0L) }

    /** What the statistics overlay says about downloading, asked for only while it is open. */
    val downloadFacts: suspend () -> DownloadFacts = downloadFacts(openSet, seriesPreloader, heldSets, traffic)

    internal val _audioOnly = MutableStateFlow(false)

    /** The open title has sound and no picture, so the stage shows its cover; false until its tracks have arrived. */
    val audioOnly: StateFlow<Boolean> = _audioOnly.asStateFlow()

    /**
     * What this viewer has chosen for the open title — speed, audio and subtitle style; framing joins it later.
     * Without a picture the framing is the plain fit whatever was remembered, and the controls for it are gone.
     */
    val choices: StateFlow<PlayerChoices> =
        combine(choicesController.choices, _audioOnly) { chosen, silent ->
            if (silent) chosen.copy(audioOnly = true, framing = Framing.FIT) else chosen
        }.stateIn(viewModelScope, SharingStarted.Eagerly, choicesController.choices.value)

    /** The open title's subtitle cues, once its chosen language's VTT has resolved — empty for "off" or a file with none. */
    val subtitleCues: StateFlow<List<TimedCue>> = choicesController.subtitleCues

    internal val marksController = PlayerMarksController(viewModelScope, session, repository, _openSetId, openFsk)
    val marks: StateFlow<PlayerMarksState?> = marksController.marks
    val actionNotice: StateFlow<String?> = marksController.actionNotice
    val sceneNotice: StateFlow<String?> = marksController.sceneNotice
    fun dismissActionNotice() = marksController.dismissNotice()

    /** What follows the open title, and the countdown that may start it unattended — ported from `refreshUpNext`/`startWhenReady` in `player.js`. */
    internal val upNextController =
        UpNextController(
            viewModelScope, handle, session, catalogRepository, choicesController.openSet,
            limit = dailyLimit,
            onRefused = {
                tellLimit(DailyLimitWords.OUT)
                // A refused Join must not stay armed for the next title opened.
                togetherLive.takeJoin()
                togetherController.outOfTime()
            },
        )
    val upNext: StateFlow<UpNextUiState> = upNextController.state
    /** Watch together in this player; see `PlayerViewModelTogether.kt`. */
    internal val togetherController = togetherController(togetherLive, relay, catalogRepository, context)
    val together: StateFlow<TogetherUi> = togetherController.ui
    internal val runIsList = MutableStateFlow(false) // a hand-built list: no sidebar, see episodeListFlow
    val episodes: StateFlow<EpisodeList?> = viewModelScope.episodeListFlow(catalogRepository, _openSetId, upNextController.state, repository.snapshot, runIsList)

    /** The open title's last error and the broken-video report; the phone and TV sheets render [report]. */
    internal val reporting = PlayerReport(reportChannel, viewModelScope)
    val report: StateFlow<ReportUi> = reporting.ui
    fun openReport(fromFailure: Boolean) = reporting.openReport(fromFailure)
    fun closeReport() = reporting.closeReport()

    fun sendReport(reason: ReportReason, note: String) {
        val setId = session.openSetId ?: return
        reporting.send(
            ReportFacts(
                reason = reason,
                title = titleLine(openSet.value),
                note = note,
                profile = repository.chosenProfile.value?.name,
                screen = labelOf(context),
                device = "${Build.MANUFACTURER} ${Build.MODEL}",
                app = "Android ${versionName()}",
                positionSeconds = handle.positionMs()?.let { it / 1000.0 },
                played = "direct",
                held = held.value,
                error = null, // PlayerReport fills in the open title's last error
                setId = setId,
            ),
        )
    }

    private fun versionName(): String? =
        try {
            context.packageManager.getPackageInfo(context.packageName, 0).versionName
        } catch (e: PackageManager.NameNotFoundException) {
            null
        }

    /** Takes the next two episodes of an open show into the cache while this one plays. */
    internal val preloadController = PlayerPreloadController(viewModelScope, catalogRepository, seriesPreloader)

    /** Whether the open title plays with no network at all — the stats overlay's "cached" line. */
    internal val heldController = PlayerHeldController(viewModelScope, heldSets, seriesPreloader, choicesController.openSet)
    val held: StateFlow<Boolean> = heldController.held

    /** The open title's notes, when it has any; see [PlayerNotesController]. */
    internal val notesController = PlayerNotesController(viewModelScope, summarySource, choicesController.openSet)
    val notes: StateFlow<PlayerNotes?> = notesController.notes
    fun toggleNotes() = notesController.toggle()

    /** A title to navigate to, once — the UI layer owns `LibraryPositions`, so it (not this VM) moves there and calls [switchAcknowledged]. */
    val pendingSwitch: StateFlow<PendingPlayerSwitch?> = upNextController.pendingSwitch
    fun switchAcknowledged() = upNextController.switchAcknowledged()

    /** Words over the picture, through the pill watch together's notices use; shown even with the controls hidden. */
    private fun tellLimit(words: String) = togetherController.tell(words, DAILY_LIMIT_NOTICE_MS)

    /** The lookup of the open title's kind; a newer open cancels it, so a slow answer never lands on the wrong title. */
    private var limitLookup: Job? = null

    /**
     * A title opened: its one warning is due, if little is left, and only
     * once the catalog positively says it is not a book. Until then it is
     * held back, so a slow or missing answer never warns a book.
     */
    internal fun limitOpened(setId: String) {
        limitWarning.opened(book = true)
        limitLookup?.cancel()
        limitLookup = viewModelScope.launch {
            val set = orDefault(null, "the set $setId") { catalogRepository.mediaSet(setId) }
            if (set != null && set.kind != Kind.AUDIOBOOK) limitWarning.opened(book = false)
        }
    }

    /** The run changed for the still-open title (the catalog was not Ready yet when it opened). */
    fun updateRun(setId: String, run: List<String>) = upNextController.updateRun(setId, run)

    init {
        handle.setListener(this)
        syncMetadataToHandle()
    }

    /** Starts whatever follows the open title, the same as its own "Play next" button. */
    fun playNext() = upNextController.playNow()

    /** The viewer dismissed the up-next panel; the standing button stays. */
    fun cancelUpNext() = upNextController.cancel()

    /** Called when the player screen leaves composition, so codecs and audio focus aren't held idle. */
    fun stop() {
        // Read before handle.stop(), which drops the player to STATE_IDLE —
        // positionMs()/durationMs() would already answer null afterwards.
        val setId = session.openSetId
        val atMs = handle.positionMs()
        val durationMs = handle.durationMs()
        val profileId = playingAs.value?.id
        togetherController.close()
        handle.stop()
        playbackServiceController.stop()
        session.clear()
        // After the session's last save, which may still land inside handle.stop().
        _playingAs.value = null
        openFsk.value = null
        _openSetId.value = null
        reporting.titleOpened()
        marksController.reset()
        choicesController.reset()
        upNextController.stop()
        viewModelScope.launch {
            if (setId != null && atMs != null) {
                recorder.save(setId, atMs / 1000.0, durationMs?.let { it / 1000.0 }, profileId)
            }
            // Only once the save above has landed, so the round this starts
            // has this position to sync rather than the one before it —
            // the moment a viewer is most likely to have moved on, and the
            // moment the web's Continue shelf most wants to hear about it.
            watchSync.soon()
        }
    }

    /**
     * Writes wherever the player currently is, against whichever set is
     * open. Called by the ten-second ticker, on pause, on leaving the
     * player, and by the screen's own `ON_STOP` observer.
     */
    fun save() = session.save()

    override fun onPlayingChanged(isPlaying: Boolean) {
        _state.value = if (isPlaying) PlayerUiState.Playing else PlayerUiState.Paused
        // A picture-in-picture dismissal pauses and stops the service
        // without closing the title (`pauseForPipDismissal`); pressing play
        // again on that same still-open title never runs through `open()`,
        // so this is the only place that notices playback has resumed and
        // has to bring the session back. Safe on every ordinary play too —
        // starting an already-running service is a no-op.
        if (isPlaying) playbackServiceController.start()
        session.onPlayingChanged(isPlaying)
        upNextController.onPlayingChanged(isPlaying)
    }

    override fun onError(message: String) {
        session.stopTicking()
        _state.value = PlayerUiState.Failed(message)
    }

    override fun onErrorCode(code: String) = reporting.failed(code)

    override fun onEnded() {
        upNextController.onEnded()
        togetherController.onTitleEnded(hasNext = upNext.value.hasNext)
    }

    override fun onSeeked() = upNextController.onSeeked()

    override fun onCleared() {
        session.stopTicking()
        choicesController.release()
        handle.setListener(null)
        closeTogether(relay)
    }
}

/** For a view model built without a core, such as a test's: a report has nowhere to go. */
private object NoReportChannel : ReportChannel {
    override suspend fun send(text: String) = error("no report channel")
}
