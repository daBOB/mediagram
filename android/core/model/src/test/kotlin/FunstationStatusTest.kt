package model

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class FunstationStatusTest {
    // A missing fixture must fail the test, never skip it.
    private val example: String =
        run {
            var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
            while (dir != null) {
                val f = File(dir, "scripts/funstation/doctor/tests/fixtures/status-example.json")
                if (f.isFile) return@run f.readText()
                dir = dir.parentFile
            }
            error("status-example.json not found")
        }

    @Test
    fun parsesTheDoctorsExampleStatus() {
        val status = assertNotNull(parseFunstationStatus(example))
        assertEquals(3, status.checks.size)
        assertEquals(CheckState.OK, status.checks[0].state)
        assertEquals("Android's sound is working", status.checks[0].summary)
        assertEquals(listOf("Last sound written 3 s ago"), status.checks[0].details)
        assertEquals("Restart Android", status.checks[0].fix)
        assertEquals(CheckState.UNKNOWN, status.checks[2].state)
        assertTrue(status.history[0].auto)
        assertEquals(true, status.history[0].worked)
        assertNull(status.soundTest)
    }

    @Test
    fun historyKeepsEveryEntryWithAnUnknownOrFailedOutcome() {
        val json = example.replace(
            "\"history\": [",
            """"history": [
              {"at": 1796265800, "check": "wifi", "what": "Wi-Fi was down", "did": "Reconnected Wi-Fi", "worked": null, "auto": true},
              {"at": 1796265750, "check": "tv-sound", "what": "w", "did": "d", "worked": false, "auto": false},""",
        )
        val history = assertNotNull(parseFunstationStatus(json)).history
        assertEquals(listOf("wifi", "tv-sound", "android-sound"), history.map { it.check })
        assertEquals(listOf(null, false, true), history.map { it.worked })
        assertEquals(listOf(true, false, true), history.map { it.auto })
    }

    @Test
    fun rejectsOtherVersions() {
        assertNull(parseFunstationStatus(example.replace("\"version\": 1", "\"version\": 2")))
        assertNull(parseFunstationStatus(example.replace("\"id\": \"wifi\"", "\"id\": \"other\"")))
    }

    @Test
    fun staleAfterFifteenMinutes() {
        val status = assertNotNull(parseFunstationStatus(example))
        assertTrue(status.isStale(status.checkedAt + 901))
        assertTrue(!status.isStale(status.checkedAt + 900))
    }

    @Test
    fun unknownStateBecomesUnknownAndMissingOptionalsDefault() {
        val json =
            """{"version":1,"checked_at":5,"checks":[
              {"id":"android-sound","state":"weird","summary":"s"},
              {"id":"wifi","state":"needs-you","summary":"w"},
              {"id":"tv-sound","state":"skipped","summary":"t"}]}"""
        val status = assertNotNull(parseFunstationStatus(json))
        assertEquals(CheckState.UNKNOWN, status.checks[0].state)
        assertEquals(CheckState.NEEDS_YOU, status.checks[1].state)
        assertEquals(CheckState.SKIPPED, status.checks[2].state)
        assertEquals(emptyList(), status.checks[0].details)
        assertNull(status.checks[0].fix)
        assertEquals(emptyList(), status.history)
        assertNull(status.soundTest)
    }

    @Test
    fun parsesASoundTest() {
        val json = example.replace(
            "\"sound_test\": null",
            """"sound_test": {"id":"k3x9","phase":"heard?","box_ok":true,"failed_step":null,"level_db":-12.5,"retried":true,"verdict":null}""",
        )
        val t = assertNotNull(assertNotNull(parseFunstationStatus(json)).soundTest)
        assertEquals(FunstationSoundTest("k3x9", "heard?", true, null, -12.5, true, null), t)
    }

    @Test
    fun malformedInputGivesNullAndNeverThrows() {
        for (bad in listOf("", "not json", "[]", "null", "{}", "{\"version\":\"1\"}", "{\"version\":1,\"checks\":5}", "{\"version\":1,\"checked_at\":\"x\",\"checks\":[]}")) {
            assertNull(parseFunstationStatus(bad), bad)
        }
        // Wrong types inside otherwise valid parts fall back instead of throwing.
        val wrong =
            """{"version":1,"checked_at":5,"checks":[
              {"id":"android-sound","state":7,"summary":"s","details":"x","fix":3},
              {"id":"wifi","state":"ok","summary":"w"},
              {"id":"tv-sound","state":"ok","summary":"t"}],
              "history":[{"at":"x"},5],"sound_test":"nope"}"""
        val status = assertNotNull(parseFunstationStatus(wrong))
        assertEquals(CheckState.UNKNOWN, status.checks[0].state)
        assertEquals(emptyList(), status.checks[0].details)
        assertNull(status.checks[0].fix)
        assertEquals(emptyList(), status.history)
        assertNull(status.soundTest)
    }

    @Test
    fun checkedAtMayBeAnyJsonNumber() {
        for (n in listOf("1.7965E9", "1796500000.0", "1796500000.5")) {
            val status = assertNotNull(parseFunstationStatus(example.replace("1796500000", n)), n)
            assertEquals(1796500000L, status.checkedAt, n)
        }
        assertNull(parseFunstationStatus(example.replace("\"checked_at\": 1796500000", "\"checked_at\": \"1796500000\"")))
    }

    @Test
    fun extraChecksAreIgnoredAndKnownOnesComeInPageOrder() {
        val base = assertNotNull(parseFunstationStatus(example))
        val extra = example.replace(
            "\"checks\": [",
            "\"checks\": [{\"id\":\"future\",\"state\":\"ok\",\"summary\":\"x\"},",
        )
        assertEquals(base.checks.map { it.id }, assertNotNull(parseFunstationStatus(extra)).checks.map { it.id })
        val reordered = example.replace("\"id\": \"wifi\"", "\"id\": \"zz\"").replace("\"id\": \"android-sound\"", "\"id\": \"wifi\"").replace("\"id\": \"zz\"", "\"id\": \"android-sound\"")
        val got = assertNotNull(parseFunstationStatus(reordered))
        assertEquals(listOf("android-sound", "wifi", "tv-sound"), got.checks.map { it.id })
        assertEquals("Good signal (-56 dBm), no drops today", got.checks[0].summary)
    }
}
