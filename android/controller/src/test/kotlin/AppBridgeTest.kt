package com.mediagram.controller

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import org.json.JSONObject
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.test.assertEquals

@RunWith(RobolectricTestRunner::class)
class AppBridgeTest {
    private val prefs =
        ApplicationProvider
            .getApplicationContext<Context>()
            .getSharedPreferences("bridge-test", Context.MODE_PRIVATE)
    private val buzzes = mutableListOf<String>()

    private val motion = FakeMotion()

    private fun bridge() = AppBridge(prefs, { buzzes += it }, motion)

    private class FakeMotion : MotionControl {
        var starts = mutableListOf<Pair<String, Int>>()
        var stops = 0

        override fun support() = "no_gyro"

        override fun start(
            orientation: String,
            rate: Int,
        ) {
            starts += orientation to rate
        }

        override fun stop() {
            stops++
        }
    }

    @Test
    fun emptyMemoryIsAnEmptyObject() {
        assertEquals("{}", bridge().getMemory())
    }

    @Test
    fun memoryIsWrittenReadAndRemoved() {
        val bridge = bridge()

        bridge.setMemory("spieltisch.name", "Ada")
        assertEquals("Ada", JSONObject(bridge.getMemory()).getString("spieltisch.name"))

        bridge.setMemory("spieltisch.name", null)
        assertEquals("{}", bridge.getMemory())
    }

    @Test
    fun memorySurvivesANewBridge() {
        bridge().setMemory("spieltisch.token", "t1")

        assertEquals("t1", JSONObject(bridge().getMemory()).getString("spieltisch.token"))
    }

    @Test
    fun theAppsOwnSettingsStayOutOfThePagesMemory() {
        prefs.edit().putString("box.url", "http://192.168.0.37:8080/").commit()

        assertEquals("{}", bridge().getMemory())
    }

    @Test
    fun vibrateReachesTheBuzzer() {
        bridge().vibrate("won")

        assertEquals(listOf("won"), buzzes)
    }

    @Test
    fun start_motion_reads_orientation_and_rate() {
        bridge().startMotion("""{"orientation":"landscape","rate":60}""")

        assertEquals(listOf("landscape" to 60), motion.starts)
    }

    @Test
    fun bad_json_starts_nothing() {
        val bridge = bridge()
        bridge.startMotion("nope")
        bridge.startMotion("{}")

        assertEquals(emptyList(), motion.starts)
    }

    @Test
    fun motion_support_is_passed_through() {
        assertEquals("no_gyro", bridge().motionSupport())
    }

    @Test
    fun stop_motion_is_passed_through() {
        bridge().stopMotion()

        assertEquals(1, motion.stops)
    }
}
