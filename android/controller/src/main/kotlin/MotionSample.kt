package com.mediagram.controller

import org.json.JSONArray
import org.json.JSONObject

/**
 * One reading in the frame both apps and the page share (device axes: x right, y out of the top
 * edge, z out of the screen). [t] is milliseconds, [rot] the locked screen rotation in degrees,
 * [q] device to world with world z up, [g] where gravity points, [a] the device's own
 * acceleration with gravity removed, [r] rotation rate in rad/s.
 */
data class MotionSample(
    val t: Double,
    val rot: Int,
    val q: FloatArray,
    val g: FloatArray,
    val a: FloatArray,
    val r: FloatArray,
)

/** Android's `TYPE_GRAVITY` points away from the ground; the page expects where gravity points (`0f -` keeps zero as +0). */
fun gravityFromSensor(v: FloatArray): FloatArray = FloatArray(v.size) { 0f - v[it] }

/** Pure numbers only, so the result can sit inside a single-quoted JS string without escaping. */
fun batchJson(samples: List<MotionSample>): String =
    JSONObject()
        .put(
            "s",
            JSONArray(
                samples.map {
                    JSONObject()
                        .put("t", it.t)
                        .put("rot", it.rot)
                        .put("q", it.q.toJson())
                        .put("g", it.g.toJson())
                        .put("a", it.a.toJson())
                        .put("r", it.r.toJson())
                },
            ),
        ).toString()

private fun FloatArray.toJson() = JSONArray(map { it.toDouble() })
