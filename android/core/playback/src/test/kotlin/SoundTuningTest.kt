package playback

import org.junit.Rule
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** Robolectric because an unreadable file logs through `android.util.Log`. */
@RunWith(RobolectricTestRunner::class)
class SoundTuningTest {
    @get:Rule
    val folder = TemporaryFolder()

    private fun tuningFile(text: String): File = File(folder.root, SOUND_TUNING_FILE).also { it.writeText(text) }

    @Test
    fun aMissingFileGivesTheStartingValues() {
        assertEquals(SoundTuning(), readSoundTuning(File("/nonexistent")))
    }

    @Test
    fun theFileOverridesWhatItNames() {
        val tuning = readSoundTuning(tuningFile("voice=1.2\nnight_ratio=6\n"))
        assertEquals(SoundTuning(voice = 1.2f, nightRatio = 6f), tuning)
    }

    @Test
    fun aGarbledValueFallsBackForThatKeyOnly() {
        val tuning = readSoundTuning(tuningFile("voice=loud\nsurround=0.4\n"))
        assertEquals(1f, tuning.voice)
        assertEquals(0.4f, tuning.surround)
    }

    @Test
    fun nonFiniteAndOutOfRangeValuesFallBack() {
        val tuning = readSoundTuning(
            tuningFile(
                "voice=5\nsurround=NaN\nclear_ratio=0.5\nnight_ratio=Infinity\n" +
                    "clear_threshold_db=-Infinity\nnight_threshold_db=-20\n" +
                    "attack_ms=0\nrelease_ms=500\nceiling_db=3\n",
            ),
        )
        assertEquals(SoundTuning(nightThresholdDb = -20f, releaseMs = 500f), tuning)
    }

    @Test
    fun sixChannelsIsReadAsABoolean() {
        assertEquals(false, readSoundTuning(tuningFile("six_channels=false")).sixChannels)
        assertEquals(true, readSoundTuning(tuningFile("six_channels=true")).sixChannels)
        assertNull(readSoundTuning(tuningFile("voice=1")).sixChannels)
    }

    @Test
    fun anUnreadableFileGivesTheStartingValues() {
        // A directory where the file should be cannot be read as properties.
        File(folder.root, SOUND_TUNING_FILE).mkdir()
        val source = soundTuningSource(enabled = true, folder = folder.root)
        assertEquals(SoundTuning(), source.current())
        assertEquals(SoundTuning(), source.current())
    }

    @Test
    fun aNormalBuildIgnoresTheFile() {
        tuningFile("voice=2")
        assertEquals(SoundTuning(), soundTuningSource(enabled = false, folder = folder.root).current())
        assertEquals(SoundTuning(), soundTuningSource(enabled = true, folder = null).current())
    }

    @Test
    fun theTuningBuildRereadsTheFile() {
        val source = soundTuningSource(enabled = true, folder = folder.root)
        tuningFile("voice=1.5")
        assertEquals(1.5f, source.current().voice)
        tuningFile("voice=0.8")
        assertEquals(0.8f, source.current().voice)
    }

    @Test
    fun makeUpOverridesAreReadWithinRangeOnly() {
        val ok = readSoundTuning(tuningFile("clear_makeup_db=6\nnight_makeup_db=30\n"))
        assertEquals(6f, ok.clearMakeupDb)
        assertEquals(30f, ok.nightMakeupDb)
        val bad = readSoundTuning(tuningFile("clear_makeup_db=-1\nnight_makeup_db=31\n"))
        assertNull(bad.clearMakeupDb)
        assertNull(bad.nightMakeupDb)
    }
}
