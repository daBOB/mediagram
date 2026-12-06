package com.mediagram.controller

import org.json.JSONObject
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertFalse

@RunWith(RobolectricTestRunner::class)
class MotionSampleTest {
    private val sample =
        MotionSample(
            t = 1234.5,
            rot = 90,
            q = floatArrayOf(0f, 0f, 0f, 1f),
            g = floatArrayOf(0f, 0f, -9.5f),
            a = floatArrayOf(0f, 1.5f, 0f),
            r = floatArrayOf(0.25f, 0f, -0.5f),
        )

    @Test
    fun batch_json_has_the_agreed_shape() {
        val root = JSONObject(batchJson(listOf(sample)))

        assertEquals(setOf("s"), root.keys().asSequence().toSet())
        val s = root.getJSONArray("s")
        assertEquals(1, s.length())
        val o = s.getJSONObject(0)
        assertEquals(setOf("t", "rot", "q", "g", "a", "r"), o.keys().asSequence().toSet())
        assertEquals(1234.5, o.getDouble("t"))
        assertEquals(90, o.getInt("rot"))
        assertEquals(1.0, o.getJSONArray("q").getDouble(3))
        assertEquals(-9.5, o.getJSONArray("g").getDouble(2))
        assertEquals(1.5, o.getJSONArray("a").getDouble(1))
        assertEquals(-0.5, o.getJSONArray("r").getDouble(2))
    }

    @Test
    fun gravity_points_down_when_face_up() {
        assertContentEquals(floatArrayOf(0f, 0f, -9.81f), gravityFromSensor(floatArrayOf(0f, 0f, 9.81f)))
    }

    @Test
    fun batch_json_escapes_nothing_a_single_quote_could_break() {
        assertFalse(batchJson(listOf(sample, sample)).contains('\''))
    }

    @Test
    fun a_sample_with_a_non_finite_value_is_dropped() {
        val bad = sample.copy(q = floatArrayOf(Float.NaN, 0f, 0f, 1f))
        val badTime = sample.copy(t = Double.POSITIVE_INFINITY)

        assertEquals(1, JSONObject(batchJson(listOf(sample, bad, badTime))).getJSONArray("s").length())
        assertEquals("""{"s":[]}""", batchJson(listOf(bad)))
    }
}
