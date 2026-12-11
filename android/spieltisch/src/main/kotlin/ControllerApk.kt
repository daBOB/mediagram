package com.mediagram.spieltisch

import android.content.Context
import android.util.Log
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException

/**
 * The Android apps this build carries, by their names in its assets and in the files folder, where the
 * game server looks for them (controller_apk.rs): Spieltisch, the controller, and Zeichenbrett, the
 * drawing board for a tablet.
 */
private val CARRIED_APKS = listOf("spieltisch-controller.apk", "zeichenbrett.apk")

/**
 * Puts the Android apps this build carries where the game server hands them to devices that joined in
 * the browser (`/spieltisch.apk`, `/zeichenbrett.apk`). Copied again only after this app was updated;
 * a build without one in its assets serves none.
 */
fun Context.placeControllerApk() {
    val updated = packageManager.getPackageInfo(packageName, 0).lastUpdateTime
    for (name in CARRIED_APKS) {
        val target = File(filesDir, name)
        if (target.lastModified() > updated) continue
        try {
            val part = File(filesDir, "$name.part")
            assets.open(name).use { input -> part.outputStream().use { input.copyTo(it) } }
            // renamed whole, so a phone never downloads half an app
            if (!part.renameTo(target)) part.delete()
        } catch (e: FileNotFoundException) {
            target.delete()
        } catch (e: IOException) {
            Log.w("ControllerApk", "$name could not be placed", e)
        }
    }
}
