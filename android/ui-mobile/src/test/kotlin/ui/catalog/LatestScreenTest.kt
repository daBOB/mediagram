package ui.catalog

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.unit.width
import androidx.compose.ui.unit.dp
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isHeading
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import catalog.CollectionKind
import catalog.Department
import catalog.Entry
import catalog.Shelf
import catalog.libraryPagesOf
import model.Kind
import model.WatchSnapshot
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** Latest as `renderLatest` draws it: each part under its department's name, courses as a list rather than plates. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], qualifiers = "w400dp-h2400dp")
class LatestScreenTest : BrowsePageTest() {
    private val shelves =
        listOf(
            Shelf(Department.MOVIES, listOf(Entry.Film(film("old", addedAt = 1)), Entry.Film(film("new", addedAt = 2)))),
            Shelf(Department.SERIES, listOf(collection("Engines", CollectionKind.SHOW))),
            Shelf(Department.TUTORIALS, listOf(collection("Forex", CollectionKind.COURSE))),
        )

    private fun render(onOpenTitle: (String) -> Unit = {}, onOpenCollection: (String) -> Unit = {}) =
        show { LatestScreen(libraryPagesOf(shelves, WatchSnapshot.Empty, emptySet(), now = 0).latest, WatchSnapshot.Empty, emptySet(), columns = 3, onOpenTitle, onOpenCollection) }

    @Test fun eachPartIsHeadedByItsDepartmentsName() {
        render()
        // The bar above names the page; its head says only how it is ordered.
        compose.onNodeWithText("Latest").assertDoesNotExist()
        compose.onNodeWithText("NEWEST ARRIVALS FIRST").assertExists()
        // The headings, not the jump line's buttons, which name the same parts.
        listOf("Movies", "Series", "Tutorials").forEach { compose.onNode(hasText(it) and isHeading()).assertExists() }
        compose.onAllNodesWithText("Latest ", substring = true).assertCountEquals(0)
    }

    @Test fun theNewestFilmComesFirst() {
        render()
        assertTrue(boundsOf("Film new").left < boundsOf("Film old").left)
    }

    @Test fun coursesAreAListRowAcrossThePageNotAPlate() {
        var opened: String? = null
        render(onOpenCollection = { opened = it })
        compose.onNodeWithText("one lesson · one chapter").assertExists()
        // A plate in a three-across grid is under a third of the 352dp
        // content width; a list row spans all of it.
        val row = compose.onNode(hasText("Forex") and hasClickAction())
        assertTrue(row.getUnclippedBoundsInRoot().width >= 350.dp, "expected a full-width row, got ${row.getUnclippedBoundsInRoot().width}")
        row.performClick()
        assertEquals("COURSE/Forex", opened)
    }

    /** Documentaries are plates that play, and the line under the heading names every part, each a button that jumps to it. */
    @Test fun documentariesPlayFromTheirPlatesAndTheLineJumpsToEachPart() {
        var played: String? = null
        val withDocs = shelves + Shelf(Department.DOCUMENTARIES, listOf(Entry.Film(film("doc", addedAt = 3))))
        show {
            LatestScreen(
                libraryPagesOf(withDocs, WatchSnapshot.Empty, emptySet(), now = 0).latest, WatchSnapshot.Empty, emptySet(), columns = 3,
                onOpenTitle = {}, onOpenCollection = {}, onPlay = { played = it },
            )
        }
        listOf("Movies", "Series", "Documentaries", "Tutorials").forEach { compose.onNode(hasText(it) and hasClickAction()).assertExists() }
        compose.onNode(hasText("Film doc") and hasClickAction()).performClick()
        assertEquals("doc", played)
    }

    /** The newest books come last, as the web's `renderLatest` ends with them: a jump pill, a heading, and a cover that plays. */
    @Test fun audiobooksComeLastAndPlayFromTheirCovers() {
        var played: String? = null
        val withBooks = shelves + Shelf(Department.AUDIOBOOKS, listOf(Entry.Film(film("book", addedAt = 4).copy(kind = Kind.AUDIOBOOK))))
        show {
            LatestScreen(
                libraryPagesOf(withBooks, WatchSnapshot.Empty, emptySet(), now = 0).latest, WatchSnapshot.Empty, emptySet(), columns = 3,
                onOpenTitle = {}, onOpenCollection = {}, onPlay = { played = it },
            )
        }
        compose.onNode(hasText("Audiobooks") and hasClickAction()).assertExists()
        compose.onNode(hasText("Audiobooks") and isHeading()).assertExists()
        compose.onNode(hasText("Film book") and hasClickAction()).performScrollTo().performClick()
        assertEquals("book", played)
    }
}
