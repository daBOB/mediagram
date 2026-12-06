package data.settings

import android.app.UiModeManager
import android.content.Context
import android.content.res.Configuration
import androidx.test.core.app.ApplicationProvider
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import kotlin.test.Test
import kotlin.test.assertEquals

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class SoundSettingsTest {
    @Test
    fun aTelevisionWithNothingStoredGetsClearVoices() {
        assertEquals(SoundMode.CLEAR_VOICES, soundModeFrom(null, television = true))
    }

    @Test
    fun aPhoneWithNothingStoredGetsTheOriginalMix() {
        assertEquals(SoundMode.ORIGINAL, soundModeFrom(null, television = false))
    }

    @Test
    fun aStoredValueWinsOverTheDeviceDefault() {
        assertEquals(SoundMode.NIGHT, soundModeFrom("night", television = false))
        assertEquals(SoundMode.ORIGINAL, soundModeFrom("original", television = true))
    }

    /** A value some later version wrote must still leave something to play. */
    @Test
    fun anUnknownValueReadsAsTheDevicesDefault() {
        assertEquals(SoundMode.CLEAR_VOICES, soundModeFrom("loud", television = true))
        assertEquals(SoundMode.ORIGINAL, soundModeFrom("loud", television = false))
    }

    @Test
    fun aChoiceIsWhatTheSettingThenSays() {
        val settings = InMemorySoundSettings()
        settings.choose(SoundMode.NIGHT)
        assertEquals(SoundMode.NIGHT, settings.mode.value)
    }

    /** Original is stored too: on a TV, absence would read back as Clear voices. */
    @Test
    fun aChoiceSurvivesANewInstance() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        shadowOf(context.getSystemService(UiModeManager::class.java))
            .setCurrentModeType(Configuration.UI_MODE_TYPE_TELEVISION)

        assertEquals(SoundMode.CLEAR_VOICES, SharedPreferencesSoundSettings(context).mode.value)
        SharedPreferencesSoundSettings(context).choose(SoundMode.ORIGINAL)

        assertEquals(SoundMode.ORIGINAL, SharedPreferencesSoundSettings(context).mode.value)
    }
}
