package player

import data.settings.SoundMode
import kotlinx.coroutines.flow.StateFlow

/** What the viewer reads for each sound choice; the same words on the phone and the television. */
val SoundMode.label: String
    get() =
        when (this) {
            SoundMode.ORIGINAL -> "Original"
            SoundMode.CLEAR_VOICES -> "Clear voices"
            SoundMode.NIGHT -> "Night"
        }

val SoundMode.hint: String
    get() =
        when (this) {
            SoundMode.ORIGINAL -> "The film's own mix"
            SoundMode.CLEAR_VOICES -> "Voices louder, effects tamer"
            SoundMode.NIGHT -> "Loud and quiet close together"
        }

/** This device's sound choice, which the player follows as it changes. */
val PlayerViewModel.soundMode: StateFlow<SoundMode> get() = soundSettings.mode

fun PlayerViewModel.chooseSound(mode: SoundMode) = soundSettings.choose(mode)
