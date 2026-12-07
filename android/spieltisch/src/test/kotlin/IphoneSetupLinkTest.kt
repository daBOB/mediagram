package com.mediagram.spieltisch

import android.content.Intent
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import java.util.concurrent.atomic.AtomicReference
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** What the funstation host hears from Spieltisch, and what the TV page hears from the host. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class IphoneSetupLinkTest {
    @get:Rule val folder = TemporaryFolder()

    private val app = RuntimeEnvironment.getApplication()
    private var now = 1_765_000_000_000L
    private val file get() = folder.root.resolve("iphone.json")

    // one holder per test: the app's real one lives as long as its process
    private val last = AtomicReference("")

    private fun TestScope.started(): IphoneSetupLink =
        IphoneSetupLink(app, folder.root, last) { now }.also {
            it.start(backgroundScope)
            runCurrent()
        }

    private fun heartbeat() = JSONObject(file.readText())

    private fun send(status: String) {
        app.sendBroadcast(Intent(IPHONE_STATUS_ACTION).setPackage(app.packageName).putExtra(IPHONE_STATUS_EXTRA, status))
        shadowOf(android.os.Looper.getMainLooper()).idle()
    }

    @Test
    fun writesTheHeartbeatAndTheGuideFlag() =
        runTest {
            val link = started()
            assertEquals(now, heartbeat().getLong("at"))
            assertFalse(heartbeat().getBoolean("guide"))
            link.guide(true)
            assertTrue(heartbeat().getBoolean("guide"))
            now += 30_000
            advanceTimeBy(30_001)
            assertEquals(now, heartbeat().getLong("at"))
            assertTrue(heartbeat().getBoolean("guide"))
            link.stop()
        }

    @Test
    fun stopDeletesTheFile() =
        runTest {
            val link = started()
            assertTrue(file.exists())
            link.stop()
            assertFalse(file.exists())
            link.guide(true) // a page closing after the frame went away must not bring it back
            assertFalse(file.exists())
        }

    @Test
    fun keepsTheLastValidStatus() =
        runTest {
            val link = started()
            assertEquals("", link.status())
            shadowOf(app).grantPermissions(IPHONE_STATUS_SENDER)
            send("""{"version":1,"at":1}""")
            assertEquals("""{"version":1,"at":1}""", link.status())
            link.stop()
        }

    @Test
    fun theNextNightStartsWithTheLastStatus() =
        runTest {
            val tonight = started()
            shadowOf(app).grantPermissions(IPHONE_STATUS_SENDER)
            send("""{"version":1,"at":1}""")
            tonight.stop()
            val tomorrow = started() // a new frame, a new link: the host only resends every 30 s
            assertEquals("""{"version":1,"at":1}""", tomorrow.status())
            tomorrow.stop()
        }

    @Test
    fun rejectsOversizedOrBrokenStatus() =
        runTest {
            val link = started()
            shadowOf(app).grantPermissions(IPHONE_STATUS_SENDER)
            send("""{"version":1,"at":1}""")
            send("[1,2]")
            send("{broken")
            send("""{"x":"${"a".repeat(IPHONE_STATUS_MAX)}"}""")
            assertEquals("""{"version":1,"at":1}""", link.status())
            link.stop()
        }

    @Test
    fun receiverRequiresTheDumpPermission() =
        runTest {
            val link = started()
            val mine = shadowOf(app).registeredReceivers.filter { it.intentFilter.hasAction(IPHONE_STATUS_ACTION) }
            assertEquals(listOf(IPHONE_STATUS_SENDER), mine.map { it.broadcastPermission })
            link.stop()
            assertTrue(shadowOf(app).registeredReceivers.none { it.intentFilter.hasAction(IPHONE_STATUS_ACTION) })
        }
}
