package com.mediagram.controller

import android.app.Activity
import android.content.Context
import android.content.pm.ActivityInfo
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Handler
import android.os.Looper
import android.view.Surface

/** What the page may ask of the phone's motion hardware; implemented by [MotionSource]. */
interface MotionControl {
    /** `"ok"` when the phone has a gyroscope and a game rotation vector, else `"no_gyro"`. */
    fun support(): String

    fun start(
        orientation: String,
        rate: Int,
    )

    fun stop()
}

/**
 * Reads the sensors the page's aim maths needs and hands them on as JSON batches via [sink].
 * Every call is posted to the main thread, because the bridge calls in from a web view thread
 * while sensors, the activity's orientation and the web view all belong to the main one.
 * One sample goes out per rotation-vector event, carrying the latest gravity, acceleration and
 * rotation rate; samples gather for up to [BATCH_MS] so the page is not woken per event.
 */
class MotionSource(
    private val activity: Activity,
    /** The orientation the screen goes back to when no pad asks for one: free, or landscape for the drawing board. */
    private val rest: Int = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED,
    private val sink: (String) -> Unit,
) : MotionControl,
    SensorEventListener {
    private val main = Handler(Looper.getMainLooper())
    private val sensors = activity.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private val pending = mutableListOf<MotionSample>()
    private var gravity = FloatArray(3)
    private var linear = FloatArray(3)
    private var gyro = FloatArray(3)
    private var running = false
    private var lockWhenLandscape = false

    override fun support() =
        if (sensors.getDefaultSensor(Sensor.TYPE_GAME_ROTATION_VECTOR) != null &&
            sensors.getDefaultSensor(Sensor.TYPE_GYROSCOPE) != null
        ) {
            "ok"
        } else {
            "no_gyro"
        }

    override fun start(
        orientation: String,
        rate: Int,
    ) {
        main.post {
            halt()
            running = true
            when (orientation) {
                "landscape" -> {
                    activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                    lockWhenLandscape = true
                }
                else -> activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
            }
            if (rate > 0) {
                for (type in TYPES) sensors.getDefaultSensor(type)?.let { sensors.registerListener(this, it, 1_000_000 / rate, main) }
            }
            main.postDelayed(tick, BATCH_MS)
        }
    }

    override fun stop() {
        main.post {
            halt()
            activity.requestedOrientation = rest
        }
    }

    private fun halt() {
        running = false
        lockWhenLandscape = false
        sensors.unregisterListener(this)
        main.removeCallbacks(tick)
        pending.clear()
    }

    private val tick =
        object : Runnable {
            override fun run() {
                if (!running) return
                // locking only once landscape keeps a phone held upright from freezing in portrait
                if (lockWhenLandscape && rotation() != 0) {
                    activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LOCKED
                    lockWhenLandscape = false
                }
                if (pending.isNotEmpty()) {
                    sink(batchJson(pending))
                    pending.clear()
                }
                main.postDelayed(this, BATCH_MS)
            }
        }

    override fun onSensorChanged(event: SensorEvent) {
        val v = event.values
        when (event.sensor.type) {
            Sensor.TYPE_GRAVITY -> gravity = gravityFromSensor(v.copyOf(3))
            Sensor.TYPE_LINEAR_ACCELERATION -> linear = v.copyOf(3)
            Sensor.TYPE_GYROSCOPE -> gyro = v.copyOf(3)
            Sensor.TYPE_GAME_ROTATION_VECTOR ->
                pending += MotionSample(event.timestamp / 1e6, rotation(), v.copyOf(4), gravity, linear, gyro)
        }
    }

    override fun onAccuracyChanged(
        sensor: Sensor,
        accuracy: Int,
    ) = Unit

    /** The contract's rotation: 0 portrait, 90 top edge left, 270 top edge right (upside down is not offered). */
    @Suppress("DEPRECATION")
    private fun rotation() =
        when (activity.windowManager.defaultDisplay.rotation) {
            Surface.ROTATION_90 -> 90
            Surface.ROTATION_270 -> 270
            else -> 0
        }

    private companion object {
        const val BATCH_MS = 16L
        val TYPES =
            intArrayOf(
                Sensor.TYPE_GAME_ROTATION_VECTOR,
                Sensor.TYPE_GRAVITY,
                Sensor.TYPE_LINEAR_ACCELERATION,
                Sensor.TYPE_GYROSCOPE,
            )
    }
}
