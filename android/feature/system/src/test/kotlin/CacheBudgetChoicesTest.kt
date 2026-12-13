package system

import playback.MIN_CACHE_BYTES
import kotlin.test.Test
import kotlin.test.assertEquals

private const val GIB = 1L shl 30

class CacheBudgetChoicesTest {
    @Test
    fun aRoomyTabletIsOfferedFourStepsBelowAllItCanSpare() {
        // 65 GB free and 120 held, less the reserve: the tablet that showed 512 MB to 128 GB.
        assertEquals(listOf(16, 32, 64, 128, 184).map { it * GIB }, cacheBudgetChoices(184 * GIB + 300L * 1024 * 1024))
    }

    @Test
    fun aStepTooCloseToTheTopIsLeftOut() {
        assertEquals(listOf(8, 16, 32, 64, 140).map { it * GIB }, cacheBudgetChoices(140 * GIB))
    }

    @Test
    fun aSmallVolumeStillOffersTheFloor() {
        assertEquals(listOf(MIN_CACHE_BYTES), cacheBudgetChoices(MIN_CACHE_BYTES))
        assertEquals(listOf(MIN_CACHE_BYTES, GIB), cacheBudgetChoices(1536L * 1024 * 1024))
    }
}
