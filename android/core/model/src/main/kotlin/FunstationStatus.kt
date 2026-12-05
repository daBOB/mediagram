package model

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.doubleOrNull

// What the funstation-doctor helper on the host reports about the box, read from
// its status broadcast (version 1). The text is the helper's own English and is
// shown as given.

enum class CheckState { OK, BROKEN, FIXING, NEEDS_YOU, UNKNOWN, SKIPPED }

data class FunstationCheck(
    val id: String,
    val state: CheckState,
    val summary: String,
    val details: List<String>,
    val fix: String?,
)

data class FunstationFix(
    val at: Long,
    val check: String,
    val what: String,
    val did: String,
    val worked: Boolean?,
    val auto: Boolean,
)

data class FunstationSoundTest(
    val id: String,
    val phase: String,
    val boxOk: Boolean?,
    val failedStep: String?,
    val levelDb: Double?,
    val retried: Boolean,
    val verdict: String?,
)

data class FunstationStatus(
    val checkedAt: Long,
    val checks: List<FunstationCheck>,
    val history: List<FunstationFix>,
    val soundTest: FunstationSoundTest?,
)

private val CHECK_IDS = listOf("android-sound", "wifi", "tv-sound")
private const val STALE_AFTER_SECONDS = 900L

fun FunstationStatus.isStale(nowSeconds: Long): Boolean = nowSeconds - checkedAt > STALE_AFTER_SECONDS

/**
 * The status, or null unless it is version 1 and carries all three known checks, in any order;
 * extra check ids are ignored.
 * The text arrives in a broadcast, so nothing here throws: a wrong type in an
 * optional part falls back to its default, in a required part it gives null.
 */
fun parseFunstationStatus(json: String): FunstationStatus? =
    try {
        val root = Json.parseToJsonElement(json) as? JsonObject
        val parsed = (root?.get("checks") as? JsonArray)?.mapNotNull { parseCheck(it) }
        // Unknown extra checks are ignored; the known ones come back in the order the page shows them.
        val checks = parsed?.let { all -> CHECK_IDS.map { id -> all.firstOrNull { it.id == id } } }
        if (root.long("version") != 1L || checks == null || checks.any { it == null }) {
            null
        } else {
            FunstationStatus(
                checkedAt = root.long("checked_at") ?: return null,
                checks = checks.filterNotNull(),
                history = (root["history"] as? JsonArray)?.mapNotNull { parseFix(it) }.orEmpty(),
                soundTest = parseSoundTest(root["sound_test"]),
            )
        }
    } catch (_: Exception) {
        null
    }

private fun parseCheck(e: JsonElement): FunstationCheck? {
    val o = e as? JsonObject ?: return null
    return FunstationCheck(
        id = o.str("id") ?: return null,
        state = checkState(o.str("state")),
        summary = o.str("summary") ?: return null,
        details = (o["details"] as? JsonArray)?.mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content }.orEmpty(),
        fix = o.str("fix"),
    )
}

private fun parseFix(e: JsonElement): FunstationFix? {
    val o = e as? JsonObject ?: return null
    return FunstationFix(
        at = o.long("at") ?: return null,
        check = o.str("check") ?: return null,
        what = o.str("what") ?: return null,
        did = o.str("did") ?: return null,
        worked = o.bool("worked"),
        auto = o.bool("auto") ?: false,
    )
}

private fun parseSoundTest(e: JsonElement?): FunstationSoundTest? {
    val o = e as? JsonObject ?: return null
    return FunstationSoundTest(
        id = o.str("id") ?: return null,
        phase = o.str("phase") ?: return null,
        boxOk = o.bool("box_ok"),
        failedStep = o.str("failed_step"),
        levelDb = (o["level_db"] as? JsonPrimitive)?.doubleOrNull,
        retried = o.bool("retried") ?: false,
        verdict = o.str("verdict"),
    )
}

private fun checkState(s: String?): CheckState =
    when (s) {
        "ok" -> CheckState.OK
        "broken" -> CheckState.BROKEN
        "fixing" -> CheckState.FIXING
        "needs-you" -> CheckState.NEEDS_YOU
        "skipped" -> CheckState.SKIPPED
        else -> CheckState.UNKNOWN
    }

private fun JsonObject?.prim(key: String): JsonPrimitive? = (this?.get(key) as? JsonPrimitive)?.takeIf { it !is JsonNull }

private fun JsonObject?.str(key: String): String? = prim(key)?.takeIf { it.isString }?.content

// A JSON number may arrive as 1.7965E9 or 1796500000.0; truncated to whole seconds.
private fun JsonObject?.long(key: String): Long? = prim(key)?.takeIf { !it.isString }?.doubleOrNull?.toLong()

private fun JsonObject?.bool(key: String): Boolean? = prim(key)?.takeIf { !it.isString }?.booleanOrNull
