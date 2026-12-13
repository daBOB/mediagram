package catalog

import model.MediaSet

/** How many plates a row holds before the rest is left to its own shelf. Also TV's own row width — six plates fit a television without a rail (`TvHomeRow`'s own doc); changing it moves TV too, not just parity with the web's own row limits. */
const val HOME_ROW_LIMIT = 6

/** The web's own `POSTER_ROW_LIMIT` (`home-shelves.js:21`) — Recently Added and Latest series hold this many on Home, more than [HOME_ROW_LIMIT] (which still governs Continue/Next up and Latest courses there, and TV's own row width everywhere). */
const val HOME_POSTER_ROW_LIMIT = 8

/** One set on Continue or Next up: what to play, what to say under it, and its own mark. */
data class SetCard(val set: MediaSet, val caption: String, val progress: Float?, val watched: Boolean, val held: Boolean = false)

/**
 * What arrived, newest first, by department — the web's `latestMovies`,
 * `latestSeries`, `latestCourses` and `latestDocumentaries`
 * (`home-shelves.js`). Home draws the series, the documentaries and the
 * courses; the Latest page draws all four. Each total is the whole shelf,
 * what "See all" would open, which a cut row cannot say on its own.
 * [documentaries] are titles, not folders: a documentary plays as itself,
 * on its own or in a folder, as the Documentaries page's "Recently added" has it.
 * [audiobooks] are the newest books, which only the Latest page draws, as the
 * web's `renderLatest` does after its courses.
 */
data class Latest(
    val movies: List<Entry.Film>,
    val series: List<Entry.Collection>,
    val courses: List<Entry.Collection>,
    val moviesTotal: Int,
    val seriesTotal: Int,
    val coursesTotal: Int,
    val documentaries: List<MediaSet> = emptyList(),
    val documentariesTotal: Int = 0,
    val audiobooks: List<MediaSet> = emptyList(),
)

/**
 * [Latest] over [shelves]: films and series cut to [posterLimit], courses to
 * [limit], as the web's `homeShelves` cuts them — a course row is a list, not
 * a row of posters, and keeps the shorter limit. Documentaries are cut to
 * [posterLimit] too, singles before folders' episodes on a tie, in the web's
 * order. No anime: the web never draws it as a Latest row.
 */
fun latestOf(
    shelves: List<Shelf>,
    posterLimit: Int = HOME_POSTER_ROW_LIMIT,
    limit: Int = HOME_ROW_LIMIT,
): Latest {
    fun entriesOf(department: Department) = shelves.firstOrNull { it.department == department }?.entries.orEmpty()
    val movies = entriesOf(Department.MOVIES)
    val series = entriesOf(Department.SERIES)
    val courses = entriesOf(Department.TUTORIALS)
    val docus = entriesOf(Department.DOCUMENTARIES)
    val documentaries =
        docus.filterIsInstance<Entry.Film>().map { it.set } +
            docus.filterIsInstance<Entry.Collection>().flatMap { playOrder(it.divisions) }
    return Latest(
        movies = newestFirst(movies, posterLimit).filterIsInstance<Entry.Film>(),
        series = newestFirst(series, posterLimit).filterIsInstance<Entry.Collection>(),
        courses = newestFirst(courses, limit).filterIsInstance<Entry.Collection>(),
        moviesTotal = movies.size,
        seriesTotal = series.size,
        coursesTotal = courses.size,
        documentaries = documentaries.sortedByDescending(MediaSet::addedAt).take(posterLimit),
        documentariesTotal = documentaries.size,
        audiobooks = entriesOf(Department.AUDIOBOOKS).filterIsInstance<Entry.Film>().map { it.set }.sortedByDescending(MediaSet::addedAt).take(posterLimit),
    )
}

/**
 * [shelves]' own collections, for [underwayOf]'s "what is underway" —
 * Documentaries excluded, the same way `home-shelves.js`'s own underway loop
 * only ever walks series, anime and tutorials: a documentary has no "next
 * episode" the way a show or a course does, so its folders never offer one
 * here even though a viewer can still resume one directly through the flat,
 * kind-agnostic Continue list [underwayOf] also returns. Audiobooks holds
 * no collections at all.
 */
internal fun collectionsForNextUp(shelves: List<Shelf>): List<Entry.Collection> =
    shelves
        .asSequence()
        .filter {
            when (it.department) {
                Department.DOCUMENTARIES, Department.AUDIOBOOKS -> false
                Department.MOVIES, Department.SERIES, Department.ANIME, Department.TUTORIALS -> true
            }
        }.flatMap { it.entries }
        .filterIsInstance<Entry.Collection>()
        .toList()

/**
 * Every set anywhere in [shelves], keyed by id — a film as much as an
 * episode or a lesson. [continueWall], [watchlistWall] and [kidsWall] in
 * `KeptShelves.kt` resolve the same ids the same way, against the same
 * shelves. A department page needs it for the same reason [magazineHomeOf]
 * does: a Continue row resolves a progress row to its set before the
 * department's own [showsDepartmentOf] narrows it to one kind, and a
 * progress row can name a set of any kind.
 */
fun allSetsById(shelves: List<Shelf>): Map<String, MediaSet> {
    val byId = HashMap<String, MediaSet>()
    for (shelf in shelves) {
        for (entry in shelf.entries) {
            when (entry) {
                // Every copy of a film held more than once, each as itself: a progress row or a list names a copy.
                is Entry.Film -> for (version in versionsOf(entry.set)) byId[version.setId] = version

                is Entry.Collection -> for (division in entry.divisions.asSequence().flatMap { it.walk() }) {
                    for (set in division.items) byId[set.setId] = set
                }
            }
        }
    }
    return byId
}

/**
 * Newest first, on a copy — the shelf keeps the order it was built in.
 * Internal rather than private: [showsDepartmentOf] (`Departments.kt`) ranks
 * a department's own "New episodes" row the same way, over a department's
 * shows rather than a whole shelf.
 */
internal fun newestFirst(
    entries: List<Entry>,
    limit: Int,
): List<Entry> = entries.sortedByDescending(::arrivedAt).take(limit)

/**
 * When an entry last gained something.
 *
 * A collection is dated by its newest member, not its first: a series still
 * being uploaded keeps its place on the row, and one finished two years ago
 * does not hold the top of it for having been started recently.
 */
private fun arrivedAt(entry: Entry): Long =
    when (entry) {
        is Entry.Film -> {
            entry.set.addedAt
        }

        is Entry.Collection -> {
            entry.divisions
                .asSequence()
                .flatMap { it.walk() }
                .flatMap { it.items.asSequence() }
                .maxOfOrNull(MediaSet::addedAt)
                ?: 0
        }
    }
