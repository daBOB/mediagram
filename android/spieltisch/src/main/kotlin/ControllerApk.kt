package com.mediagram.spieltisch

import android.content.Context
import android.util.Log
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException

/** Its name in this app's assets and in the files folder, where the game server looks for it (controller_apk.rs). */
private const val CONTROLLER_APK = "spieltisch-controller.apk"

/**
 * Puts the Android controller app this build carries where the game server hands it to Android phones
 * that joined in the browser (`/spieltisch.apk`). Copied again only after this app was updated; a build
 * without one in its assets serves none.
 */
fun Context.placeControllerApk() {
    val target = File(filesDir, CONTROLLER_APK)
    if (target.lastModified() > packageManager.getPackageInfo(packageName, 0).lastUpdateTime) return
    try {
        val part = File(filesDir, "$CONTROLLER_APK.part")
        assets.open(CONTROLLER_APK).use { input -> part.outputStream().use { input.copyTo(it) } }
        // renamed whole, so a phone never downloads half an app
        if (!part.renameTo(target)) part.delete()
    } catch (e: FileNotFoundException) {
        target.delete()
    } catch (e: IOException) {
        Log.w("ControllerApk", "the controller app could not be placed", e)
    }
}
