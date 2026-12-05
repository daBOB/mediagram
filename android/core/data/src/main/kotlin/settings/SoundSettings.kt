package data.settings

import android.content.Context
import data.isTelevision
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/** How the player treats the soundtrack: untouched, voices lifted, or loud and quiet pulled together. */
enum class SoundMode(val stored: String) {
    ORIGINAL("original"),
    CLEAR_VOICES("clear"),
    NIGHT("night"),
}

/**
 * What a stored value means. Nothing stored, or a value from some later
 * version, is the device's default: a television sits across a room with
 * small speakers and gets Clear voices, anything else keeps the film's own mix.
 */
fun soundModeFrom(stored: String?, television: Boolean): SoundMode =
    SoundMode.entries.firstOrNull { it.stored == stored }
        ?: if (television) SoundMode.CLEAR_VOICES else SoundMode.ORIGINAL

/** This device's sound choice. A property of the device, not of the profile: the speakers are what differ. */
interface SoundSettings {
    val mode: StateFlow<SoundMode>

    fun choose(mode: SoundMode)
}

/** In-memory implementation for tests; nothing here ever touches disk. */
class InMemorySoundSettings(initial: SoundMode = SoundMode.ORIGINAL) : SoundSettings {
    private val _mode = MutableStateFlow(initial)
    override val mode: StateFlow<SoundMode> = _mode.asStateFlow()

    override fun choose(mode: SoundMode) {
        _mode.value = mode
    }
}

/**
 * Plain preferences, as for the shelf view: a sound choice is not a secret.
 * Every choice is stored, Original included, because the default depends on
 * the kind of device and so absence cannot stand for one fixed value.
 */
class SharedPreferencesSoundSettings(context: Context) : SoundSettings {
    private val preferences = context.getSharedPreferences(PREFS_FILE_NAME, Context.MODE_PRIVATE)
    private val _mode = MutableStateFlow(
        soundModeFrom(preferences.getString(KEY_MODE, null), isTelevision(context)),
    )
    override val mode: StateFlow<SoundMode> = _mode.asStateFlow()

    override fun choose(mode: SoundMode) {
        _mode.value = mode
        preferences.edit().putString(KEY_MODE, mode.stored).apply()
    }

    private companion object {
        const val PREFS_FILE_NAME = "sound_settings"
        const val KEY_MODE = "sound_mode"
    }
}
