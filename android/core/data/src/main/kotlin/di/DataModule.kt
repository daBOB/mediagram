package data.di

import android.content.Context
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.android.qualifiers.ApplicationContext
import dagger.hilt.components.SingletonComponent
import data.BackdropWidth
import data.CatalogRepository
import data.CoreLibraryEvents
import data.CoreProvider
import data.CoreReportChannel
import data.CoreStorage
import data.CoreTogetherChannel
import data.DefaultCatalogRepository
import data.DefaultPlayerPreferences
import data.DefaultTogetherLive
import data.DefaultWatchStateRepository
import data.DeviceBackdropWidth
import data.DefaultHouseholdsRepository
import data.DefaultWatchSync
import data.FileCoreStorage
import data.HouseholdsRepository
import data.LibraryEvents
import data.PlayerPreferences
import data.ReportChannel
import data.RefreshLog
import data.SharedLibraryEvents
import data.TogetherChannel
import data.TogetherLive
import data.WatchStateRepository
import data.WatchSync
import data.settings.ArtworkFetchMark
import data.settings.EncryptedLanCacheTokenSettings
import data.settings.EncryptedLibrarySettings
import data.settings.EncryptedTelegramSettings
import data.settings.EncryptedTmdbSettings
import data.settings.LanCacheTokenSettings
import data.settings.LibrarySettings
import data.settings.SharedPreferencesArtworkFetchMark
import data.settings.SharedPreferencesShelfViewSettings
import data.settings.SharedPreferencesSoundSettings
import data.settings.ShelfViewSettings
import data.settings.SoundSettings
import data.settings.TelegramSettings
import data.settings.TmdbSettings
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
object DataModule {
    // The one dispatcher this app's blocking work goes to: keystore
    // decryption, the native library's first load, and the file reads
    // behind "is this device signed in". None of it may run on main, and a
    // ViewModel cannot be handed Dispatchers.IO directly and still be
    // testable.
    @Provides
    @Singleton
    fun provideIoDispatcher(): CoroutineDispatcher = Dispatchers.IO

    @Provides
    @Singleton
    fun provideLibrarySettings(
        @ApplicationContext context: Context,
        dispatcher: CoroutineDispatcher,
    ): LibrarySettings = EncryptedLibrarySettings(context, dispatcher)

    @Provides
    @Singleton
    fun provideArtworkFetchMark(
        @ApplicationContext context: Context,
    ): ArtworkFetchMark = SharedPreferencesArtworkFetchMark(context)

    @Provides
    @Singleton
    fun provideShelfViewSettings(
        @ApplicationContext context: Context,
    ): ShelfViewSettings = SharedPreferencesShelfViewSettings(context)

    @Provides
    @Singleton
    fun provideSoundSettings(
        @ApplicationContext context: Context,
    ): SoundSettings = SharedPreferencesSoundSettings(context)

    @Provides
    @Singleton
    fun provideTelegramSettings(
        @ApplicationContext context: Context,
        dispatcher: CoroutineDispatcher,
    ): TelegramSettings = EncryptedTelegramSettings(context, dispatcher)

    @Provides
    @Singleton
    fun provideTmdbSettings(
        @ApplicationContext context: Context,
        dispatcher: CoroutineDispatcher,
    ): TmdbSettings = EncryptedTmdbSettings(context, dispatcher)

    @Provides
    @Singleton
    fun provideBackdropWidth(
        @ApplicationContext context: Context,
    ): BackdropWidth = DeviceBackdropWidth(context)

    @Provides
    @Singleton
    fun provideLanCacheTokenSettings(
        @ApplicationContext context: Context,
        dispatcher: CoroutineDispatcher,
    ): LanCacheTokenSettings = EncryptedLanCacheTokenSettings(context, dispatcher)

    // The same directory the core is constructed with, so clearing it
    // clears the state that core wrote.
    @Provides
    @Singleton
    fun provideCoreStorage(
        @ApplicationContext context: Context,
        dispatcher: CoroutineDispatcher,
    ): CoreStorage = FileCoreStorage(context.filesDir, dispatcher)

    // One per process, like the counters it is shaped after: the catalog
    // writes what a refresh did and the System screen reads it back, and a
    // second instance would leave the screen reporting on refreshes that
    // never happened.
    @Provides
    @Singleton
    fun provideRefreshLog(): RefreshLog = RefreshLog()

    @Provides
    @Singleton
    fun provideCatalogRepository(
        coreProvider: CoreProvider,
        settings: LibrarySettings,
        refreshes: RefreshLog,
        dispatcher: CoroutineDispatcher,
    ): CatalogRepository = DefaultCatalogRepository(coreProvider, settings, refreshes, dispatcher)

    // Process-lifetime work that is not playback: see AppScope's own doc
    // for why it is a second scope rather than the MainThreadScope one.
    @Provides
    @Singleton
    @AppScope
    fun provideAppScope(): CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    // The core serves one update stream: a second collector's wait queues
    // behind the first and takes whichever event comes next. Both the
    // catalog's INDEX handling and WatchSync's STATE handling read this one
    // shared collection instead of asking the core each on their own.
    @Provides
    @Singleton
    fun provideLibraryEvents(
        coreProvider: CoreProvider,
        settings: LibrarySettings,
        @AppScope scope: CoroutineScope,
    ): LibraryEvents = SharedLibraryEvents(CoreLibraryEvents(coreProvider, settings), scope)

    @Provides
    @Singleton
    fun provideWatchStateRepository(
        coreProvider: CoreProvider,
        dispatcher: CoroutineDispatcher,
    ): WatchStateRepository = DefaultWatchStateRepository(coreProvider, dispatcher)

    @Provides
    @Singleton
    fun provideHouseholdsRepository(
        coreProvider: CoreProvider,
        watchState: WatchStateRepository,
        @AppScope scope: CoroutineScope,
    ): HouseholdsRepository = DefaultHouseholdsRepository(coreProvider, watchState, scope)

    @Provides
    @Singleton
    fun providePlayerPreferences(coreProvider: CoreProvider): PlayerPreferences =
        DefaultPlayerPreferences(coreProvider)

    @Provides
    @Singleton
    fun provideTogetherChannel(
        coreProvider: CoreProvider,
        settings: LibrarySettings,
        libraryEvents: LibraryEvents,
    ): TogetherChannel = CoreTogetherChannel(coreProvider, settings, libraryEvents)

    @Provides
    @Singleton
    fun provideReportChannel(coreProvider: CoreProvider): ReportChannel = CoreReportChannel(coreProvider)

    // One per process, on the app's scope rather than a screen's: a leave or
    // an end is still sent after the player that asked for it has gone, and
    // every screen sees the one session this device holds.
    @Provides
    @Singleton
    fun provideTogetherLive(
        channel: TogetherChannel,
        catalog: CatalogRepository,
        @AppScope scope: CoroutineScope,
    ): TogetherLive =
        DefaultTogetherLive(channel, scope, durationOf = { catalog.mediaSet(it)?.durationSecs?.toDouble() })

    @Provides
    @Singleton
    fun provideWatchSync(
        coreProvider: CoreProvider,
        settings: LibrarySettings,
        repository: WatchStateRepository,
        libraryEvents: LibraryEvents,
        @AppScope scope: CoroutineScope,
    ): WatchSync = DefaultWatchSync(coreProvider, settings, repository, libraryEvents, scope)
}
