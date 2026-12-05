package ui.tv.settings

/** The android-sound check as a working box reports it. */
internal const val OK_ANDROID_SOUND =
    """{"id": "android-sound", "state": "ok", "summary": "Android's sound is working", "details": ["Last sound written 3 s ago"], "fix": "Restart Android"}"""

/** The android-sound check as a stuck box reports it, its fix still offered. */
internal const val BROKEN_ANDROID_SOUND =
    """{"id": "android-sound", "state": "broken", "summary": "Android's sound is stuck", "details": [], "fix": "Restart Android"}"""

/** A history entry for a restart that fixed Android's sound. */
internal const val RESTART_WORKED =
    """{"at": 1796265704, "check": "android-sound", "what": "Android's sound was stuck", "did": "Restarted Android", "worked": true, "auto": true}"""

/** A version-1 status as the funstation doctor broadcasts it, with the parts a test changes. */
internal fun funstationStatusJson(
    checkedAt: Long = System.currentTimeMillis() / 1000,
    android: String = OK_ANDROID_SOUND,
    soundTest: String = "null",
    history: String = RESTART_WORKED,
) = """
    {
      "version": 1,
      "checked_at": $checkedAt,
      "checks": [
        $android,
        {"id": "wifi", "state": "ok", "summary": "Good signal (-56 dBm), no drops today", "details": ["HOMELAB · 5220 MHz"], "fix": "Reconnect Wi-Fi"},
        {"id": "tv-sound", "state": "unknown", "summary": "Run the sound test to check", "details": [], "fix": "Send the TV a fresh audio signal"}
      ],
      "history": [$history],
      "sound_test": $soundTest
    }
""".trimIndent()
