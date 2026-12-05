package ui.tv.settings

import android.content.Intent
import android.os.Looper
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import androidx.hilt.lifecycle.viewmodel.HiltViewModelFactory
import io.mockk.every
import io.mockk.mockkStatic
import io.mockk.unmockkStatic
import model.Profile
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ActivityController
import org.robolectric.annotation.Config
import ui.tv.TvAppFixture
import ui.tv.TvAppTestActivity
import ui.tv.TvSetupStage
import ui.tv.catalog.films
import java.io.File
import kotlin.test.assertEquals

/**
 * The funstation doctor's page in TV Settings, over the real app: a device the
 * helper never told shows no Troubleshooting at all, though every visit asks; a
 * reported status adds the section, its fix buttons leave request files for the
 * helper, and its sound test follows the helper's phases.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], qualifiers = "w960dp-h540dp")
class TvTroubleshootingSectionTest {
    @get:Rule val compose = createEmptyComposeRule()
    private lateinit var fixture: TvAppFixture
    private lateinit var controller: ActivityController<TvAppTestActivity>

    @Before
    fun open() {
        mockkStatic(::HiltViewModelFactory)
        every { HiltViewModelFactory(any(), any()) } answers { secondArg() }
        compose.runOnUiThread {
            fixture = TvAppFixture(TvSetupStage.READY, listOf(Profile(id = "ada", name = "Ada")), "ada", films(2))
            TvAppTestActivity.fixture = fixture
            controller = Robolectric.buildActivity(TvAppTestActivity::class.java).setup().visible()
        }
        compose.waitUntil(timeoutMillis = 5_000) { compose.onAllNodes(hasText("Film 1")).fetchSemanticsNodes().isNotEmpty() }
    }

    @After
    fun close() {
        try {
            compose.runOnUiThread {
                if (::controller.isInitialized) controller.close()
                if (::fixture.isInitialized) fixture.close()
            }
        } finally {
            unmockkStatic(::HiltViewModelFactory)
        }
    }

    @Test
    fun aDeviceNobodyToldAsksOnceAndShowsNoTroubleshooting() {
        val old = File(requestFolder().apply { mkdirs() }, "${System.currentTimeMillis() - 120_000}-check").apply { writeText("") }
        openSettings()
        compose.onNodeWithText("Troubleshooting", substring = true).assertDoesNotExist()
        assertEquals(false, old.exists(), "a request older than a minute is pruned")
        val names = requests().map { it.name }
        assertEquals(1, names.count { Regex("^[0-9]{13}-check$").matches(it) }, "one fresh check: $names")
        assertEquals(1, names.size, "nothing else: $names")
    }

    @Test
    fun aReportedStatusAddsTheSection() {
        openSettings()
        report(funstationStatusJson())
        troubleshootingRow().assertExists()
        compose.onNode(hasText("Troubleshooting") and hasText("Android's sound is working")).assertExists()

        back()
        openSettings()
        compose.onNode(hasText("Troubleshooting") and hasText("Android's sound is working")).assertExists()
    }

    @Test
    fun aFixButtonWritesItsRequest() {
        openSettings()
        report(funstationStatusJson(android = BROKEN_ANDROID_SOUND))
        press(troubleshootingRow())

        press(compose.onNodeWithText("Restart Android"))

        val names = requests().map { it.name }
        assertEquals(1, names.count { Regex("^[0-9]{13}-fix-android-sound$").matches(it) }, "one request, named for the fix: $names")
        assertEquals(emptyList(), names.filter { it.endsWith(".tmp") })
    }

    @Test
    fun theRemoteStepsDownThroughEachCheckAndItsFix() {
        openSettings()
        report(funstationStatusJson())
        press(troubleshootingRow())
        // The page's line, not the index row beside it that repeats the summary.
        compose.onNode(hasText("Android's sound is working") and !hasClickAction()).assertIsFocused()

        for (next in listOf("Restart Android", "Good signal (-56 dBm), no drops today", "Reconnect Wi-Fi", "Run the sound test to check", "Send the TV a fresh audio signal", "Run the sound test", "What the box fixed on its own")) {
            press(Key.DirectionDown)
            compose.onNodeWithText(next).assertIsFocused()
        }
    }

    @Test
    fun historyShowsWhatTheBoxDidAndWhenItDidNotHelp() {
        openSettings()
        report(funstationStatusJson(history = "$RESTART_WORKED, ${RESTART_WORKED.replace("\"worked\": true", "\"worked\": false")}"))
        press(troubleshootingRow())
        compose.onNodeWithText("Android's sound was stuck — Restarted Android").assertExists()
        compose.onNodeWithText("Android's sound was stuck — Restarted Android — it didn't help").assertExists()
    }

    @Test
    fun staleStatusSaysWhenItLastReported() {
        openSettings()
        report(funstationStatusJson(checkedAt = nowSeconds() - 20 * 60))
        press(troubleshootingRow())
        // The check asked for on opening has its ten seconds to answer before the page calls the box silent.
        compose.mainClock.advanceTimeBy(11_000)
        compose.waitForIdle()
        // The page's own banner; the index row beside it says the same.
        compose.onNode(hasText("The box hasn't reported since", substring = true) and !hasClickAction()).assertExists()
    }

    @Test
    fun aSilentBoxTurnsTheIndexLineIntoWhenItLastReported() {
        openSettings()
        report(funstationStatusJson(checkedAt = nowSeconds() - 20 * 60))
        back()
        openSettings()
        compose.mainClock.advanceTimeBy(11_000)
        compose.waitForIdle()
        compose.onNode(hasText("Troubleshooting") and hasText("The box hasn't reported since", substring = true)).assertExists()
        compose.onNodeWithText("Android's sound is working").assertDoesNotExist()
    }

    @Test
    fun theSoundTestAsksWhetherItWasHeardAndAFinishedTestTheBoxClearsGoesIdle() {
        openSettings()
        report(funstationStatusJson())
        press(troubleshootingRow())

        press(compose.onNodeWithText("Run the sound test"))
        val id = requests().single { it.name.endsWith("-sound-test") }.readText()
        assertEquals(true, Regex("^[a-z0-9]{1,16}$").matches(id), "a test id the helper accepts: $id")

        report(funstationStatusJson(soundTest = """{"id": "$id", "phase": "heard?", "box_ok": true, "failed_step": null, "level_db": -14.2, "retried": false, "verdict": null}"""))
        press(compose.onNodeWithText("Yes, I heard it"))
        assertEquals(id, requests().single { it.name.endsWith("-heard-yes") }.readText())

        report(funstationStatusJson(soundTest = "null"))
        compose.mainClock.advanceTimeBy(11_000)
        compose.waitForIdle()
        compose.onNodeWithText("The box isn't answering").assertDoesNotExist()
        compose.onNodeWithText("Run the sound test").assertIsEnabled()
    }

    /** The rail's System row: named by its description while the rail is collapsed, by its label once Back left the remote on it. */
    private fun openSettings() = press(compose.onNode(hasContentDescription("System") or hasText("System")))

    /** The index row itself: once its section is shown, the page head repeats its name. */
    private fun troubleshootingRow() = compose.onNode(hasText("Troubleshooting") and hasClickAction())

    private fun requestFolder() = File(RuntimeEnvironment.getApplication().getExternalFilesDir(null), "funstation/requests")

    private fun requests() = requestFolder().listFiles().orEmpty().toList()

    private fun report(json: String) {
        val intent = Intent(FUNSTATION_STATUS_ACTION).putExtra(FUNSTATION_STATUS_EXTRA, json)
        compose.runOnUiThread {
            RuntimeEnvironment.getApplication().sendBroadcast(intent, FUNSTATION_STATUS_SENDER)
            shadowOf(Looper.getMainLooper()).idle()
        }
        compose.waitForIdle()
    }

    private fun press(node: SemanticsNodeInteraction) {
        node.performSemanticsAction(SemanticsActions.OnClick)
        compose.waitForIdle()
    }

    private fun press(key: Key) {
        compose.onNode(isFocused()).performKeyInput { pressKey(key) }
        compose.waitForIdle()
    }

    private fun back() {
        compose.runOnUiThread { controller.get().onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
    }

    private fun nowSeconds() = System.currentTimeMillis() / 1000
}
