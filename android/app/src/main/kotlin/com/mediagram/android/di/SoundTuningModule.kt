package com.mediagram.android.di

import android.content.Context
import com.mediagram.android.R
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.android.qualifiers.ApplicationContext
import dagger.hilt.components.SingletonComponent
import playback.SoundTuningSource
import playback.soundTuningSource
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
object SoundTuningModule {
    /** Reads the tuning file only where `sound_tuning` is set (`app/build.gradle.kts`); released builds never do. */
    @Provides
    @Singleton
    fun soundTuning(
        @ApplicationContext context: Context,
    ): SoundTuningSource = soundTuningSource(context.resources.getBoolean(R.bool.sound_tuning), context.getExternalFilesDir(null))
}
