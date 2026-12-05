package player.di

import android.content.Context
import androidx.media3.exoplayer.ExoPlayer
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.android.qualifiers.ApplicationContext
import dagger.hilt.components.SingletonComponent
import data.CoreProvider
import data.di.MainThreadScope
import data.settings.SoundSettings
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.launch
import playback.DefaultSubtitleTrackSource
import playback.DefaultSummarySource
import playback.LanCacheRuntime
import playback.PlaybackCounters
import playback.SubtitleTrackSource
import playback.SoundTuningSource
import playback.SummarySource
import playback.UpstreamTraffic
import playback.buildPlayer
import playback.followSoundMode
import player.AndroidPlaybackServiceController
import player.DefaultPlayerHandle
import player.PlaybackServiceController
import player.PlayerHandle
import javax.inject.Singleton

/**
 * `buildPlayer` does real disk/database I/O building the cache. Starting
 * it here with `async`, rather than calling it directly from a plain
 * `@Provides` function, means Hilt's synchronous resolution of
 * [PlayerHandle] — triggered by `hiltViewModel()` during composition on
 * main — only ever starts the work and hands back a handle to it; nothing
 * in this module blocks waiting for the result. [DefaultPlayerHandle]
 * awaits the [Deferred] itself, off main, before touching the player.
 *
 * The same `async` now also absorbs a second wait: the core it reads
 * through does not exist until the device has been set up, so on a first
 * run this deferred stays pending rather than failing. Nothing can reach a
 * player before then, and the handle already renders a pending player as
 * "preparing".
 *
 * The series and film preloaders' own wiring — which shares this same
 * deferred player, behind [dagger.Lazy] so asking for it does not itself
 * force the build (see `ActivePlayback`'s own doc) — lives in
 * `di/PreloadModule`, so this file keeps to the player's own concerns.
 */
@Module
@InstallIn(SingletonComponent::class)
object PlaybackModule {
    @Provides
    @Singleton
    @MainThreadScope
    fun providePlaybackScope(): CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    // Deferred<out T>'s declaration-site variance compiles to Java's
    // Deferred<? extends ExoPlayer>, which Dagger's binding graph treats
    // as a different type from the plain Deferred<ExoPlayer> a consumer
    // asks for; @JvmSuppressWildcards drops the wildcard so the two match.
    @Provides
    @Singleton
    fun provideExoPlayerDeferred(
        @ApplicationContext context: Context,
        coreProvider: CoreProvider,
        counters: PlaybackCounters,
        lan: LanCacheRuntime,
        traffic: UpstreamTraffic,
        sound: SoundSettings,
        tuning: SoundTuningSource,
        @MainThreadScope scope: CoroutineScope,
    ): @JvmSuppressWildcards Deferred<ExoPlayer> =
        scope.async {
            // Awaited once so the cache is not built on a device that has never
            // been set up, then read per data source rather than captured: the
            // player outlives a start-over, the core it reads through does not.
            coreProvider.awaitCore()
            val player =
                buildPlayer(context, counters, lan, traffic, soundMode = { sound.mode.value }, soundTuning = tuning) {
                    coreProvider.core.value
                }
            // Same scope, so ExoPlayer is only ever called on main.
            scope.launch { followSoundMode(context, player, sound.mode) }
            player
        }

    @Provides
    @Singleton
    fun providePlayerHandle(
        playerDeferred: @JvmSuppressWildcards Deferred<ExoPlayer>,
        @MainThreadScope scope: CoroutineScope,
    ): PlayerHandle = DefaultPlayerHandle(playerDeferred, scope)

    @Provides
    @Singleton
    fun provideSubtitleTrackSource(coreProvider: CoreProvider): SubtitleTrackSource =
        DefaultSubtitleTrackSource(coreProvider)

    @Provides
    @Singleton
    fun provideSummarySource(coreProvider: CoreProvider): SummarySource = DefaultSummarySource(coreProvider)

    // Upcasts a constructor-injected concrete type to the interface
    // PlayerViewModel actually depends on — this module is a plain
    // `object`, so `@Binds` (which needs an abstract class) is not an
    // option here.
    @Provides
    @Singleton
    fun providePlaybackServiceController(controller: AndroidPlaybackServiceController): PlaybackServiceController = controller
}
