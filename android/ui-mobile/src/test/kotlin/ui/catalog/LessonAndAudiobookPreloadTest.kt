package ui.catalog

import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import catalog.AudiobooksDepartment
import catalog.CollectionKind
import catalog.Division
import catalog.Entry
import model.Kind
import model.MediaSet
import model.WatchSnapshot
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.android.controller.ActivityController
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import playback.FilmPreloadState
import ui.common.catalog.TitlePreloadUi
import kotlin.test.assertEquals

/** A course's lesson rows and the audiobook wall's covers carry the Preload control an episode row has. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], qualifiers = "w1200dp-h800dp")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LessonAndAudiobookPreloadTest {
    @get:Rule val compose = createEmptyComposeRule()
    private lateinit var controller: ActivityController<ComponentActivity>

    @After fun close() {
        compose.runOnUiThread { if (::controller.isInitialized) controller.close() }
    }

    private fun set(id: String, kind: Kind, title: String, show: String? = null) =
        MediaSet(
            setId = id, kind = kind, title = title, show = show,
            chapter = null, path = null, season = null, episodeFirst = null, episodeLast = null,
            year = 2020, durationSecs = 1800, posterPath = null, totalBytes = TOTAL,
        )

    private fun idle(onToggle: () -> Unit = {}) =
        TitlePreloadUi(state = FilmPreloadState.Idle(0L, TOTAL), serverLine = null, onToggle = onToggle, onRemove = {}, onOpenStorage = {}, heldBytes = 0L)

    private fun show(content: @androidx.compose.runtime.Composable () -> Unit) {
        compose.runOnUiThread {
            controller = Robolectric.buildActivity(ComponentActivity::class.java).setup().visible()
            controller.get().setContent { MaterialTheme { content() } }
        }
        compose.waitForIdle()
    }

    @Test
    fun aLessonRowOffersPreloadAndCallsItALesson() {
        val lesson = set("l1", Kind.TUTORIAL, "Welcome", show = "Course")
        val course = Entry.Collection(
            key = "course/Course", kind = CollectionKind.COURSE, name = "Course", posterPath = null, posterKey = null,
            count = 1, chapters = 1, divisions = listOf(Division("Basics", null, listOf(lesson), emptyList())),
        )
        var toggled = 0
        show {
            CollectionScreen(
                collection = course, info = null, watch = WatchSnapshot.Empty, heldIds = emptySet(),
                onOpenTitle = {}, onOpenGenre = {},
                episodePreload = { idle(onToggle = { toggled++ }) },
            )
        }

        compose.onNode(hasContentDescription("Preload · 100 MB. Tap to preload this lesson to your device.") and hasClickAction()).performClick()

        assertEquals(1, toggled)
    }

    @Test
    fun anAudiobookCoverOffersPreloadUnderItAndStillPlaysOnTap() {
        val books = listOf(set("b1", Kind.AUDIOBOOK, "Momo"), set("b2", Kind.AUDIOBOOK, "A much longer title that runs onto two lines"))
        val department = AudiobooksDepartment(itemCount = 2, resumeCards = emptyList(), recentlyAdded = emptyList(), categories = emptyList(), books = books)
        var played: String? = null
        show {
            AudiobooksDepartmentScreen(
                department = department, watch = WatchSnapshot.Empty, columns = 4, onPlay = { played = it },
                preloadOf = { idle() },
            )
        }
        compose.onNode(hasTestTag(AUDIOBOOKS_DEPT_TEST_TAG)).performScrollToNode(hasText("Momo"))

        // One under each cover, the wall's lines measured to one height around them.
        assertEquals(2, compose.onAllNodes(hasContentDescription("Preload · 100 MB. Tap to preload this audiobook to your device.")).fetchSemanticsNodes().size)
        compose.onNodeWithText("Momo").performClick()
        assertEquals("b1", played)
    }

    private companion object {
        const val TOTAL = 100L shl 20
    }
}
